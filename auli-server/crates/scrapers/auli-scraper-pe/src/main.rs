// auli-scraper-pe — scraper da SEFAZ-PE (serviços; SharePoint 2013 on-prem, HTML server-side).
//
// Conhece UMA entidade ("pe"); não lê o registry. Sem headless Chrome (classe do SC): o portal é
// SharePoint 2013 clássico (WebForms) e renderiza tudo no servidor. O menu global `#menu_servicos`
// traz o catálogo curado em 3 blocos (público: cidadãos/empresas/municípios) × subgrupos opcionais
// (classe); um mesmo link aparece sob vários públicos (ex.: e-Fisco nos 3) — o schema v2+
// (`Ocorrencia`) comporta isso nativamente.
//
// D-PE1 (fase 1): coleta SÓ o menu (1 requisição na home). As páginas de detalhe
// (`/Servicos/...`, corpo em `div.ms-rtestate-field`) ficam para uma fase 2, se o RAG precisar.
// D-PE4 (etiqueta): coleta de baixíssima frequência e volume mínimo (1 GET por rodada na fase 1),
// com cache em disco. O robots.txt (gerido pela Cloudflare, revisto em 06/11/2026) libera
// `User-agent: *` com `Content-Signal: search=yes,ai-train=no,use=reference` e só barra robôs
// nomeados, não o AuliBot — não é mais restritivo a crawlers genéricos, como esta nota dizia.
//
// As FAQs vêm das páginas "Perguntas e Respostas" do IPVA e do ITCMD, no mesmo portal — `faqs.rs`. As Resoluções de
// Consulta da DLO (`consultas.rs`) e os acórdãos do TATE (`acordaos.rs`) vão direto para a árvore
// `data/pe/docs/<coleção>/`, sem snapshot (docs/ESTUDO-PE-Consultas-Acordaos.md).

mod acordaos;
mod biblioteca;
mod consultas;
mod faqs;
mod rede;
mod scrape;
mod texto;

/// A entidade que este scraper conhece (D-F2.1 — um crate binário por entidade).
pub const ENTITY: &str = "pe";
const DATA_DIR: &str = "../data/pe/raw";
/// A identidade da frota (D-FROTA-UA), nas duas coleções. O `robots.txt` do portal libera `*`, com os
/// sinais `ai-train=no` (o Auli não treina) e `use=reference` (o Auli responde com o link) — D-PE4,
/// D-PEFAQ-5.
pub(crate) const UA: &str =
    "AuliBot/0.1 (+https://github.com/oxschellen/auli; carlos.schellenberger@gmail.com)";

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // CLI: auli-scraper-pe [--usecache] servicos|faqs|all|consultas|acordaos   (omitido -> servicos)
    let raw: Vec<String> = std::env::args().skip(1).collect();
    let use_cache = raw.iter().any(|a| a == "--usecache");
    let cmd = raw
        .iter()
        .find(|a| !a.starts_with("--"))
        .map(String::as_str)
        .unwrap_or("servicos");

    println!("🏛️  Scraper PE (SEFAZ-PE) — coleção: {}", cmd);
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
        // Resoluções de Consulta da DLO (D-PECON-1..10): grava a árvore `docs/consultas/` e retorna, sem snapshot.
        // Fora do `all`, como nos outros estados.
        "consultas" => {
            consultas::run(DATA_DIR, use_cache)?;
            return Ok(());
        }
        // Acórdãos do TATE pelas bibliotecas de inteiro teor (D-TATE-1..10): grava a árvore `docs/acordaos/` e
        // retorna, sem snapshot. Opt-in, como `consultas`.
        "acordaos" => {
            acordaos::run(DATA_DIR, use_cache)?;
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
