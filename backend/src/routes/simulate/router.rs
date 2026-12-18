use axum::{extract::DefaultBodyLimit, routing::post, Json, Router};
use tower_http::cors::CorsLayer;

use crate::models::simulation::request::SimulationRequest;
use crate::models::simulation::response::SimulationResponse;
use crate::routes::simulate::service;
use crate::routes::simulate::validation::{validate_request, ApiError};

/// Максимальный размер тела запроса — 1 МиБ.
const MAX_BODY_SIZE_BYTES: usize = 1024 * 1024;

pub(crate) async fn get_router() -> Router {
    Router::new()
        .route("/api/simulate", post(simulate))
        .layer(DefaultBodyLimit::max(MAX_BODY_SIZE_BYTES))
        .layer(CorsLayer::permissive())
}

async fn simulate(
    Json(request): Json<SimulationRequest>,
) -> Result<Json<SimulationResponse>, ApiError> {
    validate_request(&request)?;
    Ok(Json(service::simulate(request)))
}
