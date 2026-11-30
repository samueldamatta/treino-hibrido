mod comum;

use axum::http::StatusCode;
use comum::Cliente;
use serde_json::{json, Value};
use sqlx::PgPool;

#[sqlx::test]
async fn a_registered_set_comes_back_with_the_workout(db: PgPool) {
    let cliente = Cliente::com_programa(db).await;
    let supino = cliente.prescricao(1, "A", 1, 0).await;

    let status = cliente.registrar(&supino, 2, json!({ "kg": 42.5, "repeticoes": 14 })).await;

    assert_eq!(status, StatusCode::NO_CONTENT);
    let supino = cliente.prescricao(1, "A", 1, 0).await;
    assert_eq!(supino["exercicio"]["com_carga"], true);
    assert_eq!(
        supino["series_feitas"],
        json!([{ "numero": 2, "kg": 42.5, "repeticoes": 14, "kg_leve": null, "repeticoes_leve": null }])
    );
}

#[sqlx::test]
async fn editing_a_set_replaces_it_and_clearing_every_field_removes_it(db: PgPool) {
    let cliente = Cliente::com_programa(db).await;
    let supino = cliente.prescricao(1, "A", 1, 0).await;
    cliente.registrar(&supino, 1, json!({ "kg": 40, "repeticoes": 15 })).await;
    cliente.registrar(&supino, 2, json!({ "kg": 40, "repeticoes": 15 })).await;

    cliente.registrar(&supino, 1, json!({ "kg": 45, "repeticoes": 12 })).await;
    let status = cliente.registrar(&supino, 2, json!({ "kg": null, "repeticoes": null })).await;

    assert_eq!(status, StatusCode::NO_CONTENT);
    let supino = cliente.prescricao(1, "A", 1, 0).await;
    let feitas: Vec<_> =
        supino["series_feitas"].as_array().unwrap().iter().map(|s| (s["numero"].clone(), s["kg"].clone())).collect();
    assert_eq!(feitas, [(json!(1), json!(45.0))]);
}

#[sqlx::test]
async fn sets_outside_the_prescription_or_in_the_warm_up_do_not_exist(db: PgPool) {
    let cliente = Cliente::com_programa(db).await;
    let supino = cliente.prescricao(1, "A", 1, 0).await;
    let aquecimento = cliente.prescricao(1, "A", 0, 0).await;
    let polichinelo_no_aquecimento = cliente.prescricao(1, "B", 0, 1).await;
    let serie = json!({ "repeticoes": 10 });

    assert_eq!(cliente.registrar(&supino, 0, serie.clone()).await, StatusCode::NOT_FOUND);
    assert_eq!(cliente.registrar(&supino, 4, serie.clone()).await, StatusCode::NOT_FOUND);
    assert_eq!(cliente.registrar(&aquecimento, 1, serie.clone()).await, StatusCode::NOT_FOUND);
    assert_eq!(cliente.registrar(&polichinelo_no_aquecimento, 1, serie.clone()).await, StatusCode::NOT_FOUND);
    assert_eq!(cliente.registrar(&json!({ "id": 999999 }), 1, serie).await, StatusCode::NOT_FOUND);
}

#[sqlx::test]
async fn fields_that_do_not_fit_the_prescription_are_refused_and_nothing_is_saved(db: PgPool) {
    let cliente = Cliente::com_programa(db).await;
    let supino = cliente.prescricao(1, "A", 1, 0).await;
    let flexao = cliente.prescricao(1, "A", 1, 1).await;

    for (p, serie) in [
        (&flexao, json!({ "kg": 10, "repeticoes": 12 })),
        (&supino, json!({ "kg": 40, "repeticoes": 15, "kg_leve": 20 })),
        (&supino, json!({ "repeticoes": 15, "repeticoes_leve": 10 })),
        (&supino, json!({ "kg": -1, "repeticoes": 15 })),
        (&supino, json!({ "kg": 40, "repeticoes": -1 })),
    ] {
        assert_eq!(cliente.registrar(p, 1, serie.clone()).await, StatusCode::UNPROCESSABLE_ENTITY, "{serie}");
    }

    assert_eq!(cliente.prescricao(1, "A", 1, 0).await["series_feitas"], json!([]));
    assert_eq!(cliente.prescricao(1, "A", 1, 1).await["series_feitas"], json!([]));
}

#[sqlx::test]
async fn bodyweight_sets_record_reps_and_drop_sets_record_a_heavy_and_a_light_part(db: PgPool) {
    let cliente = Cliente::com_programa(db).await;
    let flexao = cliente.prescricao(1, "A", 1, 1).await;
    let cadeira_drop = cliente.prescricao(1, "A", 2, 0).await;
    let remada_6_12 = cliente.prescricao(1, "C", 0, 0).await;

    assert_eq!(cliente.registrar(&flexao, 1, json!({ "repeticoes": 20 })).await, StatusCode::NO_CONTENT);
    let pesada_e_leve = json!({ "kg": 50, "repeticoes": 10, "kg_leve": 30, "repeticoes_leve": 8 });
    assert_eq!(cliente.registrar(&cadeira_drop, 3, pesada_e_leve.clone()).await, StatusCode::NO_CONTENT);
    assert_eq!(cliente.registrar(&remada_6_12, 1, pesada_e_leve).await, StatusCode::NO_CONTENT);

    assert_eq!(cliente.prescricao(1, "A", 1, 1).await["series_feitas"][0]["repeticoes"], 20);
    let drop = &cliente.prescricao(1, "A", 2, 0).await["series_feitas"][0];
    assert_eq!((drop["numero"].clone(), drop["kg_leve"].clone(), drop["repeticoes_leve"].clone()), (json!(3), json!(30.0), json!(8)));
    assert_eq!(cliente.prescricao(1, "C", 0, 0).await["series_feitas"][0]["kg_leve"], 30.0);
}

#[sqlx::test]
async fn the_suggested_load_is_the_last_set_of_the_same_exercise_with_the_same_target_reps(db: PgPool) {
    let cliente = Cliente::com_programa(db).await;
    let supino_3x12 = cliente.prescricao(1, "C", 1, 1).await;
    let supino_3x15 = cliente.prescricao(1, "A", 1, 0).await;
    cliente.registrar(&supino_3x12, 3, json!({ "kg": 45, "repeticoes": 10 })).await;
    cliente.registrar(&supino_3x12, 1, json!({ "kg": 40, "repeticoes": 12 })).await;
    // Mais recente, mas com outras repetições-alvo.
    cliente.registrar(&supino_3x15, 1, json!({ "kg": 30, "repeticoes": 15 })).await;

    let proximo_3x12 = cliente.prescricao(5, "A", 0, 0).await;

    assert_eq!(proximo_3x12["sugestao"], json!({ "kg": 45.0, "kg_leve": null, "referencia": null }));
}

#[sqlx::test]
async fn without_the_same_target_reps_the_suggestion_comes_from_another_prescription_labeled(db: PgPool) {
    let cliente = Cliente::com_programa(db).await;
    let supino_3x15 = cliente.prescricao(1, "A", 1, 0).await;
    cliente.registrar(&supino_3x15, 1, json!({ "kg": 30, "repeticoes": 15 })).await;

    let primeiro_3x12 = cliente.prescricao(1, "C", 1, 1).await;

    assert_eq!(
        primeiro_3x12["sugestao"],
        json!({ "kg": 30.0, "kg_leve": null, "referencia": { "series": 3, "repeticoes": "15" } })
    );
}

#[sqlx::test]
async fn there_is_no_suggestion_without_history_elsewhere_or_for_bodyweight_exercises(db: PgPool) {
    let cliente = Cliente::com_programa(db).await;
    let supino = cliente.prescricao(1, "A", 1, 0).await;
    let flexao = cliente.prescricao(1, "A", 1, 1).await;
    cliente.registrar(&supino, 1, json!({ "kg": 30, "repeticoes": 15 })).await;
    cliente.registrar(&flexao, 1, json!({ "repeticoes": 20 })).await;

    assert_eq!(cliente.prescricao(1, "A", 1, 0).await["sugestao"], Value::Null);
    assert_eq!(cliente.prescricao(1, "A", 1, 1).await["sugestao"], Value::Null);
    assert_eq!(cliente.prescricao(1, "C", 0, 0).await["sugestao"], Value::Null);
}

#[sqlx::test]
async fn a_set_with_heavy_and_light_parts_suggests_both(db: PgPool) {
    let cliente = Cliente::com_programa(db).await;
    let remada_6_12 = cliente.prescricao(1, "C", 0, 0).await;
    cliente.registrar(&remada_6_12, 3, json!({ "kg": 60, "repeticoes": 6, "kg_leve": 35, "repeticoes_leve": 12 })).await;

    let remada_3x10 = cliente.prescricao(1, "C", 1, 0).await;

    assert_eq!(remada_3x10["sugestao"]["kg"], 60.0);
    assert_eq!(remada_3x10["sugestao"]["kg_leve"], 35.0);
    assert_eq!(remada_3x10["sugestao"]["referencia"], json!({ "series": 3, "repeticoes": "6/12" }));
}

#[sqlx::test]
async fn clearing_and_retyping_an_old_set_does_not_make_it_the_newest(db: PgPool) {
    let cliente = Cliente::com_programa(db).await;
    let supino_semana_1 = cliente.prescricao(1, "C", 1, 1).await;
    let supino_semana_5 = cliente.prescricao(5, "A", 0, 0).await;
    cliente.registrar(&supino_semana_1, 1, json!({ "kg": 40, "repeticoes": 12 })).await;
    cliente.registrar(&supino_semana_5, 1, json!({ "kg": 50, "repeticoes": 12 })).await;

    cliente.registrar(&supino_semana_1, 1, json!({ "kg": null, "repeticoes": null })).await;
    cliente.registrar(&supino_semana_1, 1, json!({ "kg": 41, "repeticoes": 12 })).await;

    let supino_3x15 = cliente.prescricao(1, "A", 1, 0).await;
    assert_eq!(supino_3x15["sugestao"]["kg"], 50.0);
}

#[sqlx::test]
async fn each_prescription_carries_the_record_set_outside_it(db: PgPool) {
    let cliente = Cliente::com_programa(db).await;
    let supino_a = cliente.prescricao(1, "A", 1, 0).await;
    let supino_c = cliente.prescricao(1, "C", 1, 1).await;
    let cadeira_drop = cliente.prescricao(1, "A", 2, 0).await;
    cliente.registrar(&supino_a, 1, json!({ "kg": 30, "repeticoes": 15 })).await;
    cliente.registrar(&supino_a, 2, json!({ "kg": 45, "repeticoes": 15 })).await;
    cliente.registrar(&supino_c, 1, json!({ "kg": 40, "repeticoes": 12 })).await;
    cliente.registrar(&cadeira_drop, 1, json!({ "kg": 50, "repeticoes": 10, "kg_leve": 70, "repeticoes_leve": 8 })).await;

    assert_eq!(cliente.prescricao(1, "A", 1, 0).await["recorde"], 40.0);
    assert_eq!(cliente.prescricao(1, "C", 1, 1).await["recorde"], 45.0);
    assert_eq!(cliente.prescricao(5, "A", 0, 0).await["recorde"], 45.0);
    assert_eq!(cliente.prescricao(1, "B", 1, 0).await["recorde"], 50.0);
    assert_eq!(cliente.prescricao(1, "A", 2, 0).await["recorde"], Value::Null);
}
