//! biblioteca — a view `Forms/AllItems.aspx` de uma biblioteca de documentos do SharePoint 2013 do site, renderizada
//! no servidor (o `_api`, o `listdata.svc` e o `owssvr.dll` dão 403). A página traz 30 linhas e o link da seguinte
//! (`?Paged=TRUE&…&PageFirstRow=31&…`). Ordenada por "Modificado", da mais recente para a mais antiga, a 1ª página
//! dá as novidades, e o link da página seguinte leva a ordem junto (`docs/ESTUDO-PE-Consultas-Acordaos.md` §3).

use std::sync::LazyLock;

use anyhow::{Result, bail};
use regex::Regex;
use scraper::{ElementRef, Html, Selector};

use crate::rede::{Rede, codificar};

pub const HOST: &str = "https://www.sefaz.pe.gov.br";
/// Uma biblioteca de 5 mil arquivos tem 167 páginas.
const MAX_PAGINAS: usize = 1000;

/// Uma linha da view.
#[derive(Debug, Clone, PartialEq)]
pub struct Linha {
    /// O link do arquivo, em percent-encoding.
    pub url: String,
    /// O nome do arquivo, como a view mostra no link (`ACÓRDÃO 1ª TJ Nº 0001_2025(08).pdf`).
    pub nome: String,
    /// "Modificado", como `AAAA-MM-DD HH:MM`.
    pub modificado: String,
    /// A coluna de agrupamento: "Turma 1/2025" ("Turma/Ano"), "2026" ("Ano"), "Pleno/2020" ou "1ª Inst.2020"
    /// ("Instância/Ano").
    pub grupo: String,
}

/// Uma página da view.
#[derive(Debug, PartialEq)]
pub struct Pagina {
    pub linhas: Vec<Linha>,
    /// A URL da página seguinte, ou `None` na última.
    pub proxima: Option<String>,
}

/// As colunas de agrupamento, na ordem de preferência: a biblioteca de 2015–2020 tem "Ano" (vazia) e "Instância/Ano".
const GRUPOS: [&str; 3] = ["Instância/Ano", "Turma/Ano", "Ano"];

static CABECALHO: LazyLock<Selector> =
    LazyLock::new(|| Selector::parse("table.ms-listviewtable tr.ms-viewheadertr > th").unwrap());
static NOME_COLUNA: LazyLock<Selector> =
    LazyLock::new(|| Selector::parse("div[displayname]").unwrap());
static LINHA: LazyLock<Selector> =
    LazyLock::new(|| Selector::parse("table.ms-listviewtable tr[iid]").unwrap());
static LINK_ARQUIVO: LazyLock<Selector> =
    LazyLock::new(|| Selector::parse("div[field=LinkFilename] a[href]").unwrap());
static PAGINACAO: LazyLock<Selector> = LazyLock::new(|| Selector::parse("a[onclick]").unwrap());
static REFRESH: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r#"RefreshPageTo\(event,\s*"([^"]*\?Paged=TRUE[^"]*)""#).unwrap());
static PRIMEIRA_LINHA: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"PageFirstRow=(\d+)").unwrap());
static DATA: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^(\d{2})/(\d{2})/(\d{4}) (\d{2}):(\d{2})$").unwrap());

/// As linhas e o link da página seguinte. Erro se a página não tem a tabela da view, se falta a coluna "Modificado"
/// ou a de agrupamento, ou se uma data sai do formato `dd/mm/aaaa hh:mm`.
pub fn ler_pagina(html: &str) -> Result<Pagina> {
    let doc = Html::parse_document(html);
    let colunas: Vec<String> = doc
        .select(&CABECALHO)
        .map(|th| {
            th.select(&NOME_COLUNA)
                .next()
                .and_then(|d| d.value().attr("displayname"))
                .unwrap_or_default()
                .to_string()
        })
        .collect();
    if colunas.is_empty() {
        bail!("a página não tem a tabela da view (ms-listviewtable)");
    }
    let indice = |nome: &str| colunas.iter().position(|c| c == nome);
    let Some(i_mod) = indice("Modificado") else {
        bail!("a view não tem a coluna \"Modificado\": {colunas:?}");
    };
    let Some(i_grupo) = GRUPOS.iter().find_map(|g| indice(g)) else {
        bail!("a view não tem a coluna de ano: {colunas:?}");
    };

    let mut linhas = Vec::new();
    for tr in doc.select(&LINHA) {
        let tds: Vec<ElementRef> = tr
            .children()
            .filter_map(ElementRef::wrap)
            .filter(|e| e.value().name() == "td")
            .collect();
        let Some(href) = tr
            .select(&LINK_ARQUIVO)
            .next()
            .and_then(|a| a.value().attr("href"))
        else {
            continue;
        };
        let texto = |i: usize| {
            tds.get(i)
                .map(|td| td.text().collect::<String>().trim().to_string())
                .unwrap_or_default()
        };
        let bruto = texto(i_mod);
        let Some(d) = DATA.captures(&bruto) else {
            bail!("{href}: \"Modificado\" fora do formato dd/mm/aaaa hh:mm: {bruto:?}");
        };
        let absoluto = if href.starts_with('/') {
            format!("{HOST}{href}")
        } else {
            href.to_string()
        };
        linhas.push(Linha {
            url: codificar(&absoluto),
            nome: href.rsplit('/').next().unwrap_or_default().to_string(),
            modificado: format!("{}-{}-{} {}:{}", &d[3], &d[2], &d[1], &d[4], &d[5]),
            grupo: texto(i_grupo),
        });
    }

    // A página seguinte: o link de paginação para a frente (sem `PagedPrev`) que começa mais adiante.
    let proxima = doc
        .select(&PAGINACAO)
        .filter_map(|a| REFRESH.captures(a.value().attr("onclick")?))
        .map(|c| c[1].to_string())
        .filter(|u| !u.contains("PagedPrev=TRUE"))
        .max_by_key(|u| {
            PRIMEIRA_LINHA
                .captures(u)
                .and_then(|c| c[1].parse::<u32>().ok())
                .unwrap_or(0)
        })
        .map(|u| format!("{HOST}{}", codificar(&u.replace("&&", "&"))));
    Ok(Pagina { linhas, proxima })
}

/// As linhas da biblioteca, da modificação mais recente para a mais antiga, e as páginas lidas. Com `corte`, para na
/// página cuja última linha é mais antiga que ele: as outras já foram lidas numa rodada anterior.
pub fn percorrer(rede: &Rede, caminho: &str, corte: Option<&str>) -> Result<(Vec<Linha>, usize)> {
    let mut url = Some(format!(
        "{HOST}{}/Forms/AllItems.aspx?SortField=Modified&SortDir=Desc",
        codificar(caminho)
    ));
    let mut linhas = Vec::new();
    let mut paginas = 0;
    while let Some(u) = url {
        if paginas == MAX_PAGINAS {
            bail!("{caminho}: a view passou de {MAX_PAGINAS} páginas");
        }
        let p = ler_pagina(&rede.get_texto(&u)?).map_err(|e| e.context(u.clone()))?;
        paginas += 1;
        let parar =
            corte.is_some_and(|c| p.linhas.last().is_some_and(|l| l.modificado.as_str() < c));
        linhas.extend(p.linhas);
        url = if parar { None } else { p.proxima };
    }
    Ok((linhas, paginas))
}

#[cfg(test)]
mod tests {
    use super::*;

    const VIEW: &str = include_str!("../tests/fixtures/pe-tate-view.html");

    #[test]
    fn a_view_da_as_linhas_e_a_pagina_seguinte_com_a_ordem() {
        let p = ler_pagina(VIEW).unwrap();
        assert_eq!(
            p.linhas,
            [
                Linha {
                    url: "https://www.sefaz.pe.gov.br/Servicos/TATE/Acordo%20Inteiro%20Teor/AC%C3%93RD%C3%83O%20PLENO%20N%C2%BA%200012_2020%2802%29.pdf".into(),
                    nome: "ACÓRDÃO PLENO Nº 0012_2020(02).pdf".into(),
                    modificado: "2023-02-15 11:40".into(),
                    grupo: "Pleno/2020".into(),
                },
                Linha {
                    url: "https://www.sefaz.pe.gov.br/Servicos/TATE/Acordo%20Inteiro%20Teor/Decis%C3%A3o%20JT%20n%C2%BA0627_2020%2815%29.pdf".into(),
                    nome: "Decisão JT nº0627_2020(15).pdf".into(),
                    modificado: "2021-04-29 15:33".into(),
                    grupo: "1ª Inst.2020".into(),
                },
            ]
        );
        assert_eq!(
            p.proxima.as_deref(),
            Some(
                "https://www.sefaz.pe.gov.br/Servicos/TATE/Acordo%20Inteiro%20Teor/Forms/AllItems.aspx?Paged=TRUE&p_SortBehavior=0&p_Modified=20210417%2013%3a23%3a25&p_FileLeafRef=Decis%c3%a3o%20JT%20n%c2%ba0146%5f2021%2816%29%2epdf&p_ID=5653&SortField=Modified&SortDir=Desc&PageFirstRow=31&SortField=Modified&SortDir=Desc&View=%7B35CECC67-C38A-4E52-B1B1-EE18691B3718%7D"
            )
        );
    }

    #[test]
    fn a_ultima_pagina_nao_tem_seguinte_e_a_data_torta_e_erro() {
        let sem_seguinte = VIEW.replace("PageFirstRow=31", "PageFirstRow=1&amp;PagedPrev=TRUE");
        assert_eq!(ler_pagina(&sem_seguinte).unwrap().proxima, None);
        assert!(ler_pagina(&VIEW.replace("15/02/2023 11:40", "Há 2 horas")).is_err());
        assert!(ler_pagina("<html><body>Erro</body></html>").is_err());
    }
}
