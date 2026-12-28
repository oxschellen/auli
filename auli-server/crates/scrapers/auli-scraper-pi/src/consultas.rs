//! consultas — os pareceres da UNATRI, a unidade de administração tributária da SEFAZ/PI, que respondem às consultas dos
//! contribuintes. Estudo e decisões D-PICON-1..8: `docs/ESTUDO-PI-Consultas-Acordaos.md`.
//!
//! FONTE (D-PICON-2) — a busca do Portal da Legislação ([`crate::busca`]), numa página só, e um PDF por parecer.
//!
//! RECORTE (D-PICON-1) — de 2020 em diante: 82 pareceres de 2022 a 22/01/2025 na medição de 25/12/2026. É uma seleção do
//! Estado, e está parada desde então.
//!
//! IDENTIDADE (D-PICON-3) — (número, ano) da linha "PARECER SEFAZ-PI/SUPREC/UNATRI/GETRI Nº 263/2023" do PDF, que tem de
//! ser o do título da lista; se não for, o parecer fica de fora, com aviso.
//!
//! DOCUMENTO (D-PICON-4..7) — título `Parecer UNATRI nº 263/2023`; `ementa` = o "ASSUNTO:" da lista; `## corpo` = da linha
//! do número até "É o parecer.", sem o "À consideração superior" e o número da página; `link` = o PDF. O consulente já
//! vem escondido; o nome e a inscrição que escaparam, e o número do processo, viram "XXXX", a marca que o próprio Estado
//! usa; o CPF e o CNPJ, `[CPF 1]` e `[CNPJ 1]` ([`Marcas`]). O `## resumo` é a sinopse do `auli-collections pi sinopse`.
//!
//! INCREMENTAL — a lista vai sempre à rede; o parecer que já tem `.md` nem baixa, e o texto de cada PDF fica no cache.

use std::path::Path;
use std::sync::LazyLock;

use anyhow::{Context, Result, bail};
use regex::Regex;

use auli_contract::mddoc::{self, DocHeader};
use auli_scraper_kit::pessoais::{Marcas, sem_dados_pessoais};
use auli_scraper_kit::{clean, docs};

use crate::busca::{Entrada, Fonte, Janela, ano_corrente};

const DOCS_DIR: &str = "../data/pi/docs/consultas";
const ANO_MINIMO: u32 = 2020;
/// Guarda contra lista truncada: 82 em 25/12/2026.
const MIN_PARECERES: usize = 80;
const MAX_FALHAS_SEGUIDAS: usize = 5;

#[derive(Debug, PartialEq)]
struct Lido {
    ementa: String,
    corpo: String,
    /// A inscrição estadual foi coberta sem que o nome ao lado dela fosse reconhecido: o nome pode ter ficado.
    conferir_nome: bool,
}

fn titulo(e: &Entrada) -> String {
    format!("Parecer UNATRI nº {}/{}", e.numero, e.ano)
}

pub fn run(data_dir: &str, use_cache: bool) -> Result<()> {
    let fonte = Fonte::nova(data_dir, "consultas", use_cache);
    let lista = fonte.listar("Consulta", vec![Janela::anos(ANO_MINIMO, ano_corrente())])?;
    println!(
        "📇 Portal da Legislação: {} pareceres publicados de {ANO_MINIMO} em diante.",
        lista.len()
    );
    if lista.len() < MIN_PARECERES {
        bail!(
            "a busca traz {} pareceres (< {MIN_PARECERES}): veio truncada? Nada foi gravado",
            lista.len()
        );
    }

    let dir = Path::new(DOCS_DIR);
    std::fs::create_dir_all(dir).with_context(|| format!("criar {DOCS_DIR}"))?;
    let mut fora: Vec<(String, String)> = Vec::new();
    let mut falhas: Vec<(String, String)> = Vec::new();
    let mut lote: Vec<(DocHeader, String)> = Vec::new();
    let mut pulados = 0;
    let mut seguidas = 0;
    for entrada in lista {
        let e = match entrada {
            Ok(e) if e.ano >= ANO_MINIMO => e,
            Ok(_) => continue,
            Err(motivo) => {
                fora.push(("lista".to_string(), motivo));
                continue;
            }
        };
        let titulo = titulo(&e);
        if dir.join(format!("{}.md", mddoc::slug(&titulo))).exists() {
            pulados += 1;
            continue;
        }
        let Some(url) = &e.url else {
            fora.push((titulo, "a lista não traz o PDF".to_string()));
            continue;
        };
        let texto = match fonte.texto_do_pdf(url) {
            Ok(t) => t,
            Err(erro) => {
                falhas.push((titulo, format!("{erro:#}")));
                seguidas += 1;
                if seguidas == MAX_FALHAS_SEGUIDAS {
                    eprintln!(
                        "⚠️  {MAX_FALHAS_SEGUIDAS} PDFs falharam em sequência: a rodada para aqui."
                    );
                    break;
                }
                continue;
            }
        };
        seguidas = 0;
        match ler(&texto, &e) {
            Ok(lido) => {
                if lido.conferir_nome {
                    println!(
                        "⚠️  {titulo}: inscrição estadual coberta, mas o nome ao lado pode ter ficado; confira o .md"
                    );
                }
                let h = mddoc::cabecalho_jurisprudencia(&titulo, &lido.ementa, url);
                lote.push((h, lido.corpo));
            }
            Err(motivo) => fora.push((titulo, motivo)),
        }
    }

    let (criados, _) = mddoc::escrever_lote_se_ausente(dir, &lote)?;
    for (rotulo, motivo) in &fora {
        eprintln!("  ⤫ {rotulo}: {motivo}");
    }
    for (rotulo, erro) in &falhas {
        eprintln!("  ❌ {rotulo}: {erro}");
    }
    docs::relatar(dir, criados, pulados);
    if !falhas.is_empty() {
        bail!(
            "{} parecer(es) não baixaram; a próxima rodada tenta de novo",
            falhas.len()
        );
    }
    Ok(())
}

/// O "ASSUNTO:" (ou "ASSUNTOS:") da lista, sem o rótulo.
fn assunto(ementa: &str) -> String {
    static ROTULO: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"(?i)^ASSUNTOS?\s*:\s*").unwrap());
    ROTULO.replace(ementa, "").into_owned()
}

/// A ementa da lista e o texto do PDF, da linha do número (que tem de ser o da lista) até "É o parecer.".
fn ler(texto: &str, e: &Entrada) -> Result<Lido, String> {
    static NUMERO: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"^PARECER\s+SEFAZ\S*\s+N[º°o.]*\s*(\d{1,4})\s*/\s*(\d{4})\b").unwrap()
    });
    // "É o parecer. À consideração superior.", "É a informação, ora submetida à superior consideração."
    static FIM: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"(?i)^[ÉE]\s+(?:o\s+parecer|a\s+informação)\b").unwrap());
    static PAGINA: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^\d{1,3}$").unwrap());
    let mut linhas: Vec<String> = Vec::new();
    for pagina in texto.replace('\u{ad}', "").split('\u{c}') {
        let mut ls: Vec<String> = pagina.lines().map(clean).collect();
        while ls.last().is_some_and(|l| l.is_empty()) {
            ls.pop();
        }
        if ls.last().is_some_and(|l| PAGINA.is_match(l)) {
            ls.pop();
        }
        linhas.extend(ls);
    }
    let (inicio, numero) = linhas
        .iter()
        .enumerate()
        .find_map(|(i, l)| NUMERO.captures(l).map(|c| (i, c)))
        .map(|(i, c)| (i, (c[1].parse().unwrap_or(0), c[2].parse().unwrap_or(0))))
        .ok_or("sem a linha \"PARECER SEFAZ-PI/… Nº n/aaaa\"")?;
    if numero != (e.numero, e.ano) {
        return Err(format!(
            "o PDF é o parecer {}/{}, e não o da lista",
            numero.0, numero.1
        ));
    }
    let (fim, frase) = linhas
        .iter()
        .enumerate()
        .rev()
        .find_map(|(i, l)| FIM.find(l).map(|m| (i, m.as_str())))
        .ok_or("sem o \"É o parecer.\" do fim")?;
    let mut corpo: Vec<&str> = Vec::new();
    for l in &linhas[inicio..fim] {
        // Uma linha vazia só entre os parágrafos.
        if !l.is_empty() || corpo.last().is_some_and(|u| !u.is_empty()) {
            corpo.push(l);
        }
    }
    let frase = format!("{frase}.");
    corpo.push(&frase);
    let mut ementa = coberto(&assunto(&e.ementa)).0;
    let (mut corpo, conferir_nome) = coberto(&corpo.join("\n"));
    Marcas::default().fechar(&mut [&mut ementa, &mut corpo]);
    Ok(Lido {
        ementa,
        corpo,
        conferir_nome,
    })
}

/// O texto com "XXXX" no lugar da inscrição estadual (CAGEP) e do nome ligado a ela e do número do processo,
/// e sem o nome de pessoas (D-PICON-6); e se alguma inscrição foi coberta sem que o nome ao lado dela fosse reconhecido.
fn coberto(texto: &str) -> (String, bool) {
    // "empresa FICTÍCIA PEÇAS LTDA, inscrita no CAGEP sob o nº 19.000.000-0"
    static NOME_INSCRITA: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(
            r"(?i)(\bempresa\s+)[^,;:]{2,100}?(,?\s+inscrit[ao]\s+no\s+CAGEP\s+sob\s+o\s+n[º°o.]*\s*)19\.\d{3}\.\d{3}-\d\b",
        )
        .unwrap()
    });
    // "(F I FICTÍCIO – 19.000.000-0)"
    static NOME_E_NUMERO: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"\([^()]{2,100}?(\s*[-–]\s*)19\.\d{3}\.\d{3}-\d\s*\)").unwrap()
    });
    static INSCRICAO: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"\b19\.\d{3}\.\d{3}-\d\b").unwrap());
    static PROCESSO: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"\b\d{5}\.\d{6}/\d{4}-\d{2}\b").unwrap());
    let t = NOME_INSCRITA.replace_all(texto, "${1}XXXX${2}XXXX");
    let t = NOME_E_NUMERO.replace_all(&t, "(XXXX${1}XXXX)");
    let conferir = INSCRICAO.is_match(&t);
    let t = INSCRICAO.replace_all(&t, "XXXX");
    let t = PROCESSO.replace_all(&t, "XXXX");
    (sem_dados_pessoais(&t, &[]), conferir)
}

#[cfg(test)]
mod tests {
    use super::*;

    // Um parecer no formato dos PDFs (`pdftotext -layout`), cortado, com o nome e os números trocados por fictícios.
    const PARECER: &str = include_str!("../tests/fixtures/pi-unatri.txt");

    fn da_lista(numero: u32) -> Entrada {
        Entrada {
            numero,
            ano: 2024,
            titulo: String::new(),
            url: None,
            publicacao: String::new(),
            ementa: "ASSUNTO: ICMS. Consulta do CNPJ 11.222.333/0001-81.".to_string(),
        }
    }

    #[test]
    fn o_cpf_e_o_cnpj_ganham_a_mesma_marca_na_ementa_e_no_corpo() {
        let t = PARECER.replace(
            "É o Parecer.",
            "O CNPJ 11444777000161, o CNPJ 11222333000181 e o CPF 123.456.789-09.\nÉ o Parecer.",
        );
        let l = ler(&t, &da_lista(903)).unwrap();
        assert_eq!(l.ementa, "ICMS. Consulta do CNPJ [CNPJ 1].");
        assert!(
            l.corpo
                .contains("O CNPJ [CNPJ 2], o CNPJ [CNPJ 1] e o CPF [CPF 1]."),
            "{}",
            l.corpo
        );
    }

    #[test]
    fn o_corpo_vai_do_numero_ao_e_o_parecer() {
        let l = ler(PARECER, &da_lista(903)).unwrap();
        assert!(
            l.corpo
                .starts_with("PARECER SEFAZ-PI/SUPREC/UNATRI/GETRI Nº 903/2024\n\nASSUNTO: ICMS."),
            "{}",
            l.corpo
        );
        assert!(
            l.corpo.ends_with("respondida a consulta.\n\nÉ o Parecer."),
            "{}",
            l.corpo
        );
        // O número da página sai; o "21" do texto, sozinho na linha, fica.
        assert!(
            l.corpo.contains("nº 21.866/2023.\n\nAs mercadorias"),
            "{}",
            l.corpo
        );
        assert!(l.corpo.contains("alíquota de\n21\npor cento"));
        assert!(!l.corpo.contains("\n\n\n"));
    }

    #[test]
    fn o_consulente_e_o_processo_ficam_cobertos() {
        let l = ler(PARECER, &da_lista(903)).unwrap();
        assert!(
            l.corpo.contains("Processo nº\nXXXX, formulou"),
            "{}",
            l.corpo
        );
        assert!(
            l.corpo
                .contains("da empresa XXXX, inscrita no CAGEP sob o nº XXXX, para operar"),
            "{}",
            l.corpo
        );
        assert!(
            l.corpo.contains("do consulente (XXXX – XXXX) têm"),
            "{}",
            l.corpo
        );
        assert!(!l.corpo.contains("FICTÍCI"));
        assert!(!l.conferir_nome);
        // O CNAE e o decreto não são dados do consulente.
        assert!(l.corpo.contains("CNAE 4530-7/01") && l.corpo.contains("nº 975/2019"));
    }

    #[test]
    fn a_inscricao_sem_o_nome_ao_lado_avisa() {
        let (t, conferir) = coberto("a FICTÍCIA LTDA, de inscrição estadual 19.000.000-0, vendeu");
        assert_eq!(t, "a FICTÍCIA LTDA, de inscrição estadual XXXX, vendeu");
        assert!(conferir);
        // A pessoa que o texto apresenta sai; a empresa fica.
        assert_eq!(
            coberto("o sócio Fulano de Tal vendeu à FICTÍCIA LTDA").0,
            "o sócio [NOME OMITIDO] vendeu à FICTÍCIA LTDA"
        );
    }

    #[test]
    fn o_parecer_de_outro_numero_ou_sem_as_marcas_fica_de_fora() {
        let e = ler(PARECER, &da_lista(904)).unwrap_err();
        assert!(e.contains("903/2024"), "{e}");
        assert!(ler("(PDF sem texto)", &da_lista(903)).is_err());
        assert!(
            ler(
                &PARECER.replace("É o Parecer", "Atenciosamente"),
                &da_lista(903)
            )
            .is_err()
        );
    }

    #[test]
    fn a_informacao_tambem_fecha_o_parecer() {
        let t = PARECER.replace(
            "É o Parecer. À consideração superior.",
            "É a informação, ora submetida à superior consideração.",
        );
        assert!(
            ler(&t, &da_lista(903))
                .unwrap()
                .corpo
                .ends_with("\n\nÉ a informação.")
        );
    }

    #[test]
    fn o_assunto_sai_sem_o_rotulo() {
        assert_eq!(assunto("ASSUNTO: ICMS. Consulta."), "ICMS. Consulta.");
        assert_eq!(assunto("ASSUNTOS: ICMS e ITCMD."), "ICMS e ITCMD.");
    }
}
