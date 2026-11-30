use axum::{
    extract::{Path, State},
    http::StatusCode,
    Json,
};
use serde::Serialize;
use sqlx::PgPool;

use crate::telas::erro_do_banco;

#[derive(Serialize)]
pub struct Evolucao {
    exercicio: Exercicio,
    recorde: Option<f64>,
    semanas: Vec<PontoSemana>,
}

#[derive(Serialize, sqlx::FromRow)]
struct Exercicio {
    id: String,
    nome: String,
}

#[derive(Serialize, sqlx::FromRow)]
struct PontoSemana {
    programa: i64,
    semana: i16,
    kg: f64,
}

pub async fn evolucao(State(db): State<PgPool>, Path(id): Path<String>) -> Result<Json<Evolucao>, StatusCode> {
    let exercicio: Exercicio = sqlx::query_as("SELECT id, nome FROM exercicios WHERE id = $1")
        .bind(&id)
        .fetch_optional(&db)
        .await
        .map_err(erro_do_banco)?
        .ok_or(StatusCode::NOT_FOUND)?;

    // kg é a parte pesada; programa é a ordem de import, para a Semana 1 de dois Programas não se misturar.
    let semanas: Vec<PontoSemana> = sqlx::query_as(
        "SELECT pr.ordem AS programa, sm.numero AS semana, max(s.kg)::float8 AS kg \
         FROM series s \
         JOIN prescricoes p ON p.id = s.prescricao_id \
         JOIN blocos b ON b.id = p.bloco_id \
         JOIN treinos t ON t.id = b.treino_id \
         JOIN semanas sm ON sm.id = t.semana_id \
         JOIN (SELECT id, row_number() OVER (ORDER BY id) AS ordem FROM programas) pr ON pr.id = sm.programa_id \
         WHERE p.exercicio_id = $1 AND s.kg IS NOT NULL \
         GROUP BY pr.ordem, sm.numero \
         ORDER BY pr.ordem, sm.numero",
    )
    .bind(&id)
    .fetch_all(&db)
    .await
    .map_err(erro_do_banco)?;

    let recorde = semanas.iter().map(|s| s.kg).reduce(f64::max);
    Ok(Json(Evolucao { exercicio, recorde, semanas }))
}
