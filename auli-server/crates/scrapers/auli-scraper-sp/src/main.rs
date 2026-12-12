// auli-scraper-sp — scraper da SEFAZ-SP (serviços e FAQs; listas SharePoint via REST `_api` anônimo).
//
// Conhece UMA entidade ("sp"); não lê o registry. Sem headless Chrome e sem parser HTML: o catálogo
// vem em JSON (duas listas SharePoint — 'Serviços' e 'Homes 360'). Um serviço pertence a várias
// facetas (Cidadão/Empresa/Servidor/Tributo) → múltiplas `Ocorrencia`s (schema v2 nativo).

mod acordaos;
mod consultas;
mod faqs;
mod scrape;

/// A entidade que este scraper conhece (D-F2.1 — um crate binário por entidade).
pub const ENTITY: &str = "sp";
const DATA_DIR: &str = "../data/sp/raw";

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // CLI: auli-scraper-sp [--usecache] servicos|faqs|all|consultas   (omitido -> servicos)
    //      auli-scraper-sp acordaos [--desde AAAA-MM]   (sem --desde: os últimos 3 meses)
    let raw: Vec<String> = std::env::args().skip(1).collect();
    let use_cache = raw.iter().any(|a| a == "--usecache");
    let cmd = raw
        .iter()
        .find(|a| !a.starts_with("--"))
        .map(String::as_str)
        .unwrap_or("servicos");

    println!("🏛️  Scraper SP (SEFAZ-SP) — coleção: {}", cmd);
    if use_cache {
        println!("📦 --usecache: usando apenas páginas em cache (sem rede).");
    }

    match cmd {
        "servicos" => run_servicos(use_cache)?,
        "faqs" => faqs::run(DATA_DIR, use_cache)?,
        // As duas coleções de atendimento. `consultas` fica fora, como no RS, no SC e no PR (D-SPFAQ-6).
        "all" => {
            run_servicos(use_cache)?;
            faqs::run(DATA_DIR, use_cache)?;
        }
        // Respostas de Consultas (RC): grava a árvore `../data/sp/docs/consultas/` e retorna (sem
        // snapshot — a sinopse é estágio posterior, como no SC).
        // `pareceres` (o nome antigo da coleção) segue aceito como apelido até 31/03/2027
        // (docs/ESTUDO-Pareceres-Rename.md, D-CON-3).
        "consultas" | "pareceres" => {
            consultas::run(use_cache)?;
            return Ok(());
        }
        // Acórdãos do TIT (docs/ESTUDO-SP-TIT.md): grava a árvore `docs/acordaos/` e retorna, como as
        // consultas. A consulta é sempre lida ao vivo; o texto dos PDFs vem do cache dele.
        "acordaos" => {
            acordaos::run(&raw)?;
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
    // No SP a URL NÃO é chave única (vários serviços distintos compartilham um login), então o scraper
    // monta os `ServicoRaw` direto (um por serviço do catálogo, com suas ocorrências) em vez de passar
    // pelo `aggregate_servicos` do kit (que dedupa por link).
    let (items, publicos_ordem) = scrape::scrape(DATA_DIR, use_cache)?;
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
