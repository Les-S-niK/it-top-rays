use axum::{extract::Path, response::IntoResponse, routing::get, Json, Router};

pub(crate) async fn get_router() -> Router {
    Router::new().route("/", get(hello))
}

async fn hello() -> &'static str {
    "Hello"
}
