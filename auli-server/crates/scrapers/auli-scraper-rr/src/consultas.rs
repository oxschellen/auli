//! consultas — as Soluções de Consulta da DPAF, a Divisão de Procedimentos Administrativos Fiscais da SEFAZ-RR, que
//! responde às consultas dos contribuintes sobre a legislação do estado (o papel da GEOT em GO).
//! Estudo e decisões D-RRCON-1..9: `docs/ESTUDO-RR-Consultas-Acordaos.md`.
//!
//! FONTE (D-RRCON-2) — a pasta `CONSULTA DPAF 1ª INSTÂNCIA` do Acervo Contencioso, um PDF por consulta, lida pelo
//! [`crate::acervo`]. As em imagem (32, quase todas de 2020 a 2022) ficam de fora, e a rodada as lista (D-RRCON-3).
//!
//! IDENTIDADE (D-RRCON-4, D-RRCON-5) — (ano, número) da linha "SOLUÇÃO DE CONSULTA TRIBUTÁRIA Nº 7/2024/SEFAZ/CONAF/DPAF"
//! do texto: o nome do arquivo não serve. Título: `Solução de Consulta DPAF nº 7/2024`.
//!
//! DOCUMENTO (D-RRCON-6, D-RRCON-7, D-RRCON-8) — `ementa` = o trecho de "EMENTA:", sem a abertura fixa; `## corpo` = da
//! ementa até o "DESPACHO DECISÓRIO", que só entra quando traz a decisão. O cabeçalho do consulente (nome, CNPJ,
//! endereço, e-mail) não é gravado; no texto, o nome de pessoa vira "[NOME OMITIDO]", e o da empresa fica; o CPF e o CNPJ
//! viram `[CPF 1]` e `[CNPJ 1]` ([`Marcas`]). A consulta a que a DPAF negou provimento, ou que deu por prejudicada, leva um
//! aviso no alto do corpo. O `## resumo` é a sinopse do `auli-collections rr sinopse`.

use std::path::Path;
use std::sync::LazyLock;

use anyhow::{Context, Result, anyhow, bail};
use auli_contract::mddoc::{self, DocHeader};
use auli_scraper_kit::docs;
use auli_scraper_kit::pessoais::{Marcas, sem_dados_pessoais};
use regex::Regex;

use crate::acervo::{
    ANO_MINIMO, Colecao, Obtido, junto, linhas, mostrar, pessoas_apresentadas, pessoas_das_partes,
    sem_acento, sem_dados_de_pessoa, sem_linhas_vazias_repetidas,
};

const DOCS_DIR: &str = "../data/rr/docs/consultas";
const PASTA: &str = "CONSULTA%20DPAF%201%C2%AA%20INST%C3%82NCIA";
/// Guarda contra listagem truncada: 92 arquivos em 25/12/2026.
const MIN_ARQUIVOS: usize = 85;
/// Mais PDFs com texto que não são soluções de consulta que isto: o formato mudou. Em 25/12/2026 é 1, uma ata.
const MAX_FORA: usize = 5;
const NEGADA: &str = "[Nota da coleta: a DPAF negou provimento a esta consulta ou a deu por prejudicada; o motivo está \
                      na ementa. Isso não quer dizer que o imposto é devido.]";

/// Uma solução de consulta lida.
#[derive(Debug, PartialEq)]
struct Solucao {
    ano: u32,
    numero: u32,
    ementa: String,
    corpo: String,
}

pub fn run(data_dir: &str, use_cache: bool) -> Result<()> {
    let colecao = Colecao::nova(data_dir, use_cache, "consultas", PASTA);
    let arquivos = colecao.listar(MIN_ARQUIVOS)?;
    println!(
        "📇 Acervo: {} arquivos de consultas de {ANO_MINIMO} em diante.",
        arquivos.len()
    );

    let (obtidos, falhas) = colecao.ler_todos(&arquivos)?;
    let mut sem_texto = Vec::new();
    let mut fora = Vec::new();
    let mut repetidas = Vec::new();
    let mut lote: Vec<(DocHeader, String)> = Vec::new();
    for (arquivo, obtido) in obtidos {
        let s = match obtido {
            Obtido::Fora(motivo) => {
                sem_texto.push((arquivo.rotulo(), motivo));
                continue;
            }
            Obtido::Texto(t) => match ler(&t) {
                Ok(s) => s,
                Err(e) => {
                    fora.push((arquivo.rotulo(), format!("{e:#}")));
                    continue;
                }
            },
        };
        let titulo = format!("Solução de Consulta DPAF nº {}/{}", s.numero, s.ano);
        if lote.iter().any(|(h, _)| h.titulo == titulo) {
            repetidas.push((
                arquivo.rotulo(),
                format!("traz a {titulo}, que já vem de outro arquivo"),
            ));
            continue;
        }
        lote.push((
            mddoc::cabecalho_jurisprudencia(&titulo, &s.ementa, &arquivo.url),
            s.corpo,
        ));
    }
    mostrar("🖼 ", &sem_texto);
    mostrar("⤫ ", &fora);
    mostrar("⚠️ ", &repetidas);
    println!(
        "📚 {} soluções de consulta ({} arquivos sem texto, {} fora por não ter as marcas, {} repetidas).",
        lote.len(),
        sem_texto.len(),
        fora.len(),
        repetidas.len()
    );
    if fora.len() > MAX_FORA {
        bail!(
            "{} PDFs com texto não são soluções de consulta: o formato mudou? Nada foi gravado",
            fora.len()
        );
    }

    let dir = Path::new(DOCS_DIR);
    std::fs::create_dir_all(dir).with_context(|| format!("criar {DOCS_DIR}"))?;
    let (criados, pulados) = mddoc::escrever_lote_se_ausente(dir, &lote)?;
    docs::relatar(dir, criados, pulados);
    if !falhas.is_empty() {
        mostrar("❌", &falhas);
        bail!(
            "{} PDF(s) não baixaram; a próxima rodada tenta só eles",
            falhas.len()
        );
    }
    Ok(())
}

/// Lê o texto de um PDF. Erro, com o motivo, se ele não é uma solução de consulta (a ata de sessão na pasta de 2023).
fn ler(texto: &str) -> Result<Solucao> {
    // "SOLUÇÃO DE CONSULTA TRIBUTÁRIA Nº 7/2024/SEFAZ/CONAF/DPAF" e, até 2022, "PROCESSO ESPECIAL DE CONSULTA – DECISÃO N.º
    // 009/2022".
    static NUMERO: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"^(?:SOLUCAO|PROCESSO\s+ESPECIAL)\s+DE\s+CONSULTA\b.*\bN\s*[º°O.]+\s*0*(\d+)\s*/\s*(\d{4})\b")
            .unwrap()
    });
    // Na 1/2023 as seções são "DA CONSULTA" e "FUNDAMENTAÇÃO DE FATO E DE DIREITO"; na 7/2026, "I – RELATÓRIO".
    static RELATORIO: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"^(?:I\s*[-–.]\s*)?(?:RELATORIO|DA\s+CONSULTA)\s*[:.]?$").unwrap()
    });
    static DESPACHO: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"^(?:[IVX]+\s*[-–.]\s*)?DESPACHO\s+DECISORIO\s*[:.]?$").unwrap()
    });
    static CIENCIA: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^DE-SE\s+CIENCIA\b").unwrap());
    static ASSINATURA: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"^\(\s*ASSINA(?:DO|TURA)\b").unwrap());
    let ls = linhas(&sem_dados_de_pessoa(texto));
    let mai: Vec<String> = ls.iter().map(|l| sem_acento(l)).collect();
    let acha = |de: usize, re: &Regex| (de..mai.len()).find(|&i| re.is_match(&mai[i]));
    let i_numero =
        acha(0, &NUMERO).ok_or_else(|| anyhow!("sem o título da solução de consulta"))?;
    let n = NUMERO.captures(&mai[i_numero]).expect("casou acima");
    let i_ementa = (i_numero..mai.len())
        .find(|&i| mai[i].starts_with("EMENTA"))
        .ok_or_else(|| anyhow!("sem a ementa"))?;
    let i_relatorio = acha(i_ementa, &RELATORIO).ok_or_else(|| anyhow!("sem o RELATÓRIO"))?;
    let i_despacho =
        acha(i_relatorio, &DESPACHO).ok_or_else(|| anyhow!("sem o DESPACHO DECISÓRIO"))?;
    // O despacho é de rotina ("Dê-se ciência…"), mas em alguns a decisão vem nele, antes disso.
    let i_ciencia = acha(i_despacho, &CIENCIA).unwrap_or(i_despacho);
    let so_rotina = ls[i_despacho..i_ciencia]
        .iter()
        .skip(1)
        .all(|l| l.is_empty());
    let fim = if so_rotina { i_despacho } else { i_ciencia };
    // Na 1/2023 a assinatura vem antes do despacho.
    let fim = acha(i_relatorio, &ASSINATURA).map_or(fim, |a| a.min(fim));
    // O nome da consulente que é pessoa sai do texto (D-RRCON-7), e o de quem o relatório apresenta também.
    let mut nomes = pessoas_das_partes(&consulentes(&ls[i_numero + 1..i_ementa]));
    nomes.extend(pessoas_apresentadas(&ls[i_relatorio..fim].join("\n")));
    nomes.sort_by_key(|n| std::cmp::Reverse(n.as_str().len()));
    let limpo = |t: &str| sem_dados_pessoais(t, &nomes);
    let ementa = limpo(&junto(&ls[i_ementa..i_relatorio]));
    let ementa = ementa["EMENTA".len()..].trim_start_matches([':', '.', '-', '–', ' ']);

    let mut corpo = Vec::new();
    if negada(ementa) {
        corpo.extend([NEGADA.to_string(), String::new()]);
    }
    corpo.extend([format!("EMENTA: {ementa}"), String::new()]);
    corpo.extend(sem_linhas_vazias_repetidas(&ls[i_relatorio..fim]));
    let (mut ementa, mut corpo) = (sem_abertura(ementa), limpo(&corpo.join("\n")));
    Marcas::default().fechar(&mut [&mut ementa, &mut corpo]);
    Ok(Solucao {
        numero: n[1].parse()?,
        ano: n[2].parse()?,
        ementa,
        corpo,
    })
}

/// Os nomes nas linhas "CONSULENTE:" do cabeçalho, cada um até o rótulo seguinte ("CONSULENTE: FULANO CGF: …").
fn consulentes(cabecalho: &[String]) -> Vec<String> {
    static CONSULENTE: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"CONSULENTES?\s*\d?\s*:\s*(.*?)\s*(?:\b(?:CGF|CNPJ|CPF|ENDERE[ÇC]O|PROCESSO|INSCRI[ÇC][ÃA]O|CEP|E-MAIL|TELEFONE|MUNIC[ÍI]PIO|CONSULENTES?\s*\d?)\b|$)")
            .unwrap()
    });
    CONSULENTE
        .captures_iter(&junto(cabecalho))
        .map(|c| c[1].to_string())
        .collect()
}

/// A ementa sem a abertura que quase todas repetem: de "ICMS. OBRIGAÇÃO PRINCIPAL. Consulta. Operação com sorvete." fica
/// "ICMS. Operação com sorvete.".
fn sem_abertura(ementa: &str) -> String {
    static FIXA: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"(?i)^((?:ICMS\.\s*)?)(?:(?:OBRIGA[ÇC][ÃA]O\s+PRINCIPAL|CONSULTA)\.\s*)+(ICMS\.\s*)?(?:(?:OBRIGA[ÇC][ÃA]O\s+PRINCIPAL|CONSULTA)\.\s*)*")
            .unwrap()
    });
    let curta = FIXA.replace(ementa, "$1$2").into_owned();
    if letras_minimas(&curta) {
        curta
    } else {
        ementa.to_string()
    }
}

/// O que sobrou é mais que o nome do tributo.
fn letras_minimas(s: &str) -> bool {
    s.chars().filter(|c| c.is_alphabetic()).count() > 10
}

/// A consulta foi negada inteira (D-RRCON-8): a DPAF negou provimento a ela, ou a deu por prejudicada por não atender
/// aos arts. 74 a 76 da Lei 072/94. A resposta "prejudicada pelo item 1" é de um item só, e não conta.
fn negada(ementa: &str) -> bool {
    static NEGADA: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(
            r"NEGADO\s+(?:O\s+)?PROVIMENTO|PROVIMENTO\s+(?:AO\s+PEDIDO\s+[^.]{0,30})?NEGADO|PREJUDICADA\s+(?:COM\s+BASE|EM\s+FACE)\s[^.]{0,60}\bART\.\s*7[4-6]",
        )
        .unwrap()
    });
    NEGADA.is_match(&sem_acento(ementa))
}

#[cfg(test)]
mod tests {
    use super::*;

    // Texto real de um PDF (`pdftotext -layout`), encurtado, com os nomes, os números e os contatos trocados por fictícios.
    const PREJUDICADA: &str = include_str!("../tests/fixtures/rr-dpaf-negada.txt");

    #[test]
    fn a_solucao_de_consulta_inteira() {
        let s = ler(PREJUDICADA).unwrap();
        assert_eq!((s.ano, s.numero), (2024, 80));
        let resposta = "Operação com sorvete. Art. 839-R do RICMS/RR. Resposta. i. Resposta prejudicada com base no \
                        inciso II do art. 75 e parágrafo 3º do art. 76, ambos da Lei 072/94 (CAF/RR).";
        assert_eq!(s.ementa, format!("ICMS. {resposta}"));
        // O cabeçalho da consulente e o despacho de rotina não entram; o telefone do relatório é mascarado.
        assert_eq!(
            s.corpo,
            format!(
                "{NEGADA}\n\n\
                 EMENTA: ICMS. OBRIGAÇÃO PRINCIPAL. Consulta. {resposta}\n\n\
                 RELATÓRIO\n\
                 Trata-se o presente de Processo Especial de Consulta formulada por GAMA\n\
                 COMÉRCIO FICTÍCIO LTDA, acima qualificada, fone [telefone omitido].\n\
                 Recebido o processo eletronicamente, a Agência de Rendas de Boa Vista o destinou a\n\
                 este Contencioso (9000000).\n\n\
                 FUNDAMENTAÇÃO\n\
                 A Consulente não detalha a operação objeto de análise.\n"
            )
        );
    }

    /// D-RRCON-7: a consulente que é pessoa e quem o relatório apresenta saem do texto; a empresa fica, mesmo a que tem um "e".
    #[test]
    fn o_nome_de_pessoa_sai_do_texto() {
        let t = PREJUDICADA
            .replace(
                "CONSULENTE: GAMA COMÉRCIO FICTÍCIO LTDA",
                "CONSULENTE: BELTRANO EXEMPLO VAZ",
            )
            .replace(
                "GAMA\nCOMÉRCIO FICTÍCIO LTDA, acima",
                "BELTRANO\nEXEMPLO VAZ, por sua procuradora, a Sra. Sicrana de Amostra, acima",
            )
            .replace("Operação com\n", "Operação de Beltrano Exemplo Vaz com\n");
        let s = ler(&t).unwrap();
        assert!(s.ementa.contains("Operação de [NOME OMITIDO] com sorvete"));
        assert!(s.corpo.contains(
            "formulada por [NOME OMITIDO], por sua procuradora, a Sra. [NOME OMITIDO], acima"
        ));
        let t = PREJUDICADA
            .replace(
                "CONSULENTE: GAMA COMÉRCIO FICTÍCIO LTDA",
                "CONSULENTE: GAMA PANELAS E TALHERES LTDA",
            )
            .replace(
                "GAMA\nCOMÉRCIO FICTÍCIO LTDA",
                "GAMA PANELAS E TALHERES LTDA",
            );
        assert!(
            ler(&t)
                .unwrap()
                .corpo
                .contains("por GAMA PANELAS E TALHERES LTDA, acima")
        );
    }

    #[test]
    fn o_cpf_e_o_cnpj_saem_da_ementa_e_do_corpo() {
        let t = PREJUDICADA
            .replace(
                "Operação com\n",
                "Operação do CNPJ 11.222.333/0001-81 com\n",
            )
            .replace(
                "acima qualificada",
                "CNPJ 11222333000181, do sócio de CPF nº 529.982.247-25, acima qualificada",
            );
        let s = ler(&t).unwrap();
        let operacao = "Operação do CNPJ [CNPJ 1] com sorvete";
        assert!(s.ementa.contains(operacao), "{}", s.ementa);
        for trecho in [
            operacao,
            "LTDA, CNPJ [CNPJ 1], do sócio de CPF nº [CPF 1], acima qualificada",
        ] {
            assert!(s.corpo.contains(trecho), "{trecho}: {}", s.corpo);
        }
    }

    /// Até 2022: "PROCESSO ESPECIAL DE CONSULTA – DECISÃO N.º 009/2022"; em algumas o relatório é a seção "DA CONSULTA" ou
    /// "I – RELATÓRIO".
    #[test]
    fn as_outras_formas_do_titulo_e_do_relatorio() {
        let t = PREJUDICADA
            .replace(
                "SOLUÇÃO DE CONSULTA TRIBUTÁRIA Nº 80/2024/SEFAZ/CONAF/DPAF",
                "PROCESSO ESPECIAL DE CONSULTA – DECISÃO N.º 090/2022",
            )
            .replace("RELATÓRIO", "DA CONSULTA");
        let s = ler(&t).unwrap();
        assert_eq!((s.ano, s.numero), (2022, 90));
        assert!(s.corpo.contains("\n\nDA CONSULTA\n"));
        assert!(ler(&PREJUDICADA.replace("RELATÓRIO", "I – RELATÓRIO")).is_ok());
    }

    /// Em algumas a decisão vem dentro do despacho: ela fica, e a ciência sai.
    #[test]
    fn a_decisao_dentro_do_despacho() {
        let t = PREJUDICADA.replace(
            "DESPACHO DECISÓRIO\n",
            "DESPACHO DECISÓRIO\nNego provimento à consulta.\n",
        );
        let s = ler(&t).unwrap();
        assert!(
            s.corpo
                .trim_end()
                .ends_with("DESPACHO DECISÓRIO\nNego provimento à consulta.")
        );
    }

    /// Na 1/2023 a assinatura vem antes do despacho.
    #[test]
    fn a_assinatura_antes_do_despacho() {
        let t = PREJUDICADA.replace(
            "objeto de análise.\n",
            "objeto de análise.\n(assinatura eletrônica)\nFULANO EXEMPLO DE TAL\n",
        );
        let s = ler(&t).unwrap();
        assert!(s.corpo.trim_end().ends_with("operação objeto de análise."));
    }

    #[test]
    fn a_ata_e_a_sem_ementa_nao_sao_consultas() {
        let e = ler("ATA DA 30ª REUNIÃO ORDINÁRIA\nEMENTA: X\nRELATÓRIO\nDESPACHO DECISÓRIO\n");
        assert!(e.unwrap_err().to_string().contains("sem o título"));
        let e = ler(&PREJUDICADA.replace("EMENTA", "RESUMO"));
        assert!(e.unwrap_err().to_string().contains("sem a ementa"));
    }

    #[test]
    fn a_abertura_fixa_da_ementa() {
        for (ementa, esperado) in [
            (
                "ICMS. OBRIGAÇÃO PRINCIPAL. Consulta. Operação com sorvete.",
                "ICMS. Operação com sorvete.",
            ),
            (
                "CONSULTA. ICMS. OBRIGAÇÃO PRINCIPAL. DÚVIDA NA TRIBUTAÇÃO.",
                "ICMS. DÚVIDA NA TRIBUTAÇÃO.",
            ),
            (
                "Crédito presumido. Consulta. Resposta.",
                "Crédito presumido. Consulta. Resposta.",
            ),
            // Quando não sobra nada, fica como está.
            (
                "ICMS. OBRIGAÇÃO PRINCIPAL. Consulta.",
                "ICMS. OBRIGAÇÃO PRINCIPAL. Consulta.",
            ),
        ] {
            assert_eq!(sem_abertura(ementa), esperado);
        }
    }

    /// D-RRCON-8: só a negada inteira.
    #[test]
    fn a_consulta_negada() {
        for (ementa, esperado) in [
            (
                "Provimento negado com base no § 3º do art. 76 da Lei 072/94.",
                true,
            ),
            (
                "I. Negado o provimento da consulta, por não atendimento aos artigos 74 e 75",
                true,
            ),
            ("Provimento ao Pedido de Consulta negado.", true),
            (
                "Consulta prejudicada em face do disposto no parágrafo 3º do art. 76 da Lei 072/94.",
                true,
            ),
            ("ii. Resposta prejudicada pelo item 1.", false),
            ("ii. Resposta prejudicada com base na do item 1.", false),
            (
                "Resposta prejudicada, uma vez que o art. 460 tem os efeitos exauridos.",
                false,
            ),
            ("IV. Pedidos liminares indeferidos.", false),
        ] {
            assert_eq!(negada(ementa), esperado, "{ementa}");
        }
    }
}
