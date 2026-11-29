mod comum;

use axum::http::{Method, StatusCode};
use comum::Cliente;
use serde_json::{json, Value};
use sqlx::PgPool;

// Posição (bloco, prescrição) no Treino do Programa fictício.
async fn prescricao(cliente: &Cliente, semana: u64, letra: &str, bloco: usize, ordem: usize) -> Value {
    let id = cliente.id_do_treino(semana, letra).await;
    let treino = cliente.get(&format!("/api/treinos/{id}")).await;
    treino["blocos"][bloco]["prescricoes"][ordem].clone()
}

async fn registrar(cliente: &Cliente, prescricao: &Value, numero: u64, serie: Value) -> StatusCode {
    let id = prescricao["id"].as_i64().unwrap();
    let (status, _) = cliente.enviar(Method::PUT, &format!("/api/prescricoes/{id}/series/{numero}"), Some(serie)).await;
    status
}

#[sqlx::test]
async fn a_registered_set_comes_back_with_the_workout(db: PgPool) {
    let cliente = Cliente::com_programa(db).await;
    let supino = prescricao(&cliente, 1, "A", 1, 0).await;

    let status = registrar(&cliente, &supino, 2, json!({ "kg": 42.5, "repeticoes": 14 })).await;

    assert_eq!(status, StatusCode::NO_CONTENT);
    let supino = prescricao(&cliente, 1, "A", 1, 0).await;
    assert_eq!(supino["exercicio"]["com_carga"], true);
    assert_eq!(
        supino["series_feitas"],
        json!([{ "numero": 2, "kg": 42.5, "repeticoes": 14, "kg_leve": null, "repeticoes_leve": null }])
    );
}

#[sqlx::test]
async fn editing_a_set_replaces_it_and_clearing_every_field_removes_it(db: PgPool) {
    let cliente = Cliente::com_programa(db).await;
    let supino = prescricao(&cliente, 1, "A", 1, 0).await;
    registrar(&cliente, &supino, 1, json!({ "kg": 40, "repeticoes": 15 })).await;
    registrar(&cliente, &supino, 2, json!({ "kg": 40, "repeticoes": 15 })).await;

    registrar(&cliente, &supino, 1, json!({ "kg": 45, "repeticoes": 12 })).await;
    let status = registrar(&cliente, &supino, 2, json!({ "kg": null, "repeticoes": null })).await;

    assert_eq!(status, StatusCode::NO_CONTENT);
    let supino = prescricao(&cliente, 1, "A", 1, 0).await;
    let feitas: Vec<_> =
        supino["series_feitas"].as_array().unwrap().iter().map(|s| (s["numero"].clone(), s["kg"].clone())).collect();
    assert_eq!(feitas, [(json!(1), json!(45.0))]);
}

#[sqlx::test]
async fn sets_outside_the_prescription_or_in_the_warm_up_do_not_exist(db: PgPool) {
    let cliente = Cliente::com_programa(db).await;
    let supino = prescricao(&cliente, 1, "A", 1, 0).await;
    let aquecimento = prescricao(&cliente, 1, "A", 0, 0).await;
    let polichinelo_no_aquecimento = prescricao(&cliente, 1, "B", 0, 1).await;
    let serie = json!({ "repeticoes": 10 });

    assert_eq!(registrar(&cliente, &supino, 0, serie.clone()).await, StatusCode::NOT_FOUND);
    assert_eq!(registrar(&cliente, &supino, 4, serie.clone()).await, StatusCode::NOT_FOUND);
    assert_eq!(registrar(&cliente, &aquecimento, 1, serie.clone()).await, StatusCode::NOT_FOUND);
    assert_eq!(registrar(&cliente, &polichinelo_no_aquecimento, 1, serie.clone()).await, StatusCode::NOT_FOUND);
    assert_eq!(registrar(&cliente, &json!({ "id": 999999 }), 1, serie).await, StatusCode::NOT_FOUND);
}

#[sqlx::test]
async fn fields_that_do_not_fit_the_prescription_are_refused_and_nothing_is_saved(db: PgPool) {
    let cliente = Cliente::com_programa(db).await;
    let supino = prescricao(&cliente, 1, "A", 1, 0).await;
    let flexao = prescricao(&cliente, 1, "A", 1, 1).await;

    for (p, serie) in [
        (&flexao, json!({ "kg": 10, "repeticoes": 12 })),
        (&supino, json!({ "kg": 40, "repeticoes": 15, "kg_leve": 20 })),
        (&supino, json!({ "repeticoes": 15, "repeticoes_leve": 10 })),
        (&supino, json!({ "kg": -1, "repeticoes": 15 })),
        (&supino, json!({ "kg": 40, "repeticoes": -1 })),
    ] {
        assert_eq!(registrar(&cliente, p, 1, serie.clone()).await, StatusCode::UNPROCESSABLE_ENTITY, "{serie}");
    }

    assert_eq!(prescricao(&cliente, 1, "A", 1, 0).await["series_feitas"], json!([]));
    assert_eq!(prescricao(&cliente, 1, "A", 1, 1).await["series_feitas"], json!([]));
}

#[sqlx::test]
async fn bodyweight_sets_record_reps_and_drop_sets_record_a_heavy_and_a_light_part(db: PgPool) {
    let cliente = Cliente::com_programa(db).await;
    let flexao = prescricao(&cliente, 1, "A", 1, 1).await;
    let cadeira_drop = prescricao(&cliente, 1, "A", 2, 0).await;
    let remada_6_12 = prescricao(&cliente, 1, "C", 0, 0).await;

    assert_eq!(registrar(&cliente, &flexao, 1, json!({ "repeticoes": 20 })).await, StatusCode::NO_CONTENT);
    let pesada_e_leve = json!({ "kg": 50, "repeticoes": 10, "kg_leve": 30, "repeticoes_leve": 8 });
    assert_eq!(registrar(&cliente, &cadeira_drop, 3, pesada_e_leve.clone()).await, StatusCode::NO_CONTENT);
    assert_eq!(registrar(&cliente, &remada_6_12, 1, pesada_e_leve).await, StatusCode::NO_CONTENT);

    assert_eq!(prescricao(&cliente, 1, "A", 1, 1).await["series_feitas"][0]["repeticoes"], 20);
    let drop = &prescricao(&cliente, 1, "A", 2, 0).await["series_feitas"][0];
    assert_eq!((drop["numero"].clone(), drop["kg_leve"].clone(), drop["repeticoes_leve"].clone()), (json!(3), json!(30.0), json!(8)));
    assert_eq!(prescricao(&cliente, 1, "C", 0, 0).await["series_feitas"][0]["kg_leve"], 30.0);
}
