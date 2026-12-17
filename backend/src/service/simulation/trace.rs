use std::collections::hash_map::RandomState;
use std::hash::{BuildHasher, Hasher};

use crate::models::simulation::request::{SceneObject, TriangleOrientation};
use crate::models::simulation::response::TerminationReason;
use crate::service::geometry::ray::Ray;
use crate::service::geometry::shapes::{ray_circle, ray_segment, Hit};
use crate::service::geometry::vec2::Vec2;

#[derive(Debug, Clone, PartialEq)]
pub struct TraceOutcome {
    pub points: Vec<Vec2>,
    pub bounces: u32,
    pub absorbed: bool,
    pub reason: TerminationReason,
}

/// Строит полный путь луча: последовательно ищет ближайшие пересечения
/// с объектами сцены, отражает луч с заданной вероятностью и останавливается
/// при поглощении или достижении лимитов `max_bounces` / `max_distance`.
pub fn trace_ray(
    origin: Vec2,
    dir: Vec2,
    objects: &[SceneObject],
    reflection_chance: f64,
    max_bounces: u32,
    max_distance: f64,
) -> TraceOutcome {
    let mut points = vec![origin];
    let mut bounces = 0;

    let dir_len = dir.len();
    if !(dir_len > 0.0 && dir_len.is_finite())
        || !origin.x.is_finite()
        || !origin.y.is_finite()
        || !(max_distance > 0.0)
    {
        return TraceOutcome {
            points,
            bounces,
            absorbed: false,
            reason: TerminationReason::MaxDistance,
        };
    }

    let mut current_origin = origin;
    let mut current_dir = dir.scale(1.0 / dir_len);
    let mut remaining = max_distance;

    loop {
        if !(remaining > 0.0) {
            return TraceOutcome {
                points,
                bounces,
                absorbed: false,
                reason: TerminationReason::MaxDistance,
            };
        }

        let ray = Ray {
            origin: current_origin,
            dir: current_dir,
            max_distance: remaining,
        };

        match nearest_hit(&ray, objects) {
            Some(hit) if hit.t <= remaining => {
                points.push(hit.point);

                if !should_reflect(reflection_chance) {
                    return TraceOutcome {
                        points,
                        bounces,
                        absorbed: true,
                        reason: TerminationReason::Absorbed,
                    };
                }

                if bounces >= max_bounces {
                    return TraceOutcome {
                        points,
                        bounces,
                        absorbed: false,
                        reason: TerminationReason::MaxBounces,
                    };
                }

                bounces += 1;
                remaining -= hit.t;

                let reflected = ray.reflect(hit.point, hit.normal);
                current_origin = reflected.origin;
                current_dir = reflected.dir;
            }
            _ => {
                if remaining.is_finite() {
                    points.push(current_origin.add(current_dir.scale(remaining)));
                }
                return TraceOutcome {
                    points,
                    bounces,
                    absorbed: false,
                    reason: TerminationReason::MaxDistance,
                };
            }
        }
    }
}

fn nearest_hit(ray: &Ray, objects: &[SceneObject]) -> Option<Hit> {
    let mut nearest: Option<Hit> = None;

    for object in objects {
        match object {
            SceneObject::Square { x, y, size, .. } => {
                if let Some(edges) = square_edges(*x, *y, *size) {
                    for (a, b) in edges {
                        update_nearest(&mut nearest, ray_segment(ray, a, b));
                    }
                }
            }
            SceneObject::Triangle {
                x,
                y,
                size,
                orientation,
                ..
            } => {
                if let Some(edges) = triangle_edges(*x, *y, *size, *orientation) {
                    for (a, b) in edges {
                        update_nearest(&mut nearest, ray_segment(ray, a, b));
                    }
                }
            }
            SceneObject::Circle { x, y, radius, .. } => {
                update_nearest(&mut nearest, ray_circle(ray, Vec2::new(*x, *y), *radius));
            }
        }
    }

    nearest
}

fn update_nearest(nearest: &mut Option<Hit>, candidate: Option<Hit>) {
    if let Some(hit) = candidate {
        if nearest.as_ref().map_or(true, |current| hit.t < current.t) {
            *nearest = Some(hit);
        }
    }
}

fn square_edges(x: f64, y: f64, size: f64) -> Option<[(Vec2, Vec2); 4]> {
    if !(size > 0.0 && size.is_finite() && x.is_finite() && y.is_finite()) {
        return None;
    }

    let top_left = Vec2::new(x, y);
    let top_right = Vec2::new(x + size, y);
    let bottom_right = Vec2::new(x + size, y + size);
    let bottom_left = Vec2::new(x, y + size);

    Some([
        (top_left, top_right),
        (top_right, bottom_right),
        (bottom_right, bottom_left),
        (bottom_left, top_left),
    ])
}

fn triangle_edges(
    x: f64,
    y: f64,
    size: f64,
    orientation: TriangleOrientation,
) -> Option<[(Vec2, Vec2); 3]> {
    if !(size > 0.0 && size.is_finite() && x.is_finite() && y.is_finite()) {
        return None;
    }

    match orientation {
        TriangleOrientation::Up => {
            let apex = Vec2::new(x + size * 0.5, y);
            let bottom_left = Vec2::new(x, y + size);
            let bottom_right = Vec2::new(x + size, y + size);

            Some([
                (apex, bottom_right),
                (bottom_right, bottom_left),
                (bottom_left, apex),
            ])
        }
        TriangleOrientation::Down => {
            let top_left = Vec2::new(x, y);
            let top_right = Vec2::new(x + size, y);
            let bottom = Vec2::new(x + size * 0.5, y + size);

            Some([
                (top_left, top_right),
                (top_right, bottom),
                (bottom, top_left),
            ])
        }
    }
}

fn should_reflect(reflection_chance: f64) -> bool {
    if !(reflection_chance > 0.0) {
        return false;
    }
    if reflection_chance >= 1.0 {
        return true;
    }

    random_unit() < reflection_chance
}

fn random_unit() -> f64 {
    // RandomState инициализируется системным генератором ОС, поэтому
    // последовательность не повторяется между запусками.
    let state = RandomState::new();
    let mut hasher = state.build_hasher();
    hasher.write_u64(0);
    let bits = hasher.finish();

    (bits >> 11) as f64 / (1u64 << 53) as f64
}

#[cfg(test)]
mod tests {
    use super::*;

    const EPS: f64 = 1e-9;

    #[track_caller]
    fn assert_approx(actual: f64, expected: f64) {
        assert!(
            (actual - expected).abs() <= EPS,
            "expected {expected}, got {actual} (diff = {})",
            (actual - expected).abs()
        );
    }

    #[track_caller]
    fn assert_point(actual: Vec2, expected: Vec2) {
        assert_approx(actual.x, expected.x);
        assert_approx(actual.y, expected.y);
    }

    #[track_caller]
    fn assert_points(actual: &[Vec2], expected: &[Vec2]) {
        assert_eq!(actual.len(), expected.len());
        for (actual, expected) in actual.iter().zip(expected) {
            assert_point(*actual, *expected);
        }
    }

    fn square(x: f64, y: f64, size: f64) -> SceneObject {
        SceneObject::Square {
            id: "square".to_string(),
            x,
            y,
            size,
        }
    }

    #[test]
    fn empty_scene_terminates_at_max_distance() {
        let outcome = trace_ray(Vec2::new(0.0, 0.0), Vec2::new(1.0, 0.0), &[], 0.5, 5, 100.0);

        assert_points(
            &outcome.points,
            &[Vec2::new(0.0, 0.0), Vec2::new(100.0, 0.0)],
        );
        assert_eq!(outcome.bounces, 0);
        assert!(!outcome.absorbed);
        assert_eq!(outcome.reason, TerminationReason::MaxDistance);
    }

    #[test]
    fn reflection_chance_zero_absorbs_at_first_hit() {
        let objects = vec![square(10.0, -5.0, 10.0)];

        let outcome = trace_ray(
            Vec2::new(0.0, 0.0),
            Vec2::new(1.0, 0.0),
            &objects,
            0.0,
            5,
            100.0,
        );

        assert_points(
            &outcome.points,
            &[Vec2::new(0.0, 0.0), Vec2::new(10.0, 0.0)],
        );
        assert_eq!(outcome.bounces, 0);
        assert!(outcome.absorbed);
        assert_eq!(outcome.reason, TerminationReason::Absorbed);
    }

    #[test]
    fn reflection_chance_one_reflects_off_square() {
        let objects = vec![square(10.0, -5.0, 10.0)];

        let outcome = trace_ray(
            Vec2::new(0.0, 0.0),
            Vec2::new(1.0, 0.0),
            &objects,
            1.0,
            5,
            100.0,
        );

        assert_points(
            &outcome.points,
            &[
                Vec2::new(0.0, 0.0),
                Vec2::new(10.0, 0.0),
                Vec2::new(-80.0, 0.0),
            ],
        );
        assert_eq!(outcome.bounces, 1);
        assert!(!outcome.absorbed);
        assert_eq!(outcome.reason, TerminationReason::MaxDistance);
    }

    #[test]
    fn max_bounces_terminates_reflected_path() {
        let objects = vec![square(0.0, 0.0, 10.0)];

        let outcome = trace_ray(
            Vec2::new(5.0, 5.0),
            Vec2::new(1.0, 0.0),
            &objects,
            1.0,
            2,
            100.0,
        );

        assert_points(
            &outcome.points,
            &[
                Vec2::new(5.0, 5.0),
                Vec2::new(10.0, 5.0),
                Vec2::new(0.0, 5.0),
                Vec2::new(10.0, 5.0),
            ],
        );
        assert_eq!(outcome.bounces, 2);
        assert!(!outcome.absorbed);
        assert_eq!(outcome.reason, TerminationReason::MaxBounces);
    }

    #[test]
    fn max_distance_stops_before_square() {
        let objects = vec![square(10.0, -5.0, 10.0)];

        let outcome = trace_ray(
            Vec2::new(0.0, 0.0),
            Vec2::new(1.0, 0.0),
            &objects,
            0.0,
            5,
            5.0,
        );

        assert_points(&outcome.points, &[Vec2::new(0.0, 0.0), Vec2::new(5.0, 0.0)]);
        assert_eq!(outcome.bounces, 0);
        assert!(!outcome.absorbed);
        assert_eq!(outcome.reason, TerminationReason::MaxDistance);
    }
}
