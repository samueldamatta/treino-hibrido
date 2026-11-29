use sqlx::PgPool;
use serde_json::{json, Value};
use treino_hibrido::programa::{self, Erro, Resumo};

const FICTICIO: &str = include_str!("import/ficticio.json");

#[sqlx::test]
async fn importing_the_program_reports_what_was_saved(db: PgPool) {
    let resumo = programa::importar(&db, FICTICIO).await.unwrap();

    assert_eq!(
        resumo,
        Resumo {
            exercicios_novos: 6,
            exercicios_reaproveitados: 0,
            semanas: 2,
            treinos: 4,
            blocos: 8,
            prescricoes: 11,
        }
    );
}

#[sqlx::test]
async fn reimporting_reuses_the_exercises_already_in_the_catalog(db: PgPool) {
    programa::importar(&db, FICTICIO).await.unwrap();

    let resumo = programa::importar(&db, FICTICIO).await.unwrap();

    assert_eq!(resumo.exercicios_novos, 0);
    assert_eq!(resumo.exercicios_reaproveitados, 6);
}

#[sqlx::test]
async fn the_last_imported_program_is_the_only_active_one(db: PgPool) {
    assert_eq!(programa::ativo(&db).await.unwrap(), None);

    programa::importar(&db, FICTICIO).await.unwrap();
    let primeiro = programa::ativo(&db).await.unwrap();
    programa::importar(&db, FICTICIO).await.unwrap();
    let segundo = programa::ativo(&db).await.unwrap();

    assert!(primeiro.is_some());
    assert!(segundo.is_some());
    assert_ne!(primeiro, segundo);
}

#[sqlx::test]
async fn files_refused_by_the_schema_are_not_imported(db: PgPool) {
    let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/import/invalidos");
    let mut aceitos = Vec::new();
    for entrada in std::fs::read_dir(dir).unwrap() {
        let caminho = entrada.unwrap().path();
        let json = std::fs::read_to_string(&caminho).unwrap();
        if programa::importar(&db, &json).await.is_ok() {
            aceitos.push(caminho.file_name().unwrap().to_owned());
        }
    }

    assert!(aceitos.is_empty(), "aceitos: {aceitos:?}");
    assert_eq!(programa::ativo(&db).await.unwrap(), None);
}

fn ficticio_alterado(alterar: impl FnOnce(&mut Value)) -> String {
    let mut valor: Value = serde_json::from_str(FICTICIO).unwrap();
    alterar(&mut valor);
    valor.to_string()
}

async fn erro_de_conteudo(db: &PgPool, json: &str) -> String {
    match programa::importar(db, json).await {
        Err(Erro::Conteudo(msg)) => msg,
        outro => panic!("esperava Erro::Conteudo, veio {outro:?}"),
    }
}

#[sqlx::test]
async fn a_prescription_of_an_exercise_missing_from_the_file_is_refused(db: PgPool) {
    let json = ficticio_alterado(|v| {
        v["semanas"][0]["treinos"][0]["blocos"][1]["prescricoes"][0]["exercicio"] = json!("inexistente")
    });

    assert!(erro_de_conteudo(&db, &json).await.contains("inexistente"));
    assert_eq!(programa::ativo(&db).await.unwrap(), None);
}

#[sqlx::test]
async fn an_exercise_listed_twice_is_refused(db: PgPool) {
    let json = ficticio_alterado(|v| {
        let primeiro = v["exercicios"][0].clone();
        v["exercicios"].as_array_mut().unwrap().push(primeiro)
    });

    assert!(erro_de_conteudo(&db, &json).await.contains("aquecimento-ficticio"));
}

#[sqlx::test]
async fn a_week_listed_twice_is_refused(db: PgPool) {
    let json = ficticio_alterado(|v| {
        v["semanas"][1]["numero"] = json!(1);
        v["semanas"][1]["etapa"] = json!("base");
    });

    assert!(erro_de_conteudo(&db, &json).await.contains("Semana 1"));
}

#[sqlx::test]
async fn a_workout_letter_repeated_in_a_week_is_refused(db: PgPool) {
    let json = ficticio_alterado(|v| v["semanas"][0]["treinos"][1]["letra"] = json!("A"));

    assert!(erro_de_conteudo(&db, &json).await.contains("Treino A"));
}

#[sqlx::test]
async fn reimporting_cannot_change_whether_an_exercise_takes_load(db: PgPool) {
    programa::importar(&db, FICTICIO).await.unwrap();
    let antes = programa::ativo(&db).await.unwrap();
    let json = ficticio_alterado(|v| v["exercicios"][2]["com_carga"] = json!(false));

    assert!(erro_de_conteudo(&db, &json).await.contains("supino-ficticio"));
    assert_eq!(programa::ativo(&db).await.unwrap(), antes);
}
