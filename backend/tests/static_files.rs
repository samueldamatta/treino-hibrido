use axum::{body::Body, http::Request, http::StatusCode};
use http_body_util::BodyExt;
use sqlx::PgPool;
use tower::ServiceExt;

async fn get(app: axum::Router, uri: &str) -> (StatusCode, String) {
    let req = Request::get(uri).body(Body::empty()).unwrap();
    let res = app.oneshot(req).await.unwrap();
    let status = res.status();
    let body = res.into_body().collect().await.unwrap().to_bytes();
    (status, String::from_utf8_lossy(&body).into_owned())
}

fn app_with_frontend(db: PgPool) -> (axum::Router, tempfile::TempDir) {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(dir.path().join("index.html"), "<h1>Treino</h1>").unwrap();
    std::fs::create_dir(dir.path().join("assets")).unwrap();
    std::fs::write(dir.path().join("assets/app.js"), "console.log(1)").unwrap();
    (treino_hibrido::app(db, dir.path()), dir)
}

#[sqlx::test]
async fn root_serves_the_frontend(db: PgPool) {
    let (app, _dir) = app_with_frontend(db);

    assert_eq!(get(app, "/").await, (StatusCode::OK, "<h1>Treino</h1>".into()));
}

#[sqlx::test]
async fn assets_are_served_as_files(db: PgPool) {
    let (app, _dir) = app_with_frontend(db);

    assert_eq!(get(app, "/assets/app.js").await, (StatusCode::OK, "console.log(1)".into()));
}

#[sqlx::test]
async fn unknown_page_falls_back_to_the_frontend(db: PgPool) {
    let (app, _dir) = app_with_frontend(db);

    assert_eq!(get(app, "/semana/3").await, (StatusCode::OK, "<h1>Treino</h1>".into()));
}

#[sqlx::test]
async fn unknown_api_route_is_not_found(db: PgPool) {
    let (app, _dir) = app_with_frontend(db);

    assert_eq!(get(app, "/api/nada").await.0, StatusCode::NOT_FOUND);
}

#[sqlx::test]
async fn missing_asset_is_not_found(db: PgPool) {
    let (app, _dir) = app_with_frontend(db);

    assert_eq!(get(app, "/assets/nada.js").await.0, StatusCode::NOT_FOUND);
}
