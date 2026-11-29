use std::{sync::Arc, time::Duration};

use argon2::{
    password_hash::{rand_core::OsRng, PasswordHash, PasswordHasher, PasswordVerifier, SaltString},
    Argon2,
};
use axum::{
    extract::{FromRef, Request, State},
    http::{header, HeaderMap, StatusCode},
    middleware::Next,
    response::{IntoResponse, Response},
    Json,
};
use rand::RngCore;
use serde::Deserialize;
use sha2::{Digest, Sha256};
use sqlx::PgPool;

use crate::limitador::Limitador;

const COOKIE: &str = "sessao";
const DURACAO_DIAS: i64 = 90;
const MAX_FALHAS: u32 = 5;
const BLOQUEIO: Duration = Duration::from_secs(15 * 60);

#[derive(Clone, FromRef)]
pub struct AuthState {
    pub db: PgPool,
    pub senha_hash: Arc<str>,
    pub limitador: Arc<Limitador>,
    // Uma tentativa por vez: sem isso, chutes em paralelo passam todos pela checagem do limitador.
    pub tentativa: Arc<tokio::sync::Mutex<()>>,
}

impl AuthState {
    pub fn new(db: PgPool, senha_hash: String) -> Self {
        Self {
            db,
            senha_hash: senha_hash.into(),
            limitador: Arc::new(Limitador::new(MAX_FALHAS, BLOQUEIO)),
            tentativa: Arc::default(),
        }
    }
}

pub fn gerar_hash(senha: &str) -> String {
    let salt = SaltString::generate(&mut OsRng);
    Argon2::default()
        .hash_password(senha.as_bytes(), &salt)
        .expect("falha ao gerar hash")
        .to_string()
}

pub fn hash_valido(hash: &str) -> bool {
    PasswordHash::new(hash).is_ok()
}

#[derive(Deserialize)]
pub struct Login {
    senha: String,
}

pub async fn login(State(st): State<AuthState>, Json(body): Json<Login>) -> Response {
    let _vez = st.tentativa.lock().await;
    if st.limitador.bloqueado() {
        return StatusCode::TOO_MANY_REQUESTS.into_response();
    }
    let hash = st.senha_hash.clone();
    let ok = tokio::task::spawn_blocking(move || senha_confere(&body.senha, &hash))
        .await
        .unwrap_or(false);
    if !ok {
        st.limitador.registrar_falha();
        return StatusCode::UNAUTHORIZED.into_response();
    }
    st.limitador.registrar_sucesso();

    let _ = sqlx::query("DELETE FROM sessoes WHERE expira_em <= now()").execute(&st.db).await;
    let mut bytes = [0u8; 32];
    OsRng.fill_bytes(&mut bytes);
    let token = hex(&bytes);
    let criada = sqlx::query(
        "INSERT INTO sessoes (token_hash, expira_em) VALUES ($1, now() + make_interval(days => $2))",
    )
    .bind(hash_token(&token))
    .bind(DURACAO_DIAS as i32)
    .execute(&st.db)
    .await;
    if criada.is_err() {
        return StatusCode::SERVICE_UNAVAILABLE.into_response();
    }

    let max_age = DURACAO_DIAS * 24 * 60 * 60;
    let cookie =
        format!("{COOKIE}={token}; Path=/; Max-Age={max_age}; HttpOnly; Secure; SameSite=Lax");
    (StatusCode::NO_CONTENT, [(header::SET_COOKIE, cookie)]).into_response()
}

pub async fn exigir_sessao(State(db): State<PgPool>, req: Request, next: Next) -> Response {
    let Some(token) = token_do_cookie(req.headers()) else {
        return StatusCode::UNAUTHORIZED.into_response();
    };
    let valida = sqlx::query("SELECT 1 FROM sessoes WHERE token_hash = $1 AND expira_em > now()")
        .bind(hash_token(token))
        .fetch_optional(&db)
        .await;
    match valida {
        Ok(Some(_)) => next.run(req).await,
        Ok(None) => StatusCode::UNAUTHORIZED.into_response(),
        Err(_) => StatusCode::SERVICE_UNAVAILABLE.into_response(),
    }
}

fn senha_confere(senha: &str, hash: &str) -> bool {
    PasswordHash::new(hash)
        .map(|h| Argon2::default().verify_password(senha.as_bytes(), &h).is_ok())
        .unwrap_or(false)
}

fn token_do_cookie(headers: &HeaderMap) -> Option<&str> {
    headers
        .get_all(header::COOKIE)
        .iter()
        .filter_map(|v| v.to_str().ok())
        .flat_map(|v| v.split(';'))
        .find_map(|par| par.trim().strip_prefix(COOKIE)?.strip_prefix('='))
}

fn hash_token(token: &str) -> Vec<u8> {
    Sha256::digest(token.as_bytes()).to_vec()
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}
