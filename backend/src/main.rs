use std::{env, io, path::PathBuf, time::Duration};

use base64ct::{Base64, Encoding};
use sqlx::postgres::PgPoolOptions;
use tower_http::trace::TraceLayer;
use tracing_subscriber::EnvFilter;

#[tokio::main]
async fn main() {
    if env::args().nth(1).as_deref() == Some("hash-senha") {
        return imprimir_hash();
    }

    tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::try_from_default_env().unwrap_or_else(|_| "info".into()))
        .init();

    let database_url = env::var("DATABASE_URL").expect("DATABASE_URL não definida");
    let static_dir = PathBuf::from(env::var("STATIC_DIR").unwrap_or_else(|_| "static".into()));
    let bind_addr = env::var("BIND_ADDR").unwrap_or_else(|_| "0.0.0.0:8080".into());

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

fn imprimir_hash() {
    eprintln!("Digite a senha e tecle Enter:");
    let mut senha = String::new();
    io::stdin().read_line(&mut senha).expect("falha ao ler a senha");
    let senha = senha.trim_end_matches(['\r', '\n']);
    assert!(!senha.is_empty(), "senha vazia");
    let hash = treino_hibrido::auth::gerar_hash(senha);
    println!("{}", Base64::encode_string(hash.as_bytes()));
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
