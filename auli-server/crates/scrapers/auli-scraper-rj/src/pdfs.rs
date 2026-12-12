//! Os PDFs das consultas tributárias: a [`Aba`] que os baixa pelo Chromium (D-RJPAR-2, usada pelos `pareceres`) e
//! a sonda que gravou as amostras do estudo (D-RJPAR-3, docs/ESTUDO-RJ-Consultas.md §5) em `cache/sonda-pdf/`, sem
//! parse nem snapshot.
//!
//! Os PDFs estão atrás da mesma proteção do portal: o AuliBot recebe a página de "IP bloqueado" também nos
//! arquivos. O caminho: a aba abre uma página do host do PDF ([`pagina_de_entrada`]), o que resolve o desafio e
//! deixa os cookies dele; depois um `fetch()` de dentro da página, na mesma origem, traz o arquivo, que volta em
//! base64 pelo `evaluate`. Uma navegação por host e um download por PDF, 1 s entre os downloads.

use std::path::Path;
use std::sync::Arc;
use std::time::Duration;

use anyhow::{Context, Result, anyhow, bail};
use base64::Engine;
use serde_json::Value;

use crate::rj;

/// A amostra do estudo (§5): uma consulta de cada situação.
pub const AMOSTRA_PDFS: &[&str] = &[
    // 010/20: a mais antiga do recorte, processo E-04.
    "https://portal.fazenda.rj.gov.br/consulta-tributaria/wp-content/uploads/sites/45/2023/10/c010-E-04-005394-17.pdf",
    // 030/22: meio do recorte.
    "https://portal.fazenda.rj.gov.br/consulta-tributaria/wp-content/uploads/sites/45/2023/10/c030-22-SEI-040079-004380-2021.pdf",
    // 050/24: nome com sufixo "-2".
    "https://portal.fazenda.rj.gov.br/consulta-tributaria/wp-content/uploads/sites/45/2024/07/C050-24-SEI-040006-012361-24-2.pdf",
    // 077/24: com o aviso de revisão (ADI 7.476) no lugar do assunto.
    "https://portal.fazenda.rj.gov.br/consulta-tributaria/wp-content/uploads/sites/45/2024/10/C077-24-SEI-040006-024502-2024.pdf",
    // 052/25: no outro host.
    "https://legislacao.fazenda.rj.gov.br/wp-content/uploads/052.pdf",
    // 01/26: a mais nova; o índice a linka por http.
    "http://portal.fazenda.rj.gov.br/consulta-tributaria/wp-content/uploads/sites/45/2026/03/01_2026.pdf",
];

/// O índice das consultas: a página que linka os PDFs do portal. A raiz `https://portal.fazenda.rj.gov.br/`
/// redireciona para `www.fazenda.rj.gov.br/portal-fazenda/`, outra origem, e de lá o `fetch()` é barrado pelo CORS
/// ("Failed to fetch"); o índice fica no host.
pub(crate) const INDICE: &str =
    "https://portal.fazenda.rj.gov.br/consulta-tributaria/consultas-realizadas/";

/// O maior PDF que se aceita pelo GET simples. O maior da amostra tem 3,2 MB (a 01/26).
const LIMITE_PDF: u64 = 32 << 20;

/// A aba do Chromium que baixa os PDFs. Entra uma vez em cada host, pela página de entrada dele, e baixa pelo
/// `fetch()` de dentro da página. O `Browser` fecha o processo no drop, inclusive no caminho de erro.
pub(crate) struct Aba {
    _browser: headless_chrome::Browser,
    tab: Arc<headless_chrome::Tab>,
    /// A origem da página aberta: os PDFs dela saem sem nova navegação.
    origem: Option<String>,
}

impl Aba {
    pub(crate) fn abrir() -> Result<Self> {
        let browser = rj::abrir_chromium()?;
        let tab = browser.new_tab()?;
        // Um PDF grande demora mais que os 20 s padrão de uma chamada ao Chromium.
        tab.set_default_timeout(Duration::from_secs(120));
        Ok(Self {
            _browser: browser,
            tab,
            origem: None,
        })
    }

    /// Abre `pagina`, o que resolve o desafio do host dela, e devolve o HTML. Os PDFs da mesma origem saem dela.
    pub(crate) fn entrar(&mut self, pagina: &str) -> Result<String> {
        let html = rj::navegar(&self.tab, pagina).with_context(|| format!("abrir {pagina}"))?;
        mesma_origem(pagina, &self.tab.get_url())?;
        self.origem = Some(raiz(pagina)?);
        Ok(html)
    }

    /// Um PDF. Se a aba está em outra origem, entra antes pela [`pagina_de_entrada`] do host dele.
    pub(crate) fn pdf(&mut self, url: &str) -> Result<Vec<u8>> {
        let url = https_no_portal(url);
        if self.origem.as_deref() != Some(raiz(&url)?.as_str()) {
            let pagina = pagina_de_entrada(&url)?;
            self.entrar(&pagina)?;
            println!("RJ: {pagina} aberta (desafio resolvido)");
            std::thread::sleep(rj::CORTESIA);
        }
        baixar(&self.tab, &url)
    }
}

/// Um PDF pelo GET simples: o caminho de quando o portal volta a servir sem o desafio (o critério de saída da
/// D-RJ-WAF). Passa pela mesma [`conferir`] do Chromium.
pub(crate) fn por_get(agent: &ureq::Agent, url: &str) -> Result<Vec<u8>> {
    let url = https_no_portal(url);
    let mut r = agent
        .get(&url)
        .call()
        .with_context(|| format!("GET {url}"))?;
    let status = u64::from(r.status().as_u16());
    let ct = r
        .headers()
        .get("content-type")
        .and_then(|v| v.to_str().ok())
        .unwrap_or_default()
        .to_string();
    let bytes = r
        .body_mut()
        .with_config()
        .limit(LIMITE_PDF)
        .read_to_vec()
        .with_context(|| format!("ler {url}"))?;
    conferir(status, &ct, &bytes)?;
    Ok(bytes)
}

/// Baixa cada PDF pelo Chromium e grava em `<data_dir>/cache/sonda-pdf/<arquivo>`.
pub fn sondar(data_dir: &str, urls: &[&str]) -> Result<()> {
    let dir = Path::new(data_dir).join("cache/sonda-pdf");
    std::fs::create_dir_all(&dir).with_context(|| format!("criar {}", dir.display()))?;
    let mut aba = Aba::abrir()?;
    let mut falhas = 0;
    for (i, url) in urls.iter().enumerate() {
        if i > 0 {
            std::thread::sleep(rj::CORTESIA);
        }
        let resultado = (|| -> Result<(String, usize)> {
            let bytes = aba.pdf(url)?;
            let nome = nome_do_arquivo(&https_no_portal(url))?;
            std::fs::write(dir.join(&nome), &bytes).with_context(|| format!("gravar {nome}"))?;
            Ok((nome, bytes.len()))
        })();
        match resultado {
            Ok((nome, n)) => println!("RJ sonda-pdf: ✅ {url} — {n} B → {nome}"),
            Err(e) => {
                falhas += 1;
                eprintln!("RJ sonda-pdf: ❌ {url} — {e:#}");
            }
        }
    }
    println!(
        "RJ sonda-pdf: {} de {} PDFs gravados em {}",
        urls.len() - falhas,
        urls.len(),
        dir.display()
    );
    if falhas > 0 {
        bail!("{falhas} PDF(s) da sonda não vieram");
    }
    Ok(())
}

/// O `fetch()` de dentro da página: status, content-type e o corpo em base64, num JSON.
const FETCH_JS: &str = r#"(async (url) => {
  const r = await fetch(url, { credentials: "include" });
  const ct = r.headers.get("content-type") || "";
  const b = new Uint8Array(await r.arrayBuffer());
  let s = "";
  for (let i = 0; i < b.length; i += 0x8000) s += String.fromCharCode.apply(null, b.subarray(i, i + 0x8000));
  return JSON.stringify({ status: r.status, ct: ct, b64: btoa(s) });
})"#;

/// Um PDF pela aba já aberta na origem dele. O que não for PDF é erro, com o nome do que veio.
fn baixar(tab: &headless_chrome::Tab, url: &str) -> Result<Vec<u8>> {
    let js = format!("{FETCH_JS}({})", serde_json::to_string(url)?);
    let r = tab.evaluate(&js, true)?;
    let json = match r.value {
        Some(Value::String(s)) => s,
        _ => bail!(
            "o fetch() falhou na página: {}",
            r.description.unwrap_or_else(|| "(sem descrição)".into())
        ),
    };
    let (status, ct, bytes) = decodificar(&json)?;
    conferir(status, &ct, &bytes)?;
    Ok(bytes)
}

/// O JSON do [`FETCH_JS`] → `(status, content-type, bytes)`.
fn decodificar(json: &str) -> Result<(u64, String, Vec<u8>)> {
    let v: Value = serde_json::from_str(json).context("resposta do fetch() não é JSON")?;
    let status = v["status"].as_u64().ok_or_else(|| anyhow!("sem status"))?;
    let ct = v["ct"].as_str().unwrap_or_default().to_string();
    let b64 = v["b64"].as_str().ok_or_else(|| anyhow!("sem corpo"))?;
    let bytes = base64::engine::general_purpose::STANDARD
        .decode(b64)
        .context("corpo em base64 inválido")?;
    Ok((status, ct, bytes))
}

/// Só passa PDF de verdade: status 200 e a assinatura `%PDF-`. A página de bloqueio vem com 200 e `text/html`,
/// então o status sozinho não basta.
fn conferir(status: u64, ct: &str, bytes: &[u8]) -> Result<()> {
    if bytes.starts_with(b"%PDF-") && status == 200 {
        return Ok(());
    }
    let texto = String::from_utf8_lossy(&bytes[..bytes.len().min(4096)]);
    let o_que = match rj::classificar(&texto) {
        rj::Resposta::Bloqueio => "a página de \"IP bloqueado\"",
        rj::Resposta::Desafio => "o desafio JavaScript",
        rj::Resposta::Pagina => "outra coisa",
    };
    bail!(
        "não veio PDF: status {status}, {ct:?}, {} B — {o_que}",
        bytes.len()
    )
}

/// Os links `http` do portal passam a `https`: a aba está na raiz `https`, e o `fetch()` de uma página `https`
/// para `http` é barrado como conteúdo misto. Outro host fica como está.
pub(crate) fn https_no_portal(url: &str) -> String {
    match url.strip_prefix("http://") {
        Some(resto) if host(resto).ends_with("fazenda.rj.gov.br") => format!("https://{resto}"),
        _ => url.to_string(),
    }
}

/// A página que a aba abre para resolver o desafio do host do PDF: o [`INDICE`] no host dele, a raiz nos outros.
fn pagina_de_entrada(url: &str) -> Result<String> {
    let origem = raiz(url)?;
    Ok(if origem == raiz(INDICE)? {
        INDICE.to_string()
    } else {
        origem
    })
}

/// A aba tem de ter ficado na origem do PDF: um redirecionamento para outro host faria o `fetch()` esbarrar no
/// CORS, e o erro do Chromium ("Failed to fetch") não diz por quê.
fn mesma_origem(pdf: &str, aba: &str) -> Result<()> {
    if raiz(pdf)? != raiz(aba)? {
        bail!(
            "a aba foi parar em {aba}, outra origem que a do PDF: o fetch() seria barrado pelo CORS"
        );
    }
    Ok(())
}

/// `esquema://host/` do link: a origem dele.
pub(crate) fn raiz(url: &str) -> Result<String> {
    let (esquema, resto) = url
        .split_once("://")
        .ok_or_else(|| anyhow!("link sem esquema: {url}"))?;
    let h = host(resto);
    if h.is_empty() {
        bail!("link sem host: {url}");
    }
    Ok(format!("{esquema}://{h}/"))
}

fn host(resto: &str) -> &str {
    resto.split(['/', '?', '#']).next().unwrap_or_default()
}

/// O último segmento do caminho, sem a query: é o nome do arquivo no portal.
fn nome_do_arquivo(url: &str) -> Result<String> {
    let caminho = url.split(['?', '#']).next().unwrap_or_default();
    let nome = caminho.rsplit('/').next().unwrap_or_default();
    if nome.is_empty() || nome.contains("..") {
        bail!("link sem nome de arquivo: {url}");
    }
    Ok(nome.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn erro<T>(r: Result<T>) -> String {
        match r {
            Ok(_) => panic!("esperava Err"),
            Err(e) => format!("{e:#}"),
        }
    }

    const BLOQUEIO: &str = include_str!("../tests/fixtures/rj-bloqueio.html");

    #[test]
    fn http_do_portal_vira_https_e_outro_host_nao() {
        assert_eq!(
            https_no_portal("http://portal.fazenda.rj.gov.br/a/01_2026.pdf"),
            "https://portal.fazenda.rj.gov.br/a/01_2026.pdf"
        );
        assert_eq!(
            https_no_portal("https://legislacao.fazenda.rj.gov.br/x.pdf"),
            "https://legislacao.fazenda.rj.gov.br/x.pdf"
        );
        assert_eq!(
            https_no_portal("http://127.0.0.1:8765/x.pdf"),
            "http://127.0.0.1:8765/x.pdf"
        );
        // O nome do host decide, não um pedaço do caminho.
        assert_eq!(
            https_no_portal("http://exemplo.org/fazenda.rj.gov.br/x.pdf"),
            "http://exemplo.org/fazenda.rj.gov.br/x.pdf"
        );
    }

    #[test]
    fn raiz_e_o_host_com_o_esquema() {
        assert_eq!(
            raiz("https://legislacao.fazenda.rj.gov.br/wp-content/uploads/052.pdf").unwrap(),
            "https://legislacao.fazenda.rj.gov.br/"
        );
        assert_eq!(
            raiz("http://127.0.0.1:8765/a.pdf?x=1").unwrap(),
            "http://127.0.0.1:8765/"
        );
        // A query sem barra antes ainda não é host.
        assert_eq!(
            raiz("http://127.0.0.1:8765?x=1").unwrap(),
            "http://127.0.0.1:8765/"
        );
        assert!(erro(raiz("portal.fazenda.rj.gov.br/a.pdf")).contains("sem esquema"));
        assert!(erro(raiz("https:///a.pdf")).contains("sem host"));
    }

    #[test]
    fn o_portal_entra_pelo_indice_e_os_outros_pela_raiz() {
        assert_eq!(pagina_de_entrada(AMOSTRA_PDFS[0]).unwrap(), INDICE);
        assert_eq!(
            pagina_de_entrada(&https_no_portal(AMOSTRA_PDFS[5])).unwrap(),
            INDICE
        );
        assert_eq!(
            pagina_de_entrada(AMOSTRA_PDFS[4]).unwrap(),
            "https://legislacao.fazenda.rj.gov.br/"
        );
        assert_eq!(
            pagina_de_entrada("http://127.0.0.1:8765/a.pdf").unwrap(),
            "http://127.0.0.1:8765/"
        );
    }

    #[test]
    fn a_aba_tem_de_ficar_na_origem_do_pdf() {
        assert!(mesma_origem(AMOSTRA_PDFS[0], INDICE).is_ok());
        // O que a raiz do portal fez em 11/12: redirecionou para o www.
        let e = erro(mesma_origem(
            AMOSTRA_PDFS[0],
            "https://www.fazenda.rj.gov.br/portal-fazenda/",
        ));
        assert!(e.contains("outra origem"), "{e}");
        // O esquema também conta: http e https são origens diferentes.
        assert!(erro(mesma_origem(AMOSTRA_PDFS[5], INDICE)).contains("CORS"));
    }

    #[test]
    fn nome_do_arquivo_sem_query() {
        assert_eq!(
            nome_do_arquivo("https://h/x/c005-23%20SEI.pdf?lve").unwrap(),
            "c005-23%20SEI.pdf"
        );
        assert!(erro(nome_do_arquivo("https://h/x/")).contains("sem nome"));
        assert!(erro(nome_do_arquivo("https://h/x/..")).contains("sem nome"));
    }

    #[test]
    fn decodifica_o_json_do_fetch() {
        let json = r#"{"status":200,"ct":"application/pdf","b64":"JVBERi0xLjQK"}"#;
        let (status, ct, bytes) = decodificar(json).unwrap();
        assert_eq!((status, ct.as_str()), (200, "application/pdf"));
        assert_eq!(bytes, b"%PDF-1.4\n");
        assert!(erro(decodificar(r#"{"status":200,"ct":"","b64":"%%"}"#)).contains("base64"));
        assert!(erro(decodificar(r#"{"ct":"","b64":""}"#)).contains("sem status"));
        assert!(erro(decodificar("nada")).contains("não é JSON"));
    }

    #[test]
    fn so_passa_pdf_com_200() {
        assert!(conferir(200, "application/pdf", b"%PDF-1.7 ...").is_ok());
        // O bloqueio vem com 200 e text/html: é a assinatura que decide.
        let e = erro(conferir(200, "text/html", BLOQUEIO.as_bytes()));
        assert!(e.contains("IP bloqueado"), "{e}");
        assert!(erro(conferir(404, "application/pdf", b"%PDF-1.7")).contains("status 404"));
        assert!(erro(conferir(200, "text/html", b"<html>oi</html>")).contains("outra coisa"));
    }
}
