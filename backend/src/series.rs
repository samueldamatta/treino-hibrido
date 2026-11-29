use axum::{
    extract::{Path, State},
    http::StatusCode,
    Json,
};
use serde::{Deserialize, Serialize};
use sqlx::PgPool;

#[derive(Serialize, Deserialize, sqlx::FromRow)]
pub struct Serie {
    #[serde(skip_deserializing)]
    pub numero: i16,
    pub kg: Option<f64>,
    pub repeticoes: Option<i16>,
    pub kg_leve: Option<f64>,
    pub repeticoes_leve: Option<i16>,
}

impl Serie {
    fn vazia(&self) -> bool {
        self.kg.is_none() && self.repeticoes.is_none() && self.kg_leve.is_none() && self.repeticoes_leve.is_none()
    }

    fn cabe_em(&self, p: &Alvo) -> bool {
        let com_leve = matches!(p.tipo.as_str(), "drop_set" | "seis_pesada_doze_leve");
        let sem_carga_indevida = p.com_carga || (self.kg.is_none() && self.kg_leve.is_none());
        let sem_leve_indevida = com_leve || (self.kg_leve.is_none() && self.repeticoes_leve.is_none());
        let kg_valido = [self.kg, self.kg_leve].iter().flatten().all(|kg| kg.is_finite() && (0.0..=1000.0).contains(kg));
        let reps_validas = [self.repeticoes, self.repeticoes_leve].iter().flatten().all(|r| *r >= 0);
        sem_carga_indevida && sem_leve_indevida && kg_valido && reps_validas
    }
}

#[derive(sqlx::FromRow)]
struct Alvo {
    series: Option<i16>,
    tipo: String,
    com_carga: bool,
}

pub async fn registrar(
    State(db): State<PgPool>,
    Path((prescricao, numero)): Path<(i64, i16)>,
    Json(serie): Json<Serie>,
) -> StatusCode {
    match gravar(&db, prescricao, numero, &serie).await {
        Ok(status) => status,
        Err(_) => StatusCode::SERVICE_UNAVAILABLE,
    }
}

async fn gravar(db: &PgPool, prescricao: i64, numero: i16, serie: &Serie) -> Result<StatusCode, sqlx::Error> {
    let alvo: Option<Alvo> = sqlx::query_as(
        "SELECT p.series, b.tipo, e.com_carga \
         FROM prescricoes p \
         JOIN blocos b ON b.id = p.bloco_id \
         JOIN exercicios e ON e.id = p.exercicio_id \
         WHERE p.id = $1",
    )
    .bind(prescricao)
    .fetch_optional(db)
    .await?;
    // Aquecimento só tem check, mesmo com séries prescritas.
    let Some(alvo) = alvo.filter(|a| a.tipo != "aquecimento" && a.series.is_some_and(|n| (1..=n).contains(&numero)))
    else {
        return Ok(StatusCode::NOT_FOUND);
    };

    if serie.vazia() {
        sqlx::query("DELETE FROM series WHERE prescricao_id = $1 AND numero = $2")
            .bind(prescricao)
            .bind(numero)
            .execute(db)
            .await?;
        return Ok(StatusCode::NO_CONTENT);
    }
    if !serie.cabe_em(&alvo) {
        return Ok(StatusCode::UNPROCESSABLE_ENTITY);
    }
    sqlx::query(
        "INSERT INTO series (prescricao_id, numero, kg, repeticoes, kg_leve, repeticoes_leve) \
         VALUES ($1, $2, $3::float8::numeric, $4, $5::float8::numeric, $6) \
         ON CONFLICT (prescricao_id, numero) DO UPDATE SET \
             kg = EXCLUDED.kg, repeticoes = EXCLUDED.repeticoes, \
             kg_leve = EXCLUDED.kg_leve, repeticoes_leve = EXCLUDED.repeticoes_leve",
    )
    .bind(prescricao)
    .bind(numero)
    .bind(serie.kg)
    .bind(serie.repeticoes)
    .bind(serie.kg_leve)
    .bind(serie.repeticoes_leve)
    .execute(db)
    .await?;
    Ok(StatusCode::NO_CONTENT)
}
