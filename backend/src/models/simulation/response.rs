// API-контракт для взаимодействия с Front-end частью.
// Не менять локально
// Все изменения только через согласование.

use serde::{Deserialize, Serialize};

use crate::models::scene::SceneSize;

#[derive(Debug, Serialize)]
pub struct SimulationResponse {
    pub scene: SceneSize,
    pub rays: Vec<RayResult>,
    pub stats: SimulationStats,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RayResult {
    pub source_id: String,
    pub ray_index: u32,
    pub angle: f64,
    pub points: Vec<RayPoint>,
    pub bounces: u32,
    pub absorbed: bool,
    pub termination_reason: TerminationReason,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub struct RayPoint {
    pub x: f64,
    pub y: f64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum TerminationReason {
    Absorbed,
    MaxBounces,
    MaxDistance,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SimulationStats {
    pub total_rays: u64,
    pub total_bounces: u64,
    pub total_absorbed: u64,
    pub total_terminated_by_limit: u64,
    pub simulation_time_ms: u64,
}
