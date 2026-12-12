// auli-scraper-pr — scraper da SEFA-PR (serviços; portal Drupal server-side, HTML pronto — e as FAQs
// do Portal de Atendimento do SAC, outro host, também HTML pronto).
//
// Conhece UMA entidade ("pr"); não lê o registry. Sem headless Chrome (classe do SC). O mega-menu
// "Serviços para você!" traz o catálogo curado em 7 abas (público) × grupos (classe); um mesmo link
// aparece sob várias abas/classes — o schema v2 (`Ocorrencia`) comporta isso nativamente.

mod acordaos;
mod consultas;
mod faqs;
mod folio;
mod scrape;

/// A entidade que este scraper conhece (D-F2.1 — um crate binário por entidade).
pub const ENTITY: &str = "pr";
const DATA_DIR: &str = "../data/pr/raw";

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // CLI: auli-scraper-pr [--usecache] servicos|faqs|all|consultas|acordaos   (omitido -> servicos)
    let raw: Vec<String> = std::env::args().skip(1).collect();
    let use_cache = raw.iter().any(|a| a == "--usecache");
    let cmd = raw
        .iter()
        .find(|a| !a.starts_with("--"))
        .map(String::as_str)
        .unwrap_or("servicos");

    println!("🏛️  Scraper PR (SEFA-PR) — coleção: {}", cmd);
    if use_cache {
        println!("📦 --usecache: usando apenas páginas em cache (sem rede).");
    }

    match cmd {
        "servicos" => run_servicos(use_cache)?,
        "faqs" => faqs::run(DATA_DIR, use_cache)?,
        // As duas coleções de atendimento. `consultas` fica fora, como no RS e no SC (D-PRFAQ-8).
        "all" => {
            run_servicos(use_cache)?;
            faqs::run(DATA_DIR, use_cache)?;
        }
        // Consultas Tributárias (Folio CONSULTAS_PESQ, uma por documento): grava a árvore
        // `docs/consultas/` e retorna (sem snapshot — a ingestão é estágio posterior, como no SC/SP).
        // `pareceres` (o nome antigo da coleção) segue aceito como apelido até 31/03/2027
        // (docs/ESTUDO-Pareceres-Rename.md, D-CON-3).
        "consultas" | "pareceres" => {
            consultas::run(use_cache)?;
            return Ok(());
        }
        // Acórdãos do CCRF (Folio ACORDAOS_PESQ, docs/ESTUDO-PR-CCRF.md): grava a árvore
        // `docs/acordaos/` e retorna. Como `consultas`, é opt-in e não gera snapshot.
        "acordaos" => {
            acordaos::run(use_cache)?;
            return Ok(());
        }
        other => {
            return Err(format!(
                "coleção desconhecida: '{}'. Use: servicos | faqs | all | consultas | acordaos",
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
    let (inputs, publicos_ordem) = scrape::scrape(DATA_DIR, use_cache)?;
    let items = auli_scraper_kit::aggregate_servicos(&inputs);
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
