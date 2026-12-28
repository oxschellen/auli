//! consultas — as soluções de consulta do Corpo Técnico para a Tributação (CEGAT/COTET) da SEFAZ-MA, publicadas no
//! Diário Oficial do Estado. Estudo e decisões D-MACON-1..7: `docs/ESTUDO-MA-Consultas-Acordaos.md`.
//!
//! FONTE (D-MACON-2) — o caderno do Executivo do Diário ([`crate::diario`]), pelas edições que a busca acha com duas
//! frases ([`FRASES`]): só "Solução de Consulta" perde a edição de 12/04/2023, em que as de nº 2 a 8 saíram como "Edital
//! de Intimação". A edição sem nenhuma solução (a intimação do contribuinte, uma portaria sobre a CEGAT) é ignorada.
//!
//! RECORTE (D-MACON-1) — tudo o que o Diário publicou: de 2020 a 2022 ele só traz as intimações, sem a resposta; de 2023
//! a 2025, 65 soluções, em lotes.
//!
//! IDENTIDADE (D-MACON-3, D-MACON-4) — (número, ano) do título, "SOLUÇÃO DE CONSULTA Nº 09/2023". As de nº 1 a 8 de 2023
//! têm o título "EDITAL Nº 01/2023", com o mesmo texto e a mesma numeração. Na republicação, vale a edição mais recente.
//!
//! DOCUMENTO (D-MACON-4..6) — título `Solução de Consulta SEFAZ/MA nº 22/2025`; `ementa` = a ementa em maiúsculas; `##
//! corpo` = o título, a abertura, a ementa, os itens da resposta, os dispositivos legais e a data, sem a assinatura;
//! `link` = a edição, na página da solução. O nome de pessoa, o CPF e o CNPJ saem ([`auli_scraper_kit::pessoais`]); o nome
//! da empresa que perguntou fica. O `## resumo` é a sinopse do `auli-collections ma sinopse`.
//!
//! GUARDAS — param a rodada sem gravar nada: a busca truncada, as edições que falham em sequência e menos de
//! [`MIN_SOLUCOES`] soluções lidas. A solução que não se lê fica de fora, com o motivo na saída.

use std::collections::BTreeMap;
use std::path::Path;
use std::sync::LazyLock;

use anyhow::{Context, Result, anyhow, bail};
use auli_contract::mddoc::{self, DocHeader};
use auli_scraper_kit::docs;
use auli_scraper_kit::pessoais::{Marcas, pessoas_do_texto, sem_dados_pessoais};
use regex::Regex;

use crate::diario::{self, Diario, Edicao, Linha, junto, mostrar};

const FRASES: [&str; 2] = ["Solução de Consulta", "Corpo Técnico para a Tributação"];
const DOCS_DIR: &str = "../data/ma/docs/consultas";
/// Guarda contra a busca ou o formato que mudou: 65 soluções em 25/12/2026.
const MIN_SOLUCOES: usize = 60;
/// O único ano em que a solução saiu como edital.
const ANO_DOS_EDITAIS: i32 = 2023;

pub fn run(data_dir: &str, use_cache: bool) -> Result<()> {
    let diario = Diario::novo(data_dir, use_cache);
    let mut codigos = diario.buscar(FRASES[0])?;
    codigos.extend(diario.buscar(FRASES[1])?);
    println!(
        "📇 Diário Oficial do MA: {} edições que citam a consulta ou a CEGAT/COTET.",
        codigos.len()
    );
    let (edicoes, falhas) = diario.ler(&codigos)?;

    // As edições vêm em ordem de data: a solução republicada fica com a última.
    let mut solucoes: BTreeMap<(i32, u32), Solucao> = BTreeMap::new();
    let mut fora = Vec::new();
    for e in &edicoes {
        let (lidas, erros) = ler_edicao(e);
        fora.extend(erros);
        for s in lidas {
            if let Some(antes) = solucoes.insert((s.ano, s.numero), s) {
                println!(
                    "⚠️  {} saiu em {} e em {}; vale a última (se o .md é de antes dela, apague-o e rode de novo)",
                    antes.titulo(),
                    antes.edicao,
                    e.codigo
                );
            }
        }
    }
    mostrar("⤫ ", &fora);
    if falhas.is_empty() && solucoes.len() < MIN_SOLUCOES {
        bail!(
            "só {} soluções de consulta lidas (< {MIN_SOLUCOES}): a busca ou o formato mudou? Nada foi gravado",
            solucoes.len()
        );
    }
    let faltam = faltam(&solucoes);
    if !faltam.is_empty() {
        println!("⚠️  faltam na numeração: {}", faltam.join(", "));
    }

    let lote: Vec<(DocHeader, String)> = solucoes.values().map(Solucao::documento).collect();
    let dir = Path::new(DOCS_DIR);
    std::fs::create_dir_all(dir).with_context(|| format!("criar {DOCS_DIR}"))?;
    let (criados, pulados) = mddoc::escrever_lote_se_ausente(dir, &lote)?;
    docs::relatar(dir, criados, pulados);
    if !falhas.is_empty() {
        mostrar("❌", &falhas);
        bail!(
            "{} edição(ões) não baixaram; a próxima rodada tenta só elas",
            falhas.len()
        );
    }
    Ok(())
}

/// Os números que faltam em cada ano, do 1 ao maior publicado.
fn faltam(solucoes: &BTreeMap<(i32, u32), Solucao>) -> Vec<String> {
    let mut maior: BTreeMap<i32, u32> = BTreeMap::new();
    for (ano, numero) in solucoes.keys() {
        maior.insert(*ano, *numero);
    }
    maior
        .into_iter()
        .flat_map(|(ano, n)| (1..n).map(move |i| (ano, i)))
        .filter(|k| !solucoes.contains_key(k))
        .map(|(ano, n)| format!("{n}/{ano}"))
        .collect()
}

#[derive(Debug, PartialEq)]
struct Solucao {
    numero: u32,
    ano: i32,
    edicao: String,
    pagina: usize,
    ementa: String,
    corpo: String,
}

impl Solucao {
    fn titulo(&self) -> String {
        format!(
            "Solução de Consulta SEFAZ/MA nº {}/{}",
            self.numero, self.ano
        )
    }

    fn documento(&self) -> (DocHeader, String) {
        (
            mddoc::cabecalho_jurisprudencia(
                &self.titulo(),
                &self.ementa,
                &diario::link(&self.edicao, self.pagina),
            ),
            self.corpo.clone(),
        )
    }
}

/// "SOLUÇÃO DE CONSULTA N.º 17/2024", "EDITAL DE INTIMAÇÃO nº 03/2023", "EDITAL nº 01/2023".
static TITULO: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"^(SOLU[ÇC][ÃA]O DE CONSULTA|EDITAL(?: DE INTIMA[ÇC][ÃA]O)?)\s+[Nn][.º°]*\s*(\d{1,3})/(\d{4})$",
    )
    .unwrap()
});
/// O item da resposta, em algarismos romanos: "I – Trata-se de …", "II.- A posição …". O 15/2024 começa no V.
static ITEM: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^[IVX]+\s*[-–.]").unwrap());
static EMENTA: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^EMENTA\s*[:.]?\s*").unwrap());

/// As soluções de uma edição, e as que não se leem, com o motivo.
fn ler_edicao(e: &Edicao) -> (Vec<Solucao>, Vec<(String, String)>) {
    let ls = diario::linhas(&e.texto);
    let titulos: Vec<usize> = (0..ls.len())
        .filter(|&i| TITULO.is_match(&ls[i].texto))
        .collect();
    let (mut lidas, mut fora) = (Vec::new(), Vec::new());
    for (k, &i) in titulos.iter().enumerate() {
        let fim = titulos.get(k + 1).copied().unwrap_or(ls.len());
        match ler(&e.codigo, &ls[i..fim]) {
            Ok(Some(s)) => lidas.push(s),
            Ok(None) => {}
            Err(motivo) => fora.push((format!("{} {}", e.codigo, ls[i].texto), motivo.to_string())),
        }
    }
    (lidas, fora)
}

/// Lê uma solução, do título em diante. `None` para o edital que não é uma consulta.
fn ler(codigo: &str, ls: &[Linha]) -> Result<Option<Solucao>> {
    static DISPOSITIVOS: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"^DISPOSITIVOS?\s+LEGA(?:L|IS)").unwrap());
    static MINUSCULAS: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\p{Ll}{2}").unwrap());
    let t = TITULO.captures(&ls[0].texto).context("sem título")?;
    let (numero, ano): (u32, i32) = (t[2].parse()?, t[3].parse()?);
    let textos: Vec<&str> = ls.iter().map(|l| l.texto.as_str()).collect();
    let i_item = textos.iter().position(|l| ITEM.is_match(l));
    if t[1].starts_with("EDITAL") {
        let abertura = junto(textos[1..i_item.unwrap_or(1)].iter().copied());
        if ano != ANO_DOS_EDITAIS || !abertura.contains("Consulta") {
            return Ok(None);
        }
    }
    let i_item = i_item.ok_or_else(|| anyhow!("sem os itens da resposta"))?;
    // A ementa sem a palavra "EMENTA" (22 e 23/2025) são as linhas em maiúsculas antes do 1º item.
    let i_ementa = (1..i_item)
        .find(|&i| EMENTA.is_match(textos[i]))
        .unwrap_or_else(|| {
            let antes = (1..i_item).rev().find(|&i| MINUSCULAS.is_match(textos[i]));
            antes.map_or(1, |i| i + 1)
        });
    let ementa = junto(textos[i_ementa..i_item].iter().copied());
    let ementa = EMENTA.replace(&ementa, "").into_owned();
    if ementa.is_empty() {
        bail!("a ementa está vazia");
    }

    // Um parágrafo para a abertura, a ementa, cada item e os dispositivos; a data fecha.
    let mut paragrafos: Vec<Vec<&str>> = vec![textos[1..i_ementa].to_vec()];
    for (i, l) in textos.iter().enumerate().skip(i_ementa) {
        if i == i_ementa || i >= i_item && (ITEM.is_match(l) || DISPOSITIVOS.is_match(l)) {
            paragrafos.push(Vec::new());
        }
        paragrafos.last_mut().unwrap().push(l);
    }
    let corpo = std::iter::once(ls[0].texto.clone())
        .chain(paragrafos.iter().map(|p| junto(p.iter().copied())))
        .collect::<Vec<_>>()
        .join("\n\n");
    let fecho = diario::fecho(&corpo).ok_or_else(|| anyhow!("sem a data no fim"))?;
    let corpo = format!("{}\n\n{}.", corpo[..fecho.inicio].trim_end(), fecho.texto);
    let nomes = pessoas_do_texto(&corpo);
    let [mut ementa, mut corpo] = [&ementa, &corpo].map(|s| sem_dados_pessoais(s, &nomes));
    Marcas::default().fechar(&mut [&mut ementa, &mut corpo]);
    Ok(Some(Solucao {
        numero,
        ano,
        edicao: codigo.to_string(),
        pagina: ls[0].pagina,
        ementa,
        corpo,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    // Recortes do Diário (o texto em faixas), com os nomes, os números e o CPF trocados por fictícios.
    const EDICAO: &str = include_str!("../tests/fixtures/ma-diario-consultas.txt");

    fn lidas() -> (Vec<Solucao>, Vec<(String, String)>) {
        ler_edicao(&Edicao {
            codigo: "EX20230412".to_string(),
            texto: EDICAO.to_string(),
        })
    }

    #[test]
    fn o_cnpj_ganha_a_mesma_marca_na_ementa_e_no_corpo() {
        let (s, _) = ler_edicao(&Edicao {
            codigo: "EX20230412".to_string(),
            texto: EDICAO.replace("MVA-", "CNPJ 11222333000181 ").replace(
                "dá publicidade ao",
                "CNPJ 11444777000161, dá publicidade ao",
            ),
        });
        for campo in [&s[0].ementa, &s[0].corpo] {
            assert!(campo.contains("TRIBUTÁRIA. CNPJ [CNPJ 1] "), "{campo}");
        }
        assert!(s[0].corpo.contains("CNPJ [CNPJ 2], dá"), "{}", s[0].corpo);
    }

    #[test]
    fn o_edital_de_2023_e_uma_solucao_de_consulta() {
        let (s, _) = lidas();
        // O 1º edital da fixture é de outra coisa.
        assert_eq!(s[0].titulo(), "Solução de Consulta SEFAZ/MA nº 3/2023");
        assert_eq!(
            s[0].ementa,
            "CONSULTA FISCAL. ICMS. SUBSTITUIÇÃO TRIBUTÁRIA. MVA-ST."
        );
        assert_eq!(
            s[0].corpo,
            "EDITAL DE INTIMAÇÃO nº 03/2023\n\n\
             A GESTORA DO CORPO TÉCNICO PARA A TRIBUTAÇÃO DA SECRETARIA DE ESTADO DA FAZENDA DO MARANHÃO, no uso de suas \
             atribuições legais, dá publicidade ao Parecer nº 97/2023 – Consulta Fiscal.\n\n\
             EMENTA:CONSULTA FISCAL. ICMS. SUBSTITUIÇÃO TRIBUTÁRIA. MVA-ST.\n\n\
             I – Trata-se de consulta de [NOME OMITIDO], CPF nº [CPF 1], sobre a mercadoria do inciso II do art. 5º;\n\n\
             II.- A resposta está na posição da norma.\n\n\
             DISPOSITIVOS LEGAIS: Decreto nº 31.865/2016.\n\n\
             São Luís, 28 de março de 2023."
        );
        let (h, _) = s[0].documento();
        assert_eq!(
            h.link,
            "https://www.diariooficial.ma.gov.br/download.php?arqv=1&arq=EX20230412#page=1"
        );
    }

    #[test]
    fn a_pessoa_que_a_resposta_apresenta_sai_tambem_da_ementa() {
        let (s, _) = ler_edicao(&Edicao {
            codigo: "EX20230412".to_string(),
            texto: EDICAO.replace("ICMS. SUBS-", "ICMS. FULANO DE TAL. SUBS-"),
        });
        assert!(
            s[0].ementa.contains("ICMS. [NOME OMITIDO]. SUBSTITUIÇÃO"),
            "{}",
            s[0].ementa
        );
    }

    #[test]
    fn o_edital_de_outro_ano_nao_e_uma_solucao() {
        let texto = EDICAO.replace("INTIMAÇÃO nº 03/2023", "INTIMAÇÃO nº 03/2026");
        let (s, fora) = ler_edicao(&Edicao {
            codigo: "EX20260412".to_string(),
            texto,
        });
        assert_eq!((s.len(), fora.len()), (1, 1));
        assert_eq!(s[0].titulo(), "Solução de Consulta SEFAZ/MA nº 22/2025");
    }

    #[test]
    fn a_ementa_sem_a_palavra_ementa_e_os_itens_que_comecam_no_v() {
        let (s, _) = lidas();
        assert_eq!(
            s[1].ementa,
            "CONSULTA FISCAL. EFICAZ. ISENÇÃO POR TEMPO INDETERMINADO."
        );
        assert!(s[1].corpo.contains(
            "do Processo nº 999900000022.\n\nCONSULTA FISCAL. EFICAZ. ISENÇÃO POR TEMPO INDETERMINADO.\n\nV- Trata-se"
        ));
        assert!(!s[1].corpo.contains("Gestora Exemplar"));
    }

    #[test]
    fn a_solucao_sem_resposta_fica_de_fora_com_o_motivo() {
        let (s, fora) = lidas();
        assert_eq!(s.len(), 2);
        assert_eq!(
            fora,
            [(
                "EX20230412 SOLUÇÃO DE CONSULTA Nº 23/2025".to_string(),
                "sem os itens da resposta".to_string()
            )]
        );
    }

    #[test]
    fn os_numeros_que_faltam_em_cada_ano() {
        let (s, _) = lidas();
        let mapa: BTreeMap<(i32, u32), Solucao> =
            s.into_iter().map(|s| ((s.ano, s.numero), s)).collect();
        let f = faltam(&mapa);
        assert_eq!(f[..3], ["1/2023", "2/2023", "1/2025"]);
        assert_eq!(f.len(), 2 + 21);
    }
}
