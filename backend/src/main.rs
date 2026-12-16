mod models;
mod routes;
mod service;
mod utils;

use std::net::SocketAddr;

#[tokio::main]
async fn main() {
    let port = 8090;
    let address = SocketAddr::from(([0, 0, 0, 0], port));

    let app = routes::simulate::router::get_router().await;

    axum::Server::bind(&address)
        .serve(app.into_make_service())
        .await
        .unwrap();
}
