//! folio — o visualizador de infobases Folio LivePublish da SEFA-PR,
//! `www.legislacaotributaria.pr.gov.br/sefacre/lpext.dll` (templates da Loggos, 2005). É para onde
//! apontam os "Acesse aqui" de consultas e de acórdãos do portal. Estudo:
//! `docs/ESTUDO-PR-Consultas-Folio.md` §2.
//!
//! - **Sumário** (`?f=templates&fn=tools-contents.htm&cp=<nó>&2.0`): 20 filhos por página, a seguinte
//!   em `next_toc_page_url`. O `start` dela é **inclusivo** (o último item de uma página abre a
//!   seguinte), daí o dedup por caminho. Pedir o sumário de uma FOLHA devolve a lista do pai: só se
//!   desce em nó expansível.
//! - **Documento** (`/sefacre/lpext.dll/<nó>?fn=document-frame.htm&f=templates&2.0`): ~7 KB de
//!   JavaScript do visualizador. O texto vem depois do `<hr>` que segue a trilha; depois dele só há
//!   o formulário oculto do contador de ocorrências.
//! - **Windows-1252** sem `charset` no cabeçalho (o `\x96` é o travessão): lido em bytes e decodificado
//!   aqui. O `get_string` do kit exige UTF-8.
//!
//! ACESSO: UA AuliBot, cortesia de 1 s **só depois de ir à rede**, cache por URL. O sumário do que pode
//! ganhar itens novos vem sempre da rede (`vivo`): a lição do SC #248 e do SP/PR #251 é que listagem
//! cache-first esconde o que é novo.

use std::collections::HashSet;
use std::sync::LazyLock;
use std::thread::sleep;
use std::time::Duration;

use anyhow::{Result, anyhow, bail};
use regex::Regex;

use auli_scraper_kit::html::{Opcoes, html_para_texto};

use crate::pareceres::COURTESY;

pub const BASE: &str = "https://www.legislacaotributaria.pr.gov.br";
const DATA_DIR: &str = "../data/pr/raw";
const CACHE_KIND: &str = "folio";
const TENTATIVAS: u32 = 3;

/// Um item do sumário.
#[derive(Debug, Clone, PartialEq)]
pub struct No {
    /// O nó para pedir o sumário dos filhos (`ACORDAOS_PESQ/53040`). `None` = folha.
    pub cp: Option<String>,
    /// O caminho do documento (`/sefacre/lpext.dll/…?fn=document-frame.htm&f=templates&2.0`).
    pub doc: Option<String>,
    /// O rótulo, decodificado e de uma linha.
    pub rotulo: String,
}

/// O que a coleta precisa do Folio. O [`Folio`] vai à rede; os testes servem HTML fixo.
pub trait Fonte {
    /// Os filhos de `cp`, com as páginas do sumário juntadas. `vivo`: ignora o cache.
    fn filhos(&self, cp: &str, vivo: bool) -> Result<Vec<No>>;
    /// O texto do documento em `doc` (caminho de [`No::doc`]).
    fn texto(&self, doc: &str) -> Result<String>;
}

/// O Folio de verdade.
pub struct Folio {
    agent: ureq::Agent,
    use_cache: bool,
}

impl Folio {
    pub fn new(agent: ureq::Agent, use_cache: bool) -> Self {
        Self { agent, use_cache }
    }

    /// Cache por URL, com a convenção da frota: `--usecache` nunca vai à rede.
    fn baixar(&self, url: &str, vivo: bool) -> Result<String> {
        if !vivo || self.use_cache {
            if let Some(html) = auli_scraper_kit::cache::read(DATA_DIR, CACHE_KIND, url) {
                return Ok(html);
            }
            if self.use_cache {
                bail!("cache miss (modo --usecache, sem rede): {url}");
            }
        }
        let html = get_cp1252(&self.agent, url)?;
        auli_scraper_kit::cache::write(DATA_DIR, CACHE_KIND, url, &html);
        sleep(COURTESY);
        Ok(html)
    }

    /// O HTML inteiro do documento em `doc` (caminho de [`No::doc`]), do cache ou da rede. Para quem
    /// precisa da estrutura que o [`Fonte::texto`] apaga, como as linhas em branco.
    pub fn html(&self, doc: &str) -> Result<String> {
        self.baixar(&url(doc), false)
    }
}

impl Fonte for Folio {
    fn filhos(&self, cp: &str, vivo: bool) -> Result<Vec<No>> {
        juntar_paginas(&url_sumario(cp), |url| self.baixar(url, vivo))
    }

    fn texto(&self, doc: &str) -> Result<String> {
        ler_documento(&self.html(doc)?)
    }
}

/// A URL absoluta de um caminho do Folio — o `link` do documento.
pub fn url(caminho: &str) -> String {
    format!("{BASE}{caminho}")
}

fn url_sumario(cp: &str) -> String {
    url(&format!(
        "/sefacre/lpext.dll?f=templates&fn=tools-contents.htm&cp={cp}&2.0"
    ))
}

/// GET em bytes, decodificado como Windows-1252, com retry.
fn get_cp1252(agent: &ureq::Agent, url: &str) -> Result<String> {
    println!("Fetching: {url}");
    let mut ultimo = anyhow!("sem tentativa");
    for tentativa in 1..=TENTATIVAS {
        match agent
            .get(url)
            .call()
            .and_then(|mut r| r.body_mut().read_to_vec())
        {
            Ok(b) if !b.is_empty() => return Ok(decodificar(&b)),
            Ok(_) => ultimo = anyhow!("resposta vazia"),
            Err(e) => ultimo = anyhow!(e),
        }
        if tentativa < TENTATIVAS {
            eprintln!("⚠️  Folio: tentativa {tentativa} falhou ({ultimo}); retentando…");
            sleep(Duration::from_secs(2 * u64::from(tentativa)));
        }
    }
    Err(anyhow!("falha ao buscar {url}: {ultimo}"))
}

fn decodificar(bytes: &[u8]) -> String {
    encoding_rs::WINDOWS_1252.decode(bytes).0.into_owned()
}

static RE_LINHA: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?s)<TR NOWRAP>\s*<TD NOWRAP>(.*?)</TD>").unwrap());
static RE_EXPANDE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r#"cp=([^&"]+)&2\.0" TARGET="_self""#).unwrap());
static RE_DOC: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?s)HREF="(/sefacre/lpext\.dll/[^"]+)" TARGET="doc">(.*?)</A>"#).unwrap()
});
static RE_PROXIMA: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"var next_toc_page_url = '([^']*)'").unwrap());

/// Uma página do sumário: os itens e a URL da página seguinte. A tabela antes do 1º `<hr>` é o
/// caminho até o nó, não os filhos. Numa linha, a folha tem duas âncoras para o documento, o ícone e
/// o rótulo, nessa ordem (14.541 de 14.541 linhas medidas); o rótulo é a última.
fn ler_sumario(html: &str) -> (Vec<No>, Option<String>) {
    let corpo = html.split_once("<hr>").map_or(html, |(_, d)| d);
    let itens = RE_LINHA
        .captures_iter(corpo)
        .map(|linha| {
            let cel = &linha[1];
            let doc = RE_DOC.captures_iter(cel).last();
            No {
                cp: RE_EXPANDE.captures(cel).map(|c| c[1].to_string()),
                doc: doc.as_ref().map(|c| c[1].to_string()),
                rotulo: doc
                    .map(|c| html_para_texto(&c[2], Opcoes::default()).replace('\n', " "))
                    .unwrap_or_default(),
            }
        })
        .collect();
    let proxima = RE_PROXIMA
        .captures(corpo)
        .map(|c| c[1].to_string())
        .filter(|u| !u.is_empty());
    (itens, proxima)
}

/// Segue a paginação do sumário a partir de `primeira` e junta as páginas, sem repetir o item que
/// abre cada página (o `start` é inclusivo).
fn juntar_paginas(
    primeira: &str,
    mut baixar: impl FnMut(&str) -> Result<String>,
) -> Result<Vec<No>> {
    let mut itens: Vec<No> = Vec::new();
    let mut vistos: HashSet<String> = HashSet::new();
    let mut pagina = Some(primeira.to_string());
    while let Some(u) = pagina.take() {
        let (novos, proxima) = ler_sumario(&baixar(&u)?);
        for no in novos {
            let chave = no.doc.clone().or_else(|| no.cp.clone()).unwrap_or_default();
            if vistos.insert(chave) {
                itens.push(no);
            }
        }
        pagina = proxima.map(|p| url(&p));
    }
    Ok(itens)
}

/// O texto de um documento: o que vem depois da trilha (o `<hr>` após o `<body bgcolor>`).
fn ler_documento(html: &str) -> Result<String> {
    let corpo = html
        .find(r##"<body bgcolor="#ffffff">"##)
        .and_then(|i| html[i..].find("<hr>").map(|h| i + h + "<hr>".len()))
        .ok_or_else(|| anyhow!("documento do Folio sem a trilha (`<body bgcolor>` + `<hr>`)"))?;
    Ok(html_para_texto(&html[corpo..], Opcoes::default()))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Uma página de sumário como o Folio serve: o caminho até o nó, o `<hr>`, uma linha expansível,
    /// uma folha (ícone + rótulo) e o ponteiro para a página seguinte.
    fn pagina(itens: &[(&str, bool)], proxima: &str) -> String {
        let mut s = String::from(
            r#"<TABLE><TR NOWRAP><TD NOWRAP><A HREF="/sefacre/lpext.dll?f=templates&fn=tools-contents.htm&cp=/&2.0" TARGET="_self"><img src="x"></A><A HREF="/sefacre/lpext.dll/?fn=document-frame.htm&f=templates&2.0" TARGET="doc">SETOR CONSULTIVO</A></TD></TR></TABLE>
<hr>
<TABLE>"#,
        );
        for (id, expande) in itens {
            s.push_str("<TR NOWRAP>\n<TD NOWRAP>\n");
            if *expande {
                s.push_str(&format!(
                    r#"<A HREF="/sefacre/lpext.dll?f=templates&fn=tools-contents.htm&cp=CONSULTAS_PESQ/{id}&2.0" TARGET="_self"><img src="x"></A>"#
                ));
            } else {
                s.push_str(&format!(
                    r#"<A HREF="/sefacre/lpext.dll/CONSULTAS_PESQ/{id}?fn=document-frame.htm&f=templates&2.0" TARGET="doc"><img src="/sefacre/lpext.dll?f=images&fn=toc-leaf.gif&2.0"></A>"#
                ));
            }
            s.push_str(&format!(
                "\n<A HREF=\"/sefacre/lpext.dll/CONSULTAS_PESQ/{id}?fn=document-frame.htm&f=templates&2.0\" TARGET=\"doc\">CONSULTA N&ordm;: {id}, de 1&ordm; de dezembro de 2022</A>\n</TD>\n</TR>\n"
            ));
        }
        s.push_str(&format!(
            "</TABLE>\n<script>var next_toc_page_url = '{proxima}';</script>"
        ));
        s
    }

    #[test]
    fn o_sumario_le_no_documento_e_rotulo_e_ignora_o_caminho_ate_o_no() {
        let (itens, proxima) = ler_sumario(&pagina(&[("a1", true), ("b2", false)], ""));
        assert_eq!(
            itens.len(),
            2,
            "a linha do caminho (antes do <hr>) não é filho"
        );
        assert_eq!(itens[0].cp.as_deref(), Some("CONSULTAS_PESQ/a1"));
        assert_eq!(
            itens[0].doc.as_deref(),
            Some("/sefacre/lpext.dll/CONSULTAS_PESQ/a1?fn=document-frame.htm&f=templates&2.0")
        );
        assert_eq!(
            itens[0].rotulo,
            "CONSULTA Nº: a1, de 1º de dezembro de 2022"
        );
        assert_eq!(itens[1].cp, None, "folha não expande");
        assert_eq!(
            itens[1].rotulo,
            "CONSULTA Nº: b2, de 1º de dezembro de 2022"
        );
        assert_eq!(proxima, None);
    }

    #[test]
    fn a_paginacao_junta_as_paginas_sem_repetir_o_item_da_fronteira() {
        let p1 = pagina(
            &[("a1", true), ("a2", true)],
            "/sefacre/lpext.dll/CONSULTAS_PESQ?f=templates&fn=tools-contents.htm&start=a2&2.0",
        );
        // O `start` é inclusivo: a 2ª página abre com o último item da 1ª.
        let p2 = pagina(&[("a2", true), ("a3", false)], "");
        let mut pedidos = Vec::new();
        let itens = juntar_paginas("primeira", |u| {
            pedidos.push(u.to_string());
            Ok(if u == "primeira" {
                p1.clone()
            } else {
                p2.clone()
            })
        })
        .unwrap();
        let ids: Vec<&str> = itens.iter().map(|n| n.rotulo.as_str()).collect();
        assert_eq!(ids.len(), 3, "{ids:?}");
        assert!(ids[2].contains("a3"));
        assert_eq!(
            pedidos[1],
            format!(
                "{BASE}/sefacre/lpext.dll/CONSULTAS_PESQ?f=templates&fn=tools-contents.htm&start=a2&2.0"
            )
        );
    }

    #[test]
    fn o_documento_e_o_texto_depois_da_trilha() {
        let html = r##"<html><head><title>SEFA - CRE</title><body><script>function x(){ parent.frames['toc']; }</script>
<body bgcolor="#ffffff">
<font face="Arial" size="2" color="blue"><b> SETOR CONSULTIVO/ANO: 2022/CONSULTA Nº: 099/SÚMULA: ICMS. </b></font>
<hr>
<TABLE><TR><TD ROWSPAN=5 WIDTH=0><IMG SRC="/sefacre/lpext.dll/CONSULTAS_PESQ/bad6/c5c8/c5ca?f=images&fn=doc-tab.gif&up=1&2.0" BORDER=0></TD>
<TD><P ALIGN=JUSTIFY><FONT FACE='Courier New' SIZE=3>S&Uacute;MULA:&nbsp; &nbsp; ICMS. TRANSFER&Ecirc;NCIA. </FONT></TD></TR></TABLE>
<TABLE><TR><TD><P ALIGN=JUSTIFY><FONT FACE='Courier New' SIZE=3>A consulente informa que&nbsp; comercializa.</FONT></TD></TR></TABLE>
<FORM NAME="LPHitCountForm"><INPUT TYPE=HIDDEN NAME="LPHitCount" VALUE="0"></FORM>
</body></html>"##;
        assert_eq!(
            ler_documento(html).unwrap(),
            "SÚMULA: ICMS. TRANSFERÊNCIA.\nA consulente informa que comercializa."
        );
        assert!(ler_documento("<html><body>sem trilha</body></html>").is_err());
    }

    #[test]
    fn os_bytes_sao_windows_1252() {
        // `\x96` é o travessão do Windows-1252; em Latin-1 seria um caractere de controle.
        assert_eq!(
            decodificar(b"EPAF-0001/2023 \x96 1\xaa C\xe2mara"),
            "EPAF-0001/2023 – 1ª Câmara"
        );
    }
}
