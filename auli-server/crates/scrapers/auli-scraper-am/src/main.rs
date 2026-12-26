// auli-scraper-am — scraper da SEFAZ-AM (serviços, "Portfólio de Serviços" — Next.js App Router).
// Sem headless, sem HTML parsing: a fonte é o flight RSC (header `RSC: 1`) da listagem + rotas de perfil.
//
// As FAQs são uma seção do detalhe de cada serviço, no flight RSC do detalhe — `faqs.rs`.
//
// Os acórdãos do CRF, o Conselho de Recursos Fiscais, vêm de outro sistema da SEFAZ — `acordaos.rs`. Ficam fora do `all`:
// a coleta deles é a árvore `docs/`, não o snapshot.
//
// Conhece UMA entidade ("am"); não lê o registry. Grava o snapshot de serviços (v3); a derivação
// dos artefatos é o `auli-collections am`.

mod acordaos;
mod am;
mod faqs;

/// A entidade que este scraper conhece (um crate binário por entidade).
pub const ENTITY: &str = "am";
const DATA_DIR: &str = "../data/am/raw";

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // CLI: auli-scraper-am [--usecache] servicos|faqs|acordaos|all   (omitido -> servicos)
    let raw: Vec<String> = std::env::args().skip(1).collect();
    let use_cache = raw.iter().any(|a| a == "--usecache");
    let cmd = raw
        .iter()
        .find(|a| !a.starts_with("--"))
        .map(String::as_str)
        .unwrap_or("servicos");

    println!("🏛️  Scraper AM (SEFAZ-AM) — coleção: {}", cmd);
    if use_cache {
        println!("📦 --usecache: usando apenas o cache (sem rede).");
    }

    match cmd {
        "servicos" => run_servicos(use_cache)?,
        "faqs" => faqs::run(DATA_DIR, use_cache)?,
        // Emite um `.md` por acórdão em `data/am/docs/acordaos/`: não toca o snapshot, daí o retorno antecipado.
        "acordaos" => {
            acordaos::run(DATA_DIR, use_cache)?;
            return Ok(());
        }
        "all" => {
            run_servicos(use_cache)?;
            faqs::run(DATA_DIR, use_cache)?;
        }
        other => {
            return Err(format!(
                "coleção desconhecida: '{}'. Use: servicos | faqs | acordaos | all",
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
    // Montagem direta de `ServicoRaw` (padrão MS): a identidade é o `id` do serviço e cada serviço
    // carrega N ocorrências (público × classe).
    let (items, publicos_ordem) = am::scrape(DATA_DIR, use_cache)?;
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
