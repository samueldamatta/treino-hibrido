use std::time::Duration;

use axum::{body::Body, http::Request, http::StatusCode};
use sqlx::{postgres::PgPoolOptions, PgPool};
use tower::ServiceExt;

async fn get_status(app: axum::Router, uri: &str) -> StatusCode {
    let req = Request::get(uri).body(Body::empty()).unwrap();
    app.oneshot(req).await.unwrap().status()
}

#[sqlx::test]
async fn health_is_ok_when_database_is_reachable(db: PgPool) {
    let dir = tempfile::tempdir().unwrap();
    let app = treino_hibrido::app(db, dir.path(), String::new());

    assert_eq!(get_status(app, "/api/health").await, StatusCode::OK);
}

#[tokio::test]
async fn health_is_unavailable_when_database_is_unreachable() {
    let db = PgPoolOptions::new()
        .acquire_timeout(Duration::from_millis(500))
        .connect_lazy("postgres://nobody:nothing@127.0.0.1:1/none")
        .unwrap();
    let dir = tempfile::tempdir().unwrap();
    let app = treino_hibrido::app(db, dir.path(), String::new());

    assert_eq!(get_status(app, "/api/health").await, StatusCode::SERVICE_UNAVAILABLE);
}
