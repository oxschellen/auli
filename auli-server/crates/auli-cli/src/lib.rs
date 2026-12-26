//! `auli-cli` library — the application layer. Holds the server (axum/RAG) and the update
//! (vectorizer) flows; the `auli` binary in `main.rs` is a thin clap dispatcher over the two.
//!
//! Layering: depends on `auli-core` (domain) and `vector-store` (storage). The server links only
//! the read face (`ReadStore`, via `packs`); the writer (`vector_store::Writer`) is used solely by
//! `update` — so the server is incapable of mutating packs by construction.

use std::net::SocketAddr;
use std::sync::Arc;

use axum::Router;
use tokio::net::TcpListener;

pub mod api;
pub mod bundle;
pub mod config;
pub mod entities;
pub mod error;
#[cfg(test)]
mod fase0_hibrida;
pub mod llm;
pub mod mcp;
pub mod packs;
pub mod rag;
pub mod remocoes;
pub mod state;
mod triagem;
pub mod update;
pub mod usuarios;
mod util;

use crate::api::{
    cors_routes, data_routes, log_routes, mcp_routes, public_routes, question_routes,
    retrieve_routes, usuario_routes,
};
use crate::config::config;
use crate::state::AppState;

pub use bundle::run_bundle;
pub use remocoes::run_remover;
pub use update::run_update;

/// Timestamp das linhas do `tracing` no fuso local (America/Sao_Paulo nesta máquina), para casar
/// com o `Local::now()` que os `println!` das rotinas e o log de consultas do RAG já usam — o timer
/// default do `tracing-subscriber` imprime UTC, o que deixava a mesma requisição com dois horários.
/// Via `chrono` (já dependência) e não pela feature `local-time`: o `time::OffsetTime::local_*`
/// não consegue detectar o offset em processo multithread no Linux e cai para sem-timestamp.
struct HoraLocal;

impl tracing_subscriber::fmt::time::FormatTime for HoraLocal {
    fn format_time(&self, w: &mut tracing_subscriber::fmt::format::Writer<'_>) -> std::fmt::Result {
        write!(
            w,
            "{}",
            chrono::Local::now().format("%Y-%m-%d %H:%M:%S%.3f %:z")
        )
    }
}

/// Assemble the full application router. Kept separate from `run_server` so tests can build the
/// router and exercise handlers without binding a socket.
pub fn app(state: Arc<AppState>) -> Router {
    // UM limiter para `/v1/question` + `/v1/retrieve`: é o mesmo recurso disputado (o embedder),
    // e o construtor cria um limiter novo a cada chamada — instanciar por rota dobraria a cota
    // efetiva por IP. Ver D-MCP-6.
    let embed_limiter = api::ratelimit::question_rate_limiter();

    Router::new()
        .merge(public_routes())
        .merge(question_routes(state.clone(), embed_limiter.clone()))
        .merge(retrieve_routes(state.clone(), embed_limiter.clone()))
        .merge(log_routes(embed_limiter))
        .merge(data_routes(state.clone()))
        .merge(usuario_routes(state.usuarios.clone()))
        .merge(mcp_routes(state))
        .layer(cors_routes())
}

/// Build shared state from pre-built packs and serve on `<bind>:<port>`.
/// `bind` default é `0.0.0.0` (instância única); multi-instância atrás de
/// reverse proxy deve passar `127.0.0.1` para não expor a porta na rede.
pub async fn run_server(packs_dir: Option<String>, port: u16, bind: String) {
    // Default to `info`; override per-target with RUST_LOG (e.g. `RUST_LOG=auli_cli=debug`
    // to see score arrays / the full RAG prompt, or `=trace` for everything).
    tracing_subscriber::fmt()
        .with_timer(HoraLocal)
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| tracing_subscriber::EnvFilter::new("info")),
        )
        .init();
    config().log_summary();
    entities::init();

    // Packs live under `<data>/<id>/packs/`. With no `--packs-dir`, fall back to the shared data
    // root (`AULI_DATA_DIR`, default `./data`) — the data root, sibling of the `config/` the
    // registry/prompts load from — so
    // the registry and the packs can never resolve to different roots by accident.
    let packs_dir =
        packs_dir.unwrap_or_else(|| entities::data_dir().to_string_lossy().into_owned());

    // Eager-load + validate all packs before serving (refuse to start on incompatible data).
    let collections = packs::load_all(&packs_dir).expect("Falha ao carregar os pacotes de vetores");
    println!("📦 Pacotes carregados de {}", packs_dir);

    // Load the embedding model once before serving (slow: loads/downloads the ONNX model).
    let embedder = Arc::new(
        auli_core::embed::Embedder::new(
            config().embed_cache_dir.clone().into(),
            config().embed_threads,
        )
        .expect("Falha ao inicializar o embedder (fastembed/BGE-M3)"),
    );
    println!("🧠 Embedder fastembed (BGE-M3) carregado");

    // Anonimizador de PII: compila os reconhecedores uma vez, no boot, e é compartilhado.
    let anonimizador = Arc::new(
        auli_anon::Anonimizador::novo().expect("Falha ao inicializar o anonimizador (auli-anon)"),
    );
    println!("🔒 Anonimizador de PII (auli-anon) carregado");
    println!("🔌 Servidor MCP em /mcp (rmcp, streamable HTTP)");

    // O motor (D-MCP-8): coleções + embedder + raiz da árvore `docs/` (a mesma de onde os packs
    // foram carregados — `docs/` é irmã deles). Uma fonte de verdade para as três faces.
    let engine = Arc::new(auli_retrieval::Engine::new(
        collections,
        embedder,
        std::path::PathBuf::from(&packs_dir),
    ));

    // Minhas Notas: `data/users/`, irmã das pastas dos estados. Vetoriza com o MESMO embedder das
    // perguntas — é o que põe nota e pergunta no mesmo espaço.
    let usuarios = Arc::new(usuarios::Usuarios::new(
        std::path::Path::new(&packs_dir).join("users"),
        Box::new({
            let engine = engine.clone();
            move |texto| engine.embed(texto).map_err(|e| e.to_string())
        }),
    ));

    let state = Arc::new(AppState {
        engine,
        anonimizador,
        usuarios,
    });

    println!("----------------------------------------------------");
    println!(
        "Auli Server v{} - Read-only packs + in-process embeddings",
        env!("CARGO_PKG_VERSION")
    );
    println!("----------------------------------------------------");

    let app = app(state);

    let bind_addr = format!("{bind}:{port}");
    // Bind first, then announce — so the success line can't print if the port is taken.
    let listener = TcpListener::bind(&bind_addr)
        .await
        .unwrap_or_else(|e| panic!("Falha ao escutar em {bind_addr}: {e}"));
    println!("✅ Server started successfully at {bind_addr}");
    println!(" ");

    axum::serve(
        listener,
        app.into_make_service_with_connect_info::<SocketAddr>(),
    )
    .await
    .expect("Falha no servidor HTTP");
}
