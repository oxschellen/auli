//! consultas — as respostas às consultas tributárias da SEFAZ-MT, hoje a cargo da UDCR/UNERC (Unidade de Divulgação e
//! Consultoria de Normas da Receita Pública). Estudo e decisões D-MTCON-1..10:
//! `docs/ESTUDO-MT-Consultas-Acordaos.md` (§4).
//!
//! FONTE (D-MTCON-1) — a base Domino `respostaconsulta.nsf`, pública. A view `ConsultaData`, em XML, dá a data da
//! aprovação, os assuntos, o número e o identificador (UNID) de cada documento; o texto vem da página de cada um, em
//! Windows-1252.
//!
//! PRIVACIDADE (D-MTCON-2) — a base tem outra view, por interessado, com o nome e o CNPJ do consulente ao lado do
//! número da consulta, que o texto publicado esconde. Este módulo NUNCA a lê: a única view pedida é a [`VIEW`].
//!
//! RECORTE (D-MTCON-3) — o ano do número, de 2020 em diante, não o da data de aprovação.
//!
//! IDENTIDADE (D-MTCON-4..6) — (área, número, sufixo, ano): até 2023 as áreas numeravam em paralelo. O número da view
//! é conferido com o do título do documento ([`resolver`]). Duas páginas da mesma consulta viram um documento.
//!
//! DOCUMENTO (D-MTCON-4, -7..9) — título `Informação UDCR/UNERC nº 099/2026` ou `Solução de Consulta UDCR/UNERC nº
//! 207/2026`, com a área antes do número, porque a ordem da lista sai do que vem depois da última barra; `ementa` = a da
//! tabela do começo do texto, quando há; `trilha` = os assuntos da view; `## corpo` = do título até a data, sem as
//! assinaturas. A página que traz duas informações ("Vide abaixo a Informação n° …", o desmembramento de 2020 a 2022)
//! é um documento só, com o número da primeira: a segunda não tem página própria na base. O `## resumo` é a sinopse
//! do `auli-collections mt sinopse`.
//!
//! INCREMENTAL — a view vai sempre à rede, inteira (a lição do SC, PR #248); a consulta cujo UNID já está no `link` de
//! um `.md` nem baixa a página. As páginas ficam em `cache/consultas/`: a rodada que caiu retoma sem baixar de novo. O
//! `--usecache` lê a view e as páginas do cache, sem rede.

use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::Path;
use std::sync::LazyLock;
use std::thread::sleep;
use std::time::Duration;

use anyhow::{Context, Result, anyhow, bail};
use regex::Regex;

use auli_contract::mddoc::{self, DocHeader};
use auli_scraper_kit::html::{Opcoes, html_para_texto};
use auli_scraper_kit::pessoais::Marcas;
use auli_scraper_kit::{cache, clean_decoded, docs};

const BASE: &str = "https://app1.sefaz.mt.gov.br/sistema/legislacao/respostaconsulta.nsf";
/// A única view lida (D-MTCON-2).
const VIEW: &str = "ConsultaData";
const POR_PAGINA: usize = 1000;
const DOCS_DIR: &str = "../data/mt/docs/consultas";
/// Consultas por ano na rodada anterior: a view não encolhe.
const ESTADO: &str = "consultas-indice.json";
const ANO_MINIMO: u32 = 2020;
const SEPARADOR_TRILHA: &str = " · ";
/// Antes de cada pedido (D-FROTA-ROBOTS).
const CORTESIA: Duration = Duration::from_secs(1);
const TENTATIVAS: u32 = 3;
/// A espera antes da 2ª tentativa; dobra na 3ª.
const ESPERA: Duration = Duration::from_secs(5);
const MAX_FALHAS_SEGUIDAS: usize = 5;
/// Nome, cargo, "De acordo" e "Aprovada" de quem assina: 7 a 12 linhas nas 163 páginas do estudo.
const MAX_ASSINATURAS: usize = 16;

/// As áreas que respondem desde 2020. A primeira sigla basta: a segunda vem com erros ("CDCR/SUNOR", "UDCR/UERC").
const AREAS: [&str; 5] = [
    "CRDI/SUNOR",
    "CDDF/SUIRP",
    "CDCR/SUCOR",
    "CCAD/SUIRP",
    "UDCR/UNERC",
];
/// As grafias erradas da primeira sigla, ou as duas siglas trocadas, que a fonte usa: a 238/2020, a 010/2023 e a
/// 127/2025.
const GRAFIAS: [(&str, &str); 3] = [
    ("GDDF", "CDDF/SUIRP"),
    ("UCDCR", "UDCR/UNERC"),
    ("UNERC", "UDCR/UNERC"),
];
/// A CRDI/SUNOR virou CDCR/SUCOR em 2021, e a view guarda o nome antigo em quatro informações do ano novo (a 056/2021):
/// a numeração da CDCR/SUCOR tem a lacuna delas, e vale o título.
const RENOMEADA: (&str, &str) = ("CRDI/SUNOR", "CDCR/SUCOR");
/// O ano da primeira Solução de Consulta (a 186/2026). Antes dele, a base só tem Informação.
const ANO_DAS_SOLUCOES: u32 = 2026;

/// Uma linha de documento da view.
#[derive(Debug, Clone, PartialEq)]
struct Entrada {
    unid: String,
    /// Data da aprovação, `AAAAMMDD`.
    data: String,
    assuntos: Vec<String>,
    /// Como a view o escreve: `207/2026-UDCR/UNERC`, e os malformados (`068/202-UDCR/UNERC`, `137`).
    numero: String,
}

impl Entrada {
    fn url(&self) -> String {
        format!("{BASE}/0/{}?OpenDocument", self.unid)
    }
    fn ano_da_data(&self) -> u32 {
        self.data
            .get(..4)
            .and_then(|a| a.parse().ok())
            .unwrap_or_default()
    }
    /// O ano que decide se a página é baixada: o do número ou, com o número malformado, o da data.
    fn ano(&self) -> u32 {
        numero(&self.numero).map_or_else(|| self.ano_da_data(), |n| n.ano)
    }
}

/// A identidade de uma consulta. A ordem é ano → área → número.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
struct Numero {
    ano: u32,
    area: &'static str,
    numero: u32,
    sufixo: Option<char>,
}

impl std::fmt::Display for Numero {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{} nº {:03}", self.area, self.numero)?;
        if let Some(s) = self.sufixo {
            write!(f, "-{s}")?;
        }
        write!(f, "/{}", self.ano)
    }
}

/// O que sai da página de uma consulta.
#[derive(Debug, PartialEq)]
struct Lida {
    n: Numero,
    titulo: String,
    ementa: String,
    corpo: String,
}

/// Uma consulta lida e a linha da view de onde veio.
type Pagina<'a> = (&'a Entrada, Lida);

#[derive(Default)]
struct Relatorio {
    fora: Vec<(String, String)>,
    falhas: Vec<(String, String)>,
    nao_tentadas: usize,
}

pub fn run(data_dir: &str, use_cache: bool) -> Result<()> {
    let agente = (!use_cache)
        .then(|| auli_scraper_kit::build_agent(crate::faqs::UA, Some(Duration::from_secs(60))));

    // 1) A view inteira e as guardas, antes de baixar qualquer página.
    let entradas = listar(|inicio| pagina_da_view(agente.as_ref(), data_dir, inicio))?;
    let total = entradas.len();
    let recorte: Vec<Entrada> = entradas
        .into_iter()
        .filter(|e| e.ano() >= ANO_MINIMO)
        .collect();
    println!(
        "📇 View {VIEW}: {total} páginas, {} de {ANO_MINIMO} em diante.",
        recorte.len()
    );
    conferir_estado(data_dir, &recorte)?;
    if agente.is_some() {
        gravar_estado(data_dir, &recorte)?;
    }

    // 2) As páginas que nenhum `.md` cita.
    let dir = Path::new(DOCS_DIR);
    std::fs::create_dir_all(dir).with_context(|| format!("criar {DOCS_DIR}"))?;
    let na_arvore = unids_na_arvore(dir)?;
    let pendentes: Vec<&Entrada> = recorte
        .iter()
        .filter(|e| !na_arvore.contains(&e.unid))
        .collect();
    let pulados = recorte.len() - pendentes.len();
    let mut r = Relatorio::default();
    let mut lidas: Vec<Pagina> = Vec::new();
    let mut seguidas = 0;
    for (i, e) in pendentes.iter().enumerate() {
        match pagina(agente.as_ref(), data_dir, e) {
            Ok(html) => {
                seguidas = 0;
                match ler(&html, e) {
                    // O número certo pode ser de antes do recorte, quando o da view está malformado.
                    Ok(l) if l.n.ano >= ANO_MINIMO => lidas.push((e, l)),
                    Ok(_) => {}
                    Err(motivo) => r.fora.push((rotulo(e), motivo)),
                }
            }
            Err(erro) => {
                r.falhas.push((rotulo(e), format!("{erro:#}")));
                seguidas += 1;
                if seguidas == MAX_FALHAS_SEGUIDAS {
                    r.nao_tentadas = pendentes.len() - i - 1;
                    eprintln!(
                        "⚠️  {MAX_FALHAS_SEGUIDAS} páginas falharam em sequência: a rodada para aqui, e {} ficam sem \
                         tentar.",
                        r.nao_tentadas
                    );
                    break;
                }
            }
        }
        if (i + 1) % 100 == 0 {
            println!("  … {}/{}", i + 1, pendentes.len());
        }
    }

    // 3) Um documento por consulta, e os `.md` novos, pendentes de sinopse.
    let (unicas, repetidas) = sem_repetidas(lidas, dir, &mut r.fora)?;
    let sem_ementa: Vec<&str> = unicas
        .iter()
        .filter(|(_, l)| l.n.area == "UDCR/UNERC" && l.ementa.is_empty())
        .map(|(_, l)| l.titulo.as_str())
        .collect();
    if !sem_ementa.is_empty() {
        println!(
            "  UDCR/UNERC sem ementa no texto: {}",
            sem_ementa.join(", ")
        );
    }
    let lote: Vec<(DocHeader, String)> = unicas
        .iter()
        .map(|(e, l)| {
            let mut h = mddoc::cabecalho_jurisprudencia(&l.titulo, &l.ementa, &e.url());
            h.trilha = e.assuntos.join(SEPARADOR_TRILHA);
            (h, l.corpo.clone())
        })
        .collect();
    let (criados, _) = mddoc::escrever_lote_se_ausente(dir, &lote)?;
    for titulo in &repetidas {
        println!("  ↪️  {titulo}: segunda página da mesma consulta, pulada.");
    }
    for (rotulo, motivo) in &r.fora {
        eprintln!("  ⤫ {rotulo}: {motivo}");
    }
    for (rotulo, erro) in &r.falhas {
        eprintln!("  ❌ {rotulo}: {erro}");
    }
    docs::relatar(dir, criados, pulados);
    if !r.fora.is_empty() {
        println!(
            "  {} página(s) fora (lista acima). A próxima rodada as relê do cache.",
            r.fora.len()
        );
    }
    if !r.falhas.is_empty() {
        bail!(
            "{} página(s) falharam e {} ficaram sem tentar; a próxima rodada tenta só elas",
            r.falhas.len(),
            r.nao_tentadas
        );
    }
    Ok(())
}

fn rotulo(e: &Entrada) -> String {
    format!("{} ({}, {})", e.numero, e.data, e.unid)
}

// ───────────────────────────── rede ─────────────────────────────

/// Os bytes de um GET: 1 s antes de cada pedido, um por vez, 3 tentativas.
fn baixar(agente: &ureq::Agent, url: &str) -> Result<Vec<u8>> {
    let mut espera = ESPERA;
    let mut ultimo = anyhow!("sem tentativa");
    for tentativa in 1..=TENTATIVAS {
        sleep(CORTESIA);
        match agente
            .get(url)
            .call()
            .and_then(|mut r| r.body_mut().read_to_vec())
        {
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

fn do_cache(data_dir: &str, url: &str) -> Result<String> {
    cache::read(data_dir, "consultas", url)
        .with_context(|| format!("cache miss para {url} (modo --usecache, sem rede)"))
}

/// Uma página da view, em XML (UTF-8). Sempre da rede, fora do `--usecache`.
fn pagina_da_view(agente: Option<&ureq::Agent>, data_dir: &str, inicio: &str) -> Result<String> {
    let url = format!("{BASE}/{VIEW}?ReadViewEntries&ExpandView&Count={POR_PAGINA}&Start={inicio}");
    let Some(agente) = agente else {
        return do_cache(data_dir, &url);
    };
    let xml = String::from_utf8(baixar(agente, &url)?)
        .with_context(|| format!("{url}: a view não é UTF-8"))?;
    cache::write(data_dir, "consultas", &url, &xml);
    Ok(xml)
}

/// A página de uma consulta, do cache ou da rede. Só a que tem o texto vai para o cache.
fn pagina(agente: Option<&ureq::Agent>, data_dir: &str, e: &Entrada) -> Result<String> {
    let url = e.url();
    let Some(agente) = agente else {
        return do_cache(data_dir, &url);
    };
    if let Some(html) = cache::read(data_dir, "consultas", &url) {
        return Ok(html);
    }
    let bytes = baixar(agente, &url)?;
    let html = encoding_rs::WINDOWS_1252.decode(&bytes).0.into_owned();
    if texto_da_pagina(&html).is_none() {
        bail!("{url}: a página não tem o campo Texto");
    }
    cache::write(data_dir, "consultas", &url, &html);
    Ok(html)
}

// ───────────────────────────── a view ─────────────────────────────

static LINHA: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?s)<viewentry position="([\d.]+)"([^>]*)>(.*?)</viewentry>"#).unwrap()
});
static UNID: LazyLock<Regex> = LazyLock::new(|| Regex::new(r#"\bunid="([0-9A-F]{32})""#).unwrap());
static FILHOS: LazyLock<Regex> = LazyLock::new(|| Regex::new(r#"\bchildren="(\d+)""#).unwrap());
static DATAS: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r#"<viewentries toplevelentries="(\d+)""#).unwrap());
static DATA: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"<datetime>(\d{8})[^<]*</datetime>").unwrap());
static TEXTO_DA_COLUNA: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?s)<entrydata columnnumber="(\d+)"[^>]*>\s*<text>(.*?)</text>"#).unwrap()
});

/// A view inteira, da mais recente para a mais antiga. Cada página repete a última linha da anterior. A própria view
/// diz quantas datas tem e quantos documentos há em cada uma: se a soma não bate, a lista está incompleta e a rodada
/// para.
fn listar(mut pedir: impl FnMut(&str) -> Result<String>) -> Result<Vec<Entrada>> {
    let mut entradas = Vec::new();
    let (mut datas, mut anunciados, mut data) = (0, 0, String::new());
    let mut inicio = "1".to_string();
    loop {
        let xml = pedir(&inicio)?;
        let total_datas: usize = DATAS
            .captures(&xml)
            .context("a view não veio no XML esperado")?[1]
            .parse()?;
        let linhas: Vec<regex::Captures> = LINHA.captures_iter(&xml).collect();
        if linhas.first().is_none_or(|l| l[1] != inicio) {
            bail!("a página da view pedida a partir de {inicio} não começa nessa linha");
        }
        let repetida = usize::from(inicio != "1");
        for l in linhas.iter().skip(repetida) {
            if let Some(u) = UNID.captures(&l[2]) {
                let coluna = |n: &str| {
                    TEXTO_DA_COLUNA
                        .captures_iter(&l[3])
                        .find(|c| &c[1] == n)
                        .map(|c| clean_decoded(&c[2]))
                        .unwrap_or_default()
                };
                entradas.push(Entrada {
                    unid: u[1].to_string(),
                    data: data.clone(),
                    assuntos: coluna("1")
                        .split(';')
                        .map(|a| a.trim().to_string())
                        .filter(|a| !a.is_empty())
                        .collect(),
                    numero: coluna("2"),
                });
            } else {
                datas += 1;
                anunciados += match FILHOS.captures(&l[2]) {
                    Some(c) => c[1].parse::<usize>()?,
                    None => 0,
                };
                data = DATA
                    .captures(&l[3])
                    .map(|c| c[1].to_string())
                    .unwrap_or_default();
            }
        }
        if linhas.len() < POR_PAGINA {
            if datas != total_datas || entradas.len() != anunciados {
                bail!(
                    "a view anunciou {total_datas} datas e {anunciados} documentos, e vieram {datas} e {}",
                    entradas.len()
                );
            }
            return Ok(entradas);
        }
        inicio = linhas[linhas.len() - 1][1].to_string();
    }
}

fn por_ano(recorte: &[Entrada]) -> BTreeMap<u32, usize> {
    let mut out = BTreeMap::new();
    for e in recorte {
        *out.entry(e.ano()).or_insert(0) += 1;
    }
    out
}

/// A view não encolhe: um ano com menos páginas que na rodada anterior para a rodada.
fn conferir_estado(data_dir: &str, recorte: &[Entrada]) -> Result<()> {
    let caminho = Path::new(data_dir).join(ESTADO);
    let Ok(texto) = std::fs::read_to_string(&caminho) else {
        return Ok(());
    };
    let antes: BTreeMap<u32, usize> =
        serde_json::from_str(&texto).with_context(|| format!("{} ilegível", caminho.display()))?;
    let agora = por_ano(recorte);
    let menores: Vec<String> = antes
        .iter()
        .filter_map(|(ano, &n)| {
            let m = agora.get(ano).copied().unwrap_or(0);
            (m < n).then(|| format!("{ano}: {n} → {m}"))
        })
        .collect();
    if !menores.is_empty() {
        bail!(
            "a view encolheu desde a rodada anterior ({}); se a SEFAZ-MT tirou páginas mesmo, apague {} e rode de novo",
            menores.join(", "),
            caminho.display()
        );
    }
    Ok(())
}

fn gravar_estado(data_dir: &str, recorte: &[Entrada]) -> Result<()> {
    let caminho = Path::new(data_dir).join(ESTADO);
    auli_contract::arquivo::escrever_atomico(
        &caminho,
        &format!("{}\n", serde_json::to_string_pretty(&por_ano(recorte))?),
    )
    .with_context(|| format!("gravar {}", caminho.display()))
}

// ───────────────────────────── a identidade ─────────────────────────────

/// O ano tem três algarismos no título que o corta ("168/202"): só a view o completa.
const NUMERO: &str =
    r"0*(\d{1,4})\s*(?:-\s*([A-Z])\s*)?[/-]\s*(\d{3,4})\s*[-–—/]?\s*([A-Z]{4,5})\s*/\s*[A-Z]+";
static NUMERO_DA_VIEW: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(&format!(r"(?i)^{NUMERO}$")).unwrap());
/// "INFORMAÇÃO N° 099/2026 – UDCR/UNERC", "SOLUÇÃO DE CONSULTA Nº 207/2026 - UDCR/UNERC", "INFORMAÇÃO Nº :
/// 017/2021-CDDF/SUIRP", "INFORMAÇÃO 0013 /2021 - CCAD/SUIRP/SARP". O nome vem sem as primeiras letras ("NFORMAÇÃO",
/// "FORMAÇÃO"), sem o til, com o circunflexo ou no plural; o fim, com ponto ou com a nota da retificação.
static TITULO: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(&format!(
        r"(?i)^(I?N?FORMAÇ(?:[ÃÂA]O|ÕES)|SOLUÇÃO DE CONSULTA)\s*(?:N\s*[º°o.]*)?\s*:?\s*{NUMERO}(?:/[A-Z-]+)?(?:\s*[-–]\s*Retificad[ao]\b.*)?\.?$"
    ))
    .unwrap()
});
/// O número colado ao ano, sem a barra: "INFORMAÇÃO Nº 1842026 - UDCR/UNERC".
static COLADO: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\b(\d{3})(20\d{2})\b").unwrap());

/// O número dos grupos do [`NUMERO`], a partir do grupo `g`. `None` se a área não é uma das [`AREAS`] nem das
/// [`GRAFIAS`].
fn dos_grupos(c: &regex::Captures, g: usize) -> Option<Numero> {
    let sigla = c[g + 3].to_uppercase();
    Some(Numero {
        numero: c[g].parse().ok()?,
        sufixo: c
            .get(g + 1)
            .and_then(|s| s.as_str().to_uppercase().chars().next()),
        ano: c[g + 2].parse().ok()?,
        area: AREAS
            .into_iter()
            .find(|a| a.starts_with(&sigla))
            .or_else(|| {
                GRAFIAS
                    .into_iter()
                    .find(|(grafia, _)| *grafia == sigla)
                    .map(|(_, a)| a)
            })?,
    })
}

/// O número como a view o escreve; `None` se está malformado.
fn numero(s: &str) -> Option<Numero> {
    dos_grupos(&NUMERO_DA_VIEW.captures(s.trim())?, 1).filter(|n| n.ano >= 1000)
}

/// O nome que o documento usa e o seu número, da linha do título.
fn titulo(linha: &str) -> Option<(&'static str, Numero)> {
    let linha = COLADO.replace(linha, "$1/$2");
    let c = TITULO.captures(&linha)?;
    let nome = if c[1].to_uppercase().starts_with("SOLU") {
        "Solução de Consulta"
    } else {
        "Informação"
    };
    Some((nome, dos_grupos(&c, 2)?))
}

/// O número que vale, entre o da view e o do título (D-MTCON-5): com o da view malformado, o do título, se o ano dele
/// está inteiro; quando só o ano diverge, o que bate com a data da aprovação; com a view no nome antigo da área
/// ([`RENOMEADA`]), o título. O resto não se resolve.
fn resolver(da_view: Option<Numero>, do_titulo: Numero, ano_da_data: u32) -> Option<Numero> {
    let Some(mut v) = da_view else {
        return Some(do_titulo).filter(|t| t.ano >= 1000);
    };
    if (v.area, do_titulo.area) == RENOMEADA {
        v.area = do_titulo.area;
    }
    if v == do_titulo {
        return Some(v);
    }
    let so_o_ano = Numero {
        ano: v.ano,
        ..do_titulo
    } == v;
    [v, do_titulo]
        .into_iter()
        .find(|n| so_o_ano && n.ano == ano_da_data)
}

// ───────────────────────────── o documento ─────────────────────────────

/// O HTML do campo "Texto" da página: do rótulo até o `<hr>` que fecha o formulário.
fn texto_da_pagina(html: &str) -> Option<&str> {
    let (_, texto) = html.split_once(">Texto</font>")?;
    Some(&texto[..texto.rfind("<hr ")?])
}

static TABELA: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?is)<table\b.*?</table>").unwrap());
/// O rótulo da ementa. A 053/2023 escreve "Emeta:"; a 115/2023, "ASSUNTO:".
static ROTULO_EMENTA: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)^\W*(?:eme(?:nta|ta)|assunto)\b[\s:]*").unwrap());
/// A primeira linha que tenta ser o título, mesmo sem se ler: o nome dele, ou um número com a área.
static PARECE_TITULO: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(&format!(r"(?i)^\W*(?:I?N?FORMA|SOLU)|{NUMERO}")).unwrap());

/// Os ícones do Domino que calçam a página (`/icons/ecblank.gif`). As imagens do texto ficam em `…/Texto/…`.
static ICONE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r#"(?i)<img\b[^>]*\bsrc="/icons/[^>]*>"#).unwrap());

fn texto(html: &str) -> String {
    let opcoes = Opcoes {
        base: Some(BASE),
        ..Opcoes::default()
    };
    html_para_texto(&ICONE.replace_all(html, ""), opcoes)
}

/// A consulta de uma página, ou o motivo de ela ficar fora.
fn ler(html: &str, e: &Entrada) -> Result<Lida, String> {
    let html = texto_da_pagina(html).ok_or("a página não tem o campo Texto")?;
    let texto_inteiro = texto(html);
    let todas: Vec<&str> = texto_inteiro.lines().collect();
    let linhas = sem_restos_do_rotulo(&todas);
    let primeira = linhas.first().copied().unwrap_or_default();
    let (nome, n) = match titulo(primeira) {
        Some((nome, do_titulo)) => (
            nome,
            resolver(numero(&e.numero), do_titulo, e.ano_da_data())
                .ok_or_else(|| format!("o título diz {do_titulo}, e a lista, {}", e.numero))?,
        ),
        None => sem_titulo(linhas, e)
            .ok_or_else(|| format!("o texto não começa pelo título: {primeira:?}"))?,
    };
    let mut corpo = sem_assinaturas(linhas)
        .ok_or("o bloco de assinaturas do fim não foi reconhecido")?
        .join("\n");
    let mut ementa = TABELA
        .find(html)
        .map(|t| texto(t.as_str()))
        .filter(|t| ROTULO_EMENTA.is_match(t))
        .map(|t| ROTULO_EMENTA.replace(&t, "").into_owned())
        .unwrap_or_default();
    Marcas::default().fechar(&mut [&mut ementa, &mut corpo]);
    Ok(Lida {
        n,
        titulo: format!("{nome} {n}"),
        ementa,
        corpo,
    })
}

/// As linhas depois dos restos do rótulo "Texto" colados no campo ("xto", "exto", "Texto"), que a 214/2025 traz
/// depois da "Nota Explicativa" da base.
fn sem_restos_do_rotulo<'a>(linhas: &'a [&'a str]) -> &'a [&'a str] {
    let resto = |l: &&str| l.len() >= 3 && "Texto".ends_with(l.trim());
    match linhas.iter().take(4).position(resto) {
        Some(i) => &linhas[i + 1..],
        None => linhas,
    }
}

/// O nome e o número da página que não tem título (começa pela ementa ou pelo relato, como a 135/2025 e a
/// 251/2021): o número da view, se se lê, e "Informação", o único nome antes de [`ANO_DAS_SOLUCOES`]. `None` se
/// alguma linha é um título ou a primeira tenta ser um.
fn sem_titulo(linhas: &[&str], e: &Entrada) -> Option<(&'static str, Numero)> {
    let primeira = linhas.first()?;
    if PARECE_TITULO.is_match(primeira) || linhas.iter().any(|l| titulo(l).is_some()) {
        return None;
    }
    Some((
        "Informação",
        numero(&e.numero).filter(|n| n.ano < ANO_DAS_SOLUCOES)?,
    ))
}

/// A linha que fecha a resposta: "Unidade de Divulgação …, em Cuiabá/MT, 22 de abril de 2026.", ou só a data. O "de"
/// antes do ano falta às vezes, e há data em algarismos ("em 27/05/2022.").
static FECHO: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"(?i)(?:^|cuiab[áa]\b.{0,20}?)\d{1,2}[º°o]?(?:\s+de\s+\p{L}+(?:\s+de)?\s+|/\d{1,2}/)\d{4}\W*$",
    )
    .unwrap()
});
static VISTO: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)^(?:de acordo|aprov(?:o|ad[ao]))\W*$").unwrap());

/// As linhas sem os blocos de assinaturas: o do fim e, na página com duas informações, o que fecha a primeira. `None`
/// se o do fim não é reconhecido.
fn sem_assinaturas<'a>(linhas: &[&'a str]) -> Option<Vec<&'a str>> {
    let mut cortes = vec![0];
    cortes.extend((1..linhas.len()).filter(|&i| titulo(linhas[i]).is_some()));
    cortes.push(linhas.len());
    let mut out = Vec::new();
    for par in cortes.windows(2) {
        let parte = &linhas[par[0]..par[1]];
        match inicio_das_assinaturas(parte) {
            Some(i) => out.extend(&parte[..i]),
            // O título de outra informação citado no meio do texto não fecha nada.
            None if par[1] < linhas.len() => out.extend(parte),
            None => return None,
        }
    }
    Some(out)
}

/// Onde começa o bloco de assinaturas que fecha `parte`: depois da última linha de data ou, sem ela, nas linhas curtas
/// sem ponto (o nome e o cargo) antes do primeiro "De acordo". O bloco tem até [`MAX_ASSINATURAS`] linhas e um "De
/// acordo" ou "Aprovada"; depois da data, basta que todas sejam nome e cargo (a CDDF/SUIRP de 2021 a 2023 não tem o
/// visto).
fn inicio_das_assinaturas(parte: &[&str]) -> Option<usize> {
    let nome = |l: &&str| l.chars().count() <= 100 && !l.ends_with(['.', ':', ';']);
    let vale = |i: &usize| {
        parte.len() - i <= MAX_ASSINATURAS && parte[*i..].iter().any(|l| VISTO.is_match(l))
    };
    let pela_data = parte
        .iter()
        .rposition(|l| FECHO.is_match(l))
        .map(|i| i + 1)
        .filter(|i| {
            vale(i) || (parte.len() - i <= MAX_ASSINATURAS && parte[*i..].iter().all(nome))
        });
    pela_data.or_else(|| {
        let visto = parte.iter().position(|l| VISTO.is_match(l))?;
        let nomes = parte[..visto].iter().rev().take_while(|l| nome(l)).count();
        Some(visto - nomes).filter(vale)
    })
}

// ───────────────────────────── as repetidas ─────────────────────────────

/// Os UNIDs dos `.md` da árvore, do `link` de cada um.
fn unids_na_arvore(dir: &Path) -> Result<HashSet<String>> {
    let mut out = HashSet::new();
    for entrada in std::fs::read_dir(dir)? {
        let caminho = entrada?.path();
        if caminho.extension().is_none_or(|e| e != "md") {
            continue;
        }
        let (h, _, _) = mddoc::parse_doc(&std::fs::read_to_string(&caminho)?)
            .with_context(|| format!("{} ilegível", caminho.display()))?;
        if let Some((_, fim)) = h.link.split_once(".nsf/0/") {
            out.insert(fim.chars().take(32).collect());
        }
    }
    Ok(out)
}

/// Um documento por identidade (D-MTCON-6), e os títulos das páginas repetidas. Entre duas páginas da mesma consulta,
/// fica a de data coerente com o ano do número e, no empate, a primeira da view; a que já está na árvore fica. Duas
/// páginas com o mesmo número e textos diferentes não são a mesma consulta: nenhuma das novas entra, e são listadas.
fn sem_repetidas<'a>(
    lidas: Vec<Pagina<'a>>,
    dir: &Path,
    fora: &mut Vec<(String, String)>,
) -> Result<(Vec<Pagina<'a>>, Vec<String>)> {
    let mut grupos: BTreeMap<Numero, Vec<Pagina>> = BTreeMap::new();
    for (e, l) in lidas {
        grupos.entry(l.n).or_default().push((e, l));
    }
    let (mut unicas, mut repetidas) = (Vec::new(), Vec::new());
    for (n, mut g) in grupos {
        // Estável: no empate, a ordem da view.
        g.sort_by_key(|(e, _)| e.ano_da_data() != n.ano);
        let caminho = dir.join(format!("{}.md", mddoc::slug(&g[0].1.titulo)));
        let na_arvore = if caminho.exists() {
            let md = std::fs::read_to_string(&caminho)?;
            Some(mddoc::parse_doc(&md)?.2)
        } else {
            None
        };
        let referencia = na_arvore.as_deref().unwrap_or(&g[0].1.corpo);
        if !g.iter().all(|(_, l)| parecidos(referencia, &l.corpo)) {
            for (e, _) in &g {
                fora.push((
                    rotulo(e),
                    format!("outra página, de texto diferente, também é {n}"),
                ));
            }
            continue;
        }
        let ficam = usize::from(na_arvore.is_none());
        repetidas.extend(g.iter().skip(ficam).map(|(_, l)| l.titulo.clone()));
        g.truncate(ficam);
        unicas.extend(g);
    }
    Ok((unicas, repetidas))
}

/// Dois textos com 95% das palavras em comum. As 4 duplicatas do estudo têm 98,8% ou mais.
fn parecidos(a: &str, b: &str) -> bool {
    let mut contagem: HashMap<&str, usize> = HashMap::new();
    let mut total = 0;
    for p in a.split_whitespace() {
        *contagem.entry(p).or_default() += 1;
        total += 1;
    }
    let mut comuns = 0;
    for p in b.split_whitespace() {
        total += 1;
        if let Some(n) = contagem.get_mut(p).filter(|n| **n > 0) {
            *n -= 1;
            comuns += 1;
        }
    }
    2 * comuns * 100 >= total * 95
}

#[cfg(test)]
mod tests {
    use super::*;

    const VIEW_XML: &str = include_str!("../tests/fixtures/mt-consultas-view.xml");
    const SOLUCAO: &str = include_str!("../tests/fixtures/mt-consulta-solucao.html");
    const DESMEMBRADA: &str = include_str!("../tests/fixtures/mt-consulta-desmembrada.html");

    fn entrada(numero: &str, data: &str) -> Entrada {
        Entrada {
            unid: "A36A0FDA3C5723B003258ECE004F200F".into(),
            data: data.into(),
            assuntos: vec![],
            numero: numero.into(),
        }
    }

    fn n(area: &'static str, numero: u32, ano: u32) -> Numero {
        Numero {
            ano,
            area,
            numero,
            sufixo: None,
        }
    }

    fn lida(n: Numero, corpo: &str) -> Lida {
        Lida {
            n,
            titulo: format!("Informação {n}"),
            ementa: String::new(),
            corpo: corpo.into(),
        }
    }

    fn pasta(nome: &str) -> std::path::PathBuf {
        let dir = std::env::temp_dir().join(format!("auli-mt-{nome}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn a_view_da_data_assuntos_numero_e_unid() {
        let e = listar(|inicio| {
            assert_eq!(inicio, "1");
            Ok(VIEW_XML.to_string())
        })
        .unwrap();
        assert_eq!(e.len(), 5);
        assert_eq!(e[0].numero, "207/2026-UDCR/UNERC");
        assert_eq!(e[0].data, "20261130");
        assert_eq!(
            e[0].assuntos.join(SEPARADOR_TRILHA),
            "Obrigação Principal · Ativo Imobilizado · Transporte de Mercadorias · Crédito Fiscal"
        );
        assert_eq!(
            e[0].url(),
            "https://app1.sefaz.mt.gov.br/sistema/legislacao/respostaconsulta.nsf/0/A36A0FDA3C5723B003258ECE004F200F?OpenDocument"
        );
        assert_eq!(e[4].data, "20261125");
        assert_eq!(e[4].numero, "204/2026-UDCR/UNERC");
    }

    #[test]
    fn a_view_incompleta_para_a_rodada() {
        let sem_uma = VIEW_XML.replacen(r#"unid="F407B2AFA5298E6903258ECD00766B1F""#, "", 1);
        let erro = listar(|_| Ok(sem_uma.clone())).unwrap_err().to_string();
        assert!(erro.contains("anunciou"), "{erro}");

        let sem_a_segunda_data = VIEW_XML.replace("toplevelentries=\"2\"", "toplevelentries=\"3\"");
        assert!(listar(|_| Ok(sem_a_segunda_data.clone())).is_err());
        assert!(listar(|_| Ok("<html>manutenção</html>".into())).is_err());
    }

    /// Uma data com 1.500 documentos: a 2ª página começa repetindo a última linha da 1ª.
    #[test]
    fn a_segunda_pagina_da_view_continua_a_primeira() {
        let linha = |i: usize| {
            format!(
                r#"<viewentry position="1.{i}" unid="{i:032}" noteid="1"><entrydata columnnumber="2" name="Numero"><text>{i}/2026-UDCR/UNERC</text></entrydata></viewentry>"#
            )
        };
        let pagina =
            |linhas: String| format!(r#"<viewentries toplevelentries="1">{linhas}</viewentries>"#);
        let data = r#"<viewentry position="1" children="1500"><entrydata columnnumber="0"><datetime>20261130</datetime></entrydata></viewentry>"#;
        let primeira = pagina(data.to_string() + &(1..1000).map(linha).collect::<String>());
        let segunda = pagina((999..=1500).map(linha).collect());
        let e = listar(|inicio| match inicio {
            "1" => Ok(primeira.clone()),
            "1.999" => Ok(segunda.clone()),
            outro => panic!("pediu {outro}"),
        })
        .unwrap();
        assert_eq!(e.len(), 1500);
        assert!(e.iter().all(|x| x.data == "20261130"));

        // A 2ª página que não emenda na 1ª: a view mudou no meio da rodada.
        let deslocada = pagina((1000..=1500).map(linha).collect());
        let erro = listar(|i| Ok(if i == "1" { &primeira } else { &deslocada }.clone()));
        assert!(erro.unwrap_err().to_string().contains("não começa"));
    }

    #[test]
    fn o_numero_da_view_e_as_formas_malformadas() {
        for (escrito, esperado) in [
            ("207/2026-UDCR/UNERC", n("UDCR/UNERC", 207, 2026)),
            ("183 /2020 - CRDI /SUNOR", n("CRDI/SUNOR", 183, 2020)),
            ("201/2020 – CRDI/SUNOR", n("CRDI/SUNOR", 201, 2020)),
            ("73/2021-CDDF/SUIRP", n("CDDF/SUIRP", 73, 2021)),
            ("250/2025UDCR/UNERC", n("UDCR/UNERC", 250, 2025)),
            ("039/2021–CDCR/SUNOR", n("CDCR/SUCOR", 39, 2021)),
            // As grafias erradas da primeira sigla, e as siglas trocadas.
            ("221/2025/UNERC/UDCR", n("UDCR/UNERC", 221, 2025)),
            ("171/2024-UCDCR/UNERC", n("UDCR/UNERC", 171, 2024)),
            ("238/2020 - GDDF/SUIRP", n("CDDF/SUIRP", 238, 2020)),
        ] {
            assert_eq!(numero(escrito), Some(esperado), "{escrito}");
        }
        let com_letra = numero("353-A/2022 - CDCR/SUCOR").unwrap();
        assert_eq!(com_letra.to_string(), "CDCR/SUCOR nº 353-A/2022");
        for malformado in [
            "137",
            "017/2021",
            // O ano cortado: na view, o número não se lê, e a data decide.
            "068/202-UDCR/UNERC",
            "095//2026-UDCR/UNERC",
            "046/2024-DCR/UNERC",
            "010/2022 - GCPJ/SUNOR",
            "1.131/2022 - CDDF/SUIRP",
        ] {
            assert_eq!(numero(malformado), None, "{malformado}");
        }
        // Sem número legível, é a data que decide se a página é baixada.
        assert_eq!(entrada("137", "20220614").ano(), 2022);
        assert_eq!(entrada("030/2019 - CDDF/SUIRP", "20250311").ano(), 2019);
    }

    #[test]
    fn o_titulo_do_documento_nas_grafias_da_fonte() {
        for (linha, nome, esperado) in [
            (
                "SOLUÇÃO DE CONSULTA Nº 207/2026 - UDCR/UNERC",
                "Solução de Consulta",
                n("UDCR/UNERC", 207, 2026),
            ),
            (
                "Informação n° 040/2023-CDCR/SUCOR",
                "Informação",
                n("CDCR/SUCOR", 40, 2023),
            ),
            (
                "INFORMAÇÃO 054/2025 – UDCR/UNERC",
                "Informação",
                n("UDCR/UNERC", 54, 2025),
            ),
            (
                "INFORMAÇÃO Nº050/2023 – CDCR/SUCOR",
                "Informação",
                n("CDCR/SUCOR", 50, 2023),
            ),
            (
                "INFORMAÇÃO Nº : 017/2021-CDDF/SUIRP",
                "Informação",
                n("CDDF/SUIRP", 17, 2021),
            ),
            (
                "INFORMAÇÃO 0013 /2021 - CCAD/SUIRP/SARP",
                "Informação",
                n("CCAD/SUIRP", 13, 2021),
            ),
            (
                "INFORMAÇÃO Nº 276/2022 - CDDF/SUIRP/SEFAZ-MT",
                "Informação",
                n("CDDF/SUIRP", 276, 2022),
            ),
            (
                "INFORMAÇÃO Nº 268-2022 - CDDF/SUIRP",
                "Informação",
                n("CDDF/SUIRP", 268, 2022),
            ),
            (
                "INFORMAÇÃO Nº 1131/2022 - CDDF/SUIRP",
                "Informação",
                n("CDDF/SUIRP", 1131, 2022),
            ),
        ] {
            assert_eq!(titulo(linha), Some((nome, esperado)), "{linha}");
        }
        // As grafias da primeira rodada inteira, nas 1.533 páginas.
        let udcr = |numero, ano| n("UDCR/UNERC", numero, ano);
        for (linha, esperado) in [
            ("NFORMAÇÃO Nº 070/2026-UDCR/UNERC", udcr(70, 2026)),
            ("FORMAÇÃO N° 107/2024 - UDCR/UNERC", udcr(107, 2024)),
            ("INFORMAÇÂO Nº 186/2025 - UDCR/UNERC", udcr(186, 2025)),
            (
                "INFORMAÇAO Nº 314/2022-CDCR/SUCOR",
                n("CDCR/SUCOR", 314, 2022),
            ),
            (
                "INFORMAÇÕES N° 171/2021 – CDCR/SUCOR",
                n("CDCR/SUCOR", 171, 2021),
            ),
            ("INFORMAÇÃO Nº 1842026 - UDCR/UNERC", udcr(184, 2026)),
            ("INFORMAÇÃO Nº 0712026-UDCR/UNERC", udcr(71, 2026)),
            ("INFORMAÇÃO Nº 144/2026-UDCR/UNERC.", udcr(144, 2026)),
            (
                "INFORMAÇÃO Nº 064/2025-UDCR/UNERC - Retificada pela Informação nº 175/2025 - UDCR/UNERC.",
                udcr(64, 2025),
            ),
            ("INFORMAÇÃO Nº 127/2025 - UNERC/UDCR", udcr(127, 2025)),
            ("INFORMAÇÃO 012/2023 – UCDCR/UNERC", udcr(12, 2023)),
            (
                "INFORMAÇÃO Nº 238/2020 - GDDF/SUIRP",
                n("CDDF/SUIRP", 238, 2020),
            ),
            // O ano cortado fica como está: só a view o completa.
            ("INFORMAÇÃO 168/202-UDCR/UNERC", udcr(168, 202)),
        ] {
            assert_eq!(titulo(linha), Some(("Informação", esperado)), "{linha}");
        }
        for texto in [
            "Informação nº 224/2020-CRDI/SUNOR que encontra-se transcrita às folhas 07 a 10",
            "INFORMAÇÃO Nº 064/2025-UDCR/UNERC - que trata do diferimento",
            "INFORMAÇÃO Nº 010/2022 - GCPJ/SUNOR",
            "É a informação, ora submetida à superior consideração.",
        ] {
            assert_eq!(titulo(texto), None, "{texto}");
        }
    }

    #[test]
    fn o_numero_que_vale_quando_a_view_e_o_titulo_divergem() {
        let udcr = |numero, ano| n("UDCR/UNERC", numero, ano);
        // A view malformada: vale o título, se o ano dele está inteiro.
        assert_eq!(resolver(None, udcr(68, 2024), 2024), Some(udcr(68, 2024)));
        assert_eq!(resolver(None, udcr(168, 202), 2024), None);
        assert_eq!(
            resolver(Some(udcr(168, 2024)), udcr(168, 202), 2024),
            Some(udcr(168, 2024))
        );
        // A view no nome antigo da área, e o título no novo: vale o título. Ao contrário, não.
        let (crdi, cdcr) = (n("CRDI/SUNOR", 135, 2021), n("CDCR/SUCOR", 135, 2021));
        assert_eq!(resolver(Some(crdi), cdcr, 2021), Some(cdcr));
        assert_eq!(resolver(Some(cdcr), crdi, 2021), None);
        // Só o ano diverge: vale o da data, venha de onde vier.
        assert_eq!(
            resolver(Some(udcr(161, 2026)), udcr(161, 2025), 2026),
            Some(udcr(161, 2026))
        );
        assert_eq!(
            resolver(Some(udcr(161, 2025)), udcr(161, 2026), 2026),
            Some(udcr(161, 2026))
        );
        assert_eq!(resolver(Some(udcr(161, 2024)), udcr(161, 2025), 2026), None);
        // O número ou a área diverge: não se resolve.
        assert_eq!(resolver(Some(udcr(45, 2023)), udcr(54, 2023), 2023), None);
        assert_eq!(
            resolver(Some(udcr(46, 2023)), n("CDCR/SUCOR", 46, 2023), 2023),
            None
        );
    }

    #[test]
    fn a_solucao_de_consulta_com_ementa() {
        let l = ler(SOLUCAO, &entrada("207/2026-UDCR/UNERC", "20261130")).unwrap();
        assert_eq!(l.titulo, "Solução de Consulta UDCR/UNERC nº 207/2026");
        assert!(
            l.ementa
                .starts_with("ICMS – OBRIGAÇÃO PRINCIPAL – ATIVO IMOBILIZADO"),
            "{}",
            l.ementa
        );
        // Os quatro parágrafos da célula, e nada depois da tabela.
        assert!(
            l.ementa
                .contains("As prestações de serviço de transporte de mercadorias")
        );
        assert!(!l.ementa.contains("RELATÓRIO"));
        assert!(
            l.corpo
                .starts_with("SOLUÇÃO DE CONSULTA Nº 207/2026 - UDCR/UNERC\nEmenta: ICMS")
        );
        assert!(l.corpo.ends_with("em Cuiabá/MT, 30 de novembro de 2026."));
        for fora in [
            "Fulana",
            "Beltrana",
            "Sicrano",
            "De acordo",
            "Nota Explicativa",
        ] {
            assert!(!l.corpo.contains(fora), "{fora}");
        }
        // A ementa com o rótulo "ASSUNTO:", como na 115/2023.
        let assunto = SOLUCAO.replace("Ementa:</font>", "ASSUNTO:</font>");
        let a = ler(&assunto, &entrada("207/2026-UDCR/UNERC", "20261130")).unwrap();
        assert_eq!(a.ementa, l.ementa);
    }

    #[test]
    fn o_numero_vira_marca_na_ementa_e_no_corpo() {
        let html = SOLUCAO.replacen(
            "OBRIGAÇÃO PRINCIPAL",
            "CNPJ 11.222.333/0001-81 – CPF 529.982.247-25",
            2,
        );
        let l = ler(&html, &entrada("207/2026-UDCR/UNERC", "20261130")).unwrap();
        assert!(
            l.ementa.starts_with("ICMS – CNPJ [CNPJ 1] – CPF [CPF 1]"),
            "{}",
            l.ementa
        );
        assert!(l.corpo.contains("CNPJ [CNPJ 1] – CPF [CPF 1]"));
        assert!(!l.corpo.contains("11.222.333") && !l.corpo.contains("529.982"));
    }

    #[test]
    fn a_pagina_com_duas_informacoes_perde_os_dois_blocos_de_assinaturas() {
        let l = ler(DESMEMBRADA, &entrada("224/2020 - CRDI/SUNOR", "20200928")).unwrap();
        assert_eq!(l.titulo, "Informação CRDI/SUNOR nº 224/2020");
        assert_eq!(l.ementa, "");
        assert!(l.corpo.contains(
            "em Cuiabá – MT, 28 de setembro de 2020.\nINFORMAÇÃO Nº 016/2021 - CDDF/SUIRP\nÉ oportuno"
        ));
        assert!(
            l.corpo
                .ends_with("em Cuiabá – MT em 22 de janeiro de 2021.")
        );
        for fora in ["Fulana", "FULANO", "Beltrana", "SICRANO", "FTE", "Aprov"] {
            assert!(!l.corpo.contains(fora), "{fora}");
        }
        // A imagem do texto vira o endereço dela; o calço do Domino sai.
        assert!(l.corpo.contains(
            "\n\"https://app1.sefaz.mt.gov.br/sistema/legislacao/respostaconsulta.nsf/0/E66337D6819E59E104258A28006C373F/Texto/0.1650?OpenElement&FieldElemFormat=gif\"\n"
        ));
        assert!(!l.corpo.contains("ecblank"));
    }

    #[test]
    fn a_pagina_que_nao_se_le_fica_fora_com_o_motivo() {
        let e = entrada("208/2026-UDCR/UNERC", "20261130");
        let erro = ler(SOLUCAO, &e).unwrap_err();
        assert!(
            erro.contains("nº 207/2026") && erro.contains("208/2026"),
            "{erro}"
        );
        let e = entrada("207/2026-UDCR/UNERC", "20261130");
        let antes = entrada("135/2025-UDCR/UNERC", "20250529");
        let despacho = SOLUCAO.replace("SOLUÇÃO DE CONSULTA Nº", "DESPACHO Nº");
        for e in [&e, &antes] {
            assert!(ler(&despacho, e).unwrap_err().contains("DESPACHO"));
        }
        // Depois da data, uma frase que não é nome nem cargo, e nenhum visto.
        let sem_visto = SOLUCAO
            .replace("De acordo.", "Encaminhe-se ao interessado para ciência.")
            .replace("Aprovada.", "");
        assert!(ler(&sem_visto, &e).unwrap_err().contains("assinaturas"));
        assert!(ler("<html>erro</html>", &e).is_err());
    }

    #[test]
    fn a_pagina_sem_titulo_tem_o_numero_da_view() {
        let titulo = r#"<b><font size="4" face="Arial">SOLUÇÃO DE CONSULTA Nº 207/2026 - UDCR/UNERC</font></b><br>"#;
        assert!(SOLUCAO.contains(titulo));
        let sem = SOLUCAO.replace(titulo, "");
        let l = ler(&sem, &entrada("135/2025-UDCR/UNERC", "20250529")).unwrap();
        assert_eq!(l.titulo, "Informação UDCR/UNERC nº 135/2025");
        assert!(l.ementa.starts_with("ICMS – OBRIGAÇÃO PRINCIPAL"));
        assert!(l.corpo.starts_with("Ementa: ICMS"), "{}", l.corpo);
        // De 2026 em diante há os dois nomes: a página sem título fica fora.
        let erro = ler(&sem, &entrada("207/2026-UDCR/UNERC", "20261130")).unwrap_err();
        assert!(erro.contains("não começa pelo título"), "{erro}");
        // E a view malformada não dá número nenhum.
        assert!(ler(&sem, &entrada("135", "20250529")).is_err());
        // Sem título no começo, mas com o de outra informação no meio: não é página sem título.
        let fecho = r#"<font size="4" face="Arial">Unidade de Divulgação e Consultoria"#;
        let no_meio = sem.replacen(
            fecho,
            &format!(r#"<b><font size="4" face="Arial">INFORMAÇÃO Nº 016/2021 - CDDF/SUIRP</font></b><br>{fecho}"#),
            1,
        );
        let erro = ler(&no_meio, &entrada("135/2025-UDCR/UNERC", "20250529")).unwrap_err();
        assert!(erro.contains("não começa pelo título"), "{erro}");
    }

    #[test]
    fn os_restos_do_rotulo_e_o_visto_que_falta() {
        let e = entrada("207/2026-UDCR/UNERC", "20261130");
        let certa = ler(SOLUCAO, &e).unwrap();
        let rotulo = r##"<font size="2" color="#336699" face="Verdana">Texto</font><br>"##;
        let (antes, depois) = SOLUCAO.split_once(rotulo).unwrap();
        let nota = &antes[antes.find("<hr width=").unwrap()..];
        for resto in [
            r##"<font size="2" color="#336699" face="Verdana">xto</font><br>"##.to_string(),
            rotulo.to_string(),
            // A 214/2025: a "Nota Explicativa" da base e o rótulo, colados no campo.
            format!("{nota}{rotulo}"),
        ] {
            let colado = format!("{antes}{rotulo}{resto}{depois}");
            assert_eq!(ler(&colado, &e).unwrap(), certa, "{resto}");
        }
        // Sem "De acordo" nem "Aprovada", como na CDDF/SUIRP: depois da data, só nomes e cargos.
        let sem_visto = SOLUCAO.replace("De acordo.", "").replace("Aprovada.", "");
        assert_eq!(ler(&sem_visto, &e).unwrap(), certa);
    }

    #[test]
    fn as_assinaturas_nas_formas_da_fonte() {
        let assinaturas = [
            "Fulana de Tal",
            "FTE",
            "De acordo.",
            "Beltrano",
            "Aprovada.",
        ];
        for fecho in [
            "Unidade de Divulgação, em Cuiabá/MT, 22 de agosto 2024.",
            "Coordenadoria, em Cuiabá – MT, em 27/05/2022.",
            "Superintendência, em Cuiabá/MT, 28de setembro de 2021.",
            "Cuiabá – MT, 1º de março de 2021.",
            // Sem data nenhuma, como na 094/2026.
            "É a informação, ora submetida à superior consideração.",
        ] {
            let mut linhas = vec!["INFORMAÇÃO Nº 001/2026 - UDCR/UNERC", "Texto.", fecho];
            linhas.extend(assinaturas);
            assert_eq!(sem_assinaturas(&linhas).unwrap(), linhas[..3], "{fecho}");
        }
        // Sem o "De acordo", só a "Aprovada" (030/2021).
        let linhas = [
            "Em Cuiabá/MT, 22 de fevereiro de 2021.",
            "Fulana",
            "APROVADA.",
        ];
        assert_eq!(sem_assinaturas(&linhas).unwrap(), linhas[..1]);
        // Sem visto nenhum, só nomes e cargos depois da data (123/2021).
        let linhas = [
            "É a informação, ora submetida à superior consideração.",
            "Coordenadoria, em Cuiabá – MT em 29 de julho de 2021.",
            "FULANO DE TAL",
            "Fiscal de Tributos Estaduais Mat. nº 116744",
            "Coordenador de Documentos e Declarações Fiscais CDDF/SUIRP/SARP",
        ];
        assert_eq!(sem_assinaturas(&linhas).unwrap(), linhas[..2]);
        let mut com_frase = linhas.to_vec();
        com_frase.push("Encaminhe-se ao interessado.");
        assert_eq!(sem_assinaturas(&com_frase), None);
        // O que não parece assinatura não é cortado em silêncio.
        let mut longo = vec!["Em Cuiabá/MT, 22 de fevereiro de 2021."];
        longo.extend(["Mais texto depois da data."; 20]);
        longo.push("Aprovada.");
        assert_eq!(sem_assinaturas(&longo).unwrap(), longo[..21]);
        assert_eq!(sem_assinaturas(&["Texto.", "Fim."]), None);
    }

    #[test]
    fn a_consulta_repetida_vira_um_documento() {
        let dir = pasta("repetidas");
        let id = n("CRDI/SUNOR", 183, 2020);
        let texto = "uma consulta de quarenta palavras ".repeat(10);
        let quase = format!("{texto}fim");
        let (errada, certa) = (
            entrada("183/2020 – CRDI/SUNOR", "20230825"),
            entrada("183 /2020 - CRDI /SUNOR", "20200825"),
        );
        let mut fora = Vec::new();
        // A de data coerente fica, mesmo depois da outra na view.
        let (unicas, repetidas) = sem_repetidas(
            vec![(&errada, lida(id, &texto)), (&certa, lida(id, &quase))],
            &dir,
            &mut fora,
        )
        .unwrap();
        assert_eq!(unicas.len(), 1);
        assert_eq!(unicas[0].0.data, "20200825");
        assert_eq!(repetidas, ["Informação CRDI/SUNOR nº 183/2020"]);
        assert!(fora.is_empty());

        // Na rodada seguinte, a que já está na árvore fica, e a outra é repetida.
        let h = mddoc::cabecalho_jurisprudencia(&unicas[0].1.titulo, "", &certa.url());
        mddoc::escrever_se_ausente(&dir, &h, &quase).unwrap();
        assert!(unids_na_arvore(&dir).unwrap().contains(&certa.unid));
        let (unicas, repetidas) =
            sem_repetidas(vec![(&errada, lida(id, &texto))], &dir, &mut fora).unwrap();
        assert!(unicas.is_empty() && fora.is_empty());
        assert_eq!(repetidas.len(), 1);

        // O mesmo número com outro texto não é repetição: fica fora e é listado.
        let (unicas, repetidas) = sem_repetidas(
            vec![(&errada, lida(id, "outra consulta, sobre outro assunto"))],
            &dir,
            &mut fora,
        )
        .unwrap();
        assert!(unicas.is_empty() && repetidas.is_empty());
        assert_eq!(fora.len(), 1);
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn a_view_que_encolhe_para_a_rodada() {
        let dir = pasta("estado");
        let data_dir = dir.to_str().unwrap();
        let duas = [
            entrada("207/2026-UDCR/UNERC", "20261130"),
            entrada("206/2026-UDCR/UNERC", "20261130"),
        ];
        conferir_estado(data_dir, &duas).unwrap();
        gravar_estado(data_dir, &duas).unwrap();
        conferir_estado(data_dir, &duas).unwrap();
        let erro = conferir_estado(data_dir, &duas[..1]).unwrap_err();
        assert!(erro.to_string().contains("2026: 2 → 1"), "{erro}");
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
