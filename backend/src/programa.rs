use std::{collections::HashSet, sync::LazyLock};

use serde::Deserialize;
use sqlx::{PgPool, Postgres, Transaction};

static SCHEMA: LazyLock<jsonschema::Validator> = LazyLock::new(|| {
    let schema = serde_json::from_str(include_str!("../import/schema.json")).expect("schema.json");
    jsonschema::validator_for(&schema).expect("schema.json inválido")
});

#[derive(Debug, Default, PartialEq, Eq)]
pub struct Resumo {
    pub exercicios_novos: u32,
    pub exercicios_reaproveitados: u32,
    pub semanas: u32,
    pub treinos: u32,
    pub blocos: u32,
    pub prescricoes: u32,
}

impl std::fmt::Display for Resumo {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{} semanas, {} treinos, {} blocos, {} prescrições; \
             {} exercícios novos, {} reaproveitados do catálogo",
            self.semanas, self.treinos, self.blocos, self.prescricoes,
            self.exercicios_novos, self.exercicios_reaproveitados
        )
    }
}

#[derive(Debug)]
pub enum Erro {
    Json(serde_json::Error),
    Schema(Vec<String>),
    Conteudo(String),
    Banco(sqlx::Error),
}

impl std::fmt::Display for Erro {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Erro::Json(e) => write!(f, "JSON inválido: {e}"),
            Erro::Schema(erros) => {
                write!(f, "fora do formato de import/schema.json:")?;
                erros.iter().try_for_each(|e| write!(f, "\n  {e}"))
            }
            Erro::Conteudo(msg) => write!(f, "{msg}"),
            Erro::Banco(e) => write!(f, "erro no banco: {e}"),
        }
    }
}

impl std::error::Error for Erro {}

impl From<sqlx::Error> for Erro {
    fn from(e: sqlx::Error) -> Self {
        Erro::Banco(e)
    }
}

// Espelha backend/import/schema.json.
#[derive(Deserialize)]
struct Arquivo {
    exercicios: Vec<Exercicio>,
    semanas: Vec<Semana>,
}

#[derive(Deserialize)]
struct Exercicio {
    id: String,
    nome: String,
    video: Option<String>,
    com_carga: bool,
}

#[derive(Deserialize)]
struct Semana {
    numero: i16,
    etapa: String,
    treinos: Vec<Treino>,
}

#[derive(Deserialize)]
struct Treino {
    letra: String,
    grupo: String,
    blocos: Vec<Bloco>,
}

#[derive(Deserialize)]
struct Bloco {
    tipo: String,
    intervalo_seg: i32,
    prescricoes: Vec<Prescricao>,
}

#[derive(Deserialize)]
struct Prescricao {
    exercicio: String,
    series: Option<i16>,
    repeticoes: Option<String>,
}

/// Grava o Programa do JSON como o único ativo; Exercícios com id já no catálogo são reaproveitados.
pub async fn importar(db: &PgPool, json: &str) -> Result<Resumo, Erro> {
    let valor: serde_json::Value = serde_json::from_str(json).map_err(Erro::Json)?;
    let erros: Vec<String> = SCHEMA
        .iter_errors(&valor)
        .map(|e| format!("{}: {e}", e.instance_path()))
        .collect();
    if !erros.is_empty() {
        return Err(Erro::Schema(erros));
    }
    let arquivo: Arquivo = serde_json::from_value(valor).map_err(Erro::Json)?;
    conferir_conteudo(&arquivo).map_err(Erro::Conteudo)?;

    let mut tx = db.begin().await?;
    let mut resumo = Resumo::default();

    for e in &arquivo.exercicios {
        if gravar_exercicio(&mut tx, e).await? {
            resumo.exercicios_novos += 1;
        } else {
            resumo.exercicios_reaproveitados += 1;
        }
    }

    sqlx::query("UPDATE programas SET ativo = false WHERE ativo").execute(&mut *tx).await?;
    let programa_id: i64 =
        sqlx::query_scalar("INSERT INTO programas (ativo) VALUES (true) RETURNING id")
            .fetch_one(&mut *tx)
            .await?;

    for semana in &arquivo.semanas {
        let semana_id: i64 = sqlx::query_scalar(
            "INSERT INTO semanas (programa_id, numero, etapa) VALUES ($1, $2, $3) RETURNING id",
        )
        .bind(programa_id)
        .bind(semana.numero)
        .bind(&semana.etapa)
        .fetch_one(&mut *tx)
        .await?;
        resumo.semanas += 1;

        for treino in &semana.treinos {
            let treino_id: i64 = sqlx::query_scalar(
                "INSERT INTO treinos (semana_id, letra, grupo) VALUES ($1, $2, $3) RETURNING id",
            )
            .bind(semana_id)
            .bind(&treino.letra)
            .bind(&treino.grupo)
            .fetch_one(&mut *tx)
            .await?;
            resumo.treinos += 1;

            for (ordem, bloco) in (1i16..).zip(&treino.blocos) {
                let bloco_id: i64 = sqlx::query_scalar(
                    "INSERT INTO blocos (treino_id, ordem, tipo, intervalo_seg) \
                     VALUES ($1, $2, $3, $4) RETURNING id",
                )
                .bind(treino_id)
                .bind(ordem)
                .bind(&bloco.tipo)
                .bind(bloco.intervalo_seg)
                .fetch_one(&mut *tx)
                .await?;
                resumo.blocos += 1;

                for (ordem, p) in (1i16..).zip(&bloco.prescricoes) {
                    sqlx::query(
                        "INSERT INTO prescricoes (bloco_id, ordem, exercicio_id, series, repeticoes) \
                         VALUES ($1, $2, $3, $4, $5)",
                    )
                    .bind(bloco_id)
                    .bind(ordem)
                    .bind(&p.exercicio)
                    .bind(p.series)
                    .bind(&p.repeticoes)
                    .execute(&mut *tx)
                    .await?;
                    resumo.prescricoes += 1;
                }
            }
        }
    }

    tx.commit().await?;
    Ok(resumo)
}

// O que o schema não expressa: ids e números únicos e Prescrições apontando para o catálogo.
fn conferir_conteudo(arquivo: &Arquivo) -> Result<(), String> {
    let mut catalogo = HashSet::new();
    for e in &arquivo.exercicios {
        if !catalogo.insert(e.id.as_str()) {
            return Err(format!("Exercício {} aparece duas vezes no catálogo", e.id));
        }
    }

    let mut numeros = HashSet::new();
    for semana in &arquivo.semanas {
        if !numeros.insert(semana.numero) {
            return Err(format!("Semana {} aparece duas vezes", semana.numero));
        }
        let mut letras = HashSet::new();
        for treino in &semana.treinos {
            if !letras.insert(treino.letra.as_str()) {
                return Err(format!("Treino {} aparece duas vezes na Semana {}", treino.letra, semana.numero));
            }
            let mut prescricoes = treino.blocos.iter().flat_map(|b| &b.prescricoes);
            if let Some(p) = prescricoes.find(|p| !catalogo.contains(p.exercicio.as_str())) {
                return Err(format!(
                    "Treino {} da Semana {} prescreve o Exercício {}, que não está no catálogo",
                    treino.letra, semana.numero, p.exercicio
                ));
            }
        }
    }
    Ok(())
}

// true quando o Exercício é novo no catálogo; se já existe, atualiza nome e vídeo (menos vídeo editado no app).
// com_carga não muda: mudaria o sentido das Séries já registradas.
async fn gravar_exercicio(tx: &mut Transaction<'_, Postgres>, e: &Exercicio) -> Result<bool, Erro> {
    let novo = sqlx::query_scalar(
        "INSERT INTO exercicios (id, nome, video, com_carga) VALUES ($1, $2, $3, $4) \
         ON CONFLICT (id) DO UPDATE SET nome = EXCLUDED.nome, \
             video = CASE WHEN exercicios.video_editado THEN exercicios.video ELSE EXCLUDED.video END \
         WHERE exercicios.com_carga = EXCLUDED.com_carga \
         RETURNING xmax = 0",
    )
    .bind(&e.id)
    .bind(&e.nome)
    .bind(&e.video)
    .bind(e.com_carga)
    .fetch_optional(&mut **tx)
    .await?;
    novo.ok_or_else(|| {
        Erro::Conteudo(format!(
            "Exercício {} já está no catálogo com com_carga = {}; o arquivo não pode mudar isso",
            e.id, !e.com_carga
        ))
    })
}

/// Id do Programa ativo, se algum já foi importado.
pub async fn ativo(db: &PgPool) -> Result<Option<i64>, sqlx::Error> {
    sqlx::query_scalar("SELECT id FROM programas WHERE ativo").fetch_optional(db).await
}
