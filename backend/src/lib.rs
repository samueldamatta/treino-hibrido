use std::path::Path;

use axum::{extract::State, http::StatusCode, routing::get, Router};
use sqlx::PgPool;
use tower_http::services::{ServeDir, ServeFile};

pub fn app(db: PgPool, static_dir: &Path) -> Router {
    let api = Router::new()
        .route("/health", get(health))
        .fallback(|| async { StatusCode::NOT_FOUND })
        .with_state(db);

    let frontend =
        ServeDir::new(static_dir).fallback(ServeFile::new(static_dir.join("index.html")));

    Router::new()
        .nest("/api", api)
        .nest_service("/assets", ServeDir::new(static_dir.join("assets")))
        .fallback_service(frontend)
}

async fn health(State(db): State<PgPool>) -> StatusCode {
    match sqlx::query("SELECT 1").execute(&db).await {
        Ok(_) => StatusCode::OK,
        Err(_) => StatusCode::SERVICE_UNAVAILABLE,
    }
}
