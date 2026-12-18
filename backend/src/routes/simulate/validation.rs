use axum::{
    http::StatusCode,
    response::{IntoResponse, Response},
    Json,
};
use serde::Serialize;

use crate::models::simulation::request::SimulationRequest;

/// Максимальное количество лучей в веере одного источника.
const MAX_RAYS_PER_SOURCE: u32 = 1_000;
/// Максимальное суммарное количество лучей по всем источникам.
const MAX_TOTAL_RAYS: u64 = 10_000;
/// Максимальное количество объектов на сцене.
const MAX_OBJECTS: usize = 1_000;
/// Верхняя граница лимита длины пути луча.
const MAX_MAX_DISTANCE: f64 = 100_000.0;

/// Ошибка валидации входного запроса.
///
/// Сериализуется в формат, который ожидает front-end:
/// `{ "error": { "code": "...", "message": "...", "field": "..." } }`.
#[derive(Debug, Serialize)]
pub(crate) struct ApiError {
    code: &'static str,
    message: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    field: Option<&'static str>,
}

#[derive(Debug, Serialize)]
struct ApiErrorBody {
    error: ApiError,
}

impl ApiError {
    fn validation(field: &'static str, message: impl Into<String>) -> Self {
        Self {
            code: "validation_error",
            message: message.into(),
            field: Some(field),
        }
    }

    fn limit_exceeded(field: Option<&'static str>, message: impl Into<String>) -> Self {
        Self {
            code: "limit_exceeded",
            message: message.into(),
            field,
        }
    }
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        (StatusCode::BAD_REQUEST, Json(ApiErrorBody { error: self })).into_response()
    }
}

/// Проверяет входные данные запроса на соответствие API-контракту.
pub(crate) fn validate_request(request: &SimulationRequest) -> Result<(), ApiError> {
    let scene = &request.scene;
    if !(scene.width > 0.0) {
        return Err(ApiError::validation(
            "scene.width",
            "scene.width должен быть больше 0",
        ));
    }
    if !(scene.height > 0.0) {
        return Err(ApiError::validation(
            "scene.height",
            "scene.height должен быть больше 0",
        ));
    }

    let settings = &request.settings;
    if settings.rays_per_source == 0 {
        return Err(ApiError::validation(
            "settings.raysPerSource",
            "settings.raysPerSource должен быть не меньше 1",
        ));
    }
    if !(0.0..=1.0).contains(&settings.reflection_chance) {
        return Err(ApiError::validation(
            "settings.reflectionChance",
            "settings.reflectionChance должен быть в диапазоне [0, 1]",
        ));
    }
    if !(settings.max_distance > 0.0 && settings.max_distance <= MAX_MAX_DISTANCE) {
        return Err(ApiError::validation(
            "settings.maxDistance",
            format!("settings.maxDistance должен быть больше 0 и не больше {MAX_MAX_DISTANCE}"),
        ));
    }
    if settings.max_bounces == 0 {
        return Err(ApiError::validation(
            "settings.maxBounces",
            "settings.maxBounces должен быть не меньше 1",
        ));
    }

    if settings.rays_per_source > MAX_RAYS_PER_SOURCE {
        return Err(ApiError::limit_exceeded(
            Some("settings.raysPerSource"),
            format!(
                "Слишком много лучей на источник: {} (максимум {MAX_RAYS_PER_SOURCE})",
                settings.rays_per_source
            ),
        ));
    }

    let total_rays = request.sources.len() as u64 * u64::from(settings.rays_per_source);
    if total_rays > MAX_TOTAL_RAYS {
        return Err(ApiError::limit_exceeded(
            None,
            format!("Слишком много лучей суммарно: {total_rays} (максимум {MAX_TOTAL_RAYS})"),
        ));
    }

    if request.objects.len() > MAX_OBJECTS {
        return Err(ApiError::limit_exceeded(
            Some("objects"),
            format!(
                "Слишком много объектов: {} (максимум {MAX_OBJECTS})",
                request.objects.len()
            ),
        ));
    }

    Ok(())
}
