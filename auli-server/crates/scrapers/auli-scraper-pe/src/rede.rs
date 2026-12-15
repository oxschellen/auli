//! rede — o transporte das consultas e dos acórdãos: o AuliBot (D-FROTA-UA), 1 s antes de cada pedido, um pedido por
//! vez, e 4 tentativas com espera de 15, 30 e 45 s, porque o `www.sefaz.pe.gov.br` dá 502 e 504 em rajadas
//! (`docs/ESTUDO-PE-Consultas-Acordaos.md` §3 e §7). Um host só: as páginas do SharePoint e os PDFs.

use std::thread::sleep;
use std::time::Duration;

use anyhow::{Result, anyhow};
use ureq::Agent;

/// Antes de cada pedido (D-FROTA-ROBOTS).
const CORTESIA: Duration = Duration::from_secs(1);
const TENTATIVAS: u32 = 4;
/// A espera antes da 2ª tentativa; a da 3ª é o dobro, e a da 4ª, o triplo. No estudo, toda falha passou em até 45 s.
const ESPERA: Duration = Duration::from_secs(15);
/// O Ementário das Turmas de 2013–2024 tem 34 MB.
const LIMITE: u64 = 128 * 1024 * 1024;

pub struct Rede {
    agent: Agent,
}

impl Rede {
    pub fn new() -> Self {
        Rede {
            agent: auli_scraper_kit::build_agent(crate::UA, Some(Duration::from_secs(300))),
        }
    }

    /// O corpo de um GET, em bytes.
    pub fn get(&self, url: &str) -> Result<Vec<u8>> {
        let mut ultimo = anyhow!("sem tentativa");
        for tentativa in 1..=TENTATIVAS {
            sleep(CORTESIA);
            match self
                .agent
                .get(url)
                .call()
                .and_then(|mut r| r.body_mut().with_config().limit(LIMITE).read_to_vec())
            {
                Ok(b) if !b.is_empty() => return Ok(b),
                Ok(_) => ultimo = anyhow!("resposta vazia"),
                Err(e) => ultimo = anyhow!(e),
            }
            if tentativa < TENTATIVAS {
                let espera = ESPERA * tentativa;
                eprintln!(
                    "⚠️  {url}: tentativa {tentativa} falhou ({ultimo}); de novo em {espera:?}"
                );
                sleep(espera);
            }
        }
        Err(anyhow!("{url}: {TENTATIVAS} tentativas falharam: {ultimo}"))
    }

    /// A página HTML do SharePoint, que vem em UTF-8.
    pub fn get_texto(&self, url: &str) -> Result<String> {
        String::from_utf8(self.get(url)?).map_err(|e| anyhow!("{url}: a página não é UTF-8 ({e})"))
    }
}

/// A URL com o caminho em percent-encoding, como o navegador a pede. A view do SharePoint publica o link do PDF cru,
/// com espaço, acento, "º" e parênteses (`…/ACÓRDÃO 1ª TJ Nº 0001_2025(08).pdf`); o que já vem codificado (`%C3%A7`)
/// fica como está.
pub fn codificar(url: &str) -> String {
    let mut out = String::with_capacity(url.len() + 32);
    for c in url.chars() {
        match c {
            'A'..='Z' | 'a'..='z' | '0'..='9' => out.push(c),
            '-' | '.' | '_' | '~' | '/' | ':' | '%' | '?' | '&' | '=' => out.push(c),
            _ => {
                let mut buf = [0u8; 4];
                for b in c.encode_utf8(&mut buf).bytes() {
                    out.push_str(&format!("%{b:02X}"));
                }
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn o_caminho_cru_da_view_vira_url() {
        assert_eq!(
            codificar(
                "https://www.sefaz.pe.gov.br/Servicos/TATE/x/ACÓRDÃO 1ª TJ Nº 0001-A_2025(06).pdf"
            ),
            "https://www.sefaz.pe.gov.br/Servicos/TATE/x/AC%C3%93RD%C3%83O%201%C2%AA%20TJ%20N%C2%BA%200001-A_2025%2806%29.pdf"
        );
        let ja = "https://www.sefaz.pe.gov.br/Legislacao/Resolu%C3%A7%C3%B5es%20de%20Consulta/2026/RC039_2026.pdf";
        assert_eq!(codificar(ja), ja);
        assert_eq!(
            codificar("/x/AllItems.aspx?Paged=TRUE&p_ID=897&View={12EC4A3A}"),
            "/x/AllItems.aspx?Paged=TRUE&p_ID=897&View=%7B12EC4A3A%7D"
        );
    }
}
