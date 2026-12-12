//! pareceres — as consultas tributárias respondidas pela Superintendência de Tributação da SEFAZ-RJ
//! (Coordenadoria de Consultas Jurídico-Tributárias). Estudo e decisões D-RJPAR-1..8: `docs/ESTUDO-RJ-Consultas.md`.
//!
//! FONTE — o índice `/consulta-tributaria/consultas-realizadas/` do portal: um `<h3>` por ano e, depois dele, uma
//! tabela com o número (que linka o arquivo da resposta), o processo e o assunto. O corpo é o texto do PDF, pelo
//! `pdftotext -layout` do `kit::pdf`.
//!
//! ACESSO (D-RJ-WAF, D-RJPAR-2) — o portal dá "IP bloqueado" ao AuliBot, no índice e nos PDFs. A rodada tenta antes
//! um GET simples no índice; se o portal voltar a servi-lo, os PDFs também vão pelo GET e o navegador nem abre.
//! Senão, um Chromium entra pelo índice, sempre ao vivo, e baixa os PDFs pela [`pdfs::Aba`], 1 s antes de cada um.
//!
//! RECORTE E IDENTIDADE — as tabelas de 2020 em diante (D-RJPAR-1). O título é o número normalizado (D-RJPAR-4,
//! [`normalizar_numero`]): `Consulta Tributária nº 001/26`. O link é o PDF, em `https`; os dois links que o índice
//! troca (065/22) voltam cada um à sua linha ([`TROCADAS`]).
//!
//! O QUE ENTRA — a linha sem arquivo e a de arquivo que não é PDF ficam fora (D-RJPAR-5). O PDF que é só o aviso
//! de revisão da ADI 7.476 fica fora enquanto for só o aviso, e é baixado de novo a cada rodada (D-RJPAR-6). O PDF
//! sem camada de texto entra só com o assunto do índice e um aviso no corpo (D-RJPAR-8). As três situações são
//! contadas e listadas no fim; nenhuma derruba a rodada. Sem classificação por tema (D-RJPAR-7).
//!
//! INCREMENTAL — a consulta que já tem `.md` nem baixa o PDF. O texto extraído fica em
//! `cache/pareceres/texto/<slug>.txt`: uma rodada que caiu no meio retoma sem baixar de novo o que já veio. O aviso de
//! revisão é a exceção: a rodada ao vivo o baixa de novo, e só o `--usecache` o lê do cache.

use std::collections::{HashMap, HashSet};
use std::path::Path;
use std::sync::LazyLock;
use std::time::Duration;

use anyhow::{Context, Result, bail};
use regex::Regex;
use scraper::{ElementRef, Html, Selector};

use auli_contract::mddoc;
use auli_scraper_kit::{
    clean,
    docs::{self, DocParaEmitir},
    http::GetOpts,
    pdf,
};

use crate::pdfs::{self, INDICE};
use crate::rj;

/// Árvore de documentos: um `.md` por consulta (G5).
const DOCS_DIR: &str = "../data/rj/docs/pareceres";
/// D-RJPAR-1.
const ANO_MINIMO: u32 = 2020;
/// Guarda contra índice capado: 571 linhas de 2020+ em 11/12/2026.
const MIN_LINHAS: usize = 500;
const PREFIXO_TITULO: &str = "Consulta Tributária nº ";
/// Menos letras e algarismos que isto é PDF sem camada de texto: a 01/26 dá 0, a menor resposta da amostra ~6.000.
const MIN_TEXTO: usize = 500;
/// O aviso de revisão tem ~320 letras e algarismos; um texto maior que cite a frase é uma resposta.
const MAX_AVISO: usize = 1500;
/// Downloads que falham em sequência antes de a rodada parar: o navegador caiu ou o portal mudou.
const MAX_FALHAS_SEGUIDAS: usize = 5;
/// Linhas com texto no alto e no pé de cada página que contam como cabeçalho e rodapé (ver [`limpar`]).
const MARGEM_ALTO: usize = 8;
const MARGEM_PE: usize = 3;
const AVISO_SEM_TEXTO: &str =
    "O PDF desta consulta não tem camada de texto: o inteiro teor está só no arquivo do link.";
/// Links trocados no índice (12/12/2026): a linha "065/22" aponta o PDF do recurso (`c065-22-esclarec-…`), e a
/// "065/22 esclarec", o Parecer 173/2022 (`c065-22-SEI-…`), que é a resposta à consulta. O número e o assunto de cada
/// linha estão certos; só os links estão trocados. [`destrocar`] devolve cada PDF à sua linha.
const TROCADAS: (&str, &str) = ("065/22", "065/22-esclarec");
/// O pedaço do nome do arquivo do recurso, que hoje está no link da 1ª linha de [`TROCADAS`].
const MARCA_DO_RECURSO: &str = "-esclarec-";

/// Uma linha do índice, de 2020 em diante.
#[derive(Debug, Clone, PartialEq)]
struct Linha {
    ano: u32,
    /// D-RJPAR-4: `001/26`, `023A/21`, `014/22R`, `065/22-esclarec`.
    numero: String,
    processo: String,
    assunto: String,
    /// O 1º link da célula do número, já em `https` no portal.
    link: Option<String>,
}

/// O que fazer com o arquivo da linha.
#[derive(Debug, PartialEq)]
enum Arquivo {
    Nenhum,
    NaoPdf,
    Pdf(String),
}

/// O que o PDF trouxe.
#[derive(Debug, PartialEq)]
enum Texto {
    /// Só o aviso de que a resposta está sendo revista (D-RJPAR-6).
    Aviso,
    /// Sem camada de texto (D-RJPAR-8).
    Vazio,
    /// O texto limpo ([`limpar`]).
    Corpo(String),
}

/// Por onde os PDFs vêm.
enum Via {
    /// O portal serviu o índice ao GET simples: os PDFs também vão por ele.
    Get(ureq::Agent),
    Chromium(pdfs::Aba),
}

impl Via {
    fn pdf(&mut self, url: &str) -> Result<Vec<u8>> {
        match self {
            Via::Get(agent) => pdfs::por_get(agent, url),
            Via::Chromium(aba) => aba.pdf(url),
        }
    }
}

#[derive(Default)]
struct Relatorio {
    pulados: usize,
    sem_arquivo: Vec<String>,
    nao_pdf: Vec<String>,
    aviso: Vec<String>,
    sem_texto: Vec<String>,
    falhas: Vec<(String, String)>,
    /// As que a rodada não chegou a tentar, por ter parado em [`MAX_FALHAS_SEGUIDAS`].
    nao_tentadas: usize,
}

pub fn run(data_dir: &str, use_cache: bool) -> Result<()> {
    // 1) O índice: ao vivo, nunca do cache, porque é ele que traz as consultas novas (a lição do SC, PR #248).
    //    Só o `--usecache` o lê do cache, e aí os PDFs também só saem do cache de texto.
    let (html, mut via) = if use_cache {
        let html = auli_scraper_kit::cache::read(data_dir, "pareceres", INDICE)
            .with_context(|| format!("cache miss para {INDICE} (modo --usecache, sem rede)"))?;
        (html, None)
    } else {
        let (html, via) = abrir_indice()?;
        (html, Some(via))
    };
    let linhas = parse_indice(&html)?;
    validar(&linhas)?;
    if !use_cache {
        auli_scraper_kit::cache::write(data_dir, "pareceres", INDICE, &html);
    }
    println!("📇 Índice: {} consultas de {ANO_MINIMO}+.", linhas.len());

    // 2) O que entra e o que já existe. A consulta com `.md` nem baixa o PDF.
    let dir = Path::new(DOCS_DIR);
    std::fs::create_dir_all(dir).with_context(|| format!("criar {DOCS_DIR}"))?;
    let textos = Path::new(data_dir).join("cache/pareceres/texto");
    std::fs::create_dir_all(&textos).with_context(|| format!("criar {}", textos.display()))?;
    let mut r = Relatorio::default();
    let mut pendentes: Vec<(&Linha, String)> = Vec::new();
    for l in &linhas {
        match arquivo(l) {
            Arquivo::Nenhum => r.sem_arquivo.push(l.numero.clone()),
            Arquivo::NaoPdf => r.nao_pdf.push(l.numero.clone()),
            Arquivo::Pdf(url) => {
                if dir.join(format!("{}.md", mddoc::slug(&titulo(l)))).exists() {
                    r.pulados += 1;
                } else {
                    pendentes.push((l, url));
                }
            }
        }
    }
    // Os do portal primeiro: o Chromium já está no índice, e o outro host pede uma navegação só.
    let portal = pdfs::raiz(INDICE)?;
    pendentes.sort_by_key(|(_, url)| pdfs::raiz(url).ok() != Some(portal.clone()));

    // 3) Os PDFs.
    let mut lote: Vec<(String, &Linha, String)> = Vec::new();
    let mut seguidas = 0;
    let total = pendentes.len();
    for (i, (l, url)) in pendentes.into_iter().enumerate() {
        let cache = textos.join(format!("{}.txt", mddoc::slug(&titulo(l))));
        let cacheado = std::fs::read_to_string(&cache)
            .ok()
            .filter(|t| serve_do_cache(t, via.is_some()));
        let (bruto, da_rede) = match cacheado {
            Some(t) => (t, false),
            None => {
                let Some(via) = via.as_mut() else {
                    r.falhas
                        .push((l.numero.clone(), "sem o texto no cache (--usecache)".into()));
                    continue;
                };
                std::thread::sleep(rj::CORTESIA);
                match via.pdf(&url).and_then(|b| pdf::extrair(&b)) {
                    Ok(p) => {
                        seguidas = 0;
                        (p.texto, true)
                    }
                    Err(e) => {
                        r.falhas.push((l.numero.clone(), format!("{e:#}")));
                        seguidas += 1;
                        if seguidas == MAX_FALHAS_SEGUIDAS {
                            r.nao_tentadas = total - i - 1;
                            eprintln!(
                                "⚠️  {MAX_FALHAS_SEGUIDAS} downloads falharam em sequência: a rodada para aqui, e {} \
                                 consulta(s) ficam sem tentar.",
                                r.nao_tentadas
                            );
                            break;
                        }
                        continue;
                    }
                }
            }
        };
        if da_rede {
            std::fs::write(&cache, &bruto)
                .with_context(|| format!("gravar {}", cache.display()))?;
        }
        let corpo = match classificar(&bruto) {
            Texto::Aviso => {
                r.aviso.push(l.numero.clone());
                continue;
            }
            Texto::Vazio => {
                r.sem_texto.push(l.numero.clone());
                sem_texto(l)
            }
            Texto::Corpo(texto) => com_processo(l, &texto),
        };
        lote.push((titulo(l), l, corpo));
        if lote.len().is_multiple_of(50) {
            println!("  … {} documento(s) prontos", lote.len());
        }
    }

    // 4) Os `.md` novos.
    let para_emitir: Vec<DocParaEmitir<'_>> = lote
        .iter()
        .map(|(titulo, l, corpo)| DocParaEmitir {
            numero: titulo,
            assunto: &l.assunto,
            link: l.link.as_deref().unwrap_or_default(),
            corpo,
        })
        .collect();
    let (criados, pulados) = docs::emitir_pareceres(dir, &para_emitir)?;
    r.pulados += pulados;
    relatar(&r);
    docs::relatar(dir, criados, r.pulados);
    if !r.falhas.is_empty() {
        bail!(
            "{} consulta(s) falharam e {} ficaram sem tentar; a próxima rodada tenta só elas",
            r.falhas.len(),
            r.nao_tentadas
        );
    }
    Ok(())
}

/// O índice pelo critério de saída da D-RJ-WAF: o GET simples, e o Chromium se vier o bloqueio.
fn abrir_indice() -> Result<(String, Via)> {
    let agent =
        auli_scraper_kit::build_agent(auli_scraper_kit::USER_AGENT, Some(Duration::from_secs(60)));
    let html = auli_scraper_kit::http::get_string(
        &agent,
        INDICE,
        &GetOpts {
            log_prefix: "RJ",
            ..Default::default()
        },
    )?;
    match rj::classificar(&html) {
        rj::Resposta::Pagina => {
            eprintln!(
                "⚠️  RJ: o portal serviu o índice das consultas sem o desafio JavaScript — a exceção D-RJ-WAF (Chromium) pode cair."
            );
            Ok((html, Via::Get(agent)))
        }
        r => {
            println!("RJ: GET simples → {r:?}; buscando pelo Chromium (D-RJ-WAF)");
            let mut aba = pdfs::Aba::abrir()?;
            let html = aba.entrar(INDICE)?;
            Ok((html, Via::Chromium(aba)))
        }
    }
}

static BLOCO: LazyLock<Selector> =
    LazyLock::new(|| Selector::parse("h3, figure.wp-block-table").unwrap());
static LINHA: LazyLock<Selector> = LazyLock::new(|| Selector::parse("tr").unwrap());
static CELULA: LazyLock<Selector> = LazyLock::new(|| Selector::parse("td, th").unwrap());
static LINK: LazyLock<Selector> = LazyLock::new(|| Selector::parse("a[href]").unwrap());

/// As linhas das tabelas de [`ANO_MINIMO`] em diante, com os links de [`TROCADAS`] destrocados. Cada tabela é do ano
/// do `<h3>` antes dela. Erro se um ano não tem tabela, se uma tabela não tem ano, se uma linha não tem três colunas,
/// se um número não normaliza ou é de outro ano que o da tabela.
fn parse_indice(html: &str) -> Result<Vec<Linha>> {
    let doc = Html::parse_document(html);
    let mut ano: Option<u32> = None;
    let mut linhas = Vec::new();
    let mut erros = Vec::new();
    for el in doc.select(&BLOCO) {
        if el.value().name() == "h3" {
            if let Some(a) = ano {
                bail!("o ano {a} do índice não tem tabela");
            }
            ano = texto(el).parse().ok();
            continue;
        }
        let Some(a) = ano.take() else {
            bail!("uma tabela do índice não tem o <h3> do ano antes dela");
        };
        if a < ANO_MINIMO {
            continue;
        }
        for tr in el.select(&LINHA) {
            let celulas: Vec<ElementRef> = tr.select(&CELULA).collect();
            let textos: Vec<String> = celulas.iter().map(|c| texto(*c)).collect();
            // O cabeçalho vem em <th> (até 2023) ou em <td> ("Consulta nº", de 2024 em diante).
            if celulas.iter().any(|c| c.value().name() == "th")
                || textos.iter().all(String::is_empty)
                || textos[0].starts_with("Consulta")
            {
                continue;
            }
            if celulas.len() != 3 {
                erros.push(format!(
                    "{a}: linha com {} colunas ({:?})",
                    celulas.len(),
                    textos
                ));
                continue;
            }
            let Some(numero) = normalizar_numero(&textos[0], a) else {
                erros.push(format!("{a}: número {:?} não normaliza", textos[0]));
                continue;
            };
            let link = celulas[0]
                .select(&LINK)
                .next()
                .and_then(|l| l.value().attr("href"))
                .map(|h| pdfs::https_no_portal(h.trim()));
            linhas.push(Linha {
                ano: a,
                numero,
                processo: textos[1].clone(),
                assunto: textos[2].clone(),
                link,
            });
        }
    }
    if let Some(a) = ano {
        bail!("o ano {a} do índice não tem tabela");
    }
    if !erros.is_empty() {
        bail!("o índice mudou de forma:\n  {}", erros.join("\n  "));
    }
    destrocar(&mut linhas)?;
    Ok(linhas)
}

/// Destroca os links de [`TROCADAS`]. Erro se uma das duas linhas sumiu ou se os links já não estão trocados (o
/// portal corrigiu): a exceção não fica velha em silêncio — tire-a.
fn destrocar(linhas: &mut [Linha]) -> Result<()> {
    let (a, b) = TROCADAS;
    let achar = |n: &str| linhas.iter().position(|l| l.numero == n);
    let (Some(i), Some(j)) = (achar(a), achar(b)) else {
        bail!(
            "os links trocados: o índice não tem mais as linhas {a} e {b} — tire a exceção (TROCADAS)"
        );
    };
    let do_recurso = |l: &Linha| l.link.as_deref().map(|u| u.contains(MARCA_DO_RECURSO));
    if do_recurso(&linhas[i]) != Some(true) || do_recurso(&linhas[j]) != Some(false) {
        bail!(
            "os links da {a} e da {b} não estão mais trocados no índice (o portal corrigiu?) — tire a exceção \
             (TROCADAS)"
        );
    }
    let link = linhas[i].link.take();
    linhas[i].link = std::mem::replace(&mut linhas[j].link, link);
    Ok(())
}

/// Guardas do índice inteiro: o piso de linhas, todo ano de [`ANO_MINIMO`] até o mais novo, e nenhum título repetido
/// (dois números iguais dariam o mesmo `.md`).
fn validar(linhas: &[Linha]) -> Result<()> {
    if linhas.len() < MIN_LINHAS {
        bail!(
            "o índice trouxe {} consultas de {ANO_MINIMO}+ (< {MIN_LINHAS}): capado?",
            linhas.len()
        );
    }
    let anos: HashSet<u32> = linhas.iter().map(|l| l.ano).collect();
    let mais_novo = anos.iter().copied().max().unwrap_or(ANO_MINIMO);
    let faltam: Vec<u32> = (ANO_MINIMO..=mais_novo)
        .filter(|a| !anos.contains(a))
        .collect();
    if !faltam.is_empty() {
        bail!("o índice não tem consultas de {faltam:?}");
    }
    let mut vistos: HashMap<String, &str> = HashMap::new();
    for l in linhas {
        if let Some(antes) = vistos.insert(mddoc::slug(&titulo(l)), &l.numero) {
            bail!("as consultas {antes} e {} dão o mesmo arquivo", l.numero);
        }
    }
    Ok(())
}

static NUMERO: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^(\d{1,3})([A-Z]?)/(\d{2}|\d{4})([A-Z]?)$").unwrap());

/// D-RJPAR-4: o número em três dígitos, a barra e o ano em dois, mais o sufixo de letra onde o índice o põe (`023A/21`,
/// `001/23A`) e a palavra no fim (`065/22 esclarec` → `065/22-esclarec`). O índice parte o número em pedaços ("03" e
/// "5/25" em dois links) e o escreve com espaços ("0 2 3/24", "067 /22"), que saem. `None` se não for um número, ou
/// se for de outro ano que o da tabela.
fn normalizar_numero(bruto: &str, ano: u32) -> Option<String> {
    let mut partes: Vec<&str> = bruto.split_whitespace().collect();
    let palavra = match partes.as_slice() {
        [.., p] if partes.len() > 1 && p.chars().all(|c| c.is_ascii_lowercase()) => partes.pop(),
        _ => None,
    };
    let base = partes.concat();
    let c = NUMERO.captures(&base)?;
    let n: u32 = c[1].parse().ok()?;
    let aa: u32 = c[3].parse().ok()?;
    if aa % 100 != ano % 100 || (c[3].len() == 4 && aa != ano) {
        return None;
    }
    let mut s = format!("{n:03}{}/{:02}{}", &c[2], aa % 100, &c[4]);
    if let Some(p) = palavra {
        s.push('-');
        s.push_str(p);
    }
    Some(s)
}

fn titulo(l: &Linha) -> String {
    format!("{PREFIXO_TITULO}{}", l.numero)
}

/// D-RJPAR-5: sem link, sem arquivo; o link que não termina em `.pdf` (os dois `.docx`) fica fora.
fn arquivo(l: &Linha) -> Arquivo {
    let Some(url) = &l.link else {
        return Arquivo::Nenhum;
    };
    let caminho = url.split(['?', '#']).next().unwrap_or_default();
    if caminho.to_ascii_lowercase().ends_with(".pdf") {
        Arquivo::Pdf(url.clone())
    } else {
        Arquivo::NaoPdf
    }
}

/// Se o texto em cache serve. O aviso de revisão volta à rede em toda rodada ao vivo: quando a SEFAZ publicar a
/// resposta revista, o PDF muda e a consulta entra (D-RJPAR-6). O `--usecache` o lê do cache como os outros.
fn serve_do_cache(texto: &str, ao_vivo: bool) -> bool {
    !ao_vivo || classificar(texto) != Texto::Aviso
}

/// O que veio no PDF: o aviso de revisão (curto, com "está sendo revisada"), nada (sem camada de texto) ou a resposta.
fn classificar(bruto: &str) -> Texto {
    let letras = bruto.chars().filter(|c| c.is_alphanumeric()).count();
    if letras < MAX_AVISO && clean(bruto).to_lowercase().contains("está sendo revisada") {
        return Texto::Aviso;
    }
    if letras < MIN_TEXTO {
        return Texto::Vazio;
    }
    Texto::Corpo(limpar(bruto))
}

/// O texto do `pdftotext -layout` pronto para o corpo: sem o cabeçalho e o rodapé que se repetem nas páginas, com os
/// espaços do justificado colapsados e uma linha em branco no máximo.
///
/// Cabeçalho e rodapé são as linhas que ocupam a **mesma posição** na margem (a k-ésima com texto do alto, entre as
/// [`MARGEM_ALTO`] primeiras, ou do pé, entre as [`MARGEM_PE`] últimas) em pelo menos metade das páginas, e em duas no
/// mínimo, com o número no fim da linha trocado ([`chave`]). É o bloco do processo e do governo que a 010/20 repete
/// nas 10 páginas, e o "Parecer sobre Pedido de Consulta Tributária … / pg. N" de 2025 em diante. A posição e a metade
/// protegem o texto que se repete de verdade: as perguntas da consulente, transcritas no relatório e de novo na
/// resposta (a 001/25 e a 37/26 da amostra).
fn limpar(bruto: &str) -> String {
    let paginas: Vec<Vec<String>> = bruto
        .split('\u{c}')
        .map(|p| p.lines().map(clean).collect())
        .collect();
    let margens: Vec<Vec<(usize, Posicao)>> = paginas.iter().map(|p| margem(p)).collect();
    let com_texto = paginas
        .iter()
        .filter(|p| p.iter().any(|l| !l.is_empty()))
        .count();
    let minimo = com_texto.div_ceil(2).max(2);
    let mut vezes: HashMap<(Posicao, String), usize> = HashMap::new();
    for (p, m) in paginas.iter().zip(&margens) {
        for &(i, pos) in m {
            if let Some(c) = chave(&p[i]) {
                *vezes.entry((pos, c)).or_default() += 1;
            }
        }
    }
    // As linhas em branco das pontas de cada página saem com o cabeçalho e o rodapé: o parágrafo que a quebra de
    // página partiu continua na linha seguinte.
    let mut out: Vec<&str> = Vec::new();
    for (p, m) in paginas.iter().zip(&margens) {
        let fora: HashSet<usize> = m
            .iter()
            .filter(|&&(i, pos)| {
                chave(&p[i]).is_some_and(|c| vezes.get(&(pos, c)).copied().unwrap_or(0) >= minimo)
            })
            .map(|&(i, _)| i)
            .collect();
        let ficam: Vec<&str> = p
            .iter()
            .enumerate()
            .filter(|(i, _)| !fora.contains(i))
            .map(|(_, l)| l.as_str())
            .collect();
        let Some(ini) = ficam.iter().position(|l| !l.is_empty()) else {
            continue;
        };
        let fim = ficam.iter().rposition(|l| !l.is_empty()).unwrap_or(ini);
        for l in &ficam[ini..=fim] {
            if l.is_empty() && out.last().is_some_and(|u| u.is_empty()) {
                continue;
            }
            out.push(l);
        }
    }
    out.join("\n")
}

/// A posição de uma linha na margem da página: a k-ésima com texto a partir do alto, ou do pé.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum Posicao {
    Alto(usize),
    Pe(usize),
}

/// As linhas de margem da página, com a posição: as [`MARGEM_ALTO`] primeiras e as [`MARGEM_PE`] últimas com texto. Numa
/// página curta, a mesma linha pode estar nas duas.
fn margem(pagina: &[String]) -> Vec<(usize, Posicao)> {
    let com_texto: Vec<usize> = (0..pagina.len())
        .filter(|&i| !pagina[i].is_empty())
        .collect();
    let n = com_texto.len();
    let mut m = Vec::new();
    for (k, &i) in com_texto.iter().enumerate() {
        if k < MARGEM_ALTO {
            m.push((i, Posicao::Alto(k)));
        }
        if k + MARGEM_PE >= n {
            m.push((i, Posicao::Pe(n - 1 - k)));
        }
    }
    m
}

/// A linha com o número do fim trocado por `#`, para achar a que se repete com outro número de página ("/ pg. 1",
/// "/ pg. 2"). Só o do fim: "1) Está correto…" e "2) Está correto…" são perguntas diferentes. A linha sem letra nem
/// algarismo (um "(...)") não conta.
fn chave(linha: &str) -> Option<String> {
    if !linha.chars().any(char::is_alphanumeric) {
        return None;
    }
    let sem_numero = linha.trim_end_matches(|c: char| c.is_ascii_digit());
    Some(if sem_numero.len() < linha.len() {
        format!("{sem_numero}#")
    } else {
        linha.to_string()
    })
}

/// O corpo da resposta: o processo, que o índice traz e o PDF nem sempre, na 1ª linha.
fn com_processo(l: &Linha, texto: &str) -> String {
    if l.processo.is_empty() {
        return texto.to_string();
    }
    format!("Processo: {}\n\n{texto}", l.processo)
}

/// O corpo do PDF sem camada de texto (D-RJPAR-8): o processo, o assunto do índice e o aviso.
fn sem_texto(l: &Linha) -> String {
    com_processo(l, &format!("Assunto: {}\n\n{AVISO_SEM_TEXTO}", l.assunto))
}

fn relatar(r: &Relatorio) {
    let lista = |v: &[String]| v.join(", ");
    println!(
        "  fora (D-RJPAR-5): {} sem arquivo [{}]; {} com arquivo que não é PDF [{}]",
        r.sem_arquivo.len(),
        lista(&r.sem_arquivo),
        r.nao_pdf.len(),
        lista(&r.nao_pdf)
    );
    println!(
        "  fora (D-RJPAR-6): {} só com o aviso de revisão [{}]",
        r.aviso.len(),
        lista(&r.aviso)
    );
    println!(
        "  novos só com o assunto (D-RJPAR-8): {} sem camada de texto [{}]",
        r.sem_texto.len(),
        lista(&r.sem_texto)
    );
    for (numero, e) in &r.falhas {
        eprintln!("  ❌ {numero}: {e}");
    }
}

/// O texto do elemento, com os espaços colapsados. Os pedaços de um número partido em dois links se juntam sem
/// espaço ("03" + "5/25").
fn texto(el: ElementRef) -> String {
    clean(&el.text().collect::<String>())
}

#[cfg(test)]
mod tests {
    use super::*;

    const INDICE_HTML: &str = include_str!("../tests/fixtures/rj-consultas-indice.html");

    fn erro<T: std::fmt::Debug>(r: Result<T>) -> String {
        format!("{:#}", r.expect_err("esperava Err"))
    }

    fn linha(ano: u32, numero: &str) -> Linha {
        Linha {
            ano,
            numero: numero.into(),
            processo: "SEI-040006/000001/2025".into(),
            assunto: "ICMS.".into(),
            link: Some(format!(
                "https://portal.fazenda.rj.gov.br/x/{}.pdf",
                numero.replace('/', "_")
            )),
        }
    }

    /// `n` linhas por ano, de `de` a `ate`, com números distintos.
    fn indice(de: u32, ate: u32, n: u32) -> Vec<Linha> {
        (de..=ate)
            .flat_map(|a| (1..=n).map(move |i| linha(a, &format!("{i:03}/{:02}", a % 100))))
            .collect()
    }

    #[test]
    fn o_numero_normaliza_como_a_d_rjpar_4() {
        let casos = [
            ("01/26", 2026, "001/26"),
            ("001/25", 2025, "001/25"),
            ("0 2 3/24", 2024, "023/24"),
            ("005/ 23", 2023, "005/23"),
            ("067 /22", 2022, "067/22"),
            ("001/23A", 2023, "001/23A"),
            ("014/22R", 2022, "014/22R"),
            ("023A/21", 2021, "023A/21"),
            ("065/22 esclarec", 2022, "065/22-esclarec"),
            ("7/2027", 2027, "007/27"),
        ];
        for (bruto, ano, esperado) in casos {
            assert_eq!(
                normalizar_numero(bruto, ano).as_deref(),
                Some(esperado),
                "{bruto}"
            );
        }
        for (bruto, ano) in [
            ("NÃO UTILIZADO", 2023),
            ("", 2023),
            ("1234/25", 2025),
            ("01/26", 2025),
            ("01/2026", 2025),
            ("065/22 Esclarec", 2022),
        ] {
            assert_eq!(normalizar_numero(bruto, ano), None, "{bruto}");
        }
    }

    #[test]
    fn o_indice_le_as_tabelas_de_2020_em_diante() {
        let linhas = parse_indice(INDICE_HTML).unwrap();
        let numeros: Vec<&str> = linhas.iter().map(|l| l.numero.as_str()).collect();
        // A tabela de 2019 fica fora; o cabeçalho em <th> (até 2023) e em <td> (2024+) também.
        assert_eq!(
            numeros,
            [
                "001/26",
                "002/26",
                "019/25",
                "027/25",
                "035/25",
                "052/25",
                "023/24",
                "077/24",
                "001/23A",
                "002/23",
                "005/23",
                "007/23",
                "055/23",
                "014/22R",
                "014/22A",
                "034/22",
                "065/22",
                "065/22-esclarec",
                "067/22",
                "010/21",
                "023A/21",
                "010/20",
                "016/20",
                "047A/20",
                "081/20",
            ]
        );
        let por = |n: &str| linhas.iter().find(|l| l.numero == n).unwrap();
        let base =
            "https://portal.fazenda.rj.gov.br/consulta-tributaria/wp-content/uploads/sites/45";
        // O http do portal vira https.
        assert_eq!(
            por("001/26").link.as_deref(),
            Some(format!("{base}/2026/03/01_2026.pdf").as_str())
        );
        // Número partido em dois links ("03" + "5/25"): vale o 1º, que é outro PDF que o 2º.
        assert_eq!(
            por("035/25").link.as_deref(),
            Some(format!("{base}/2025/08/C035-25-SEI-040006-013912-2025.pdf").as_str())
        );
        // O link do assunto (a 016/20 aponta para o PDF da 028) não é o da consulta.
        assert_eq!(
            por("016/20").link.as_deref(),
            Some(format!("{base}/2023/10/c016-SEI-04-079000883-19.pdf").as_str())
        );
        assert_eq!(
            por("052/25").link.as_deref(),
            Some("https://legislacao.fazenda.rj.gov.br/wp-content/uploads/052.pdf")
        );
        // Processo com <br> e assunto com &nbsp; no começo saem com os espaços colapsados.
        assert_eq!(por("035/25").processo, "SEI- 040006/013912/2025");
        assert!(
            por("035/25")
                .assunto
                .starts_with("ITD. A legislação tributária aplicável")
        );
        assert_eq!(por("002/23").processo, "");
        assert_eq!(por("002/23").assunto, "NÃO UTILIZADO");
        // O índice troca os links da 065/22 (`TROCADAS`): cada linha fica com o PDF dela.
        assert_eq!(
            por("065/22").link.as_deref(),
            Some(format!("{base}/2023/10/c065-22-SEI-040079-007596-2022.pdf").as_str())
        );
        assert_eq!(
            por("065/22-esclarec").link.as_deref(),
            Some(format!("{base}/2023/10/c065-22-esclarec-SEI-040079-007596-2022.pdf").as_str())
        );
    }

    #[test]
    fn a_troca_da_065_22_para_a_rodada_quando_o_portal_corrigir() {
        let errado = "c065-22-esclarec-SEI-040079-007596-2022.pdf\" target=\"_blank\" rel=\"noreferrer noopener\">065/22<";
        let certo = "c065-22-SEI-040079-007596-2022.pdf\" target=\"_blank\" rel=\"noreferrer noopener\">065/22<";
        let errado_esc = "c065-22-SEI-040079-007596-2022.pdf\" target=\"_blank\" rel=\"noreferrer noopener\">065/22 esclarec<";
        let certo_esc = "c065-22-esclarec-SEI-040079-007596-2022.pdf\" target=\"_blank\" rel=\"noreferrer noopener\">065/22 esclarec<";
        assert_eq!(INDICE_HTML.matches(errado).count(), 1);
        assert_eq!(INDICE_HTML.matches(errado_esc).count(), 1);
        // O portal corrigiu os dois links.
        let corrigido = INDICE_HTML
            .replacen(errado, certo, 1)
            .replacen(errado_esc, certo_esc, 1);
        assert!(erro(parse_indice(&corrigido)).contains("não estão mais trocados"));
        // Corrigiu só um, qualquer dos dois: as duas linhas apontam o mesmo PDF.
        for meio in [
            INDICE_HTML.replacen(errado, certo, 1),
            INDICE_HTML.replacen(errado_esc, certo_esc, 1),
        ] {
            assert!(erro(parse_indice(&meio)).contains("não estão mais trocados"));
        }
        // A "065/22 esclarec" perdeu o link.
        let sem_link = INDICE_HTML.replacen(
            "<a href=\"https://portal.fazenda.rj.gov.br/consulta-tributaria/wp-content/uploads/sites/45/2023/10/\
             c065-22-SEI-040079-007596-2022.pdf\" target=\"_blank\" rel=\"noreferrer noopener\">065/22 esclarec</a>",
            "065/22 esclarec",
            1,
        );
        assert_ne!(sem_link, INDICE_HTML);
        assert!(erro(parse_indice(&sem_link)).contains("não estão mais trocados"));
        // Uma das linhas sumiu.
        let sem = INDICE_HTML.replacen(">065/22 esclarec<", ">066/22<", 1);
        assert!(
            erro(parse_indice(&sem)).contains("não tem mais as linhas 065/22 e 065/22-esclarec")
        );
    }

    #[test]
    fn o_arquivo_decide_o_que_fica_fora() {
        let linhas = parse_indice(INDICE_HTML).unwrap();
        let com = |a: fn(&Arquivo) -> bool| -> Vec<&str> {
            linhas
                .iter()
                .filter(|l| a(&arquivo(l)))
                .map(|l| l.numero.as_str())
                .collect()
        };
        assert_eq!(
            com(|a| *a == Arquivo::Nenhum),
            ["002/23", "007/23", "055/23", "034/22"]
        );
        assert_eq!(com(|a| *a == Arquivo::NaoPdf), ["010/21", "081/20"]);
        assert_eq!(com(|a| matches!(a, Arquivo::Pdf(_))).len(), 19);
        // A query não engana: o caminho é que termina em .pdf.
        let mut l = linha(2023, "005/23");
        l.link = Some("https://portal.fazenda.rj.gov.br/2023/c005-23%20SEI.pdf?lve".into());
        assert!(matches!(arquivo(&l), Arquivo::Pdf(_)));
    }

    #[test]
    fn o_indice_que_mudou_de_forma_e_erro() {
        let sem_tabela = INDICE_HTML.replacen(
            "<h3 class=\"wp-block-heading\" id=\"2025\">2025</h3>",
            "<h3 class=\"wp-block-heading\" id=\"2025\">2025</h3><h3>2024½</h3>",
            1,
        );
        assert!(erro(parse_indice(&sem_tabela)).contains("o ano 2025 do índice não tem tabela"));
        let sem_ano = INDICE_HTML.replacen(
            "<h3 class=\"wp-block-heading\" id=\"2026\">2026</h3>",
            "",
            1,
        );
        assert!(erro(parse_indice(&sem_ano)).contains("não tem o <h3> do ano"));
        let duas_colunas = INDICE_HTML.replacen("<td>SEI-040006/009191/2025</td>", "", 1);
        assert!(erro(parse_indice(&duas_colunas)).contains("2026: linha com 2 colunas"));
        let outro_ano = INDICE_HTML.replacen(">02/26<", ">02/25<", 1);
        assert!(erro(parse_indice(&outro_ano)).contains("número \"02/25\" não normaliza"));
        // A tabela de antes do recorte não é conferida.
        let antiga = INDICE_HTML.replacen("<td>04/043/100206/18</td>", "", 1);
        assert!(parse_indice(&antiga).is_ok());
    }

    #[test]
    fn as_guardas_do_indice_inteiro() {
        assert!(validar(&indice(2020, 2026, 80)).is_ok());
        assert!(erro(validar(&parse_indice(INDICE_HTML).unwrap())).contains("(< 500): capado?"));
        let mut sem_2022 = indice(2020, 2026, 90);
        sem_2022.retain(|l| l.ano != 2022);
        assert!(erro(validar(&sem_2022)).contains("não tem consultas de [2022]"));
        let mut repetida = indice(2020, 2026, 80);
        repetida.push(linha(2026, "001/26"));
        assert!(
            erro(validar(&repetida)).contains("as consultas 001/26 e 001/26 dão o mesmo arquivo")
        );
    }

    #[test]
    fn titulo_e_arquivo_do_md() {
        let slug = |n: &str| mddoc::slug(&titulo(&linha(2022, n)));
        assert_eq!(
            titulo(&linha(2026, "001/26")),
            "Consulta Tributária nº 001/26"
        );
        assert_eq!(slug("001/26"), "consulta-tributaria-no-001-26");
        assert_eq!(slug("014/22A"), "consulta-tributaria-no-014-22a");
        assert_eq!(
            slug("065/22-esclarec"),
            "consulta-tributaria-no-065-22-esclarec"
        );
    }

    /// O PDF da 077/24 inteiro, pelo `pdftotext -layout`.
    const AVISO: &str =
        "A resposta dada à esta consulta está sendo revisada em virtude da decisão do
Supremo Tribunal Federal que declarou: \"a inconstitucionalidade da
expressão “localizados no Estado do Rio de Janeiro”, contida no art. 22,
parágrafo único, I, da Lei 2.657/1996, do Estado do Rio de Janeiro, nos
termos     do    voto     do     Relator\"    em     AÇÃO      DIRETA     DE
INCONSTITUCIONALIDADE 7.476 RIO DE JANEIRO
\u{c}";

    #[test]
    fn o_pdf_e_aviso_sem_texto_ou_resposta() {
        assert_eq!(classificar(AVISO), Texto::Aviso);
        // A 01/26: só as quebras de página.
        assert_eq!(classificar("\u{c}\u{c}\u{c}\u{c}\u{c}\u{c}"), Texto::Vazio);
        assert_eq!(
            classificar("  Governo do Estado do Rio de Janeiro\n\u{c}\u{c}"),
            Texto::Vazio
        );
        // Uma resposta que cita a frase do aviso é resposta.
        let longa = format!(
            "{}\nA consulente pergunta se a resposta está sendo revisada.",
            "Relatório da consulta. ".repeat(80)
        );
        assert!(matches!(classificar(&longa), Texto::Corpo(_)));
    }

    #[test]
    fn o_aviso_em_cache_volta_a_rede_ao_vivo() {
        assert!(!serve_do_cache(AVISO, true));
        assert!(serve_do_cache(AVISO, false));
        assert!(serve_do_cache(&"Relatório da consulta. ".repeat(80), true));
        assert!(serve_do_cache("\u{c}\u{c}", true));
    }

    /// Três páginas no molde da amostra: o bloco do processo e do governo no alto de cada uma (010/20), o rodapé do
    /// SEI com o número da página (2025+), o justificado, e as perguntas da consulente transcritas no relatório e de
    /// novo na resposta. A pergunta 1 está na margem da 1ª página (no pé) e da 3ª (no alto), em posições diferentes; a
    /// 2 está no alto da 2ª, na mesma posição que a 1 ocupa na 3ª. As duas ficam.
    const PAGINAS: &str = "                                    Serviço Público Estadual
                                    Processo E-04 /005 /394 /2017
                                    Data: 13/03/2017      Fls___

          Governo do Estado do Rio de Janeiro –
          Secretaria de Estado de Fazenda

ASSUNTO:   ICMS. SATÉLITE.

                         I – RELATÓRIO

       A consulente pergunta:
1) Está correto o entendimento da consulente de que a Central de Distribuição a ser
instalada pode receber as mercadorias?

Parecer sobre Pedido de Consulta Tributária 106182465    SEI SEI-040006/018251/2025 / pg. 1
\u{c}                                    Serviço Público Estadual
                                    Processo E-04 /005 /394 /2017
                                    Data: 13/03/2017      Fls___

          Governo do Estado do Rio de Janeiro –
          Secretaria de Estado de Fazenda

2) Está correto o entendimento da consulente de que a Central de Distribuição a ser
transferida mantém o regime?

       Nos     termos     do    voto     do     Relator, a análise segue
       na página seguinte.
Parecer sobre Pedido de Consulta Tributária 106182465     SEI SEI-040006/018251/2025 / pg. 2
\u{c}                                    Serviço Público Estadual
                                    Processo E-04 /005 /394 /2017
                                    Data: 13/03/2017      Fls___

          Governo do Estado do Rio de Janeiro –
          Secretaria de Estado de Fazenda
1) Está correto o entendimento da consulente de que a Central de Distribuição a ser
instalada pode receber as mercadorias?
Sim.
Parecer sobre Pedido de Consulta Tributária 106182465     SEI SEI-040006/018251/2025 / pg. 3
\u{c}";

    #[test]
    fn a_limpeza_tira_cabecalho_e_rodape_e_guarda_as_perguntas() {
        assert_eq!(
            limpar(PAGINAS),
            "ASSUNTO: ICMS. SATÉLITE.

I – RELATÓRIO

A consulente pergunta:
1) Está correto o entendimento da consulente de que a Central de Distribuição a ser
instalada pode receber as mercadorias?
2) Está correto o entendimento da consulente de que a Central de Distribuição a ser
transferida mantém o regime?

Nos termos do voto do Relator, a análise segue
na página seguinte.
1) Está correto o entendimento da consulente de que a Central de Distribuição a ser
instalada pode receber as mercadorias?
Sim."
        );
    }

    #[test]
    fn a_linha_que_se_repete_em_menos_da_metade_das_paginas_fica() {
        // Seis páginas; "Fim da seção." no pé de duas só: fica. O rodapé de todas sai.
        let pagina = |i: usize, extra: &str| {
            format!("Texto da página {i} com conteúdo.\n{extra}\nRodapé do processo / pg. {i}\n")
        };
        let bruto: Vec<String> = (1..=6)
            .map(|i| {
                pagina(
                    i,
                    if i <= 2 {
                        "Fim da seção."
                    } else {
                        "Outra linha."
                    },
                )
            })
            .collect();
        let limpo = limpar(&bruto.join("\u{c}"));
        assert_eq!(limpo.matches("Fim da seção.").count(), 2, "{limpo}");
        assert!(!limpo.contains("Rodapé"), "{limpo}");
        assert_eq!(
            limpo.matches("Outra linha.").count(),
            0,
            "4 de 6 é mais da metade: {limpo}"
        );
    }

    #[test]
    fn a_chave_troca_so_o_numero_do_fim() {
        assert_eq!(
            chave("SEI-040006/018251/2025 / pg. 12").as_deref(),
            Some("SEI-040006/018251/2025 / pg. #")
        );
        assert_eq!(chave("1) Está correto").as_deref(), Some("1) Está correto"));
        assert_eq!(chave("7").as_deref(), Some("#"));
        assert_eq!(chave("(...)"), None);
        assert_eq!(chave(""), None);
    }

    #[test]
    fn o_corpo_leva_o_processo_e_o_sem_texto_o_assunto() {
        let l = linha(2026, "001/26");
        assert_eq!(
            com_processo(&l, "Texto."),
            "Processo: SEI-040006/000001/2025\n\nTexto."
        );
        assert_eq!(
            sem_texto(&l),
            format!("Processo: SEI-040006/000001/2025\n\nAssunto: ICMS.\n\n{AVISO_SEM_TEXTO}")
        );
        let mut sem_processo = l.clone();
        sem_processo.processo.clear();
        assert_eq!(com_processo(&sem_processo, "Texto."), "Texto.");
    }
}
