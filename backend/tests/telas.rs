use axum::{
    body::Body,
    http::{header, Method, Request, StatusCode},
    Router,
};
use http_body_util::BodyExt;
use serde_json::{json, Value};
use sqlx::PgPool;
use tower::ServiceExt;

const SENHA: &str = "senha-certa";
const FICTICIO: &str = include_str!("import/ficticio.json");

struct Cliente {
    app: Router,
    cookie: String,
    _dir: tempfile::TempDir,
}

impl Cliente {
    async fn com_programa(db: PgPool) -> Self {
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

    async fn enviar(&self, metodo: Method, uri: &str, corpo: Option<Value>) -> (StatusCode, Value) {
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

    async fn get(&self, uri: &str) -> Value {
        let (status, corpo) = self.enviar(Method::GET, uri, None).await;
        assert_eq!(status, StatusCode::OK, "GET {uri}");
        corpo
    }

    async fn semana(&self, numero: u64) -> Value {
        let programa = self.get("/api/programa").await;
        programa["semanas"].as_array().unwrap().iter().find(|s| s["numero"] == numero).unwrap().clone()
    }

    async fn id_do_treino(&self, semana: u64, letra: &str) -> i64 {
        let semana = self.semana(semana).await;
        let treinos = semana["treinos"].as_array().unwrap();
        treinos.iter().find(|t| t["letra"] == letra).unwrap()["id"].as_i64().unwrap()
    }
}

#[sqlx::test]
async fn the_program_lists_weeks_with_stage_and_workouts_none_completed(db: PgPool) {
    let cliente = Cliente::com_programa(db).await;

    let semana = cliente.semana(1).await;

    assert_eq!(semana["etapa"], "base");
    assert_eq!(semana["concluida"], false);
    let treinos: Vec<_> = semana["treinos"]
        .as_array()
        .unwrap()
        .iter()
        .map(|t| (t["letra"].clone(), t["grupo"].clone(), t["concluido_em"].clone()))
        .collect();
    assert_eq!(
        treinos,
        [
            (json!("A"), json!("Peito fictício"), Value::Null),
            (json!("B"), json!("Pernas fictícias"), Value::Null),
            (json!("C"), json!("Costas fictícias"), Value::Null),
        ]
    );
}

#[sqlx::test]
async fn completing_a_b_and_c_completes_the_week_and_unchecking_one_reopens_it(db: PgPool) {
    let cliente = Cliente::com_programa(db).await;
    for letra in ["A", "B", "C"] {
        let id = cliente.id_do_treino(1, letra).await;
        let (status, _) = cliente.enviar(Method::PUT, &format!("/api/treinos/{id}/conclusao"), None).await;
        assert_eq!(status, StatusCode::NO_CONTENT);
    }
    assert_eq!(cliente.semana(1).await["concluida"], true);
    assert_eq!(cliente.semana(5).await["concluida"], false);

    let id = cliente.id_do_treino(1, "B").await;
    let (status, _) = cliente.enviar(Method::DELETE, &format!("/api/treinos/{id}/conclusao"), None).await;

    assert_eq!(status, StatusCode::NO_CONTENT);
    assert_eq!(cliente.semana(1).await["concluida"], false);
}

#[sqlx::test]
async fn completing_a_workout_records_the_date_and_completing_again_keeps_it(db: PgPool) {
    let cliente = Cliente::com_programa(db).await;
    let id = cliente.id_do_treino(1, "A").await;
    let uri = format!("/api/treinos/{id}/conclusao");

    cliente.enviar(Method::PUT, &uri, None).await;
    let primeira = cliente.semana(1).await["treinos"][0]["concluido_em"].clone();
    tokio::time::sleep(std::time::Duration::from_millis(1100)).await;
    cliente.enviar(Method::PUT, &uri, None).await;

    let data = primeira.as_str().expect("concluido_em");
    assert!(data.len() == 20 && data.ends_with('Z'), "{data}");
    assert_eq!(cliente.semana(1).await["treinos"][0]["concluido_em"], primeira);
}

#[sqlx::test]
async fn completing_a_workout_that_does_not_exist_is_not_found(db: PgPool) {
    let cliente = Cliente::com_programa(db).await;

    let (status, _) = cliente.enviar(Method::PUT, "/api/treinos/999999/conclusao", None).await;

    assert_eq!(status, StatusCode::NOT_FOUND);
}
