// auli-scraper-ba — scraper da SEFAZ-BA (Carta de Serviços ao Cidadão; ASP clássico, HTML
// server-side).
//
// Conhece UMA entidade ("ba"); não lê o registry. Sem headless Chrome (classe do SC): a Carta é
// ASP clássico + Bootstrap 3, tudo renderizado no servidor. A listagem é uma página única
// (`ul#search_list`, ~206 serviços, sem paginação); cada ficha (`index.asp?id=<slug>`) declara o
// público (`panel-title`), a classe (subtítulo `<small>`) e o conteúdo em blocos `media-service`
// (Documentos Necessários / Como Fazer / Canal / Tempo Médio / Base Legal) — ouro para o RAG.
//
// D-BA4 (etiqueta): o robots.txt do portal é restritivo a crawlers genéricos; coleta de
// baixíssima frequência, ~207 GETs por rodada com cortesia de 500ms e cache em disco.
//
// As FAQs são o "Perguntas e Respostas" do Plantão Fiscal (no mesmo portal) e três páginas do site novo — `faqs.rs`.
// Os acórdãos das Câmaras do CONSEF (D-CONSEF-1..12) — `acordaos.rs`.

mod acordaos;
mod faqs;
mod scrape;

/// A entidade que este scraper conhece (D-F2.1 — um crate binário por entidade).
pub const ENTITY: &str = "ba";
const DATA_DIR: &str = "../data/ba/raw";
/// A identidade da frota (D-FROTA-UA) nas FAQs — D-BAFAQ-5 — e nos acórdãos — D-CONSEF-2. Os serviços seguem com o UA de navegador por legado.
pub(crate) const UA: &str =
    "AuliBot/0.1 (+https://github.com/oxschellen/auli; carlos.schellenberger@gmail.com)";

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // CLI: auli-scraper-ba [--usecache] servicos|faqs|all|acordaos   (omitido -> servicos)
    let raw: Vec<String> = std::env::args().skip(1).collect();
    let use_cache = raw.iter().any(|a| a == "--usecache");
    let cmd = raw
        .iter()
        .find(|a| !a.starts_with("--"))
        .map(String::as_str)
        .unwrap_or("servicos");

    println!("🏛️  Scraper BA (SEFAZ-BA) — coleção: {}", cmd);
    if use_cache {
        println!("📦 --usecache: usando apenas páginas em cache (sem rede).");
    }

    match cmd {
        "servicos" => run_servicos(use_cache)?,
        "faqs" => faqs::run(DATA_DIR, use_cache)?,
        "all" => {
            run_servicos(use_cache)?;
            faqs::run(DATA_DIR, use_cache)?;
        }
        // Fora do `all`: grava a árvore `data/ba/docs/acordaos/`, não o snapshot.
        "acordaos" => {
            acordaos::run(DATA_DIR, use_cache)?;
            return Ok(());
        }
        other => {
            return Err(format!(
                "coleção desconhecida: '{}'. Use: servicos | faqs | all | acordaos",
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
