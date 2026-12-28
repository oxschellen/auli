//! consultas — os pareceres da GETRI (Gerência de Tributação) da SEFIN-RO sobre a legislação. Estudo e decisões
//! D-ROCON-1..9: `docs/ESTUDO-RO-Consultas-Acordaos.md`.
//!
//! FONTE (D-ROCON-2, D-ROCON-3) — a API da busca de legislação (`legislacao.sefin.ro.gov.br`): a lista dos Pareceres, dos
//! Pareceres Normativos e das Informações Fiscais de 2020 em diante (19 em 25/12/2026), que vai à rede em toda rodada, e
//! o texto em HTML de cada um que ainda não está na árvore. Os PDFs do portal antigo não são usados nem linkados: mostram
//! os nomes que a API esconde com `***`.
//!
//! IDENTIDADE (D-ROCON-4) — (categoria, número, ano) do campo `identificador` ("PARECER 26/2024"), conferida com o número
//! do texto quando ele o traz. Títulos `Parecer GETRI nº 26/2024` e `Parecer Normativo GETRI nº 46/2026`.
//!
//! DOCUMENTO (D-ROCON-5..9) — `ementa` = o campo `titulo`; `## corpo` = uma linha com o número e a data, o "Assunto"
//! do cabeçalho quando há, e o texto da "EMENTA" ou do "RELATÓRIO" até o local e a data; saem o timbre e as assinaturas. A
//! data é a do fim do texto ou, sem ela, a do Diário Oficial. O 348/2020, que a API só tem na ementa, entra com um aviso.
//! O `## resumo` é a sinopse do `auli-collections ro sinopse`. O nome de pessoa que o texto traga vira "[NOME OMITIDO]"
//! ([`auli_scraper_kit::pessoais`]); o CPF e o CNPJ, `[CPF 1]` e `[CNPJ 1]` ([`Marcas`]).
//!
//! GUARDAS — param a rodada sem gravar nada: a lista com menos de [`MIN_PARECERES`] ou cortada, e o texto que não baixa.
//! O parecer que não se lê fica de fora, com o motivo na saída.

use std::path::Path;
use std::sync::LazyLock;
use std::thread::sleep;
use std::time::Duration;

use anyhow::{Context, Result, anyhow, bail};
use regex::Regex;
use serde::Deserialize;

use auli_contract::mddoc;
use auli_scraper_kit::docs::{DocParaEmitir, emitir_consultas, relatar};
use auli_scraper_kit::html::{Opcoes, html_para_texto};
use auli_scraper_kit::http::{GetOpts, get_string};
use auli_scraper_kit::pessoais::{Marcas, sem_dados_pessoais};
use auli_scraper_kit::{build_agent, cache};

use crate::acordaos::{data, mascarar};

const HOST: &str = "https://legislacao.sefin.ro.gov.br";
/// Pareceres (128), Pareceres Normativos (124) e Informações Fiscais (121), dos mais novos aos mais antigos. A busca exige
/// os anos um a um, e aceita os que ainda não chegaram.
const LISTA: &str = "https://legislacao.sefin.ro.gov.br/pesquisar_lei?page=1&leis=&q=&categories=128,124,121&year=2020,2021,2022,2023,2024,2025,2026,2027,2028,2029,2030,2031,2032,2033,2034,2035&status=&sort_by=2&por_pagina=100";
const DOCS_DIR: &str = "../data/ro/docs/consultas";
const CACHE: &str = "consultas";
/// Antes de cada pedido (D-FROTA-ROBOTS).
const CORTESIA: Duration = Duration::from_secs(1);
/// Guarda contra lista truncada: 19 em 25/12/2026.
const MIN_PARECERES: usize = 15;
/// O parecer que a API só tem na ementa (D-ROCON-8): 105 caracteres; o menor dos outros tem 5 mil.
const SO_EMENTA: &str = "Parecer GETRI nº 348/2020";

#[derive(Deserialize)]
struct Lista {
    pagina_info: PaginaInfo,
    resultados: Vec<Item>,
}

#[derive(Deserialize)]
struct PaginaInfo {
    total_count: usize,
}

#[derive(Deserialize)]
struct Item {
    lei: u32,
    identificador: String,
    titulo: Vec<String>,
    /// "2024-12-05T04:00:00Z": o Diário Oficial. O campo `publicacao` é o dia em que o texto entrou no sistema.
    publicacaodoe: Option<String>,
}

#[derive(Deserialize)]
struct Detalhe {
    lei: u32,
    texto_html: Option<String>,
}

/// Um parecer da lista.
#[derive(Debug, PartialEq)]
struct Identidade {
    normativo: bool,
    numero: u32,
    ano: u32,
}

impl Identidade {
    /// "PARECER 26/2024" e "PARECER NORMATIVO 46/2026".
    fn ler(identificador: &str) -> Option<Self> {
        static ID: LazyLock<Regex> =
            LazyLock::new(|| Regex::new(r"^PARECER( NORMATIVO)? 0*(\d{1,4})/(\d{4})$").unwrap());
        let c = ID.captures(identificador.trim())?;
        Some(Self {
            normativo: c.get(1).is_some(),
            numero: c[2].parse().ok()?,
            ano: c[3].parse().ok()?,
        })
    }

    fn titulo(&self) -> String {
        let normativo = if self.normativo { "Normativo " } else { "" };
        format!("Parecer {normativo}GETRI nº {}/{}", self.numero, self.ano)
    }
}

pub fn run(data_dir: &str, use_cache: bool) -> Result<()> {
    let agente =
        (!use_cache).then(|| build_agent(crate::ro::USER_AGENT, Some(Duration::from_secs(60))));
    let itens = ler_lista(&pagina(agente.as_ref(), data_dir, LISTA)?)?;
    println!(
        "📇 Busca de legislação da SEFIN-RO: {} pareceres.",
        itens.len()
    );

    let dir = Path::new(DOCS_DIR);
    std::fs::create_dir_all(dir).with_context(|| format!("criar {DOCS_DIR}"))?;
    let mut pulados = 0;
    let mut fora: Vec<(String, String)> = Vec::new();
    // (título, ementa, link, corpo)
    let mut lidos: Vec<(String, String, String, String)> = Vec::new();
    for item in &itens {
        let Some(id) = Identidade::ler(&item.identificador) else {
            fora.push((
                item.identificador.clone(),
                "identificador desconhecido".to_string(),
            ));
            continue;
        };
        let titulo = id.titulo();
        if dir.join(format!("{}.md", mddoc::slug(&titulo))).exists() {
            pulados += 1;
            continue;
        }
        let url = format!("{HOST}/pesquisar_detalhe_lei/{}", item.lei);
        let detalhe: Detalhe = serde_json::from_str(&pagina(agente.as_ref(), data_dir, &url)?)
            .with_context(|| format!("o texto do {titulo}: {url}"))?;
        if detalhe.lei != item.lei {
            bail!("{url} trouxe a lei {}", detalhe.lei);
        }
        match documento(&id, item, &detalhe.texto_html.unwrap_or_default()) {
            Ok((ementa, corpo)) => {
                lidos.push((titulo, ementa, format!("{HOST}/normas/{}", item.lei), corpo))
            }
            Err(e) => fora.push((titulo, format!("{e:#}"))),
        }
    }
    let docs: Vec<DocParaEmitir> = lidos
        .iter()
        .map(|(numero, assunto, link, corpo)| DocParaEmitir {
            numero,
            assunto,
            link,
            corpo,
        })
        .collect();
    let (criados, _) = emitir_consultas(dir, &docs)?;
    for (rotulo, motivo) in &fora {
        eprintln!("⤫  {rotulo}: {motivo}");
    }
    relatar(dir, criados, pulados);
    Ok(())
}

/// Uma resposta da API: sempre da rede (e gravada no cache) ou, no `--usecache`, do cache. Os pedidos são poucos, e o texto
/// que a API devolveu vazio numa rodada não pode valer para as outras.
fn pagina(agente: Option<&ureq::Agent>, data_dir: &str, url: &str) -> Result<String> {
    let Some(agente) = agente else {
        return cache::read(data_dir, CACHE, url)
            .ok_or_else(|| anyhow!("cache miss para {url} (modo --usecache, sem rede)"));
    };
    sleep(CORTESIA);
    let texto = get_string(
        agente,
        url,
        &GetOpts {
            log_prefix: "RO",
            ..Default::default()
        },
    )?;
    // Só o JSON vai para o cache: uma página de erro com 200 não.
    serde_json::from_str::<serde::de::IgnoredAny>(&texto)
        .with_context(|| format!("{url} não respondeu em JSON"))?;
    cache::write(data_dir, CACHE, url, &texto);
    Ok(texto)
}

fn ler_lista(json: &str) -> Result<Vec<Item>> {
    let lista: Lista = serde_json::from_str(json).context("a lista de pareceres da SEFIN-RO")?;
    let n = lista.resultados.len();
    if n < MIN_PARECERES || n != lista.pagina_info.total_count {
        bail!(
            "a lista de pareceres traz {n} de {} (mínimo {MIN_PARECERES}): veio cortada?",
            lista.pagina_info.total_count
        );
    }
    Ok(lista.resultados)
}

/// O texto sem o e-mail, o telefone nem o nome das pessoas que ele apresenta.
fn limpo(texto: &str) -> String {
    sem_dados_pessoais(&mascarar(texto), &[])
}

/// A ementa e o corpo de um parecer, com o CPF e o CNPJ marcados numa conta só.
fn documento(id: &Identidade, item: &Item, html: &str) -> Result<(String, String)> {
    let (mut ementa, mut corpo) = (limpo(&item.titulo.join(" ")), corpo(id, item, html)?);
    Marcas::default().fechar(&mut [&mut ementa, &mut corpo]);
    Ok((ementa, corpo))
}

/// O corpo de um parecer: a linha do número e da data, e o texto da "EMENTA" ou do "RELATÓRIO" até o local e a data.
fn corpo(id: &Identidade, item: &Item, html: &str) -> Result<String> {
    static INICIO: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"(?i)^\W*(?:\d\W*)?(?:EMENTA|RELAT[ÓO]RIO)\b").unwrap());
    static LOCAL: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^Porto Velho\b").unwrap());
    static ASSINATURA: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"^Documento assinado eletronicamente").unwrap());
    static NUMERO: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"(?i)^PARECER\s+N\D{1,4}0*(\d{1,4})/(\d{4})").unwrap());
    let texto = limpo(&html_para_texto(html, Opcoes::default()));
    let linhas: Vec<&str> = texto.lines().collect();
    let titulo = id.titulo();
    let do_diario = item.publicacaodoe.as_deref().and_then(|d| {
        let mut p = d.get(..10)?.split('-').map(|n| n.parse::<u32>().ok());
        Some((p.next()??, p.next()??, p.next()??))
    });
    let cabecalho = |d: Option<(u32, u32, u32)>, de_onde: &str| match d {
        Some((a, m, d)) => format!("{titulo}, {de_onde} {d:02}/{m:02}/{a}."),
        None => format!("{titulo}."),
    };
    let Some(inicio) = linhas.iter().position(|l| INICIO.is_match(l)) else {
        if titulo != SO_EMENTA {
            bail!("sem a EMENTA nem o RELATÓRIO");
        }
        return Ok(format!(
            "{}\n\n{}\n\nO texto deste parecer não está na busca de legislação da SEFIN-RO, que só traz a ementa.",
            cabecalho(do_diario, "publicado em"),
            limpo(&item.titulo.join(" "))
        ));
    };
    if let Some(c) = linhas[..inicio].iter().find_map(|l| NUMERO.captures(l))
        && (c[1].parse(), c[2].parse()) != (Ok(id.numero), Ok(id.ano))
    {
        bail!("o texto é o do parecer {}/{}", &c[1], &c[2]);
    }
    let fim = linhas
        .iter()
        .rposition(|l| LOCAL.is_match(l))
        .filter(|i| *i > inicio);
    let assinatura = linhas.iter().position(|l| ASSINATURA.is_match(l));
    let (fim, do_texto) = match fim {
        Some(i) => (i + 1, data(linhas[i])),
        None => (assinatura.unwrap_or(linhas.len()), None),
    };
    let mut out = vec![match do_texto {
        Some(d) => cabecalho(Some(d), "de"),
        None => cabecalho(do_diario, "publicado em"),
    }];
    // "Assunto: Consulta interna formulada por intermédio do Memorando nº …": em 3, é quem conta de onde veio a pergunta.
    out.extend(
        linhas[..inicio]
            .iter()
            .filter(|l| l.starts_with("Assunto:"))
            .map(|l| l.to_string()),
    );
    out.push(String::new());
    out.push(linhas[inicio..fim].join("\n"));
    Ok(out.join("\n"))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn item(identificador: &str) -> Item {
        Item {
            lei: 1,
            identificador: identificador.to_string(),
            titulo: vec!["ICMS. Crédito do ativo imobilizado.".to_string()],
            publicacaodoe: Some("2024-12-05T04:00:00Z".to_string()),
        }
    }

    // O `texto_html` da API, cortado, com o número, o memorando, as datas e os nomes fictícios.
    const HTML: &str = "<p>GOVERNO DO ESTADO DE RONDÔNIA</p><p>Secretaria de Estado de Finanças - SEFIN</p>\
        <p>Parecer nº 926/2024/SEFIN-GETRI</p>\
        <p>Assunto: Consulta interna formulada por intermédio do Memorando nº 900/2023/SEFIN-GEFIS (***)</p>\
        <p><b>EMENTA</b>: ICMS. ATIVO IMOBILIZADO.</p><p>1. RELATÓRIO</p><p>A consulente, CPF 111.444.777-35, pergunta ***.</p>\
        <p>É o parecer.</p><p>Porto Velho - RO, 12 de novembro de 2024.</p><p>Fulano de Tal</p>\
        <p>Auditor Fiscal de Tributos Estaduais</p>";

    fn ler(identificador: &str, html: &str) -> Result<String> {
        let id = Identidade::ler(identificador).unwrap();
        documento(&id, &item(identificador), html).map(|(_, corpo)| corpo)
    }

    #[test]
    fn a_identidade_e_o_titulo() {
        let t = |s: &str| Identidade::ler(s).map(|i| i.titulo());
        assert_eq!(t("PARECER 26/2024").unwrap(), "Parecer GETRI nº 26/2024");
        assert_eq!(
            t("PARECER NORMATIVO 046/2026").unwrap(),
            "Parecer Normativo GETRI nº 46/2026"
        );
        assert_eq!(t("INFORMAÇÃO FISCAL 1/2020"), None);
    }

    #[test]
    fn o_corpo_vai_da_ementa_a_data_com_o_assunto_do_cabecalho() {
        assert_eq!(
            ler("PARECER 926/2024", HTML).unwrap(),
            "Parecer GETRI nº 926/2024, de 12/11/2024.\n\
             Assunto: Consulta interna formulada por intermédio do Memorando nº 900/2023/SEFIN-GEFIS (***)\n\n\
             EMENTA: ICMS. ATIVO IMOBILIZADO.\n1. RELATÓRIO\nA consulente, CPF [CPF 1], pergunta ***.\nÉ o parecer.\n\
             Porto Velho - RO, 12 de novembro de 2024."
        );
    }

    #[test]
    fn a_ementa_e_o_corpo_tem_uma_conta_so() {
        let mut i = item("PARECER 926/2024");
        i.titulo = vec!["ICMS. Venda ao CNPJ 11.444.777/0001-61.".to_string()];
        let html = HTML.replace(
            "A consulente,",
            "A filial, CNPJ 11.222.333/0001-81, compra do CNPJ 11444777000161. A consulente,",
        );
        let id = Identidade::ler(&i.identificador).unwrap();
        let (ementa, corpo) = documento(&id, &i, &html).unwrap();
        assert_eq!(ementa, "ICMS. Venda ao CNPJ [CNPJ 1].");
        assert!(
            corpo.contains(
                "A filial, CNPJ [CNPJ 2], compra do CNPJ [CNPJ 1]. A consulente, CPF [CPF 1],"
            ),
            "{corpo}"
        );
    }

    #[test]
    fn sem_a_data_no_texto_vale_a_do_diario_e_a_assinatura_eletronica_sai() {
        let html = HTML.replace(
            "<p>Porto Velho - RO, 12 de novembro de 2024.</p>",
            "<p>Documento assinado eletronicamente por ***</p>",
        );
        let c = ler("PARECER 926/2024", &html).unwrap();
        assert!(c.starts_with("Parecer GETRI nº 926/2024, publicado em 05/12/2024."));
        assert!(c.ends_with("É o parecer."), "{c}");
    }

    #[test]
    fn o_texto_de_outro_parecer_e_o_sem_marcas_sao_erro() {
        let e = ler("PARECER 7/2024", &HTML.replace("Parecer nº", "PARECER Nº."));
        assert!(e.unwrap_err().to_string().contains("926/2024"));
        let longo = format!("<p>{}</p>", "texto ".repeat(300));
        assert!(ler("PARECER 7/2024", &longo).is_err());
        // Só o 348/2020 pode ter só a ementa: o texto que a API não devolveu não vira documento.
        assert!(ler("PARECER 7/2024", "").is_err());
    }

    #[test]
    fn o_nome_de_pessoa_some_do_corpo() {
        let html = HTML.replace(
            "A consulente,",
            "O Sr. Fulano Exemplo Modelo, sócio da consulente,",
        );
        let c = ler("PARECER 926/2024", &html).unwrap();
        assert!(
            c.contains("O Sr. [NOME OMITIDO], sócio da consulente, CPF [CPF 1],"),
            "{c}"
        );
    }

    #[test]
    fn o_parecer_que_so_tem_a_ementa_leva_o_aviso() {
        let c = ler("PARECER 348/2020", "<p>Crédito do ativo imobilizado.</p>").unwrap();
        assert!(c.contains(
            "ICMS. Crédito do ativo imobilizado.\n\nO texto deste parecer não está na busca"
        ));
    }

    #[test]
    fn a_lista_cortada_para() {
        let lista = |n: usize, total: usize| {
            let itens = vec![
                r#"{"lei":1,"identificador":"PARECER 1/2024","titulo":["ICMS"],"publicacaodoe":null}"#;
                n
            ];
            ler_lista(&format!(
                r#"{{"pagina_info":{{"total_count":{total}}},"resultados":[{}]}}"#,
                itens.join(",")
            ))
        };
        assert_eq!(lista(19, 19).unwrap().len(), 19);
        assert!(lista(19, 40).is_err());
        assert!(lista(MIN_PARECERES - 1, MIN_PARECERES - 1).is_err());
        assert!(ler_lista("<html>").is_err());
    }
}
