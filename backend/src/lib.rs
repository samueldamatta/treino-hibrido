pub mod auth;
pub mod limitador;
pub mod programa;

use std::path::Path;

use axum::{
    extract::State,
    http::StatusCode,
    middleware,
    routing::{get, post},
    Router,
};
use sqlx::PgPool;
use tower_http::services::{ServeDir, ServeFile};

use auth::AuthState;

pub fn app(db: PgPool, static_dir: &Path, senha_hash: String) -> Router {
    let state = AuthState::new(db, senha_hash);

    let protegida = Router::new()
        .route("/sessao", get(|| async { StatusCode::NO_CONTENT }))
        .fallback(|| async { StatusCode::NOT_FOUND })
        .layer(middleware::from_fn_with_state(state.clone(), auth::exigir_sessao));

    let api = Router::new()
        .route("/health", get(health))
        .route("/login", post(auth::login))
        .merge(protegida)
        .with_state(state);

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
