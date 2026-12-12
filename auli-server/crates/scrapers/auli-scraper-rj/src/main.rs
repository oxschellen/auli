// auli-scraper-rj — scraper da SEFAZ-RJ (serviços, catálogo "Nossos Serviços" do portal2,
// WordPress server-rendered). Sem API: uma página, parse HTML — buscada por um Chromium headless
// quando o portal exige o desafio JavaScript (D-RJ-WAF; ver o `rj.rs`).
//
// As FAQs vêm de três páginas de subsites do mesmo portal, pelo mesmo caminho (D-RJFAQ-2) — `faqs.rs`.
// As consultas tributárias têm o corpo nos PDFs (D-RJPAR-1..8) — `consultas.rs`.
//
// Conhece UMA entidade ("rj"); não lê o registry. Grava o snapshot de serviços (v3); a derivação dos
// artefatos é o `auli-collections rj`.

mod consultas;
mod faqs;
mod pdfs;
mod rj;

/// A entidade que este scraper conhece (D-F2.1 — um crate binário por entidade).
pub const ENTITY: &str = "rj";
const DATA_DIR: &str = "../data/rj/raw";

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // CLI: auli-scraper-rj [--usecache] servicos|faqs|all   (omitido -> servicos)
    //      auli-scraper-rj [--usecache] consultas      (fora do `all`, como no SC: só o .md, sem snapshot)
    //      auli-scraper-rj sonda [URL...]          (sem URL -> rj::SONDA_URLS)
    //      auli-scraper-rj sonda-pdf [URL...]      (sem URL -> pdfs::AMOSTRA_PDFS)
    let raw: Vec<String> = std::env::args().skip(1).collect();
    let use_cache = raw.iter().any(|a| a == "--usecache");
    let cmd = raw
        .iter()
        .find(|a| !a.starts_with("--"))
        .map(String::as_str)
        .unwrap_or("servicos");

    println!("🏛️  Scraper RJ (SEFAZ-RJ) — coleção: {}", cmd);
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
        // `pareceres` (o nome antigo da coleção) segue aceito como apelido até 31/03/2027
        // (docs/ESTUDO-Pareceres-Rename.md, D-CON-3).
        "consultas" | "pareceres" => {
            // A árvore `.md` é a saída; a sinopse e os packs vêm depois (`auli-collections rj sinopse`).
            consultas::run(DATA_DIR, use_cache)?;
            return Ok(());
        }
        "sonda" => {
            // Descoberta, não coleta: grava só o HTML em cache/sonda/, sem snapshot.
            let mut urls: Vec<&str> = raw
                .iter()
                .filter(|a| !a.starts_with("--"))
                .skip(1)
                .map(String::as_str)
                .collect();
            if urls.is_empty() {
                urls = rj::SONDA_URLS.to_vec();
            }
            rj::sondar(DATA_DIR, &urls)?;
            return Ok(());
        }
        "sonda-pdf" => {
            // A amostra dos PDFs das consultas (D-RJPAR-3): grava os arquivos em cache/sonda-pdf/, sem snapshot.
            let mut urls: Vec<&str> = raw
                .iter()
                .filter(|a| !a.starts_with("--"))
                .skip(1)
                .map(String::as_str)
                .collect();
            if urls.is_empty() {
                urls = pdfs::AMOSTRA_PDFS.to_vec();
            }
            pdfs::sondar(DATA_DIR, &urls)?;
            return Ok(());
        }
        other => {
            return Err(format!(
                "coleção desconhecida: '{}'. Use: servicos | faqs | all | consultas | sonda [URL...] | sonda-pdf [URL...]",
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
    // Montagem direta de `ServicoRaw` (padrão SP): a identidade é `(link, titulo)` — D-RJ2 — e o
    // `aggregate_servicos` (que deduplica por link) não se aplica.
    let (items, publicos_ordem) = rj::scrape(DATA_DIR, use_cache)?;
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
