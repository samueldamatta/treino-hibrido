#![allow(dead_code)]

use axum::{
    body::Body,
    http::{header, Method, Request, StatusCode},
    Router,
};
use http_body_util::BodyExt;
use serde_json::{json, Value};
use sqlx::PgPool;
use tower::ServiceExt;

pub const SENHA: &str = "senha-certa";
pub const FICTICIO: &str = include_str!("../import/ficticio.json");

pub struct Cliente {
    pub app: Router,
    cookie: String,
    _dir: tempfile::TempDir,
}

impl Cliente {
    pub async fn com_programa(db: PgPool) -> Self {
        treino_hibrido::programa::importar(&db, FICTICIO).await.unwrap();
        let dir = tempfile::tempdir().unwrap();
        let app = treino_hibrido::app(db, dir.path(), treino_hibrido::auth::gerar_hash(SENHA));
        let login = Request::post("/api/login")
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::from(json!({ "senha": SENHA }).to_string()))
            .unwrap();
        let res = app.clone().oneshot(login).await.unwrap();
        let cookie = res.headers()[header::SET_COOKIE].to_str().unwrap();
        let cookie = cookie.split(';').next().unwrap().to_owned();
        Self { app, cookie, _dir: dir }
    }

    pub async fn enviar(&self, metodo: Method, uri: &str, corpo: Option<Value>) -> (StatusCode, Value) {
        let req = Request::builder()
            .method(metodo)
            .uri(uri)
            .header(header::COOKIE, &self.cookie)
            .header(header::CONTENT_TYPE, "application/json");
        let corpo = corpo.map_or(Body::empty(), |c| Body::from(c.to_string()));
        let res = self.app.clone().oneshot(req.body(corpo).unwrap()).await.unwrap();
        let status = res.status();
        let bytes = res.into_body().collect().await.unwrap().to_bytes();
        (status, serde_json::from_slice(&bytes).unwrap_or(Value::Null))
    }

    pub async fn get(&self, uri: &str) -> Value {
        let (status, corpo) = self.enviar(Method::GET, uri, None).await;
        assert_eq!(status, StatusCode::OK, "GET {uri}");
        corpo
    }

    pub async fn semana(&self, numero: u64) -> Value {
        let programa = self.get("/api/programa").await;
        programa["semanas"].as_array().unwrap().iter().find(|s| s["numero"] == numero).unwrap().clone()
    }

    pub async fn id_do_treino(&self, semana: u64, letra: &str) -> i64 {
        let semana = self.semana(semana).await;
        let treinos = semana["treinos"].as_array().unwrap();
        treinos.iter().find(|t| t["letra"] == letra).unwrap()["id"].as_i64().unwrap()
    }
}


impl Cliente {
    // Posição (bloco, prescrição) no Treino do Programa fictício.
    pub async fn prescricao(&self, semana: u64, letra: &str, bloco: usize, ordem: usize) -> Value {
        let id = self.id_do_treino(semana, letra).await;
        let treino = self.get(&format!("/api/treinos/{id}")).await;
        treino["blocos"][bloco]["prescricoes"][ordem].clone()
    }

    pub async fn registrar(&self, prescricao: &Value, numero: u64, serie: Value) -> StatusCode {
        let id = prescricao["id"].as_i64().unwrap();
        let (status, _) = self.enviar(Method::PUT, &format!("/api/prescricoes/{id}/series/{numero}"), Some(serie)).await;
        status
    }
}
