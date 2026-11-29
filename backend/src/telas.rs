use axum::{
    extract::{Path, State},
    http::StatusCode,
    Json,
};
use serde::Serialize;
use sqlx::PgPool;

// Datas saem em ISO 8601 UTC; o navegador formata no fuso de quem treina.
const ISO: &str = r#"'YYYY-MM-DD"T"HH24:MI:SS"Z"'"#;

#[derive(Serialize)]
pub struct Programa {
    semanas: Vec<Semana>,
}

#[derive(Serialize)]
struct Semana {
    numero: i16,
    etapa: String,
    concluida: bool,
    treinos: Vec<ResumoTreino>,
}

#[derive(Serialize)]
struct ResumoTreino {
    id: i64,
    letra: String,
    grupo: String,
    concluido_em: Option<String>,
}

#[derive(sqlx::FromRow)]
struct LinhaTreino {
    numero: i16,
    etapa: String,
    id: i64,
    letra: String,
    grupo: String,
    concluido_em: Option<String>,
}

fn erro_do_banco(_: sqlx::Error) -> StatusCode {
    StatusCode::SERVICE_UNAVAILABLE
}

pub async fn programa(State(db): State<PgPool>) -> Result<Json<Programa>, StatusCode> {
    let linhas: Vec<LinhaTreino> = sqlx::query_as(&format!(
        "SELECT s.numero, s.etapa, t.id, t.letra, t.grupo, \
                to_char(tc.concluido_em AT TIME ZONE 'UTC', {ISO}) AS concluido_em \
         FROM programas p \
         JOIN semanas s ON s.programa_id = p.id \
         JOIN treinos t ON t.semana_id = s.id \
         LEFT JOIN treinos_concluidos tc ON tc.treino_id = t.id \
         WHERE p.ativo \
         ORDER BY s.numero, t.letra"
    ))
    .fetch_all(&db)
    .await
    .map_err(erro_do_banco)?;
    if linhas.is_empty() {
        return Err(StatusCode::NOT_FOUND);
    }

    let mut semanas: Vec<Semana> = Vec::new();
    for l in linhas {
        if semanas.last().is_none_or(|s| s.numero != l.numero) {
            semanas.push(Semana { numero: l.numero, etapa: l.etapa, concluida: true, treinos: vec![] });
        }
        let semana = semanas.last_mut().unwrap();
        semana.concluida &= l.concluido_em.is_some();
        semana.treinos.push(ResumoTreino {
            id: l.id,
            letra: l.letra,
            grupo: l.grupo,
            concluido_em: l.concluido_em,
        });
    }
    Ok(Json(Programa { semanas }))
}

// O que se marca como feito: a linha do plano e a tabela onde a marcação fica.
struct Marcacao {
    plano: &'static str,
    feitos: &'static str,
    coluna: &'static str,
}

const TREINO: Marcacao = Marcacao { plano: "treinos", feitos: "treinos_concluidos", coluna: "treino_id" };

// Marcar de novo não mexe na data já registrada.
async fn marcar(db: &PgPool, m: &Marcacao, id: i64, feito: bool) -> Result<StatusCode, StatusCode> {
    let existe: bool = sqlx::query_scalar(&format!("SELECT EXISTS (SELECT 1 FROM {} WHERE id = $1)", m.plano))
        .bind(id)
        .fetch_one(db)
        .await
        .map_err(erro_do_banco)?;
    if !existe {
        return Err(StatusCode::NOT_FOUND);
    }
    let sql = if feito {
        format!("INSERT INTO {} ({}) VALUES ($1) ON CONFLICT DO NOTHING", m.feitos, m.coluna)
    } else {
        format!("DELETE FROM {} WHERE {} = $1", m.feitos, m.coluna)
    };
    sqlx::query(&sql).bind(id).execute(db).await.map_err(erro_do_banco)?;
    Ok(StatusCode::NO_CONTENT)
}

pub async fn concluir_treino(State(db): State<PgPool>, Path(id): Path<i64>) -> Result<StatusCode, StatusCode> {
    marcar(&db, &TREINO, id, true).await
}

pub async fn reabrir_treino(State(db): State<PgPool>, Path(id): Path<i64>) -> Result<StatusCode, StatusCode> {
    marcar(&db, &TREINO, id, false).await
}
