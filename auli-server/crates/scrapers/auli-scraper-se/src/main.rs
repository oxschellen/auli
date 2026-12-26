// auli-scraper-se — scraper da SEFAZ-SE (serviços, www.sefaz.se.gov.br; acórdãos do Conselho de Contribuintes e pareceres,
// legislacaoonline.sefaz.se.gov.br — SharePoint 2013).
// Sem headless: a Carta de Serviços é uma única página (servicos_cidadao.aspx) com 91 painéis.
//
// Conhece UMA entidade ("se"); não lê o registry. Grava o snapshot de serviços (v3), cuja derivação é o
// `auli-collections se`, e a árvore `.md` dos acórdãos e das consultas.

mod acordaos;
mod biblioteca;
mod consultas;
mod se;

/// A entidade que este scraper conhece (um crate binário por entidade).
pub const ENTITY: &str = "se";
const DATA_DIR: &str = "../data/se/raw";
/// O UA institucional do projeto (D-FROTA-UA), dos acórdãos e das consultas. Os serviços seguem com o de navegador, por
/// legado (`se.rs`).
const UA: &str =
    "AuliBot/0.1 (+https://github.com/oxschellen/auli; carlos.schellenberger@gmail.com)";

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // CLI: auli-scraper-se [--usecache] servicos|consultas|acordaos   (omitido -> servicos)
    let raw: Vec<String> = std::env::args().skip(1).collect();
    let use_cache = raw.iter().any(|a| a == "--usecache");
    let cmd = raw
        .iter()
        .find(|a| !a.starts_with("--"))
        .map(String::as_str)
        .unwrap_or("servicos");

    println!("🏛️  Scraper SE (SEFAZ-SE) — coleção: {}", cmd);
    if use_cache {
        println!("📦 --usecache: usando apenas o cache (sem rede).");
    }

    match cmd {
        "servicos" => run_servicos(use_cache)?,
        // Os dois gravam direto em `docs/`, sem snapshot nem derivação.
        "consultas" => return Ok(consultas::run(DATA_DIR, use_cache)?),
        "acordaos" => return Ok(acordaos::run(DATA_DIR, use_cache)?),
        other => {
            return Err(format!(
                "coleção desconhecida: '{}'. Use: servicos | consultas | acordaos",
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
    // Montagem direta de `ServicoRaw` (padrão AC/PB): identidade = a âncora do painel (link).
    let (items, publicos_ordem) = se::scrape(DATA_DIR, use_cache)?;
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
