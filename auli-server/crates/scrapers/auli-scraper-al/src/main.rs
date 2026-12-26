// auli-scraper-al — scraper da SEFAZ-AL (serviços, Portal Alagoas Digital — API REST pública).
// Sem headless, sem auth: uma chamada de lista (filtrada por órgão) + uma de detalhe por serviço.
//
// Conhece UMA entidade ("al"); não lê o registry. Grava o snapshot de serviços (v3); a derivação
// dos artefatos é o `auli-collections al`.
//
// As soluções de consulta (`consultas.rs`) vêm de outro host, o GCS da SEFAZ-AL, e vão direto para a árvore
// `data/al/docs/consultas/`, sem snapshot (docs/ESTUDO-AL-Consultas-Acordaos.md).

mod al;
mod consultas;

/// A entidade que este scraper conhece (um crate binário por entidade).
pub const ENTITY: &str = "al";
const DATA_DIR: &str = "../data/al/raw";

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // CLI: auli-scraper-al [--usecache] servicos|consultas   (omitido -> servicos)
    let raw: Vec<String> = std::env::args().skip(1).collect();
    let use_cache = raw.iter().any(|a| a == "--usecache");
    let cmd = raw
        .iter()
        .find(|a| !a.starts_with("--"))
        .map(String::as_str)
        .unwrap_or("servicos");

    println!("🏛️  Scraper AL (SEFAZ-AL) — coleção: {}", cmd);
    if use_cache {
        println!("📦 --usecache: usando apenas o cache (sem rede).");
    }

    match cmd {
        "servicos" => run_servicos(use_cache)?,
        // As soluções de consulta (D-ALCON-1..11): grava a árvore `docs/consultas/` e retorna, sem snapshot.
        "consultas" => {
            consultas::run(DATA_DIR, use_cache)?;
            return Ok(());
        }
        other => {
            return Err(format!(
                "coleção desconhecida: '{}'. Use: servicos | consultas",
                other
            )
            .into());
        }
    }

    println!(
        "✅ Snapshot atualizado. Rode `auli-collections {}` para derivar os artefatos.",
        ENTITY
    );
    Ok(())
}

fn run_servicos(use_cache: bool) -> Result<(), Box<dyn std::error::Error>> {
    // Montagem direta de `ServicoRaw` (padrão CE/TO): identidade = o serviço (link canônico).
    let (items, publicos_ordem) = al::scrape(DATA_DIR, use_cache)?;
    auli_contract::snapshot::write_servicos(
        ENTITY,
        DATA_DIR,
        &auli_contract::ScraperInfo::new(env!("CARGO_PKG_NAME"), env!("CARGO_PKG_VERSION")),
        publicos_ordem,
        items,
    )?;
    println!("🎉 Coleta de serviços gravada no snapshot.");
    Ok(())
}
