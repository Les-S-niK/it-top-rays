// API-контракт для взаимодействия с Front-end частью.
// Не менять локально
// Все изменения только через согласование.

use serde::{Deserialize, Serialize};

use crate::models::scene::SceneSize;

#[derive(Debug, Deserialize)]
pub struct SimulationRequest {
    pub scene: SceneSize,
    pub sources: Vec<Source>,
    pub objects: Vec<SceneObject>,
    pub settings: SimulationSettings,
}

#[derive(Debug, Deserialize)]
pub struct Source {
    pub id: String,
    pub x: f64,
    pub y: f64,
}

/// Square    → { "id", "type": "square",   "x", "y", "size" }
/// Triangle  → { "id", "type": "triangle", "x", "y", "size", "orientation"? }
/// Circle    → { "id", "type": "circle",   "x", "y", "radius" }
#[derive(Debug, Deserialize)]
#[serde(tag = "type", rename_all = "lowercase")]
pub enum SceneObject {
    Square {
        id: String,
        x: f64,
        y: f64,
        size: f64,
    },
    Triangle {
        id: String,
        x: f64,
        y: f64,
        size: f64,
        #[serde(default)]
        orientation: TriangleOrientation,
    },
    Circle {
        id: String,
        x: f64,
        y: f64,
        radius: f64,
    },
}

impl SceneObject {
    pub fn id(&self) -> &str {
        match self {
            SceneObject::Square { id, .. }
            | SceneObject::Triangle { id, .. }
            | SceneObject::Circle { id, .. } => id,
        }
    }
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum TriangleOrientation {
    #[default]
    Up,
    Down,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SimulationSettings {
    pub rays_per_source: u32,
    pub reflection_chance: f64,
    #[serde(default = "default_max_bounces")]
    pub max_bounces: u32,
    #[serde(default = "default_max_distance")]
    pub max_distance: f64,
}

fn default_max_bounces() -> u32 {
    5
}

fn default_max_distance() -> f64 {
    5000.0
}
