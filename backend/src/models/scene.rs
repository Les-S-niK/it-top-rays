// API-контракт для взаимодействия с Front-end частью.
// Не менять локально
// Все изменения только через согласование.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, Deserialize, Serialize)]
pub struct SceneSize {
    pub width: f64,
    pub height: f64,
}
