use crate::models::simulation::request::SimulationRequest;
use crate::models::simulation::response::{SimulationResponse, SimulationStats};

// Заглушка симуляции: пока не считает траектории и возвращает пустой набор лучей.
pub(crate) fn simulate(request: SimulationRequest) -> SimulationResponse {
    SimulationResponse {
        scene: request.scene,
        rays: Vec::new(),
        stats: SimulationStats {
            total_rays: 0,
            total_bounces: 0,
            total_absorbed: 0,
            total_terminated_by_limit: 0,
            simulation_time_ms: 0,
        },
    }
}
