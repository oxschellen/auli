// auli-scraper-es — scraper da SEFAZ-ES (serviços, portal.es.gov.br — SPA React sobre X-Via).
// Sem headless, sem token: a listagem por órgão vem da API pública `POST /v1/search` (anônima).
//
// Conhece UMA entidade ("es"); não lê o registry. Grava o snapshot de serviços (v3); a derivação
// dos artefatos é o `auli-collections es`.
//
// As FAQs vêm de outro portal da SEFAZ-ES, o Receita Orienta (`s1-internet.sefaz.es.gov.br`) — `faqs.rs`.
//
// Os acórdãos e as súmulas do Conselho Estadual de Recursos Fiscais (`acordaos.rs`) vão direto para a árvore
// `data/es/docs/acordaos/`, sem snapshot (docs/ESTUDO-ES-Acordaos.md). E os pareceres da GETRI (`consultas.rs`), para
// `data/es/docs/consultas/` (docs/ESTUDO-ES-Consultas.md).

mod acordaos;
mod consultas;
mod es;
mod faqs;

/// A entidade que este scraper conhece (um crate binário por entidade).
pub const ENTITY: &str = "es";
const DATA_DIR: &str = "../data/es/raw";
/// A identidade da frota (D-FROTA-UA) nas FAQs — D-ESFAQ-8 —, nos acórdãos (D-CERF-2) e nas consultas (D-ESCON-2). Os
/// serviços declaram a mesma em `es.rs`.
pub(crate) const UA: &str =
    "AuliBot/0.1 (+https://github.com/oxschellen/auli; carlos.schellenberger@gmail.com)";

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // CLI: auli-scraper-es [--usecache] servicos|faqs|all|acordaos|consultas   (omitido -> servicos)
    let raw: Vec<String> = std::env::args().skip(1).collect();
    let use_cache = raw.iter().any(|a| a == "--usecache");
    let cmd = raw
        .iter()
        .find(|a| !a.starts_with("--"))
        .map(String::as_str)
        .unwrap_or("servicos");

    println!("🏛️  Scraper ES (SEFAZ-ES) — coleção: {}", cmd);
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
        // Os acórdãos do CERF (D-CERF-1..10): grava a árvore `docs/acordaos/`, com o resumo montado na coleta, e
        // retorna. Fora do `all`.
        "acordaos" => {
            acordaos::run(DATA_DIR, use_cache)?;
            return Ok(());
        }
        // Os pareceres da GETRI (D-ESCON-1..12): grava a árvore `docs/consultas/`, pendente de sinopse, e retorna. Fora
        // do `all`.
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
    // Montagem direta de `ServicoRaw` (padrão MT): identidade = slug; N ocorrências (público × classe).
    let (items, publicos_ordem) = es::scrape(DATA_DIR, use_cache)?;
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
