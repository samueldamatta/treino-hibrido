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

#[sqlx::test]
async fn a_workout_shows_its_blocks_in_order_with_prescriptions_and_videos(db: PgPool) {
    let cliente = Cliente::com_programa(db).await;
    let id = cliente.id_do_treino(1, "A").await;

    let treino = cliente.get(&format!("/api/treinos/{id}")).await;

    assert_eq!(treino["letra"], "A");
    assert_eq!(treino["grupo"], "Peito fictício");
    assert_eq!(treino["semana"], 1);
    assert_eq!(treino["concluido_em"], Value::Null);
    let blocos: Vec<_> = treino["blocos"]
        .as_array()
        .unwrap()
        .iter()
        .map(|b| (b["tipo"].clone(), b["intervalo_seg"].clone(), b["prescricoes"].as_array().unwrap().len()))
        .collect();
    assert_eq!(
        blocos,
        [
            (json!("aquecimento"), json!(60), 1),
            (json!("bi_set"), json!(90), 2),
            (json!("drop_set"), json!(120), 1),
        ]
    );
    let flexao = &treino["blocos"][1]["prescricoes"][1];
    assert_eq!(flexao["series"], 3);
    assert_eq!(flexao["repeticoes"], "falha");
    assert_eq!(flexao["estado"], "pendente");
    assert_eq!(
        flexao["exercicio"],
        json!({ "id": "flexao-ficticia", "nome": "Flexão fictícia", "video": null })
    );
    assert_eq!(
        treino["blocos"][1]["prescricoes"][0]["exercicio"]["video"],
        "https://www.youtube.com/watch?v=ccccccccccc"
    );
    assert_eq!(treino["blocos"][0]["prescricoes"][0]["series"], Value::Null);
}

#[sqlx::test]
async fn completing_a_workout_with_a_pending_exercise_marks_that_exercise_skipped(db: PgPool) {
    let cliente = Cliente::com_programa(db).await;
    let id = cliente.id_do_treino(1, "A").await;
    let treino = cliente.get(&format!("/api/treinos/{id}")).await;
    let supino = treino["blocos"][1]["prescricoes"][0]["id"].as_i64().unwrap();

    let (status, _) = cliente.enviar(Method::PUT, &format!("/api/prescricoes/{supino}/conclusao"), None).await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    let treino = cliente.get(&format!("/api/treinos/{id}")).await;
    assert_eq!(treino["blocos"][1]["prescricoes"][0]["estado"], "concluido");
    assert_eq!(treino["blocos"][1]["prescricoes"][1]["estado"], "pendente");

    cliente.enviar(Method::PUT, &format!("/api/treinos/{id}/conclusao"), None).await;

    let treino = cliente.get(&format!("/api/treinos/{id}")).await;
    assert!(treino["concluido_em"].is_string());
    assert_eq!(treino["blocos"][1]["prescricoes"][0]["estado"], "concluido");
    assert_eq!(treino["blocos"][1]["prescricoes"][1]["estado"], "pulado");
}

#[sqlx::test]
async fn unchecking_an_exercise_makes_it_pending_again(db: PgPool) {
    let cliente = Cliente::com_programa(db).await;
    let id = cliente.id_do_treino(1, "B").await;
    let uri = |p: i64| format!("/api/prescricoes/{p}/conclusao");
    let treino = cliente.get(&format!("/api/treinos/{id}")).await;
    let cadeira = treino["blocos"][1]["prescricoes"][0]["id"].as_i64().unwrap();

    cliente.enviar(Method::PUT, &uri(cadeira), None).await;
    let (status, _) = cliente.enviar(Method::DELETE, &uri(cadeira), None).await;

    assert_eq!(status, StatusCode::NO_CONTENT);
    let treino = cliente.get(&format!("/api/treinos/{id}")).await;
    assert_eq!(treino["blocos"][1]["prescricoes"][0]["estado"], "pendente");
}

#[sqlx::test]
async fn a_workout_that_does_not_exist_is_not_found(db: PgPool) {
    let cliente = Cliente::com_programa(db).await;

    let (status, _) = cliente.enviar(Method::GET, "/api/treinos/999999", None).await;

    assert_eq!(status, StatusCode::NOT_FOUND);
}

async fn video_do_supino(cliente: &Cliente) -> Value {
    let id = cliente.id_do_treino(1, "A").await;
    let treino = cliente.get(&format!("/api/treinos/{id}")).await;
    treino["blocos"][1]["prescricoes"][0]["exercicio"]["video"].clone()
}

#[sqlx::test]
async fn an_exercise_video_can_be_changed_and_youtube_share_links_are_accepted(db: PgPool) {
    let cliente = Cliente::com_programa(db).await;
    let uri = "/api/exercicios/supino-ficticio/video";

    for link in [
        "https://youtu.be/AbCdEfGh_-1?si=compartilhado",
        "https://m.youtube.com/watch?v=AbCdEfGh_-1&t=30s",
        "https://www.youtube.com/shorts/AbCdEfGh_-1",
    ] {
        let (status, _) = cliente.enviar(Method::PUT, uri, Some(json!({ "video": link }))).await;
        assert_eq!(status, StatusCode::NO_CONTENT, "{link}");
        assert_eq!(video_do_supino(&cliente).await, "https://www.youtube.com/watch?v=AbCdEfGh_-1", "{link}");
    }
}

#[sqlx::test]
async fn an_exercise_video_can_be_removed(db: PgPool) {
    let cliente = Cliente::com_programa(db).await;

    let (status, _) =
        cliente.enviar(Method::PUT, "/api/exercicios/supino-ficticio/video", Some(json!({ "video": null }))).await;

    assert_eq!(status, StatusCode::NO_CONTENT);
    assert_eq!(video_do_supino(&cliente).await, Value::Null);
}

#[sqlx::test]
async fn a_video_outside_youtube_is_refused_and_the_old_one_stays(db: PgPool) {
    let cliente = Cliente::com_programa(db).await;
    let antes = video_do_supino(&cliente).await;

    for link in ["https://vimeo.com/123", "https://www.youtube.com/watch?v=curto", "nada"] {
        let (status, _) = cliente
            .enviar(Method::PUT, "/api/exercicios/supino-ficticio/video", Some(json!({ "video": link })))
            .await;
        assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{link}");
    }

    assert_eq!(video_do_supino(&cliente).await, antes);
}

#[sqlx::test]
async fn changing_the_video_of_an_exercise_that_does_not_exist_is_not_found(db: PgPool) {
    let cliente = Cliente::com_programa(db).await;

    let (status, _) =
        cliente.enviar(Method::PUT, "/api/exercicios/inexistente/video", Some(json!({ "video": null }))).await;

    assert_eq!(status, StatusCode::NOT_FOUND);
}

#[sqlx::test]
async fn reimporting_keeps_a_video_edited_in_the_app_and_updates_the_others(db: PgPool) {
    let cliente = Cliente::com_programa(db.clone()).await;
    let editado = "https://www.youtube.com/watch?v=EditadoNoAp";
    cliente.enviar(Method::PUT, "/api/exercicios/supino-ficticio/video", Some(json!({ "video": editado }))).await;
    let mut arquivo: Value = serde_json::from_str(FICTICIO).unwrap();
    arquivo["exercicios"][2]["video"] = json!("https://www.youtube.com/watch?v=DoArquivo01");
    arquivo["exercicios"][5]["video"] = json!("https://www.youtube.com/watch?v=DoArquivo02");

    treino_hibrido::programa::importar(&db, &arquivo.to_string()).await.unwrap();

    let id = cliente.id_do_treino(1, "A").await;
    let treino = cliente.get(&format!("/api/treinos/{id}")).await;
    assert_eq!(treino["blocos"][1]["prescricoes"][0]["exercicio"]["video"], editado);
    assert_eq!(
        treino["blocos"][2]["prescricoes"][0]["exercicio"]["video"],
        "https://www.youtube.com/watch?v=DoArquivo02"
    );
}
