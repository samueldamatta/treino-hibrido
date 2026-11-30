use axum::{
    extract::{Path, State},
    http::StatusCode,
    Json,
};
use serde::Serialize;
use sqlx::PgPool;
use std::collections::HashMap;

use crate::series::Serie;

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

pub(crate) fn erro_do_banco(_: sqlx::Error) -> StatusCode {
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

const PRESCRICAO: Marcacao =
    Marcacao { plano: "prescricoes", feitos: "exercicios_concluidos", coluna: "prescricao_id" };

pub async fn concluir_exercicio(State(db): State<PgPool>, Path(id): Path<i64>) -> Result<StatusCode, StatusCode> {
    marcar(&db, &PRESCRICAO, id, true).await
}

pub async fn reabrir_exercicio(State(db): State<PgPool>, Path(id): Path<i64>) -> Result<StatusCode, StatusCode> {
    marcar(&db, &PRESCRICAO, id, false).await
}

#[derive(Serialize)]
pub struct Treino {
    id: i64,
    semana: i16,
    letra: String,
    grupo: String,
    concluido_em: Option<String>,
    blocos: Vec<Bloco>,
}

#[derive(Serialize)]
struct Bloco {
    tipo: String,
    intervalo_seg: i32,
    prescricoes: Vec<Prescricao>,
}

#[derive(Serialize)]
struct Prescricao {
    id: i64,
    series: Option<i16>,
    repeticoes: Option<String>,
    estado: Estado,
    exercicio: Exercicio,
    series_feitas: Vec<Serie>,
    sugestao: Option<Sugestao>,
    // Recorde pessoal fora desta Prescrição: uma Série acima dele bate o recorde.
    recorde: Option<f64>,
}

#[derive(Serialize)]
struct Sugestao {
    kg: f64,
    kg_leve: Option<f64>,
    // Prescrição de onde veio a carga, quando as repetições-alvo são outras.
    referencia: Option<Referencia>,
}

#[derive(Serialize)]
struct Referencia {
    series: Option<i16>,
    repeticoes: Option<String>,
}

#[derive(Serialize)]
#[serde(rename_all = "lowercase")]
enum Estado {
    Pendente,
    Concluido,
    // Treino concluído com o Exercício sem check.
    Pulado,
}

#[derive(Serialize)]
struct Exercicio {
    id: String,
    nome: String,
    video: Option<String>,
    com_carga: bool,
}

#[derive(sqlx::FromRow)]
struct LinhaCabecalho {
    semana: i16,
    letra: String,
    grupo: String,
    concluido_em: Option<String>,
}

#[derive(sqlx::FromRow)]
struct LinhaPrescricao {
    bloco_id: i64,
    tipo: String,
    intervalo_seg: i32,
    id: i64,
    series: Option<i16>,
    repeticoes: Option<String>,
    concluido: bool,
    exercicio_id: String,
    nome: String,
    video: Option<String>,
    com_carga: bool,
    sug_kg: Option<f64>,
    sug_kg_leve: Option<f64>,
    sug_series: Option<i16>,
    sug_repeticoes: Option<String>,
    sug_mesmas_repeticoes: Option<bool>,
    recorde: Option<f64>,
}

#[derive(sqlx::FromRow)]
struct LinhaSerie {
    prescricao_id: i64,
    #[sqlx(flatten)]
    serie: Serie,
}

// Carga sugerida para a Prescrição p: entre as outras Prescrições do mesmo Exercício com carga
// registrada, a de mesmas repetições-alvo vem antes; depois a mais recente e a última Série dela.
const SUGESTAO: &str = "\
    SELECT s.kg::float8 AS kg, s.kg_leve::float8 AS kg_leve, op.series, op.repeticoes, \
           op.repeticoes IS NOT DISTINCT FROM p.repeticoes AS mesmas_repeticoes \
    FROM series s \
    JOIN prescricoes op ON op.id = s.prescricao_id \
    WHERE op.exercicio_id = p.exercicio_id AND op.id <> p.id AND s.kg IS NOT NULL \
    ORDER BY mesmas_repeticoes DESC, \
             min(s.registrada_em) OVER (PARTITION BY s.prescricao_id) DESC, \
             s.numero DESC \
    LIMIT 1";

pub async fn treino(State(db): State<PgPool>, Path(id): Path<i64>) -> Result<Json<Treino>, StatusCode> {
    let cabecalho: LinhaCabecalho = sqlx::query_as(&format!(
        "SELECT s.numero AS semana, t.letra, t.grupo, \
                to_char(tc.concluido_em AT TIME ZONE 'UTC', {ISO}) AS concluido_em \
         FROM treinos t \
         JOIN semanas s ON s.id = t.semana_id \
         LEFT JOIN treinos_concluidos tc ON tc.treino_id = t.id \
         WHERE t.id = $1"
    ))
    .bind(id)
    .fetch_optional(&db)
    .await
    .map_err(erro_do_banco)?
    .ok_or(StatusCode::NOT_FOUND)?;

    let linhas: Vec<LinhaPrescricao> = sqlx::query_as(&format!(
        "SELECT b.id AS bloco_id, b.tipo, b.intervalo_seg, p.id, p.series, p.repeticoes, \
                ec.prescricao_id IS NOT NULL AS concluido, \
                e.id AS exercicio_id, e.nome, e.video, e.com_carga, \
                sug.kg AS sug_kg, sug.kg_leve AS sug_kg_leve, sug.series AS sug_series, \
                sug.repeticoes AS sug_repeticoes, sug.mesmas_repeticoes AS sug_mesmas_repeticoes, \
                (SELECT max(s.kg)::float8 FROM series s JOIN prescricoes op ON op.id = s.prescricao_id \
                 WHERE op.exercicio_id = p.exercicio_id AND op.id <> p.id) AS recorde \
         FROM blocos b \
         JOIN prescricoes p ON p.bloco_id = b.id \
         JOIN exercicios e ON e.id = p.exercicio_id \
         LEFT JOIN exercicios_concluidos ec ON ec.prescricao_id = p.id \
         LEFT JOIN LATERAL ({SUGESTAO}) sug ON true \
         WHERE b.treino_id = $1 \
         ORDER BY b.ordem, p.ordem"
    ))
    .bind(id)
    .fetch_all(&db)
    .await
    .map_err(erro_do_banco)?;

    let feitas: Vec<LinhaSerie> = sqlx::query_as(
        "SELECT s.prescricao_id, s.numero, s.kg::float8 AS kg, s.repeticoes, \
                s.kg_leve::float8 AS kg_leve, s.repeticoes_leve \
         FROM series s \
         JOIN prescricoes p ON p.id = s.prescricao_id \
         JOIN blocos b ON b.id = p.bloco_id \
         WHERE b.treino_id = $1 \
           AND num_nonnulls(s.kg, s.repeticoes, s.kg_leve, s.repeticoes_leve) > 0 \
         ORDER BY s.numero",
    )
    .bind(id)
    .fetch_all(&db)
    .await
    .map_err(erro_do_banco)?;
    let mut feitas_por_prescricao: HashMap<i64, Vec<Serie>> = HashMap::new();
    for f in feitas {
        feitas_por_prescricao.entry(f.prescricao_id).or_default().push(f.serie);
    }

    let treino_concluido = cabecalho.concluido_em.is_some();
    let mut blocos: Vec<(i64, Bloco)> = Vec::new();
    for l in linhas {
        if blocos.last().is_none_or(|(id, _)| *id != l.bloco_id) {
            let bloco = Bloco { tipo: l.tipo, intervalo_seg: l.intervalo_seg, prescricoes: vec![] };
            blocos.push((l.bloco_id, bloco));
        }
        let estado = match (l.concluido, treino_concluido) {
            (true, _) => Estado::Concluido,
            (false, true) => Estado::Pulado,
            (false, false) => Estado::Pendente,
        };
        blocos.last_mut().unwrap().1.prescricoes.push(Prescricao {
            id: l.id,
            series: l.series,
            repeticoes: l.repeticoes,
            estado,
            exercicio: Exercicio { id: l.exercicio_id, nome: l.nome, video: l.video, com_carga: l.com_carga },
            series_feitas: feitas_por_prescricao.remove(&l.id).unwrap_or_default(),
            sugestao: l.sug_kg.map(|kg| Sugestao {
                kg,
                kg_leve: l.sug_kg_leve,
                referencia: (l.sug_mesmas_repeticoes != Some(true))
                    .then_some(Referencia { series: l.sug_series, repeticoes: l.sug_repeticoes }),
            }),
            recorde: l.recorde,
        });
    }

    Ok(Json(Treino {
        id,
        semana: cabecalho.semana,
        letra: cabecalho.letra,
        grupo: cabecalho.grupo,
        concluido_em: cabecalho.concluido_em,
        blocos: blocos.into_iter().map(|(_, b)| b).collect(),
    }))
}

#[derive(serde::Deserialize)]
pub struct NovoVideo {
    video: Option<String>,
}

pub async fn trocar_video(
    State(db): State<PgPool>,
    Path(id): Path<String>,
    Json(corpo): Json<NovoVideo>,
) -> StatusCode {
    let video = match corpo.video.as_deref().map(str::trim).filter(|v| !v.is_empty()) {
        None => None,
        Some(link) => match video_do_youtube(link) {
            Some(v) => Some(v),
            None => return StatusCode::UNPROCESSABLE_ENTITY,
        },
    };
    match sqlx::query("UPDATE exercicios SET video = $2, video_editado = true WHERE id = $1")
        .bind(&id)
        .bind(video)
        .execute(&db)
        .await
    {
        Ok(r) if r.rows_affected() == 0 => StatusCode::NOT_FOUND,
        Ok(_) => StatusCode::NO_CONTENT,
        Err(e) => erro_do_banco(e),
    }
}

// Aceita links de compartilhar do celular e grava no formato do import (watch?v=).
fn video_do_youtube(link: &str) -> Option<String> {
    let resto = link.strip_prefix("https://").or_else(|| link.strip_prefix("http://"))?;
    let (host, caminho) = resto.split_once('/')?;
    let id = match host {
        "youtu.be" => caminho.split(['?', '#']).next(),
        "youtube.com" | "www.youtube.com" | "m.youtube.com" => {
            if let Some(shorts) = caminho.strip_prefix("shorts/") {
                shorts.split(['?', '#', '/']).next()
            } else {
                let query = caminho.strip_prefix("watch?")?;
                query.split(['&', '#']).find_map(|par| par.strip_prefix("v="))
            }
        }
        _ => None,
    }?;
    let valido = id.len() == 11 && id.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-');
    valido.then(|| format!("https://www.youtube.com/watch?v={id}"))
}
