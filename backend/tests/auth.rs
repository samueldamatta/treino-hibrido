use axum::{
    body::Body,
    http::{header, Request, Response, StatusCode},
    Router,
};
use sqlx::PgPool;
use tower::ServiceExt;

const SENHA: &str = "senha-certa";

fn app(db: PgPool) -> (Router, tempfile::TempDir) {
    let dir = tempfile::tempdir().unwrap();
    let hash = treino_hibrido::auth::gerar_hash(SENHA);
    (treino_hibrido::app(db, dir.path(), hash), dir)
}

async fn send(app: &Router, req: Request<Body>) -> Response<Body> {
    app.clone().oneshot(req).await.unwrap()
}

fn sessao(cookie: Option<&str>) -> Request<Body> {
    let mut req = Request::get("/api/sessao");
    if let Some(c) = cookie {
        req = req.header(header::COOKIE, c);
    }
    req.body(Body::empty()).unwrap()
}

fn login(senha: &str) -> Request<Body> {
    Request::post("/api/login")
        .header(header::CONTENT_TYPE, "application/json")
        .body(Body::from(format!(r#"{{"senha":"{senha}"}}"#)))
        .unwrap()
}

fn set_cookie(res: &Response<Body>) -> String {
    res.headers()[header::SET_COOKIE].to_str().unwrap().to_owned()
}

fn cookie_value(set_cookie: &str) -> &str {
    set_cookie.split(';').next().unwrap()
}

#[sqlx::test]
async fn login_with_right_password_opens_a_session(db: PgPool) {
    let (app, _dir) = app(db);

    let res = send(&app, login(SENHA)).await;
    assert_eq!(res.status(), StatusCode::NO_CONTENT);
    let cookie = set_cookie(&res);

    let res = send(&app, sessao(Some(cookie_value(&cookie)))).await;
    assert_eq!(res.status(), StatusCode::NO_CONTENT);
}

#[sqlx::test]
async fn session_cookie_is_http_only_secure_and_lasts_90_days(db: PgPool) {
    let (app, _dir) = app(db);

    let cookie = set_cookie(&send(&app, login(SENHA)).await);

    assert!(cookie.contains("HttpOnly"), "{cookie}");
    assert!(cookie.contains("Secure"), "{cookie}");
    assert!(cookie.contains("Max-Age=7776000"), "{cookie}");
}

#[sqlx::test]
async fn login_with_wrong_password_is_unauthorized_and_sets_no_cookie(db: PgPool) {
    let (app, _dir) = app(db);

    let res = send(&app, login("senha-errada")).await;

    assert_eq!(res.status(), StatusCode::UNAUTHORIZED);
    assert!(res.headers().get(header::SET_COOKIE).is_none());
}

#[sqlx::test]
async fn too_many_wrong_passwords_block_login_even_with_the_right_one(db: PgPool) {
    let (app, _dir) = app(db);
    for _ in 0..5 {
        assert_eq!(send(&app, login("senha-errada")).await.status(), StatusCode::UNAUTHORIZED);
    }

    let res = send(&app, login(SENHA)).await;

    assert_eq!(res.status(), StatusCode::TOO_MANY_REQUESTS);
    assert!(res.headers().get(header::SET_COOKIE).is_none());
}

#[sqlx::test]
async fn parallel_wrong_passwords_cannot_exceed_the_attempt_limit(db: PgPool) {
    let (app, _dir) = app(db);
    let tentativas: Vec<_> = (0..20)
        .map(|_| {
            let app = app.clone();
            tokio::spawn(async move { send(&app, login("senha-errada")).await.status() })
        })
        .collect();

    let mut erradas = 0;
    for t in tentativas {
        if t.await.unwrap() == StatusCode::UNAUTHORIZED {
            erradas += 1;
        }
    }

    assert_eq!(erradas, 5);
}

#[sqlx::test]
async fn made_up_session_token_is_unauthorized(db: PgPool) {
    let (app, _dir) = app(db);

    let res = send(&app, sessao(Some("sessao=inventado"))).await;

    assert_eq!(res.status(), StatusCode::UNAUTHORIZED);
}

#[sqlx::test]
async fn unknown_api_route_is_not_found_when_logged_in(db: PgPool) {
    let (app, _dir) = app(db);
    let cookie = set_cookie(&send(&app, login(SENHA)).await);

    let req = Request::get("/api/nada")
        .header(header::COOKIE, cookie_value(&cookie))
        .body(Body::empty())
        .unwrap();

    assert_eq!(send(&app, req).await.status(), StatusCode::NOT_FOUND);
}

#[sqlx::test]
async fn api_without_session_is_unauthorized(db: PgPool) {
    let (app, _dir) = app(db);

    assert_eq!(send(&app, sessao(None)).await.status(), StatusCode::UNAUTHORIZED);
}
