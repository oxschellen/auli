//! rede — o transporte das consultas e dos acórdãos: o AuliBot das FAQs (D-FROTA-UA), 1 s antes de cada pedido,
//! um pedido por vez, 3 tentativas com espera crescente. Três hosts: o LegisFácil (JSON), o Diário Eletrônico do
//! CC/MG (formulário) e o `www.fazenda.mg.gov.br` (páginas em Windows-1252 e PDFs).

use std::thread::sleep;
use std::time::Duration;

use anyhow::{Result, anyhow};
use ureq::Agent;

/// Antes de cada pedido (D-FROTA-ROBOTS).
const CORTESIA: Duration = Duration::from_secs(1);
const TENTATIVAS: u32 = 3;
/// A espera antes da 2ª tentativa; dobra na 3ª.
const ESPERA: Duration = Duration::from_secs(5);
/// O maior PDF de acórdão da amostra tem ~1 MB e a maior página da consulta por matéria, 1,1 MB.
const LIMITE: u64 = 64 * 1024 * 1024;

pub struct Rede {
    agent: Agent,
}

impl Rede {
    pub fn new() -> Self {
        Rede {
            agent: auli_scraper_kit::build_agent(crate::faqs::UA, Some(Duration::from_secs(120))),
        }
    }

    /// O corpo de um GET, em bytes: o PDF, ou a página que quem chama decodifica.
    pub fn get(&self, url: &str) -> Result<Vec<u8>> {
        tentar(url, || {
            self.agent
                .get(url)
                .call()
                .and_then(|mut r| r.body_mut().with_config().limit(LIMITE).read_to_vec())
        })
    }

    /// O corpo de um POST de formulário.
    pub fn post_form(&self, url: &str, form: &[(&str, &str)]) -> Result<Vec<u8>> {
        tentar(url, || {
            self.agent
                .post(url)
                .send_form(form.iter().copied())
                .and_then(|mut r| r.body_mut().with_config().limit(LIMITE).read_to_vec())
        })
    }

    /// O corpo de um POST JSON, como texto.
    pub fn post_json(&self, url: &str, corpo: &serde_json::Value) -> Result<String> {
        let bytes = tentar(url, || {
            self.agent
                .post(url)
                .header("Accept", "application/json")
                .send_json(corpo)
                .and_then(|mut r| r.body_mut().with_config().limit(LIMITE).read_to_vec())
        })?;
        String::from_utf8(bytes).map_err(|e| anyhow!("POST {url}: a resposta não é UTF-8 ({e})"))
    }
}

/// A cortesia antes do pedido e as tentativas. Resposta vazia conta como falha.
fn tentar(url: &str, pedir: impl Fn() -> Result<Vec<u8>, ureq::Error>) -> Result<Vec<u8>> {
    let mut espera = ESPERA;
    let mut ultimo = anyhow!("sem tentativa");
    for tentativa in 1..=TENTATIVAS {
        sleep(CORTESIA);
        match pedir() {
            Ok(b) if !b.is_empty() => return Ok(b),
            Ok(_) => ultimo = anyhow!("resposta vazia"),
            Err(e) => ultimo = anyhow!(e),
        }
        if tentativa < TENTATIVAS {
            eprintln!("⚠️  {url}: tentativa {tentativa} falhou ({ultimo}); de novo em {espera:?}");
            sleep(espera);
            espera *= 2;
        }
    }
    Err(anyhow!("{url}: {TENTATIVAS} tentativas falharam: {ultimo}"))
}

/// A página do `www.fazenda.mg.gov.br`, que vem em Windows-1252.
pub fn cp1252(bytes: &[u8]) -> String {
    encoding_rs::WINDOWS_1252.decode(bytes).0.into_owned()
}
