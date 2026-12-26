//! diario — o Diário Oficial do Estado do Maranhão (`www.diariooficial.ma.gov.br`), a fonte dos acórdãos do TARF
//! (`acordaos.rs`) e das soluções de consulta (`consultas.rs`). Estudo: `docs/ESTUDO-MA-Consultas-Acordaos.md`.
//!
//! A BUSCA (D-TARFMA-2, D-MACON-2) — `ajax.busca.php`, uma frase exata por ano, devolve em JSON um cartão por trecho
//! achado, com o código da edição (`EX20261222`: o caderno e a data). Vai à rede em toda rodada.
//!
//! A EDIÇÃO — `download.php?arqv=1&arq=<código>`, um PDF em que se misturam a página inteira e as duas colunas, lido pelo
//! [`auli_scraper_kit::pdf::texto_em_faixas`]. É pedida uma vez: o cache, um só para as duas coleções (`cache/diario/`),
//! guarda o texto, não o PDF. Mudar o `kit::pdf` pede apagar esse cache.

use std::collections::BTreeSet;
use std::sync::LazyLock;
use std::thread::sleep;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use anyhow::{Context, Result, anyhow, bail};
use auli_scraper_kit::{build_agent, cache, clean, pdf};
use regex::{Captures, Regex};
use serde::Deserialize;
use ureq::Agent;

const HOST: &str = "https://www.diariooficial.ma.gov.br";
const CACHE: &str = "diario";
/// O corte de ano das duas coleções (D-TARFMA-1, D-MACON-1).
pub(crate) const ANO_MINIMO: i32 = 2020;
/// Antes de cada pedido (D-FROTA-ROBOTS).
const CORTESIA: Duration = Duration::from_secs(1);
const TENTATIVAS: u32 = 3;
/// O maior PDF das 222 edições baixadas em 25/12/2026 tem 8,8 MB, perto do limite padrão do ureq (10 MB).
const LIMITE: u64 = 100 * 1024 * 1024;
const MAX_FALHAS_SEGUIDAS: usize = 5;

/// Uma edição baixada: o código e o texto.
#[derive(Debug)]
pub(crate) struct Edicao {
    pub codigo: String,
    pub texto: String,
}

/// As edições lidas e as que não vieram, com o motivo.
type Lidas = (Vec<Edicao>, Vec<(String, String)>);

/// O acesso ao Diário; sem agente, é o `--usecache`: só o cache.
pub(crate) struct Diario<'a> {
    agente: Option<Agent>,
    data_dir: &'a str,
}

impl<'a> Diario<'a> {
    pub fn novo(data_dir: &'a str, use_cache: bool) -> Self {
        Diario {
            agente: (!use_cache)
                .then(|| build_agent(crate::ma::USER_AGENT, Some(Duration::from_secs(120)))),
            data_dir,
        }
    }

    /// Os códigos das edições do caderno do Executivo que trazem a frase, de [`ANO_MINIMO`] até hoje, em ordem de data.
    pub fn buscar(&self, frase: &str) -> Result<BTreeSet<String>> {
        let hoje = ano_corrente();
        let mut out = BTreeSet::new();
        for ano in ANO_MINIMO..=hoje {
            let url = url_da_busca(frase, ano);
            let json = match &self.agente {
                None => self.do_cache(&url)?,
                Some(agente) => String::from_utf8(baixar(agente, &url)?)
                    .with_context(|| format!("{url}: a resposta não está em UTF-8"))?,
            };
            out.extend(edicoes(&json).with_context(|| format!("a busca por {frase:?} em {ano}"))?);
            if self.agente.is_some() {
                cache::write(self.data_dir, CACHE, &url, &json);
            }
        }
        Ok(out)
    }

    /// O texto de cada edição e as que não vieram, com o motivo. Para com [`MAX_FALHAS_SEGUIDAS`] em sequência.
    pub fn ler(&self, codigos: &BTreeSet<String>) -> Result<Lidas> {
        let (mut lidas, mut falhas) = (Vec::new(), Vec::new());
        let mut seguidas = 0;
        for codigo in codigos {
            match self.edicao(codigo) {
                Ok(texto) => {
                    seguidas = 0;
                    lidas.push(Edicao {
                        codigo: codigo.clone(),
                        texto,
                    });
                }
                Err(e) => {
                    falhas.push((codigo.clone(), format!("{e:#}")));
                    seguidas += 1;
                    if seguidas == MAX_FALHAS_SEGUIDAS {
                        mostrar("❌", &falhas);
                        bail!(
                            "{MAX_FALHAS_SEGUIDAS} edições falharam em sequência: nada foi gravado. O texto das que já \
                             vieram está no cache, e a próxima rodada continua dele"
                        );
                    }
                }
            }
        }
        Ok((lidas, falhas))
    }

    /// O texto de uma edição: do cache, se já veio; senão da rede.
    fn edicao(&self, codigo: &str) -> Result<String> {
        let url = url_da_edicao(codigo);
        if let Some(t) = cache::read(self.data_dir, CACHE, &url) {
            return Ok(t);
        }
        let Some(agente) = &self.agente else {
            return self.do_cache(&url);
        };
        let texto = pdf::texto_em_faixas(&baixar(agente, &url)?)?;
        if texto.trim().is_empty() {
            bail!("o PDF não tem texto");
        }
        cache::write(self.data_dir, CACHE, &url, &texto);
        Ok(texto)
    }

    fn do_cache(&self, url: &str) -> Result<String> {
        cache::read(self.data_dir, CACHE, url)
            .ok_or_else(|| anyhow!("cache miss para {url} (modo --usecache, sem rede)"))
    }
}

pub(crate) fn mostrar(marca: &str, itens: &[(String, String)]) {
    for (item, motivo) in itens {
        eprintln!("{marca} {item}: {motivo}");
    }
}

/// Os bytes de um GET: 1 s antes de cada pedido, um por vez, 3 tentativas.
fn baixar(agente: &Agent, url: &str) -> Result<Vec<u8>> {
    let mut ultimo = anyhow!("sem tentativa");
    for tentativa in 1..=TENTATIVAS {
        // 1 s, 5 s e 10 s.
        sleep(CORTESIA.max(Duration::from_secs(5) * (tentativa - 1)));
        println!("Fetching: {url}");
        match agente
            .get(url)
            .call()
            .and_then(|mut r| r.body_mut().with_config().limit(LIMITE).read_to_vec())
        {
            Ok(b) if !b.is_empty() => return Ok(b),
            Ok(_) => ultimo = anyhow!("resposta vazia"),
            Err(e) => ultimo = anyhow!(e),
        }
        eprintln!("⚠️  {url}: tentativa {tentativa} de {TENTATIVAS} falhou ({ultimo})");
    }
    Err(anyhow!("{TENTATIVAS} tentativas falharam: {ultimo}"))
}

fn url_da_busca(frase: &str, ano: i32) -> String {
    let mut termo = String::new();
    for b in format!("\"{frase}\"").bytes() {
        if b.is_ascii_alphanumeric() || b"-_.~".contains(&b) {
            termo.push(b as char);
        } else {
            termo.push_str(&format!("%{b:02X}"));
        }
    }
    format!("{HOST}/ajax.busca.php?termo={termo}&datai={ano}-01-01&dataf={ano}-12-31")
}

fn url_da_edicao(codigo: &str) -> String {
    format!("{HOST}/download.php?arqv=1&arq={codigo}")
}

/// O `link` de um documento: a edição, na página em que ele começa (D-TARFMA-10, D-MACON-6).
pub(crate) fn link(codigo: &str, pagina: usize) -> String {
    format!("{}#page={pagina}", url_da_edicao(codigo))
}

#[derive(Deserialize)]
struct Resposta {
    busca: Busca,
}

#[derive(Deserialize)]
struct Busca {
    erro: bool,
    #[serde(default)]
    es_html: String,
    /// Quantas edições a busca achou, de todos os cadernos.
    total: usize,
}

/// Os códigos das edições do Executivo (`EX…`) numa resposta da busca. Erro se ela não traz todas as edições que diz ter: um
/// pedido traz no máximo 100, e o ano com mais acórdãos teve 50. O `totalFragmentos` não serve para conferir: conta só os
/// trechos que vieram.
fn edicoes(json: &str) -> Result<BTreeSet<String>> {
    static CARTAO: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"setModal\('[^']*','(?:[^']*)','([A-Z]+\d{8})\w*'").unwrap());
    let busca = serde_json::from_str::<Resposta>(json)
        .context("a resposta da busca não é o JSON esperado")?
        .busca;
    if busca.erro {
        bail!("a busca do Diário respondeu com erro");
    }
    let edicoes: BTreeSet<&str> = CARTAO
        .captures_iter(&busca.es_html)
        .map(|c| c.get(1).unwrap().as_str())
        .collect();
    if edicoes.len() != busca.total {
        bail!(
            "a busca do Diário diz ter {} edições e trouxe {}: a página mudou, ou passou a vir em partes?",
            busca.total,
            edicoes.len()
        );
    }
    Ok(edicoes
        .into_iter()
        .filter(|c| c.starts_with("EX"))
        .map(str::to_string)
        .collect())
}

/// O dia de hoje, contado de 01/01/1970.
fn hoje() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_secs() as i64 / 86_400)
}

fn ano_corrente() -> i32 {
    let mut ano = 1970;
    while dia(ano + 1, 1, 1) <= hoje() {
        ano += 1;
    }
    ano
}

/// O dia de uma data, contado de 01/01/1970 (o algoritmo `days_from_civil`, de Howard Hinnant).
fn dia(ano: i32, mes: u32, dia: u32) -> i64 {
    let a = i64::from(if mes <= 2 { ano - 1 } else { ano });
    let era = a.div_euclid(400);
    let yoe = a - era * 400;
    let m = i64::from(mes);
    let doy = (153 * (if m > 2 { m - 3 } else { m + 9 }) + 2) / 5 + i64::from(dia) - 1;
    era * 146_097 + yoe * 365 + yoe / 4 - yoe / 100 + doy - 719_468
}

/// "EX20261222" → (2026, 12, 22).
pub(crate) fn data_da_edicao(codigo: &str) -> (i32, u32, u32) {
    let n = |r: std::ops::Range<usize>| codigo.get(r).and_then(|s| s.parse::<u32>().ok());
    (
        n(2..6).unwrap_or(0) as i32,
        n(6..8).unwrap_or(0),
        n(8..10).unwrap_or(0),
    )
}

/// O dia de uma edição, contado de 01/01/1970.
pub(crate) fn dia_da_edicao(codigo: &str) -> i64 {
    let (a, m, d) = data_da_edicao(codigo);
    dia(a, m, d)
}

// ───────────────────────────── o texto ─────────────────────────────

/// Uma linha da edição, com a página do PDF em que está.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Linha {
    pub pagina: usize,
    pub texto: String,
}

/// As linhas de uma edição sem o alto das páginas ("14 TERÇA - FEIRA, 22 - DEZEMBRO - 2026", "D.O. PODER EXECUTIVO"), que
/// na página ímpar cai no meio do texto, no alto da coluna da direita, e sem as linhas de tabela das outras matérias da
/// página que entram no meio de um acórdão ou de uma solução: só telefone e e-mail, ou só data, com o cargo ou o setor
/// ("(99)999999999 fulano@exemplo", "AGENTE DA RECEITA ESTADUAL 14/12/2022", "11/12/2017" / "DÁRIO", de "FAZENDÁRIO").
pub(crate) fn linhas(texto: &str) -> Vec<Linha> {
    static ALTO: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(
            r"(?x)^(?: D\.O\.\s*PODER\ EXECUTIVO
              | (?:\d{1,3}\s+)? (?:SEGUNDA|TER[ÇC]A|QUARTA|QUINTA|SEXTA|S[ÁA]BADO|DOMINGO) \s*(?:-\s*FEIRA)?\s*,?
                \s*\d{1,2}º?\s*-\s*\p{L}+\s*-\s*\d{4}(?:\s+\d{1,3})? )$",
        )
        .unwrap()
    });
    static TABELA: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(
            r"(?x)^(?: (?:(?:\(\d{2}\)\s*[\d-]{8,10}|\S+@\S+)\s*)+
              | (?:[\p{Lu}\ /]+\ )?\d{2}/\d{2}/\d{4}(?:\ [\p{Lu}\ /]+)? | (?:FAZEN)?DÁRIO )$",
        )
        .unwrap()
    });
    let mut out = Vec::new();
    for (i, pagina) in texto.split('\u{c}').enumerate() {
        let n = i + 1;
        // O hífen que não quebra (U+2011), das edições de 2021 e 2022, e o opcional (U+00AD), no fim da linha.
        let ls: Vec<String> = pagina
            .lines()
            .map(|l| clean(&l.replace(['\u{2011}', '\u{ad}'], "-")))
            .collect();
        for l in ls {
            // O número da página, quando vem numa linha só dele.
            if !l.is_empty()
                && !ALTO.is_match(&l)
                && !TABELA.is_match(&l)
                && l != n.to_string()
                && l != format!("{n:02}")
            {
                out.push(Linha {
                    pagina: n,
                    texto: l,
                });
            }
        }
    }
    out
}

/// As linhas num parágrafo só, com a palavra partida no fim da linha refeita ("Opera-" / "ções", "SUBS-" / "TITUIÇÃO"). O
/// hífen fica quando é da palavra ("negar-" / "lhe", "refere-" / "se", "MVA-" / "ST") ou vem antes de número ou de letra solta. A palavra que o
/// Diário já imprimiu partida no meio da linha ("lan- çamento") também é refeita.
pub(crate) fn junto<'a>(ls: impl IntoIterator<Item = &'a str>) -> String {
    static MAIUSCULAS: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"(?:^|[^\p{L}])\p{Lu}{2,}$").unwrap());
    static CONTINUA: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"^\p{Lu}{2,}(?:\P{L}|$)").unwrap());
    static DA_PALAVRA: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"^(?:ST\b|MARANHÃO)").unwrap());
    // "art. 321-" / "M".
    static NUMERO_COM_HIFEN: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\d-$").unwrap());
    static PARTIDA: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"(\p{L}+)- (\p{Ll}{2,})").unwrap());
    let mut out = String::new();
    for l in ls.into_iter().filter(|l| !l.is_empty()) {
        let antes = out
            .strip_suffix('-')
            .filter(|a| a.ends_with(char::is_alphabetic));
        if let Some(antes) = antes {
            let partida = if l.starts_with(char::is_lowercase) {
                !pronome(antes, l)
            } else {
                // "negar-" / "-lhe provimento".
                l.starts_with('-')
                    || MAIUSCULAS.is_match(antes) && CONTINUA.is_match(l) && !DA_PALAVRA.is_match(l)
            };
            if partida {
                out.pop();
            }
        } else if !out.is_empty() && !out.ends_with('/') && !NUMERO_COM_HIFEN.is_match(&out) {
            out.push(' ');
        }
        out.push_str(l);
    }
    PARTIDA
        .replace_all(&out, |c: &Captures| match &c[2] {
            "ou" => c[0].to_string(),
            l if pronome(&c[1], l) => format!("{}-{l}", &c[1]),
            l => format!("{}{l}", &c[1]),
        })
        .into_owned()
}

/// O hífen é o do pronome: "negar-" / "lhe" e "refere-" / "se", mas não "deta-" / "lhe", "ba-" / "se" nem "hipóte-" / "se".
fn pronome(antes: &str, l: &str) -> bool {
    static VERBO: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"(?:^|\P{L})(?:\p{L}*[rz]|[a-zç]{3,}[aem])$").unwrap());
    static SE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^se(?:\P{L}|$)").unwrap());
    antes.ends_with('r') && l.starts_with("lhe") || VERBO.is_match(antes) && SE.is_match(l)
}

/// "São Luís (MA), 15 de outubro de 2026", com a posição em que começa: a data que fecha o acórdão e a solução.
pub(crate) struct Fecho {
    pub inicio: usize,
    pub texto: String,
    /// (dia, mês, ano); `None` se a data não existe ("23 de junho de 20221").
    pub data: Option<(u32, u32, i32)>,
}

pub(crate) fn fecho(texto: &str) -> Option<Fecho> {
    static FECHO: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(
            r"(?i)S[ãa]o\s*Lu[íi]s\s*(?:\(\s*MA\s*\)|[-/]\s*MA)?\s*,?\s*(\d{1,2})\s*[º°]?\s*(?:de)?\s*(\p{L}+)\s*de\s*(\d{4,5})",
        )
        .unwrap()
    });
    const MESES: [&str; 12] = [
        "janeiro",
        "fevereiro",
        "março",
        "abril",
        "maio",
        "junho",
        "julho",
        "agosto",
        "setembro",
        "outubro",
        "novembro",
        "dezembro",
    ];
    let c = FECHO.captures(texto)?;
    let data = MESES
        .iter()
        .position(|m| *m == c[2].to_lowercase())
        .and_then(|mes| {
            let (dia, ano) = (c[1].parse::<u32>().ok()?, c[3].parse::<i32>().ok()?);
            ((1..=31).contains(&dia) && ano < 2100).then_some((dia, mes as u32 + 1, ano))
        });
    Some(Fecho {
        inicio: c.get(0).unwrap().start(),
        texto: c[0].to_string(),
        data,
    })
}

/// "15/10/2026".
pub(crate) fn data_curta((dia, mes, ano): (u32, u32, i32)) -> String {
    format!("{dia:02}/{mes:02}/{ano}")
}

/// Um trecho curto, para as mensagens.
pub(crate) fn trecho(s: &str) -> String {
    s.chars().take(80).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    const BUSCA: &str = include_str!("../tests/fixtures/ma-diario-busca.json");

    #[test]
    fn a_busca_da_as_edicoes_do_executivo_e_recusa_a_resposta_incompleta() {
        // Dois trechos da mesma edição e um do caderno de Terceiros.
        assert_eq!(
            edicoes(BUSCA).unwrap(),
            BTreeSet::from(["EX20261222".to_string()])
        );
        // Mais edições do que cabem num pedido: o `totalFragmentos` segue igual ao número de trechos que vieram.
        let falta = BUSCA.replace(r#""total":2"#, r#""total":691"#);
        assert!(
            edicoes(&falta)
                .unwrap_err()
                .to_string()
                .contains("691 edições")
        );
        let erro = BUSCA.replace(r#""erro":false"#, r#""erro":true"#);
        assert!(edicoes(&erro).is_err());
        assert!(edicoes("<html>desafio</html>").is_err());
        // O ano sem nenhuma edição.
        let vazia = r#"{"busca":{"erro":false,"scrollId":"","total":0,"btnLoad":false}}"#;
        assert!(edicoes(vazia).unwrap().is_empty());
    }

    #[test]
    fn os_enderecos_da_busca_e_da_edicao() {
        assert_eq!(
            url_da_busca("Solução de Consulta", 2025),
            "https://www.diariooficial.ma.gov.br/ajax.busca.php?termo=%22Solu%C3%A7%C3%A3o%20de%20Consulta%22\
             &datai=2025-01-01&dataf=2025-12-31"
        );
        assert_eq!(
            link("EX20261222", 14),
            "https://www.diariooficial.ma.gov.br/download.php?arqv=1&arq=EX20261222#page=14"
        );
        assert_eq!(data_da_edicao("EX20261222"), (2026, 12, 22));
        assert_eq!(dia_da_edicao("EX20260301") - dia_da_edicao("EX20260228"), 1);
    }

    #[test]
    fn as_linhas_perdem_o_alto_da_pagina_e_guardam_o_numero_dela() {
        let texto = "fim da 1\n\u{c}2 TERÇA - FEIRA, 22 - DEZEMBRO - 2026\n12\nno meio\n\u{c}3\nQUINTA‑FEIRA,02 ‑ABRIL ‑ 2026\n\
                     D.O. PODER EXECUTIVO\nATO DO PODER EXECUTIVO";
        let ls: Vec<(usize, String)> = linhas(texto)
            .into_iter()
            .map(|l| (l.pagina, l.texto))
            .collect();
        let esperado = [
            (1, "fim da 1"),
            (2, "12"),
            (2, "no meio"),
            (3, "ATO DO PODER EXECUTIVO"),
        ];
        assert_eq!(ls, esperado.map(|(p, t)| (p, t.to_string())));
    }

    #[test]
    fn as_linhas_de_tabela_das_outras_materias_saem() {
        let texto = "Infringência\n(99)999999999 fulano@exemplo\nsicrana@exemplo\n(99)99999-9999 (99)999999999\n\
                     AGENTE DA RECEITA ESTADUAL 14/12/2022\n10/05/2033 CEGAF/TRÂNSITO\n11/12/2017\nDÁRIO\n\
                     aos arts. 30 ao 36\nde 14/12/2022, e\nDECRETO Nº 5, DE 14/12/2022\n14/12/2022.";
        let ls: Vec<String> = linhas(texto).into_iter().map(|l| l.texto).collect();
        assert_eq!(
            ls,
            [
                "Infringência",
                "aos arts. 30 ao 36",
                "de 14/12/2022, e",
                "DECRETO Nº 5, DE 14/12/2022",
                "14/12/2022."
            ]
        );
    }

    #[test]
    fn a_palavra_partida_no_fim_da_linha_volta_a_ser_uma() {
        for (ls, esperado) in [
            (["Opera-", "ções sem nota"], "Operações sem nota"),
            (["negar-", "lhe provimento"], "negar-lhe provimento"),
            (["deta-", "lhe do auto"], "detalhe do auto"),
            (["negar-", "-lhe provimento"], "negar-lhe provimento"),
            (
                ["ICMS. SUBS-", "TITUIÇÃO TRIBUTÁRIA"],
                "ICMS. SUBSTITUIÇÃO TRIBUTÁRIA",
            ),
            (["a MVA-", "ST original"], "a MVA-ST original"),
            (["DO PRO-", "MARANHÃO."], "DO PRO-MARANHÃO."),
            (["os arts. 321-", "M e 12"], "os arts. 321-M e 12"),
            (["crédito/", "débito"], "crédito/débito"),
            (["São Luís -", "MA"], "São Luís - MA"),
            (["do lan- çamento", "em dia"], "do lançamento em dia"),
            (["Isso refere-", "se ao ICMS"], "Isso refere-se ao ICMS"),
            (["a ba-", "se de cálculo"], "a base de cálculo"),
            (["a hipóte-", "se do inciso"], "a hipótese do inciso"),
            (["deve- se ao", "imposto"], "deve-se ao imposto"),
            (
                ["pré- ou pós-paga,", "pré- e pós"],
                "pré- ou pós-paga, pré- e pós",
            ),
            (["fim", "começo"], "fim começo"),
        ] {
            assert_eq!(junto(ls), esperado);
        }
    }

    #[test]
    fn o_hifen_opcional_no_fim_da_linha_tambem_parte_a_palavra() {
        // Como a edição de 14/09/2026 os traz.
        let ls = linhas("com seguran\u{ad}\nça a Procu\u{ad}\nradoria");
        assert_eq!(
            junto(ls.iter().map(|l| l.texto.as_str())),
            "com segurança a Procuradoria"
        );
    }

    #[test]
    fn a_data_que_fecha_o_texto() {
        for (texto, data) in [
            (
                "Instância.São Luís, 15 de março de 2022.",
                Some((15, 3, 2022)),
            ),
            ("São Luís (MA), 1º de outubro de 2025.", Some((1, 10, 2025))),
            ("São Luís/MA, 13 maio de 2026.", Some((13, 5, 2026))),
            // Como o Diário a imprimiu em 3 acórdãos.
            ("São Luís, 23 de junho de 20221.", None),
        ] {
            assert_eq!(fecho(texto).unwrap().data, data, "{texto}");
        }
        assert_eq!(
            fecho("Fim. São Luís, 3 de maio de 2022.").unwrap().inicio,
            5
        );
        assert!(fecho("Procedência: São Luís/MA, Relator").is_none());
        assert_eq!(data_curta((3, 5, 2022)), "03/05/2022");
    }
}
