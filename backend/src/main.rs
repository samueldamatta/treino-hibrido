use std::{env, fs, io, io::Read, path::PathBuf, process::ExitCode, time::Duration};

use base64ct::{Base64, Encoding};
use sqlx::{postgres::PgPoolOptions, PgPool};
use tower_http::trace::TraceLayer;
use tracing_subscriber::EnvFilter;

#[tokio::main]
async fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    match args.iter().map(String::as_str).collect::<Vec<_>>()[..] {
        ["hash-senha"] => imprimir_hash(),
        ["import", arquivo] => importar(arquivo).await,
        [] => {
            servir().await;
            ExitCode::SUCCESS
        }
        _ => {
            eprintln!("uso: treino-hibrido [hash-senha | import <arquivo.json | ->]");
            ExitCode::FAILURE
        }
    }
}

async fn servir() {

    tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::try_from_default_env().unwrap_or_else(|_| "info".into()))
        .init();

    let static_dir = PathBuf::from(env::var("STATIC_DIR").unwrap_or_else(|_| "static".into()));
    let bind_addr = env::var("BIND_ADDR").unwrap_or_else(|_| "0.0.0.0:8080".into());

    let db = conectar().await;
    let senha_hash = senha_hash_do_env();
    let app = treino_hibrido::app(db, &static_dir, senha_hash).layer(TraceLayer::new_for_http());

    let listener = tokio::net::TcpListener::bind(&bind_addr)
        .await
        .expect("falha ao abrir a porta");
    tracing::info!("ouvindo em {bind_addr}");

    axum::serve(listener, app)
        .with_graceful_shutdown(shutdown_signal())
        .await
        .expect("erro no servidor");
}

async fn conectar() -> PgPool {
    let database_url = env::var("DATABASE_URL").expect("DATABASE_URL não definida");
    let db = PgPoolOptions::new()
        .max_connections(5)
        .acquire_timeout(Duration::from_secs(3))
        .connect(&database_url)
        .await
        .expect("falha ao conectar no Postgres");

    sqlx::migrate!("./migrations")
        .run(&db)
        .await
        .expect("falha ao rodar as migrations");
    db
}

// "-" lê da entrada padrão, para importar de fora do container sem montar volume.
async fn importar(arquivo: &str) -> ExitCode {
    let json = if arquivo == "-" {
        let mut json = String::new();
        io::stdin().read_to_string(&mut json).map(|_| json)
    } else {
        fs::read_to_string(arquivo)
    };
    let json = match json {
        Ok(json) => json,
        Err(e) => {
            eprintln!("falha ao ler {arquivo}: {e}");
            return ExitCode::FAILURE;
        }
    };

    match treino_hibrido::programa::importar(&conectar().await, &json).await {
        Ok(r) => {
            println!(
                "Programa importado e ativo: {} semanas, {} treinos, {} blocos, {} prescrições; \
                 {} exercícios novos, {} reaproveitados do catálogo.",
                r.semanas, r.treinos, r.blocos, r.prescricoes, r.exercicios_novos, r.exercicios_reaproveitados
            );
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("import recusado: {e}");
            ExitCode::FAILURE
        }
    }
}

fn imprimir_hash() -> ExitCode {
    eprintln!("Digite a senha e tecle Enter:");
    let mut senha = String::new();
    io::stdin().read_line(&mut senha).expect("falha ao ler a senha");
    let senha = senha.trim_end_matches(['\r', '\n']);
    assert!(!senha.is_empty(), "senha vazia");
    let hash = treino_hibrido::auth::gerar_hash(senha);
    println!("{}", Base64::encode_string(hash.as_bytes()));
    ExitCode::SUCCESS
}

// Vem em base64 porque o hash argon2 tem `$`, que o Compose interpola em arquivos .env.
fn senha_hash_do_env() -> String {
    let valor = env::var("SENHA_HASH").expect("SENHA_HASH não definida");
    Base64::decode_vec(valor.trim())
        .ok()
        .and_then(|b| String::from_utf8(b).ok())
        .filter(|h| treino_hibrido::auth::hash_valido(h))
        .expect("SENHA_HASH inválida: gere com `treino-hibrido hash-senha`")
}

async fn shutdown_signal() {
    let ctrl_c = async { tokio::signal::ctrl_c().await.ok() };
    #[cfg(unix)]
    let terminate = async {
        tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate())
            .expect("falha ao instalar handler de SIGTERM")
            .recv()
            .await
    };
    #[cfg(not(unix))]
    let terminate = std::future::pending::<Option<()>>();

    tokio::select! {
        _ = ctrl_c => {},
        _ = terminate => {},
    }
}
