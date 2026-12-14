// auli-scraper-mg — scraper da SEF-MG (serviços, portal ServiceNow CSM, API JSON — e as FAQs do
// Portal SPED MG, outro host, HTML estático; as Consultas de Contribuinte, pelo índice do LegisFácil;
// os acórdãos do CCMG, pelo Diário Eletrônico do CC/MG). Sem headless Chrome.
//
// Conhece UMA entidade ("mg"); não lê o registry. Grava os snapshots de serviços (v3) e de FAQs; a
// derivação dos artefatos é o `auli-collections mg`. As consultas e os acórdãos vão direto para a
// árvore `data/mg/docs/<coleção>/`, sem snapshot (docs/ESTUDO-MG-Consultas-Acordaos.md).

mod acordaos;
mod consultas;
mod csm;
mod faqs;
mod materias;
mod mg;
mod rede;

/// A entidade que este scraper conhece (D-F2.1 — um crate binário por entidade).
pub const ENTITY: &str = "mg";
const DATA_DIR: &str = "../data/mg/raw";

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // CLI: auli-scraper-mg [--usecache] servicos|faqs|all|consultas|acordaos|acordaos-materias
    //      (omitido -> servicos)
    let raw: Vec<String> = std::env::args().skip(1).collect();
    let use_cache = raw.iter().any(|a| a == "--usecache");
    let cmd = raw
        .iter()
        .find(|a| !a.starts_with("--"))
        .map(String::as_str)
        .unwrap_or("servicos");

    println!("🏛️  Scraper MG (SEF-MG) — coleção: {}", cmd);
    if use_cache {
        println!("📦 --usecache: usando apenas páginas em cache (sem rede).");
    }

    match cmd {
        "servicos" => run_servicos(use_cache)?,
        "faqs" => faqs::run(DATA_DIR, use_cache)?,
        // As duas coleções de atendimento (D-MGFAQ-7).
        "all" => {
            run_servicos(use_cache)?;
            faqs::run(DATA_DIR, use_cache)?;
        }
        // Consultas de Contribuinte (D-MGCON-1..8): grava a árvore `docs/consultas/` e retorna, sem
        // snapshot. Fora do `all`, como nos outros estados.
        "consultas" => {
            consultas::run(DATA_DIR, use_cache)?;
            return Ok(());
        }
        // Acórdãos do CCMG pelo Diário Eletrônico do CC/MG (D-CCMG-1..10): grava a árvore
        // `docs/acordaos/` e retorna, sem snapshot. Opt-in, como `consultas`.
        "acordaos" => {
            acordaos::run(DATA_DIR, use_cache)?;
            return Ok(());
        }
        // A trilha dos acórdãos pela consulta por matéria (D-CCMG-9): a árvore inteira, uma vez por
        // mês; reescreve a trilha dos `.md`. Sempre ao vivo: as ~872 páginas não ficam em cache.
        "acordaos-materias" => {
            if use_cache {
                return Err(
                    "acordaos-materias não tem --usecache: a árvore vai sempre à rede".into(),
                );
            }
            materias::run(DATA_DIR)?;
            return Ok(());
        }
        other => {
            return Err(format!(
                "coleção desconhecida: '{}'. Use: servicos | faqs | all | consultas | acordaos | \
                 acordaos-materias",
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
    let (inputs, publicos_ordem) = mg::scrape(DATA_DIR, use_cache)?;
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
