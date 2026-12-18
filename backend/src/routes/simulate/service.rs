use std::f64::consts::TAU;
use std::time::Instant;

use crate::models::simulation::request::SimulationRequest;
use crate::models::simulation::response::{
    RayPoint, RayResult, SimulationResponse, SimulationStats,
};
use crate::service::geometry::vec2::Vec2;
use crate::service::simulation::trace::trace_ray;

pub(crate) fn simulate(request: SimulationRequest) -> SimulationResponse {
    let started_at = Instant::now();

    let settings = &request.settings;
    let mut rays = Vec::new();
    let mut total_bounces = 0_u64;
    let mut total_absorbed = 0_u64;
    let mut total_terminated_by_limit = 0_u64;

    // Порядок лучей в ответе строго фиксирован: сначала источники в порядке из запроса,
    // внутри каждого источника — по возрастанию ray_index. На этот порядок опираются тесты.
    for source in &request.sources {
        for ray_index in 0..settings.rays_per_source {
            let angle = TAU * f64::from(ray_index) / f64::from(settings.rays_per_source);
            let dir = Vec2::new(angle.cos(), angle.sin());

            let outcome = trace_ray(
                Vec2::new(source.x, source.y),
                dir,
                &request.objects,
                settings.reflection_chance,
                settings.max_bounces,
                settings.max_distance,
            );

            total_bounces += u64::from(outcome.bounces);
            if outcome.absorbed {
                total_absorbed += 1;
            } else {
                total_terminated_by_limit += 1;
            }

            rays.push(RayResult {
                source_id: source.id.clone(),
                ray_index,
                angle,
                points: outcome
                    .points
                    .into_iter()
                    .map(|point| RayPoint {
                        x: point.x,
                        y: point.y,
                    })
                    .collect(),
                bounces: outcome.bounces,
                absorbed: outcome.absorbed,
                termination_reason: outcome.reason,
            });
        }
    }

    let total_rays = rays.len() as u64;

    SimulationResponse {
        scene: request.scene,
        rays,
        stats: SimulationStats {
            total_rays,
            total_bounces,
            total_absorbed,
            total_terminated_by_limit,
            simulation_time_ms: started_at.elapsed().as_millis() as u64,
        },
    }
}
