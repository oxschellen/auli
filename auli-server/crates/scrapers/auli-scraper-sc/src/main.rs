// auli-scraper-sc — scraper da SEF-SC (serviços e FAQs, API JSON Next.js). Sem headless Chrome.
//
// Conhece UMA entidade ("sc"); não lê o registry. Grava os snapshots de serviços (v3) e de FAQs; a
// derivação dos artefatos é o `auli-collections sc`.

mod consultas;
mod faqs;
mod sc;
mod tat;

/// A entidade que este scraper conhece (D-F2.1 — um crate binário por entidade).
pub const ENTITY: &str = "sc";
const DATA_DIR: &str = "../data/sc/raw";

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // CLI: auli-scraper-sc [--usecache] servicos|faqs|all|consultas|acordaos   (omitido -> servicos)
    let raw: Vec<String> = std::env::args().skip(1).collect();
    let use_cache = raw.iter().any(|a| a == "--usecache");
    let cmd = raw
        .iter()
        .find(|a| !a.starts_with("--"))
        .map(String::as_str)
        .unwrap_or("servicos");

    println!("🏛️  Scraper SC (SEF-SC) — coleção: {}", cmd);
    if use_cache {
        println!("📦 --usecache: usando apenas páginas em cache (sem rede).");
    }

    match cmd {
        "servicos" => run_servicos(use_cache)?,
        "faqs" => faqs::run(DATA_DIR, use_cache)?,
        // As duas coleções de atendimento. `consultas` fica fora, como no RS (D-SCFAQ-6).
        "all" => {
            run_servicos(use_cache)?;
            faqs::run(DATA_DIR, use_cache)?;
        }
        // Consultas da COPAT: grava a árvore `../data/sc/docs/consultas/` e retorna (sem snapshot —
        // a sinopse é estágio posterior, como no RS).
        // `pareceres` (o nome antigo da coleção) segue aceito como apelido até 31/03/2027
        // (docs/ESTUDO-Pareceres-Rename.md, D-CON-3).
        "consultas" | "pareceres" => {
            consultas::run(use_cache)?;
            return Ok(());
        }
        // Acórdãos do TAT: materializa a árvore `../data/sc/docs/acordaos/` a partir das Publicações
        // Eletrônicas (docs/ESTUDO-SC-TAT.md). Como `consultas`, é opt-in explícito — não entra no
        // `all` — e não gera snapshot.
        // O argumento é o nome da COLEÇÃO, como `faqs` e `consultas`; `tat` (o nome do tribunal, o
        // primeiro que este comando teve) segue aceito como apelido
        // (docs/ESTUDO-renomear-tarf-acordaos.md §9).
        "acordaos" | "tat" => {
            tat::run(use_cache)?;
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
    let (inputs, publicos_ordem) = sc::scrape(DATA_DIR, use_cache)?;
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
