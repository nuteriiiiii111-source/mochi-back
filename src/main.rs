use axum::http::Method;
use axum::{
    Router,
    routing::{delete, get, post},
};
use sqlx::postgres::PgPool;
use std::net::SocketAddr;
use tower_http::cors::{Any, CorsLayer};

use crate::db::{add_mochi, all_mochi, delete_mochi, mochi};
mod db;

#[tokio::main]
async fn main() {
    let db_url = "postgres://postgres@127.0.0.1:5432/mochi";

    let pool = PgPool::connect(db_url)
        .await
        .expect("Nie udało się połączyć z bazą danych");

    let cors = CorsLayer::new()
        .allow_methods([Method::GET, Method::POST, Method::DELETE])
        .allow_origin(Any);

    let app = Router::new()
        .route("/all", get(all_mochi))
        .route("/mochi/{id}", get(mochi))
        .route("/delete/{id}", delete(delete_mochi))
        .route("/add", post(add_mochi))
        .layer(cors)
        .with_state(pool);

    let addr = SocketAddr::from(([127, 0, 0, 1], 4000));
    let listener = tokio::net::TcpListener::bind(addr).await.unwrap();
    axum::serve(listener, app).await.unwrap();
}
