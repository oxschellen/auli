//! consultas — as Resoluções de Consulta da DLO (Diretoria de Legislação e Orientação Tributárias) da SEFAZ-PE.
//! Estudo e decisões D-PECON-1..11: `docs/ESTUDO-PE-Consultas-Acordaos.md` (§4, §11.3).
//!
//! FONTE (D-PECON-1, D-PECON-2) — o PDF consolidado "Resolução de Consultas.pdf", que o menu do site abre e que a DLO
//! regrava a cada publicação. As anotações de link dão os arquivos (`…/<ano>/RC<NNN>_<ano>.pdf`); o texto dá a seção
//! de cada um; o índice por assunto, nas primeiras páginas, em duas colunas, dá a trilha. O inteiro teor vem do PDF de
//! cada resolução, a página do SEI impressa pelo navegador.
//!
//! RECORTE (D-PECON-3, D-PECON-4) — as resoluções das seções "Resoluções de Consultas <ano>" e o Despacho DLO da
//! seção "Despacho DLO 2024". Ficam fora os não acolhimentos (as RC de 2022 da seção "Consultas não acolhidas" e a
//! série CNA) e as "Consultas acolhidas", que ainda não têm resposta. A resolução cujo texto diz "resolve não acolher"
//! fica fora e é listada.
//!
//! DOCUMENTO (D-PECON-5..8) — título `Resolução de Consulta nº NN/AAAA` (o despacho: `Despacho DLO nº 001/2024`), sem
//! o consulente; `ementa` = do "EMENTA:" do parágrafo de cabeçalho até "A Diretoria de Legislação…" (o despacho não
//! tem EMENTA: vale o assunto do índice); `## corpo` = do título até o fim da RESPOSTA (no despacho, até o fim do
//! INTEIRO TEOR), sem as assinaturas e sem o cabeçalho e o rodapé que o navegador imprimiu em cada página; `link` = a
//! URL do PDF da resolução; `trilha` = os assuntos do índice, separados por ` · `. O `## resumo` é a sinopse do
//! `auli-collections pe sinopse`.
//!
//! ESCANEADA (D-PECON-11) — a resolução cujo PDF é imagem, sem texto (a RC 147/2022), entra pela entrada dela no PDF
//! consolidado: o cabeçalho, a EMENTA e a resposta, como a DLO os publica ali, e a data do DOE. O corpo avisa que o
//! inteiro teor está só no PDF.
//!
//! INCREMENTAL — o PDF consolidado vai sempre à rede (a lição do SC, PR #248); a resolução que já tem `.md` nem baixa
//! o arquivo. O texto extraído fica em `cache/consultas/texto/`, por arquivo. O `--usecache` lê o índice e os textos
//! do cache, sem rede.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use std::sync::LazyLock;

use anyhow::{Context, Result, bail};
use regex::Regex;

use auli_contract::mddoc::{self, DocHeader};
use auli_scraper_kit::pessoais::Marcas;
use auli_scraper_kit::{clean, pdf};

use crate::rede::Rede;
use crate::texto::{self, caixa_alta, recuo, sem_brancos_repetidos, sem_ligaduras};

const INDICE: &str = "https://www.sefaz.pe.gov.br/Legislacao/Tributaria/Documents/Legislacao/Resolu%C3%A7%C3%B5es%20de%20Consulta/Resolu%C3%A7%C3%A3o%20de%20Consultas.pdf";
const DOCS_DIR: &str = "../data/pe/docs/consultas";
/// Links por ano e série na rodada anterior: o índice não encolhe.
const ESTADO: &str = "consultas-indice.json";
/// Guarda contra índice truncado: 329 em 14/12/2026 (328 resoluções de mérito e o despacho).
const MIN_CONSULTAS: usize = 300;
const MAX_FALHAS_SEGUIDAS: usize = 5;
const SEPARADOR_TRILHA: &str = " · ";
/// Menos letras e algarismos que isto é PDF escaneado: a RC 147/2022 dá 0; a menor com texto, a RC 131/2022, 1.637.
const MIN_TEXTO: usize = 500;
const AVISO_ESCANEADA: &str = "O inteiro teor desta resolução está só no PDF do link, que é imagem escaneada, sem \
     texto. Abaixo, o cabeçalho, a ementa e a resposta como o PDF consolidado \"Resolução de Consultas\" da DLO os \
     publica.";

/// A série do arquivo: `RC` (Resolução de Consulta), `CNA` (despacho de não acolhimento, desde 2023) e `DESP` (o
/// despacho especial da DLO).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
enum Serie {
    Rc,
    Cna,
    Desp,
}

impl Serie {
    fn sigla(self) -> &'static str {
        match self {
            Serie::Rc => "RC",
            Serie::Cna => "CNA",
            Serie::Desp => "DESP",
        }
    }
}

/// Um arquivo do índice. A ordem é ano → série → número.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
struct Ref {
    ano: u32,
    serie: Serie,
    numero: u32,
}

impl Ref {
    /// Como o texto escreve: "Nº 01/2022", "N° 39/2026", "DESPACHO DLO N° 001/2024" (D-PECON-5).
    fn titulo(&self) -> String {
        match self.serie {
            Serie::Desp => format!("Despacho DLO nº {:03}/{}", self.numero, self.ano),
            _ => format!("Resolução de Consulta nº {:02}/{}", self.numero, self.ano),
        }
    }
}

/// Uma resolução de mérito (ou o despacho), com o link e os assuntos do índice.
#[derive(Debug, PartialEq)]
struct Consulta {
    r: Ref,
    url: String,
    assuntos: Vec<String>,
}

/// O que sai do texto de uma resolução.
#[derive(Debug, PartialEq)]
struct Lida {
    ementa: String,
    corpo: String,
}

impl Lida {
    /// Com as marcas no lugar do CPF e do CNPJ. Só aqui, no fim: o número do cabeçalho diz onde a ementa começa
    /// ([`CAMPO`]).
    fn nova(mut ementa: String, mut corpo: String) -> Self {
        Marcas::default().fechar(&mut [&mut ementa, &mut corpo]);
        Self { ementa, corpo }
    }
}

#[derive(Default)]
struct Relatorio {
    pulados: usize,
    fora: Vec<(String, String)>,
    falhas: Vec<(String, String)>,
    nao_tentadas: usize,
}

pub fn run(data_dir: &str, use_cache: bool) -> Result<()> {
    let rede = (!use_cache).then(Rede::new);

    // 1) O índice e as guardas antes de qualquer download.
    let (texto, colunas, links) = indice(rede.as_ref(), data_dir)?;
    let arquivos = refs_dos_links(&links)?;
    conferir_estado(data_dir, &arquivos)?;
    let (merito, nao_acolhidas) = secoes(&texto);
    let assuntos = assuntos(&colunas);
    let consultas = consultas(&arquivos, &merito, &nao_acolhidas, &assuntos)?;
    let sem_assunto = consultas.iter().filter(|c| c.assuntos.is_empty()).count();
    println!(
        "📇 Índice da DLO: {} arquivos, {} resoluções de mérito e despachos ({sem_assunto} ainda sem assunto no índice), \
         {} não acolhimentos fora.",
        arquivos.len(),
        consultas.len(),
        nao_acolhidas.len()
    );
    if consultas.len() < MIN_CONSULTAS {
        bail!(
            "o índice trouxe {} resoluções (< {MIN_CONSULTAS}): truncado?",
            consultas.len()
        );
    }
    if rede.is_some() {
        gravar_estado(data_dir, &arquivos)?;
    }

    // 2) Os documentos das resoluções sem `.md`.
    let dir = Path::new(DOCS_DIR);
    std::fs::create_dir_all(dir).with_context(|| format!("criar {DOCS_DIR}"))?;
    let textos = Path::new(data_dir).join("cache/consultas/texto");
    std::fs::create_dir_all(&textos).with_context(|| format!("criar {}", textos.display()))?;
    let mut r = Relatorio::default();
    let pendentes: Vec<&Consulta> = consultas
        .iter()
        .filter(|c| {
            let existe = dir
                .join(format!("{}.md", mddoc::slug(&c.r.titulo())))
                .exists();
            r.pulados += usize::from(existe);
            !existe
        })
        .collect();
    let mut lote: Vec<(DocHeader, String)> = Vec::new();
    let mut seguidas = 0;
    let total = pendentes.len();
    for (i, c) in pendentes.into_iter().enumerate() {
        let lida = texto_do_arquivo(rede.as_ref(), &textos, &c.url).map(|t| {
            if t.chars().filter(|ch| ch.is_alphanumeric()).count() < MIN_TEXTO {
                pela_entrada_do_indice(&texto, c)
            } else {
                ler(&t, c)
            }
        });
        match lida {
            Ok(Ok(lida)) => {
                seguidas = 0;
                let mut h = mddoc::cabecalho_jurisprudencia(&c.r.titulo(), &lida.ementa, &c.url);
                h.trilha = c.assuntos.join(SEPARADOR_TRILHA);
                lote.push((h, lida.corpo));
            }
            Ok(Err(motivo)) => {
                seguidas = 0;
                r.fora.push((c.r.titulo(), motivo));
            }
            Err(e) => {
                r.falhas.push((c.r.titulo(), format!("{e:#}")));
                seguidas += 1;
                if seguidas == MAX_FALHAS_SEGUIDAS {
                    r.nao_tentadas = total - i - 1;
                    eprintln!(
                        "⚠️  {MAX_FALHAS_SEGUIDAS} resoluções falharam em sequência: a rodada para aqui, e {} ficam \
                         sem tentar.",
                        r.nao_tentadas
                    );
                    break;
                }
            }
        }
        if (i + 1) % 50 == 0 {
            println!("  … {}/{total}", i + 1);
        }
    }

    // 3) Os `.md` novos, pendentes de sinopse.
    let (criados, pulados) = mddoc::escrever_lote_se_ausente(dir, &lote)?;
    r.pulados += pulados;
    for (titulo, motivo) in &r.fora {
        eprintln!("  ⤫ {titulo}: {motivo}");
    }
    for (titulo, e) in &r.falhas {
        eprintln!("  ❌ {titulo}: {e}");
    }
    auli_scraper_kit::docs::relatar(dir, criados, r.pulados);
    if !r.fora.is_empty() {
        println!(
            "  {} resolução(ões) fora: o documento não tem as marcas (lista acima). A próxima rodada tenta de novo.",
            r.fora.len()
        );
    }
    if !r.falhas.is_empty() {
        bail!(
            "{} resolução(ões) falharam e {} ficaram sem tentar; a próxima rodada tenta só elas",
            r.falhas.len(),
            r.nao_tentadas
        );
    }
    Ok(())
}

/// O PDF consolidado: o texto (`-layout`), o texto em duas colunas (para o índice por assunto) e os links. Ao vivo,
/// os três vão para o cache; com `--usecache`, saem dele.
fn indice(rede: Option<&Rede>, data_dir: &str) -> Result<(String, String, Vec<String>)> {
    let dir = Path::new(data_dir).join("cache/consultas");
    let caminhos = ["indice.txt", "indice-colunas.txt", "indice-links.txt"].map(|n| dir.join(n));
    let Some(rede) = rede else {
        let ler = |p: &Path| {
            std::fs::read_to_string(p)
                .with_context(|| format!("{} (modo --usecache, sem rede)", p.display()))
        };
        let links = ler(&caminhos[2])?.lines().map(str::to_string).collect();
        return Ok((ler(&caminhos[0])?, ler(&caminhos[1])?, links));
    };
    let bytes = rede.get(INDICE)?;
    let texto = pdf::extrair(&bytes)?.texto;
    let colunas = pdf::texto_em_faixas(&bytes)?;
    let links = pdf::links(&bytes)?;
    std::fs::create_dir_all(&dir).with_context(|| format!("criar {}", dir.display()))?;
    for (p, conteudo) in caminhos.iter().zip([&texto, &colunas, &links.join("\n")]) {
        std::fs::write(p, conteudo).with_context(|| format!("gravar {}", p.display()))?;
    }
    Ok((texto, colunas, links))
}

static LINK: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"(?i)/Resolu%C3%A7%C3%B5es%20de%20Consulta/(\d{4})/(RC|CNA|DESP)(\d{3})_(\d{4})\.pdf$",
    )
    .unwrap()
});

/// Os arquivos para os quais o índice aponta. Erro se um link da pasta das resoluções sai do padrão
/// `<ano>/<série><NNN>_<ano>.pdf`, ou se a pasta e o nome divergem no ano. Os outros links (o portal, a legislação
/// citada) não contam.
fn refs_dos_links(links: &[String]) -> Result<BTreeMap<Ref, String>> {
    let mut out = BTreeMap::new();
    for url in links {
        if !url
            .to_lowercase()
            .contains("/resolu%c3%a7%c3%b5es%20de%20consulta/")
        {
            continue;
        }
        let Some(c) = LINK.captures(url) else {
            bail!("link da pasta das resoluções fora do padrão: {url}");
        };
        if c[1] != c[4] {
            bail!("link com a pasta de um ano e o arquivo de outro: {url}");
        }
        let serie = match c[2].to_uppercase().as_str() {
            "RC" => Serie::Rc,
            "CNA" => Serie::Cna,
            _ => Serie::Desp,
        };
        let r = Ref {
            ano: c[4].parse()?,
            serie,
            numero: c[3].parse()?,
        };
        out.insert(r, url.clone());
    }
    Ok(out)
}

/// Os links por ano e série não diminuem entre rodadas.
fn conferir_estado(data_dir: &str, arquivos: &BTreeMap<Ref, String>) -> Result<()> {
    let caminho = Path::new(data_dir).join(ESTADO);
    let Ok(texto) = std::fs::read_to_string(&caminho) else {
        return Ok(());
    };
    let antes: BTreeMap<String, usize> =
        serde_json::from_str(&texto).with_context(|| format!("{} ilegível", caminho.display()))?;
    let agora = contagem(arquivos);
    let menores: Vec<String> = antes
        .iter()
        .filter_map(|(chave, &n)| {
            let m = agora.get(chave).copied().unwrap_or(0);
            (m < n).then(|| format!("{chave}: {n} → {m}"))
        })
        .collect();
    if !menores.is_empty() {
        bail!(
            "o índice perdeu links desde a rodada anterior ({}); confira o PDF consolidado antes de rodar de novo",
            menores.join(", ")
        );
    }
    Ok(())
}

fn gravar_estado(data_dir: &str, arquivos: &BTreeMap<Ref, String>) -> Result<()> {
    let caminho = Path::new(data_dir).join(ESTADO);
    auli_contract::arquivo::escrever_atomico(
        &caminho,
        &format!("{}\n", serde_json::to_string_pretty(&contagem(arquivos))?),
    )
    .with_context(|| format!("gravar {}", caminho.display()))
}

/// `"2026 RC" → 39`.
fn contagem(arquivos: &BTreeMap<Ref, String>) -> BTreeMap<String, usize> {
    let mut out = BTreeMap::new();
    for r in arquivos.keys() {
        *out.entry(format!("{} {}", r.ano, r.serie.sigla()))
            .or_insert(0) += 1;
    }
    out
}

static SECAO: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"^(RESOLUÇ(?:ÕES|ÃO) DE CONSULTAS|CONSULTAS ACOLHIDAS|CONSULTAS NÃO ACOLHIDAS|DESPACHO DLO|DESPACHOS ESPECIAIS(?: - DLO)?)\s+(\d{4})$",
    )
    .unwrap()
});
/// O começo de uma entrada. A da RC 30/2025 repete o "RESOLUÇÃO DE CONSULTA".
static ENTRADA: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"^(?:RESOLUÇÃO DE CONSULTA\s+)?(RESOLUÇÃO DE CONSULTA|DESPACHO DLO|DESPACHO)\s+N\s*[º°o]?\.?\s*(\d{1,3})\s*/\s*(\d{4})",
    )
    .unwrap()
});

/// As entradas do texto do índice, pela seção em que estão: as de mérito (com o despacho da DLO) e os não
/// acolhimentos. As "Consultas acolhidas" não têm entrada numerada.
fn secoes(texto: &str) -> (BTreeSet<Ref>, BTreeSet<Ref>) {
    let mut merito = BTreeSet::new();
    let mut nao = BTreeSet::new();
    let mut atual: Option<String> = None;
    for l in texto.lines().map(clean) {
        if let Some(c) = SECAO.captures(&l) {
            atual = Some(c[1].to_string());
            continue;
        }
        let (Some(secao), Some(r)) = (&atual, ref_da_entrada(&l)) else {
            continue;
        };
        if secao.starts_with("RESOLUÇ") || secao.starts_with("DESPACHO") {
            merito.insert(r);
        } else if secao == "CONSULTAS NÃO ACOLHIDAS" {
            nao.insert(r);
        }
    }
    (merito, nao)
}

/// A resolução de uma linha que abre entrada no texto do índice.
fn ref_da_entrada(l: &str) -> Option<Ref> {
    let c = ENTRADA.captures(l)?;
    let serie = match &c[1] {
        "DESPACHO DLO" => Serie::Desp,
        "DESPACHO" => Serie::Cna,
        _ => Serie::Rc,
    };
    Some(Ref {
        ano: c[3].parse().ok()?,
        serie,
        numero: c[2].parse().ok()?,
    })
}

/// O link do fim da entrada, às vezes partido em duas linhas ("Veja o" / "inteiro teor").
static VEJA: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\s*Veja o\s+inteiro teor\s*").unwrap());

/// A resolução escaneada pela entrada dela no PDF consolidado (D-PECON-11): da linha que a abre até a entrada ou a seção
/// seguinte, sem o "VOLTAR" do alto das páginas. A ementa é a do cabeçalho da entrada, até "A Diretoria de
/// Legislação…" ou o "Veja o inteiro teor"; o corpo, o aviso e a entrada, com a data do DOE em parágrafo próprio no
/// lugar do "Veja o inteiro teor".
fn pela_entrada_do_indice(indice: &str, c: &Consulta) -> Result<Lida, String> {
    let linhas: Vec<String> = indice.lines().map(clean).collect();
    let inicio = linhas
        .iter()
        .position(|l| ref_da_entrada(l) == Some(c.r))
        .ok_or("PDF escaneado, sem texto, e sem entrada no PDF consolidado")?;
    let fim = linhas[inicio + 1..]
        .iter()
        .position(|l| ENTRADA.is_match(l) || SECAO.is_match(l))
        .map_or(linhas.len(), |k| inicio + 1 + k);
    let entrada: Vec<&str> = linhas[inicio..fim]
        .iter()
        .map(String::as_str)
        .filter(|l| *l != "VOLTAR")
        .collect();
    let entrada = clean(&entrada.join(" "));
    let ementa = EMENTA
        .captures(VEJA.splitn(&entrada, 2).next().unwrap_or_default())
        .map(|e| e[1].to_string())
        .ok_or("PDF escaneado, sem texto, e sem \"EMENTA:\" na entrada do PDF consolidado")?;
    Ok(Lida::nova(
        ementa,
        format!(
            "{AVISO_ESCANEADA}\n\n{}",
            VEJA.replace(&entrada, "\n\n").trim()
        ),
    ))
}

static REF_INDICE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^(RC|DESPACHO/DLO) (\d{4})/(\d{3})$").unwrap());
static LETRA: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^[A-ZÁÂÃÉÊÍÓÔÕÚÇ]$").unwrap());

/// O índice por assunto, do texto em duas colunas por faixa (D-PECON-8, `kit::pdf::texto_em_faixas`): o assunto em
/// caixa alta, numa ou mais linhas, e embaixo as resoluções (`RC 2024/058`, `DESPACHO/DLO 2024/001`), que podem
/// continuar no alto da coluna seguinte. O índice começa na letra "A" (a tabela "Acesse aqui pelo ano de resposta",
/// de anos e "X", vem antes dela) e acaba na 1ª seção de resoluções, que é centrada: a faixa de cima sai inteira antes
/// dela. Os assuntos de cada resolução ficam na ordem do índice, a alfabética.
fn assuntos(colunas: &str) -> BTreeMap<Ref, Vec<String>> {
    let mut out: BTreeMap<Ref, Vec<String>> = BTreeMap::new();
    let mut atual = String::new();
    let mut apos_ref = true;
    let mut comecou = false;
    for l in colunas.lines().map(clean) {
        if l.is_empty() {
            continue;
        }
        if SECAO.is_match(&l) {
            break;
        }
        if LETRA.is_match(&l) {
            comecou = true;
            apos_ref = true;
            continue;
        }
        if !comecou {
            continue;
        }
        if let Some(c) = REF_INDICE.captures(&l) {
            let serie = if &c[1] == "RC" {
                Serie::Rc
            } else {
                Serie::Desp
            };
            let (Ok(ano), Ok(numero)) = (c[2].parse(), c[3].parse()) else {
                continue;
            };
            if !atual.is_empty() {
                let v = out.entry(Ref { ano, serie, numero }).or_default();
                if !v.contains(&atual) {
                    v.push(atual.clone());
                }
            }
            apos_ref = true;
        } else if apos_ref {
            atual = l;
            apos_ref = false;
        } else {
            atual = format!("{atual} {l}");
        }
    }
    out
}

/// As resoluções de mérito e o despacho, com o link e os assuntos. Erro se uma entrada de mérito não tem link, ou se
/// uma RC do índice não está em seção nenhuma.
fn consultas(
    arquivos: &BTreeMap<Ref, String>,
    merito: &BTreeSet<Ref>,
    nao_acolhidas: &BTreeSet<Ref>,
    assuntos: &BTreeMap<Ref, Vec<String>>,
) -> Result<Vec<Consulta>> {
    let sem_link: Vec<String> = merito
        .iter()
        .filter(|r| !arquivos.contains_key(r))
        .map(Ref::titulo)
        .collect();
    if !sem_link.is_empty() {
        bail!(
            "resolução de mérito sem link no índice: {}",
            sem_link.join(", ")
        );
    }
    let sem_secao: Vec<String> = arquivos
        .keys()
        .filter(|r| r.serie != Serie::Cna && !merito.contains(r) && !nao_acolhidas.contains(r))
        .map(Ref::titulo)
        .collect();
    if !sem_secao.is_empty() {
        bail!(
            "arquivo do índice sem seção no texto: {}",
            sem_secao.join(", ")
        );
    }
    Ok(merito
        .iter()
        .map(|r| Consulta {
            r: *r,
            url: arquivos[r].clone(),
            assuntos: assuntos.get(r).cloned().unwrap_or_default(),
        })
        .collect())
}

/// O texto de um arquivo: do cache, ou baixado e guardado nele.
fn texto_do_arquivo(rede: Option<&Rede>, textos: &Path, url: &str) -> Result<String> {
    let nome = url.rsplit('/').next().unwrap_or_default();
    let cache = textos.join(format!("{}.txt", mddoc::slug(nome)));
    if let Ok(t) = std::fs::read_to_string(&cache) {
        return Ok(t);
    }
    let Some(rede) = rede else {
        bail!("{url}: sem o texto no cache (--usecache)");
    };
    let t = pdf::extrair(&rede.get(url)?)?.texto;
    std::fs::write(&cache, &t).with_context(|| format!("gravar {}", cache.display()))?;
    Ok(t)
}

/// As linhas do órgão antes do título.
static ORGAO: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^(?:DIRETORIA DE LEGISLAÇÃO|GERÊNCIA DE )").unwrap());
static NUMERO_RC: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"RESOLUÇÃO DE CONSULTA\s+N\s*[º°o]?\.?\s*(\d{1,3})\s*/\s*(\d{4})").unwrap()
});
static NUMERO_DESP: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"DESPACHO DLO\s+N\s*[º°o]?\.?\s*(\d{1,3})\s*/\s*(\d{4})").unwrap()
});
static EMENTA: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"EMENTA\s*:\s*(.+?)\s*(?:A Diretoria de Legislação|$)").unwrap());
/// Um campo do cabeçalho com o número no fim ("INSCRIÇÃO ESTADUAL: 0179604-60. ", "OAB/PE Nº 19.334. ", o "RESOLUÇÃO
/// DE CONSULTA N° 01/2022. " que em 2022 vem depois dos outros): sem o rótulo "EMENTA:" (a RC 36/2023), a ementa vem
/// depois do último.
static CAMPO: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"(?:INSCRIÇÃO ESTADUAL|CACEPE|CNPJ|CPF|OAB/[A-Z]{2}|RESOLUÇÃO DE CONSULTA)[^.]*?\d[\d./-]*\d\.\s",
    )
    .unwrap()
});
/// O título do relatório: "RELATÓRIO", "DO RELATÓRIO" (a RC 28/2022).
static RELATORIO: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^(?:DO\s+)?RELATÓRIO$").unwrap());
/// Sem ele, o cabeçalho acaba no 1º parágrafo numerado: o título "1. RELATÓRIO" (as RC 66 e 69/2022) ou, sem título
/// (a RC 25/2026), o "1. A Consulente…".
static PARAGRAFO_1: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^1\s*[.-]\s+\S").unwrap());
/// O título da resposta: "RESPOSTA", "DA RESPOSTA" (a RC 71/2022). Sem ele, "CONCLUSÃO" (a RC 11/2024) ou "3.
/// CONCLUSÃO" (as RC 66 e 69/2022).
static RESPOSTA: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^(?:DA\s+)?RESPOSTA$").unwrap());
static CONCLUSAO: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^(?:\d+\.\s*)?CONCLUSÃO$").unwrap());

/// A ementa e o corpo (D-PECON-6). `Err(motivo)` quando falta uma marca (RELATÓRIO e RESPOSTA; no despacho, INTEIRO
/// TEOR), a EMENTA, o número ou as assinaturas; quando o número é de outra resolução; ou quando o texto é de não
/// acolhimento ou de arquivamento.
fn ler(texto: &str, c: &Consulta) -> Result<Lida, String> {
    let linhas = sem_impressao(&sem_ligaduras(texto));
    let limpas: Vec<String> = linhas.iter().map(|l| clean(l)).collect();
    let achar = |re: &Regex, desde: usize| {
        limpas[desde..]
            .iter()
            .position(|l| re.is_match(l))
            .map(|i| desde + i)
    };
    let inicio = limpas
        .iter()
        .position(|l| !l.is_empty() && !ORGAO.is_match(l))
        .ok_or("sem texto (PDF escaneado)")?;
    let (fim_cabecalho, ultima_secao) = match c.r.serie {
        Serie::Desp => {
            let i = limpas[inicio..]
                .iter()
                .position(|l| l == "INTEIRO TEOR")
                .map(|i| inicio + i)
                .ok_or("sem \"INTEIRO TEOR\"")?;
            (i, i)
        }
        _ => {
            let Some(i_rel) = achar(&RELATORIO, inicio).or_else(|| achar(&PARAGRAFO_1, inicio))
            else {
                // O arquivamento a pedido (a RC 131/2022) não tem relatório nem resposta.
                if clean(&limpas[inicio..].join(" ")).contains("decide arquivar") {
                    return Err(
                        "o texto é de arquivamento, sem resposta (\"decide arquivar\")".into(),
                    );
                }
                return Err("sem \"RELATÓRIO\"".into());
            };
            let i_resp = achar(&RESPOSTA, i_rel)
                .or_else(|| achar(&CONCLUSAO, i_rel))
                .ok_or("sem \"RESPOSTA\"")?;
            (i_rel, i_resp)
        }
    };
    let cabecalho = clean(&limpas[inicio..fim_cabecalho].join(" "));
    let numero = match c.r.serie {
        Serie::Desp => &NUMERO_DESP,
        _ => &NUMERO_RC,
    };
    let n = numero
        .captures(&cabecalho)
        .ok_or("sem o número no cabeçalho")?;
    if n[1].parse::<u32>().ok() != Some(c.r.numero) || n[2].parse::<u32>().ok() != Some(c.r.ano) {
        return Err(format!("o documento é o nº {}/{}", &n[1], &n[2]));
    }
    if cabecalho.contains("resolve não acolher") {
        return Err("o texto é de não acolhimento (\"resolve não acolher\")".into());
    }
    let ementa = match (EMENTA.captures(&cabecalho), c.r.serie) {
        (Some(e), _) => e[1].to_string(),
        (None, Serie::Desp) if !c.assuntos.is_empty() => c.assuntos.join(SEPARADOR_TRILHA),
        (None, _) => ementa_sem_rotulo(&cabecalho).ok_or("sem \"EMENTA:\" no cabeçalho")?,
    };
    // As assinaturas: o nome de quem assina, centralizado e em caixa alta, o "De acordo" ou a assinatura eletrônica.
    let fim = (ultima_secao + 1..linhas.len())
        .find(|&i| {
            let l = &limpas[i];
            l.to_lowercase().starts_with("de acordo")
                || l.starts_with("Documento assinado eletronicamente")
                || (recuo(&linhas[i]) >= 20 && caixa_alta(l))
        })
        .ok_or("sem as assinaturas depois da última seção")?;
    let corpo: Vec<&str> = limpas[inicio..fim]
        .iter()
        .map(String::as_str)
        .filter(|l| !l.chars().all(|c| c == '_') || l.is_empty())
        .collect();
    Ok(Lida::nova(ementa, sem_brancos_repetidos(&corpo)))
}

/// A ementa sem o rótulo "EMENTA:": do fim do último campo do cabeçalho até "A Diretoria de Legislação…", em caixa
/// alta e sem outro rótulo de campo no meio (um "REPRESENTANTE: …" depois do último campo com número).
fn ementa_sem_rotulo(cabecalho: &str) -> Option<String> {
    let desde = CAMPO.find_iter(cabecalho).last()?.end();
    let ate = desde + cabecalho[desde..].find("A Diretoria de Legislação")?;
    let ementa = cabecalho[desde..ate].trim();
    (caixa_alta(ementa) && !ementa.contains(':')).then(|| ementa.to_string())
}

/// As linhas do `pdftotext -layout` sem o que o navegador e o SEI imprimem em cada página: o cabeçalho com a data e o
/// título da janela, o rodapé com a URL e "n/m", e o rodapé "SEI … / pg. N" do documento publicado. As linhas em
/// branco das pontas de cada página saem junto, para o parágrafo partido na quebra de página continuar.
fn sem_impressao(texto: &str) -> Vec<String> {
    let mut out = Vec::new();
    for pagina in texto.split('\u{c}') {
        let linhas: Vec<&str> = pagina
            .lines()
            .map(str::trim_end)
            .filter(|l| {
                let t = l.trim();
                !texto::IMPRESSAO.is_match(t) && !texto::RODAPE_SEI.is_match(t)
            })
            .collect();
        let ini = linhas
            .iter()
            .position(|l| !l.is_empty())
            .unwrap_or(linhas.len());
        let fim = linhas
            .iter()
            .rposition(|l| !l.is_empty())
            .map_or(ini, |i| i + 1);
        out.extend(linhas[ini..fim].iter().map(|l| l.to_string()));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    const INDICE_TXT: &str = include_str!("../tests/fixtures/pe-consultas-indice.txt");
    const INDICE_COLUNAS: &str = include_str!("../tests/fixtures/pe-consultas-indice-colunas.txt");
    const INDICE_LINKS: &str = include_str!("../tests/fixtures/pe-consultas-indice-links.txt");
    const RC_2022: &str = include_str!("../tests/fixtures/pe-consulta-2022.txt");
    const RC_2026: &str = include_str!("../tests/fixtures/pe-consulta-2026.txt");
    const DESP: &str = include_str!("../tests/fixtures/pe-consulta-despacho.txt");

    fn rc(ano: u32, numero: u32) -> Ref {
        Ref {
            ano,
            serie: Serie::Rc,
            numero,
        }
    }

    fn links() -> Vec<String> {
        INDICE_LINKS.lines().map(str::to_string).collect()
    }

    fn consulta(r: Ref, assuntos: &[&str]) -> Consulta {
        Consulta {
            r,
            url: format!("https://x/{}{:03}_{}.pdf", r.serie.sigla(), r.numero, r.ano),
            assuntos: assuntos.iter().map(|a| a.to_string()).collect(),
        }
    }

    #[test]
    fn os_links_dao_os_arquivos_e_o_link_fora_do_padrao_e_erro() {
        let arquivos = refs_dos_links(&links()).unwrap();
        assert_eq!(
            arquivos.keys().map(Ref::titulo).collect::<Vec<_>>(),
            [
                "Resolução de Consulta nº 01/2022",
                "Resolução de Consulta nº 02/2022",
                "Resolução de Consulta nº 03/2022",
                "Resolução de Consulta nº 01/2023",
                "Resolução de Consulta nº 01/2024",
                "Despacho DLO nº 001/2024",
                "Resolução de Consulta nº 39/2026",
                "Resolução de Consulta nº 59/2026",
            ]
        );
        assert_eq!(
            arquivos[&rc(2026, 39)],
            "https://www.sefaz.pe.gov.br/Legislacao/Tributaria/Documents/Legislacao/Resolu%C3%A7%C3%B5es%20de%20Consulta/2026/RC039_2026.pdf"
        );
        let mut torto = links();
        torto.push(
            "https://www.sefaz.pe.gov.br/Legislacao/Tributaria/Documents/Legislacao/Resolu%C3%A7%C3%B5es%20de%20Consulta/2026/RC40_2026.pdf"
                .into(),
        );
        assert!(refs_dos_links(&torto).is_err());
        let mut ano_trocado = links();
        ano_trocado.push(
            "https://www.sefaz.pe.gov.br/Legislacao/Tributaria/Documents/Legislacao/Resolu%C3%A7%C3%B5es%20de%20Consulta/2025/RC040_2026.pdf"
                .into(),
        );
        assert!(refs_dos_links(&ano_trocado).is_err());
    }

    #[test]
    fn a_secao_decide_o_merito_e_o_nao_acolhimento_fica_fora() {
        let (merito, nao) = secoes(INDICE_TXT);
        // A entrada da 01/2023 repete o "RESOLUÇÃO DE CONSULTA", como a da RC 30/2025 no índice real.
        assert_eq!(
            merito.iter().map(Ref::titulo).collect::<Vec<_>>(),
            [
                "Resolução de Consulta nº 01/2022",
                "Resolução de Consulta nº 03/2022",
                "Resolução de Consulta nº 01/2023",
                "Resolução de Consulta nº 01/2024",
                "Despacho DLO nº 001/2024",
                "Resolução de Consulta nº 39/2026",
            ]
        );
        assert_eq!(
            nao.iter()
                .map(|r| (r.titulo(), r.serie))
                .collect::<Vec<_>>(),
            [
                ("Resolução de Consulta nº 02/2022".to_string(), Serie::Rc),
                ("Resolução de Consulta nº 59/2026".to_string(), Serie::Cna),
            ]
        );
    }

    #[test]
    fn o_indice_por_assunto_segue_as_colunas_e_para_na_1a_secao() {
        let a = assuntos(INDICE_COLUNAS);
        assert_eq!(
            a[&rc(2022, 1)],
            [
                "BEBIDAS QUENTES",
                "IMPORTAÇÃO POR CONTA E ORDEM OU POR ENCOMENDA"
            ]
        );
        // A referência no alto da coluna da direita continua o último assunto da coluna da esquerda.
        assert_eq!(
            a[&rc(2023, 1)],
            ["DIFERIMENTO NA IMPORTAÇÃO DE MÁQUINAS E EQUIPAMENTOS"]
        );
        assert_eq!(
            a[&rc(2026, 39)],
            ["VEÍCULOS NOVOS", "ZONA FRANCA DE MANAUS"]
        );
        let desp = Ref {
            ano: 2024,
            serie: Serie::Desp,
            numero: 1,
        };
        assert_eq!(a[&desp], ["PERC ICMS/IPVA/ICD – LC 520/2023"]);
        // A tabela de anos e "X" antes da letra "A" e o texto depois da 1ª seção não viram assunto.
        assert!(
            a.values()
                .flatten()
                .all(|s| s.chars().any(char::is_alphabetic))
        );
        assert!(!a.values().flatten().any(|s| s.contains("CONSULENTE")));
        assert_eq!(a.len(), 5);
    }

    #[test]
    fn so_entra_o_merito_com_link_e_toda_rc_tem_secao() {
        let arquivos = refs_dos_links(&links()).unwrap();
        let (merito, nao) = secoes(INDICE_TXT);
        let c = consultas(&arquivos, &merito, &nao, &assuntos(INDICE_COLUNAS)).unwrap();
        assert_eq!(c.len(), 6);
        assert!(c.iter().all(|c| c.r.serie != Serie::Cna));
        let mut sem_link = merito.clone();
        sem_link.insert(rc(2026, 40));
        assert!(consultas(&arquivos, &sem_link, &nao, &BTreeMap::new()).is_err());
        let mut sem_secao = merito.clone();
        sem_secao.remove(&rc(2024, 1));
        assert!(consultas(&arquivos, &sem_secao, &nao, &BTreeMap::new()).is_err());
    }

    #[test]
    fn a_resolucao_de_2022_vira_ementa_e_corpo_sem_a_impressao_e_sem_as_assinaturas() {
        let lida = ler(RC_2022, &consulta(rc(2022, 1), &[])).unwrap();
        assert_eq!(
            lida.ementa,
            "ICMS. IMPORTAÇÃO DE BEBIDAS POR ENCOMENDA. ICMS-ST. NÃO CABE RECOLHIMENTO NA SAÍDA INTERNA."
        );
        assert!(
            lida.corpo
                .starts_with("CONSULTA FISCAL\n\nCONSULTA PROCESSO N° 1500000000.000000/2021-00."),
            "{}",
            lida.corpo
        );
        assert!(lida.corpo.contains("\nRELATÓRIO\n"));
        assert!(lida.corpo.contains("\nDO MÉRITO\n"));
        assert!(
            lida.corpo.ends_with(
                "É o entendimento sobre a Consulta.\n\nRecife (GEOT/DLO), 20 de janeiro de 2022."
            ),
            "{}",
            lida.corpo
        );
        for fora in [
            "SEI/GOVPE",
            "sei.pe.gov.br",
            "1/3",
            "07/03/2022 18:55",
            "DIRETORIA DE LEGISLAÇÃO",
            "FULANA",
            "DE ACORDO",
            "Documento assinado",
            "____",
        ] {
            assert!(!lida.corpo.contains(fora), "{fora:?} ficou no corpo");
        }
        // O parágrafo partido na quebra de página continua na linha seguinte.
        assert!(
            lida.corpo.contains("tributária.\nArt. 3º"),
            "{}",
            lida.corpo
        );
    }

    #[test]
    fn a_resolucao_de_2026_acaba_na_resposta_antes_do_nome_centralizado() {
        let lida = ler(RC_2026, &consulta(rc(2026, 39), &[])).unwrap();
        assert_eq!(
            lida.ementa,
            "ICMS. ART. 26 DO ANEXO 3 DO DECRETO Nº 44.650, DE 30 DE JUNHO DE 2017. DEFINIÇÃO DE VEÍCULO NOVO E DE \
             FABRICANTE."
        );
        assert!(
            lida.corpo
                .starts_with("RESOLUÇÃO DE CONSULTA\n\nRESOLUÇÃO DE CONSULTA N° 39/2026.")
        );
        assert!(lida.corpo.ends_with(
            "18. Que se responda à Consulente que ela é fabricante e dá saída de veículo novo, para fins de aplicação\n\
             do artigo 26 do Decreto nº 44.650, de 2017."
        ));
        assert!(!lida.corpo.contains("FULANO"));
        assert!(lida.corpo.contains("identificado"), "a ligadura sai");
    }

    #[test]
    fn o_despacho_vai_ate_o_inteiro_teor_e_a_ementa_e_o_assunto() {
        let desp = Ref {
            ano: 2024,
            serie: Serie::Desp,
            numero: 1,
        };
        let lida = ler(DESP, &consulta(desp, &["PERC ICMS/IPVA/ICD – LC 520/2023"])).unwrap();
        assert_eq!(lida.ementa, "PERC ICMS/IPVA/ICD – LC 520/2023");
        assert!(
            lida.corpo
                .starts_with("DESPACHO DLO N° 001/2024\n\nEXTRATO\n")
        );
        assert!(lida.corpo.contains("\nINTEIRO TEOR\n"));
        assert!(
            lida.corpo
                .ends_with("Aplica-se a Tabela B do Anexo 1 da Lei Complementar nº 520, de 2023.")
        );
        assert!(!lida.corpo.contains("pg. 2"));
        assert!(
            ler(DESP, &consulta(desp, &[])).is_err(),
            "sem EMENTA nem assunto"
        );
    }

    #[test]
    fn as_grafias_dos_titulos_e_a_ementa_sem_rotulo_da_1a_coleta() {
        let c = consulta(rc(2022, 1), &[]);
        let base = ler(RC_2022, &c).unwrap();
        // Os títulos das seções como a 1ª coleta os achou: o corpo é o mesmo, com o título como está. O relatório
        // sem o "1." no 1º parágrafo, para valer o título.
        let sem_1 = RC_2022.replace("1. A Consulente", "A Consulente");
        let base_sem_1 = ler(&sem_1, &c).unwrap();
        for (de, para) in [
            ("RELATÓRIO", "DO RELATÓRIO"),
            ("RELATÓRIO", "1. RELATÓRIO"),
            ("RESPOSTA", "DA RESPOSTA"),
            ("RESPOSTA", "CONCLUSÃO"),
            ("RESPOSTA", "3. CONCLUSÃO"),
            ("DO MÉRITO", "CONCLUSÃO"),
        ] {
            let lida = ler(&sem_1.replace(de, para), &c).unwrap();
            assert_eq!(lida.ementa, base.ementa, "{para}");
            assert_eq!(
                lida.corpo,
                base_sem_1
                    .corpo
                    .replace(&format!("\n{de}\n"), &format!("\n{para}\n")),
                "{para}"
            );
        }
        // Sem o título do relatório, o cabeçalho acaba no 1º parágrafo numerado.
        let lida = ler(&RC_2022.replace("RELATÓRIO", ""), &c).unwrap();
        assert_eq!(lida.ementa, base.ementa);
        assert_eq!(lida.corpo, base.corpo.replace("\nRELATÓRIO\n", "\n\n"));
        // Sem o rótulo "EMENTA:", a ementa vem depois do último campo, até "A Diretoria de Legislação".
        let sem_rotulo = RC_2022.replace("EMENTA: ", "");
        assert_eq!(ler(&sem_rotulo, &c).unwrap().ementa, base.ementa);
        let representante =
            sem_rotulo.replace("01/2022. ", "01/2022. REPRESENTANTE: CICRANO DE TAL. ");
        assert!(ler(&representante, &c).is_err(), "outro campo no meio");
        assert!(
            ler(
                &RC_2026.replace("EMENTA: ", ""),
                &consulta(rc(2026, 39), &[])
            )
            .is_err(),
            "sem \"A Diretoria de Legislação\""
        );
    }

    #[test]
    fn falta_de_marca_numero_de_outra_ou_nao_acolhimento_deixa_fora() {
        let c = consulta(rc(2022, 1), &[]);
        assert_eq!(
            ler(RC_2022, &consulta(rc(2022, 2), &[])).unwrap_err(),
            "o documento é o nº 01/2022"
        );
        assert_eq!(
            ler(&RC_2022.replace("RESPOSTA", "PARECER"), &c).unwrap_err(),
            "sem \"RESPOSTA\""
        );
        assert!(ler(&RC_2022.replace("EMENTA:", "ASSUNTO:"), &c).is_err());
        assert_eq!(
            ler("\u{c}\u{c}\u{c}", &c).unwrap_err(),
            "sem texto (PDF escaneado)"
        );
        // O arquivamento a pedido não tem relatório nem resposta (a RC 131/2022).
        let arquivamento = "RESOLUÇÃO DE CONSULTA\n\nRESOLUÇÃO DE CONSULTA N° 01/2022. PROCESSO N° \
            1500000000.000000/2022-00. CONSULENTE:\nEMPRESA EXEMPLO LTDA. EMENTA: ICMS. DIFERIMENTO. A Diretoria de \
            Legislação e Orientação Tributárias - DLO decide arquivar este processo,\na pedido da Consulente.\n\n\
            Recife (GEOT/DLO), 10 de novembro de 2022.\n\n                         FULANO DE TAL\n";
        assert!(ler(arquivamento, &c).unwrap_err().contains("arquivamento"));
        assert_eq!(
            ler(
                &arquivamento.replace("decide arquivar", "decide manter"),
                &c
            )
            .unwrap_err(),
            "sem \"RELATÓRIO\""
        );
        assert!(
            ler(
                &RC_2022.replace(
                    "responde a consulta nos seguintes termos",
                    "resolve não acolher a consulta"
                ),
                &c
            )
            .unwrap_err()
            .contains("não acolhimento")
        );
    }

    #[test]
    fn a_escaneada_entra_pela_entrada_do_indice_ate_a_entrada_ou_a_secao_seguinte() {
        let l = pela_entrada_do_indice(INDICE_TXT, &consulta(rc(2022, 3), &[])).unwrap();
        assert_eq!(l.ementa, "ICMS. PRODUTOR RURAL.");
        assert_eq!(
            l.corpo,
            format!(
                "{AVISO_ESCANEADA}\n\nRESOLUÇÃO DE CONSULTA Nº 03/2022. PROCESSO Nº 1500000000.000006/2022-00. \
                 CONSULENTE: EMPRESA EXEMPLO SEIS LTDA. EMENTA: ICMS. PRODUTOR RURAL.\n\nPublicada no DOE de \
                 30.12.2022."
            )
        );
        let l = pela_entrada_do_indice(INDICE_TXT, &consulta(rc(2023, 1), &[])).unwrap();
        assert!(
            l.corpo
                .ends_with("56/2022.\n\nPublicado no DOE de 31.01.2023."),
            "{}",
            l.corpo
        );
        // A RC 147/2022: a quebra de página com o "VOLTAR" no meio da resposta e o link partido em duas linhas.
        let indice = "RESOLUÇÃO         DE       CONSULTA        Nº       147/2022.          PROCESSO        Nº\n\
            1500000000.000008/2021-00 (PRT Nº 2020.000000000000-00) CONSULENTE:\n\
            EMPRESA EXEMPLO OITO S/A. CACEPE: 0000000-00. REPRESENTANTE: FULANO DE TAL.\n\
            EMENTA: ICMS. REGIME DE SUBSTITUIÇÃO TRIBUTÁRIA NAS OPERAÇÕES DE IMPORTAÇÃO\n\
            DO EXTERIOR E TRANSFERÊNCIA. A Diretoria de Legislação e Orientação Tributárias - DLO,\n\
            no exame do processo acima identificado, responde à consulta nos seguintes termos: 1. O\n\
            imposto antecipado só é exigível na saída subsequente; 2. Não está correto o entendimento\n\
            \u{c}                                                                                  VOLTAR\n\
            da Consulente quanto às transferências. Veja o\n\
            inteiro teor\n\
            Publicada no DOE de 08.12.2022.\n\
            RESOLUÇÃO DE CONSULTA N° 146/2022. PROCESSO N° 1500000000.000009/2021-00. EMENTA: ICMS.\n";
        let l = pela_entrada_do_indice(indice, &consulta(rc(2022, 147), &[])).unwrap();
        assert_eq!(
            l.ementa,
            "ICMS. REGIME DE SUBSTITUIÇÃO TRIBUTÁRIA NAS OPERAÇÕES DE IMPORTAÇÃO DO EXTERIOR E TRANSFERÊNCIA."
        );
        assert!(l.corpo.starts_with(AVISO_ESCANEADA));
        assert!(
            l.corpo.ends_with(
                "o entendimento da Consulente quanto às transferências.\n\nPublicada no DOE de 08.12.2022."
            ),
            "{}",
            l.corpo
        );
        assert!(!l.corpo.contains("VOLTAR") && !l.corpo.contains("146/2022"));
        // Sem entrada no índice, fica fora.
        assert!(pela_entrada_do_indice(indice, &consulta(rc(2022, 148), &[])).is_err());
    }

    #[test]
    fn o_estado_nao_deixa_o_indice_encolher() {
        let dir = std::env::temp_dir().join(format!("auli-pe-consultas-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let d = dir.to_str().unwrap();
        let arquivos = refs_dos_links(&links()).unwrap();
        gravar_estado(d, &arquivos).unwrap();
        let ok = conferir_estado(d, &arquivos);
        let mut menos = arquivos.clone();
        menos.remove(&rc(2022, 3));
        let encolheu = conferir_estado(d, &menos);
        std::fs::remove_dir_all(&dir).unwrap();
        assert!(ok.is_ok());
        assert!(format!("{:#}", encolheu.unwrap_err()).contains("2022 RC: 3 → 2"));
    }

    #[test]
    fn o_numero_vira_marca_na_resolucao_e_na_entrada_do_indice() {
        // Sem o rótulo, a ementa começa depois do último campo do cabeçalho, que aqui é o CNPJ.
        let texto = RC_2022
            .replacen("EMENTA: ICMS.", "CNPJ 11.222.333/0001-81. ICMS.", 1)
            .replacen(
                "POR ENCOMENDA.",
                "PELO CNPJ 11.444.777/0001-61 NO BRASIL.",
                1,
            )
            .replacen(
                "por encomenda.",
                "do CPF 529.982.247-25 e do CNPJ 11.222.333/0001-81.",
                1,
            );
        let l = ler(&texto, &consulta(rc(2022, 1), &[])).unwrap();
        assert_eq!(
            l.ementa,
            "ICMS. IMPORTAÇÃO DE BEBIDAS PELO CNPJ [CNPJ 1] NO BRASIL. ICMS-ST. NÃO CABE RECOLHIMENTO NA SAÍDA INTERNA."
        );
        assert!(l.corpo.contains("CNPJ [CNPJ 2]. ICMS."), "{}", l.corpo);
        assert!(
            l.corpo
                .contains("ocorre do CPF [CPF 1] e do CNPJ [CNPJ 2].")
        );

        let indice = INDICE_TXT.replacen("PRODUTOR RURAL.", "CNPJ 11.222.333/0001-81.", 1);
        let l = pela_entrada_do_indice(&indice, &consulta(rc(2022, 3), &[])).unwrap();
        assert_eq!(l.ementa, "ICMS. CNPJ [CNPJ 1].");
        assert!(
            l.corpo.contains("EMENTA: ICMS. CNPJ [CNPJ 1].\n"),
            "{}",
            l.corpo
        );
    }
}
