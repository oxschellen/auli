// auli-scraper-ro — scraper da SEFIN-RO (serviços, "Agência Virtual" — SPA Sydle ONE conecta-360).
// Sem headless, sem HTML: a fonte é a API JSON `_search` (GET) sobre o catálogo "Serviços".
//
// As FAQs são as seções-pergunta das mesmas fichas, pelo mesmo `_search` — `faqs.rs`.
// Os acórdãos, as súmulas e os enunciados do TATE/RO (D-TATERO-1..12) — `acordaos.rs`; os pareceres da GETRI
// (D-ROCON-1..9) — `consultas.rs`.
//
// Conhece UMA entidade ("ro"); não lê o registry. Grava o snapshot de serviços (v3); a derivação
// dos artefatos é o `auli-collections ro`.

mod acordaos;
mod consultas;
mod faqs;
mod ro;

/// A entidade que este scraper conhece (um crate binário por entidade).
pub const ENTITY: &str = "ro";
const DATA_DIR: &str = "../data/ro/raw";

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // CLI: auli-scraper-ro [--usecache] servicos|faqs|all|acordaos|consultas   (omitido -> servicos)
    let raw: Vec<String> = std::env::args().skip(1).collect();
    let use_cache = raw.iter().any(|a| a == "--usecache");
    let cmd = raw
        .iter()
        .find(|a| !a.starts_with("--"))
        .map(String::as_str)
        .unwrap_or("servicos");

    println!("🏛️  Scraper RO (SEFIN-RO) — coleção: {}", cmd);
    if use_cache {
        println!("📦 --usecache: usando apenas o cache (sem rede).");
    }

    match cmd {
        "servicos" => run_servicos(use_cache)?,
        "faqs" => faqs::run(DATA_DIR, use_cache)?,
        "all" => {
            run_servicos(use_cache)?;
            faqs::run(DATA_DIR, use_cache)?;
        }
        // Fora do `all`: gravam as árvores `data/ro/docs/{acordaos,consultas}/`, não o snapshot.
        "acordaos" => {
            acordaos::run(DATA_DIR, use_cache)?;
            return Ok(());
        }
        "consultas" => {
            consultas::run(DATA_DIR, use_cache)?;
            return Ok(());
        }
        other => {
            return Err(format!(
                "coleção desconhecida: '{}'. Use: servicos | faqs | all | acordaos | consultas",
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
    // Montagem direta de `ServicoRaw` (padrão CE/PI): a identidade é o `_id` do documento.
    let (items, publicos_ordem) = ro::scrape(DATA_DIR, use_cache)?;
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
