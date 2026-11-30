mod comum;

use comum::Cliente;
use serde_json::json;
use sqlx::PgPool;

#[sqlx::test]
async fn the_evolution_has_one_point_per_week_with_the_heaviest_load(db: PgPool) {
    let cliente = Cliente::com_programa(db).await;
    let supino_a = cliente.prescricao(1, "A", 1, 0).await;
    let supino_c = cliente.prescricao(1, "C", 1, 1).await;
    let supino_5 = cliente.prescricao(5, "A", 0, 0).await;
    cliente.registrar(&supino_a, 1, json!({ "kg": 30, "repeticoes": 15 })).await;
    cliente.registrar(&supino_a, 2, json!({ "kg": 32.5, "repeticoes": 15 })).await;
    cliente.registrar(&supino_c, 1, json!({ "kg": 31, "repeticoes": 12 })).await;
    cliente.registrar(&supino_5, 1, json!({ "kg": 40, "repeticoes": 12 })).await;

    let evolucao = cliente.get("/api/exercicios/supino-ficticio/evolucao").await;

    assert_eq!(evolucao["exercicio"], json!({ "id": "supino-ficticio", "nome": "Supino fictício" }));
    assert_eq!(
        evolucao["semanas"],
        json!([{ "programa": 1, "semana": 1, "kg": 32.5 }, { "programa": 1, "semana": 5, "kg": 40.0 }])
    );
    assert_eq!(evolucao["recorde"], 40.0);
}

#[sqlx::test]
async fn the_evolution_crosses_programs_without_mixing_their_weeks(db: PgPool) {
    let cliente = Cliente::com_programa(db.clone()).await;
    cliente.registrar(&cliente.prescricao(1, "A", 1, 0).await, 1, json!({ "kg": 30, "repeticoes": 15 })).await;
    treino_hibrido::programa::importar(&db, comum::FICTICIO).await.unwrap();
    cliente.registrar(&cliente.prescricao(1, "A", 1, 0).await, 1, json!({ "kg": 35, "repeticoes": 15 })).await;

    let evolucao = cliente.get("/api/exercicios/supino-ficticio/evolucao").await;

    assert_eq!(
        evolucao["semanas"],
        json!([{ "programa": 1, "semana": 1, "kg": 30.0 }, { "programa": 2, "semana": 1, "kg": 35.0 }])
    );
}

#[sqlx::test]
async fn the_record_counts_only_the_heavy_part_and_ignores_sets_without_load(db: PgPool) {
    let cliente = Cliente::com_programa(db).await;
    let cadeira_drop = cliente.prescricao(1, "A", 2, 0).await;
    let cadeira_3x12 = cliente.prescricao(1, "B", 1, 0).await;
    cliente.registrar(&cadeira_drop, 1, json!({ "kg": 50, "repeticoes": 10, "kg_leve": 70, "repeticoes_leve": 8 })).await;
    cliente.registrar(&cadeira_3x12, 1, json!({ "repeticoes": 12 })).await;

    let evolucao = cliente.get("/api/exercicios/cadeira-ficticia/evolucao").await;

    assert_eq!(evolucao["semanas"], json!([{ "programa": 1, "semana": 1, "kg": 50.0 }]));
    assert_eq!(evolucao["recorde"], 50.0);
}

#[sqlx::test]
async fn an_exercise_without_load_has_no_evolution_and_an_unknown_one_does_not_exist(db: PgPool) {
    let cliente = Cliente::com_programa(db).await;
    cliente.registrar(&cliente.prescricao(1, "A", 1, 1).await, 1, json!({ "repeticoes": 20 })).await;

    let flexao = cliente.get("/api/exercicios/flexao-ficticia/evolucao").await;
    let (status, _) = cliente.enviar(axum::http::Method::GET, "/api/exercicios/nao-existe/evolucao", None).await;

    assert_eq!((flexao["semanas"].clone(), flexao["recorde"].clone()), (json!([]), json!(null)));
    assert_eq!(status, axum::http::StatusCode::NOT_FOUND);
}
