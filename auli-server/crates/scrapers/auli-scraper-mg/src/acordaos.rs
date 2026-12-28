//! acordaos — os acórdãos do CCMG (Conselho de Contribuintes do Estado de Minas Gerais), a segunda instância
//! administrativa de MG (o par do TARF do RS, do TAT de SC, do CCRF do PR e do TIT de SP). Estudo e decisões
//! D-CCMG-1..10: `docs/ESTUDO-MG-Consultas-Acordaos.md` (§5).
//!
//! FONTE (D-CCMG-1, D-CCMG-10) — o Diário Eletrônico do CC/MG: o calendário das datas de publicação (1 GET) e as
//! decisões de cada data (1 POST), com o link do PDF no `www`. As datas lidas ficam em `acordaos-diario.json`: a 1ª
//! rodada percorre as de 2020 em diante (~774, ~1 h); as seguintes, só as novas e as [`REVER`] últimas já vistas,
//! porque um acórdão pode sair de novo. O acórdão que ainda não saiu no Diário fica de fora, mesmo com o PDF no `www`.
//!
//! RECORTE (D-CCMG-2, D-CCMG-3) — os acórdãos de número de 2020 em diante (o `26` de `25.293/26/1ª`), das quatro
//! câmaras: a 1ª, a 2ª, a 3ª e a Especial.
//!
//! IDENTIDADE (D-CCMG-5, D-CCMG-8) — (número, ano, câmara), do nome do arquivo ([`Id::do_link`]): `2026/1/25293261.pdf`
//! é o 25.293/26/1ª, `2026/s/609026ce.pdf` é o 6.090/26/CE. Título `Acórdão 25.293/26/1ª`. O link é o PDF que o Diário
//! publica, em `https`; o acórdão que está em duas pastas de ano fica com a do ano do número.
//!
//! DOCUMENTO (D-CCMG-6) — `## resumo` = a ementa inteira, um parágrafo por tema, sem LLM; `ementa` = o trecho em caixa
//! alta do 1º tema; `## corpo` = do "Acórdão:" do cabeçalho até a "Sala das Sessões" (ou até o fim, no PDF que acaba
//! na decisão), sem as assinaturas e sem o cabeçalho e o rodapé que o PDF repete em cada página. O voto vencido que vem depois das assinaturas ("Voto
//! proferido pela Conselheira…", até a "Sala das Sessões" dele) fica no corpo.
//!
//! TRILHA (D-CCMG-9) — a classificação da consulta por matéria, do arquivo que o `acordaos-materias` grava
//! ([`crate::materias`]). Sem ele, ou com o acórdão ainda fora da árvore, a trilha fica vazia até a rodada mensal.
//!
//! INCREMENTAL — "existe ⇒ pula": o acórdão com `.md` nem baixa o PDF. O texto extraído fica em
//! `cache/acordaos/texto/` (D-CCMG-7). O `--usecache` não vai à rede: usa as datas já lidas e só o texto em cache.

use std::collections::BTreeMap;
use std::path::Path;
use std::sync::LazyLock;

use anyhow::{Context, Result, bail};
use regex::Regex;
use scraper::{Html, Selector};
use serde::{Deserialize, Serialize};

use auli_contract::mddoc::{self, DocHeader};
use auli_scraper_kit::pessoais::{Marcas, sem_marca_partida};
use auli_scraper_kit::{clean, pdf};

use crate::materias;
use crate::rede::Rede;

const ELEMENTOS: &str = "https://diarioeletronicoccmg.fazenda.mg.gov.br/opendiario/opencms/system/modules/br.gov.mg.sef.diarioeletronico/elements";
pub(crate) const DOCS_DIR: &str = "../data/mg/docs/acordaos";
/// As datas do Diário já lidas, com os links das decisões de cada uma.
const ESTADO: &str = "acordaos-diario.json";
/// D-CCMG-2.
const ANO_MINIMO: u32 = 2020;
/// As últimas datas já vistas que cada rodada lê de novo: 1 acórdão em 713 saiu em duas datas em 2026.
const REVER: usize = 5;
/// Guarda contra índice truncado: 6.884 acórdãos de 2020+ no Diário em 13/12/2026.
const MIN_ACORDAOS: usize = 6500;
/// Documentos por escrita na árvore.
const LOTE: usize = 200;
const MAX_FALHAS_SEGUIDAS: usize = 5;
/// Menos letras e algarismos que isto é PDF sem camada de texto: o menor da amostra tem ~5.600 caracteres.
const MIN_TEXTO: usize = 500;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub(crate) enum Camara {
    Primeira,
    Segunda,
    Terceira,
    Especial,
}

/// Um acórdão, como o nome do arquivo o identifica (D-CCMG-5). A ordem é ano → câmara → número.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub(crate) struct Id {
    /// Os dois dígitos do ano do número (`26`).
    pub aa: u32,
    pub camara: Camara,
    pub numero: u32,
}

static LINK: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)/acordaos/(\d{4})/(1|2|3|s)/(\d+?)(\d{2})(1|2|3|ce)\.pdf$").unwrap()
});

impl Id {
    /// O acórdão do link do PDF e o ano da pasta: `…/acordaos/2026/1/25293261.pdf` → (25.293/26/1ª, 2026). `None`
    /// se o link não segue o padrão ou se a pasta da câmara não bate com o sufixo do nome.
    pub(crate) fn do_link(url: &str) -> Option<(Id, u32)> {
        let c = LINK.captures(url.split(['?', '#']).next()?)?;
        let camara = match (
            c[2].to_ascii_lowercase().as_str(),
            c[5].to_ascii_lowercase().as_str(),
        ) {
            ("1", "1") => Camara::Primeira,
            ("2", "2") => Camara::Segunda,
            ("3", "3") => Camara::Terceira,
            ("s", "ce") => Camara::Especial,
            _ => return None,
        };
        let id = Id {
            aa: c[4].parse().ok()?,
            camara,
            numero: c[3].parse().ok()?,
        };
        Some((id, c[1].parse().ok()?))
    }

    /// Como o PDF escreve: `25.293/26/1ª`, `6.090/26/CE`.
    fn rotulo(&self) -> String {
        let n = if self.numero >= 1000 {
            format!("{}.{:03}", self.numero / 1000, self.numero % 1000)
        } else {
            self.numero.to_string()
        };
        let camara = match self.camara {
            Camara::Primeira => "1ª",
            Camara::Segunda => "2ª",
            Camara::Terceira => "3ª",
            Camara::Especial => "CE",
        };
        format!("{n}/{:02}/{camara}", self.aa)
    }

    pub(crate) fn titulo(&self) -> String {
        format!("Acórdão {}", self.rotulo())
    }

    /// A chave do acórdão no arquivo das matérias: `25293/26/1`, `6090/26/ce`.
    pub(crate) fn chave(&self) -> String {
        let camara = match self.camara {
            Camara::Primeira => "1",
            Camara::Segunda => "2",
            Camara::Terceira => "3",
            Camara::Especial => "ce",
        };
        format!("{}/{:02}/{camara}", self.numero, self.aa)
    }

    pub(crate) fn no_recorte(&self) -> bool {
        self.aa >= ANO_MINIMO % 100
    }
}

/// As datas do Diário lidas, `AAAA-MM-DD` → os links dos PDFs das decisões, como o Diário os publica. A data sem
/// decisão fica com a lista vazia.
#[derive(Debug, Default, Serialize, Deserialize)]
struct Diario {
    datas: BTreeMap<String, Vec<String>>,
}

/// O que o PDF traz.
#[derive(Debug, PartialEq)]
struct Acordao {
    /// Os parágrafos da ementa: um por tema, mais as linhas do resultado.
    ementa: Vec<String>,
    corpo: String,
}

pub fn run(data_dir: &str, use_cache: bool) -> Result<()> {
    // 1) O índice: as datas novas do Diário, e as guardas antes de qualquer download.
    let estado = Path::new(data_dir).join(ESTADO);
    let mut diario: Diario = match std::fs::read_to_string(&estado) {
        Ok(t) => {
            serde_json::from_str(&t).with_context(|| format!("{} ilegível", estado.display()))?
        }
        Err(_) => Diario::default(),
    };
    let rede = (!use_cache).then(Rede::new);
    match &rede {
        Some(rede) => atualizar(rede, &mut diario, &estado)?,
        None if diario.datas.is_empty() => {
            bail!(
                "--usecache sem o índice do Diário ({}): rode sem ele antes",
                estado.display()
            )
        }
        None => {}
    }
    let acordaos = acordaos(&diario)?;
    println!(
        "📇 Diário do CC/MG: {} datas lidas, {} acórdãos de {ANO_MINIMO} em diante.",
        diario.datas.len(),
        acordaos.len()
    );
    if acordaos.len() < MIN_ACORDAOS {
        bail!(
            "o Diário deu {} acórdãos (< {MIN_ACORDAOS}); abortando para não truncar.",
            acordaos.len()
        );
    }
    let trilhas = materias::trilhas(data_dir)?;

    // 2) Os PDFs dos acórdãos sem `.md`, em lotes.
    let dir = Path::new(DOCS_DIR);
    std::fs::create_dir_all(dir).with_context(|| format!("criar {DOCS_DIR}"))?;
    let textos = Path::new(data_dir).join("cache/acordaos/texto");
    std::fs::create_dir_all(&textos).with_context(|| format!("criar {}", textos.display()))?;
    let (mut criados, mut pulados, mut nao_tentados) = (0usize, 0usize, 0usize);
    let mut fora: Vec<(String, String)> = Vec::new();
    let mut falhas: Vec<(String, String)> = Vec::new();
    let mut lote: Vec<(DocHeader, Option<String>, String)> = Vec::new();
    let mut seguidas = 0;
    let total = acordaos.len();
    for (i, (id, link)) in acordaos.iter().enumerate() {
        let titulo = id.titulo();
        if dir.join(format!("{}.md", mddoc::slug(&titulo))).exists() {
            pulados += 1;
            continue;
        }
        match texto(rede.as_ref(), &textos, id, link) {
            Ok(t) => {
                seguidas = 0;
                match ler(&t, id) {
                    Ok(a) => {
                        let trilha = trilhas.get(&id.chave()).map_or("", String::as_str);
                        lote.push(documento(id, link, trilha, &a));
                    }
                    Err(motivo) => fora.push((titulo, motivo)),
                }
            }
            Err(e) => {
                falhas.push((titulo, format!("{e:#}")));
                seguidas += 1;
                if seguidas == MAX_FALHAS_SEGUIDAS {
                    nao_tentados = total - i - 1;
                    eprintln!(
                        "⚠️  {MAX_FALHAS_SEGUIDAS} acórdãos falharam em sequência: a rodada para aqui, e os que faltam \
                         ficam sem tentar."
                    );
                    break;
                }
            }
        }
        if lote.len() >= LOTE {
            let (c, p) = mddoc::escrever_lote_se_ausente_com_resumo(dir, &lote)?;
            criados += c;
            pulados += p;
            lote.clear();
            println!("  … {}/{total}", i + 1);
        }
    }
    let (c, p) = mddoc::escrever_lote_se_ausente_com_resumo(dir, &lote)?;
    criados += c;
    pulados += p;

    for (titulo, motivo) in &fora {
        eprintln!("  ⤫ {titulo}: {motivo}");
    }
    for (titulo, e) in &falhas {
        eprintln!("  ❌ {titulo}: {e}");
    }
    println!(
        "✅ árvore {}: {criados} novo(s), {pulados} já existente(s) (pulados), {} fora (sem as marcas do acórdão), \
         {} falha(s).",
        dir.display(),
        fora.len(),
        falhas.len()
    );
    if !falhas.is_empty() {
        bail!(
            "{} acórdão(s) falharam e {nao_tentados} ficaram sem tentar; a próxima rodada tenta só eles",
            falhas.len()
        );
    }
    Ok(())
}

/// Lê no Diário as datas novas do calendário e as [`REVER`] últimas já vistas, e grava o índice (a cada 25 datas e
/// no fim, também quando para no meio). Erro se o calendário veio vazio ou sem a última data já vista, se uma data
/// não tem nem a tabela nem o aviso de que não houve decisão, ou se uma data relida perdeu decisões.
fn atualizar(rede: &Rede, diario: &mut Diario, estado: &Path) -> Result<()> {
    let calendario =
        String::from_utf8_lossy(&rede.get(&format!("{ELEMENTOS}/carregaCalendario.jsp"))?)
            .into_owned();
    let datas = datas_do_calendario(&calendario)?;
    if let Some(ultima) = diario.datas.keys().next_back()
        && !datas.contains(ultima)
    {
        bail!("o calendário do Diário não tem mais {ultima}, a última data já lida");
    }
    let rever: Vec<String> = diario.datas.keys().rev().take(REVER).cloned().collect();
    let a_ler: Vec<&String> = datas
        .iter()
        .filter(|d| !diario.datas.contains_key(*d) || rever.contains(d))
        .collect();
    println!(
        "📅 Calendário do Diário: {} datas de {ANO_MINIMO}+, {} a ler ({} novas).",
        datas.len(),
        a_ler.len(),
        a_ler.len() - rever.len().min(a_ler.len())
    );
    for (i, data) in a_ler.iter().enumerate() {
        let lido = ler_data(rede, data).and_then(|links| match diario.datas.get(*data) {
            Some(antes) if links.len() < antes.len() => bail!(
                "o Diário tinha {} decisões em {data} e agora tem {}",
                antes.len(),
                links.len()
            ),
            _ => Ok(links),
        });
        match lido {
            Ok(links) => {
                diario.datas.insert((*data).clone(), links);
            }
            Err(e) => {
                gravar(estado, diario)?;
                return Err(e.context(format!("o Diário em {data}")));
            }
        }
        if (i + 1) % 25 == 0 {
            gravar(estado, diario)?;
            println!("  … {}/{} datas", i + 1, a_ler.len());
        }
    }
    gravar(estado, diario)
}

fn gravar(estado: &Path, diario: &Diario) -> Result<()> {
    auli_contract::arquivo::escrever_atomico(
        estado,
        &format!("{}\n", serde_json::to_string_pretty(diario)?),
    )
    .with_context(|| format!("gravar {}", estado.display()))
}

static DATA_CALENDARIO: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^(\d{2})-(\d{2})-(\d{4})$").unwrap());

/// As datas do calendário (`{"data1":"06-03-2014", …}`) de [`ANO_MINIMO`] em diante, em `AAAA-MM-DD` e em ordem.
fn datas_do_calendario(json: &str) -> Result<Vec<String>> {
    let mapa: serde_json::Map<String, serde_json::Value> =
        serde_json::from_str(json).context("o calendário do Diário não é o JSON esperado")?;
    let mut datas = Vec::new();
    for v in mapa.values() {
        let s = v.as_str().unwrap_or_default();
        let Some(c) = DATA_CALENDARIO.captures(s) else {
            bail!("data fora do formato no calendário do Diário: {v}");
        };
        if c[3].parse::<u32>()? >= ANO_MINIMO {
            datas.push(format!("{}-{}-{}", &c[3], &c[2], &c[1]));
        }
    }
    datas.sort();
    datas.dedup();
    if datas.is_empty() {
        bail!("o calendário do Diário não tem nenhuma data de {ANO_MINIMO} em diante");
    }
    Ok(datas)
}

/// Os links das decisões publicadas numa data (`AAAA-MM-DD`).
fn ler_data(rede: &Rede, data: &str) -> Result<Vec<String>> {
    let (a, m, d) = (&data[..4], &data[5..7], &data[8..10]);
    let corpo = rede.post_form(
        &format!("{ELEMENTOS}/consultar_pubdia_resultado_Decisao.jsp"),
        &[("date", &format!("{d}/{m}/{a}")), ("tipo", "decisao")],
    )?;
    links_do_dia(&String::from_utf8_lossy(&corpo))
}

static RESULTADO: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r#"id="resultadoDecisao"[^>]*>\s*(yes|no)\b"#).unwrap());
static TR: LazyLock<Selector> = LazyLock::new(|| Selector::parse("tr").unwrap());
static TD: LazyLock<Selector> = LazyLock::new(|| Selector::parse("td").unwrap());
static A: LazyLock<Selector> = LazyLock::new(|| Selector::parse("a[href]").unwrap());

/// Os links dos PDFs de uma data, na ordem da tabela e sem repetir (o acórdão de várias partes ocupa várias linhas).
/// Sem decisão, a página diz `resultadoDecisao` "no" e "Nenhuma decisão encontrada para este dia" (293 das 774 datas
/// de 2020+). Com decisão, ela diz "yes" e traz a tabela: a linha de cabeçalho (PTA … Acordão) e as decisões, com o
/// PDF na 4ª coluna. Qualquer outra coisa é erro.
fn links_do_dia(html: &str) -> Result<Vec<String>> {
    let Some(r) = RESULTADO.captures(html) else {
        bail!("a página não tem o resultadoDecisao (yes/no)");
    };
    if &r[1] == "no" {
        if !html.contains("Nenhuma decisão encontrada para este dia") {
            bail!("resultadoDecisao \"no\" sem o aviso de que não houve decisão");
        }
        return Ok(Vec::new());
    }
    let doc = Html::parse_document(html);
    let mut cabecalho = false;
    let mut links: Vec<String> = Vec::new();
    for tr in doc.select(&TR) {
        let tds: Vec<_> = tr.select(&TD).collect();
        let textos: Vec<String> = tds
            .iter()
            .map(|td| clean(&td.text().collect::<String>()))
            .collect();
        if textos.first().is_some_and(|t| t == "PTA")
            && textos.iter().any(|t| t == "Acordão" || t == "Acórdão")
        {
            cabecalho = true;
            continue;
        }
        if tds.len() < 10 {
            continue;
        }
        if !cabecalho {
            bail!("resultadoDecisao \"yes\" sem a linha de cabeçalho da tabela antes das decisões");
        }
        let Some(href) = tds[3].select(&A).find_map(|a| a.value().attr("href")) else {
            bail!("uma decisão sem o link do PDF ({:?})", textos[3]);
        };
        let href = href.trim().to_string();
        if !links.contains(&href) {
            links.push(href);
        }
    }
    if !cabecalho {
        bail!("resultadoDecisao \"yes\" sem a linha de cabeçalho da tabela");
    }
    if links.is_empty() {
        bail!("resultadoDecisao \"yes\" sem nenhuma decisão na tabela");
    }
    Ok(links)
}

/// Os acórdãos do recorte, um por identidade, com o link em `https` (D-CCMG-8). Entre dois links do mesmo acórdão
/// fica o da pasta do ano do número (D-CCMG-5). Erro se um link não dá a identidade.
fn acordaos(diario: &Diario) -> Result<Vec<(Id, String)>> {
    let mut por_id: BTreeMap<Id, (String, u32)> = BTreeMap::new();
    for links in diario.datas.values() {
        for l in links {
            let Some((id, pasta)) = Id::do_link(l) else {
                bail!("o número do acórdão não sai do link {l}");
            };
            if !id.no_recorte() {
                continue;
            }
            let https = match l.strip_prefix("http://") {
                Some(resto) => format!("https://{resto}"),
                None => l.clone(),
            };
            let do_ano = 2000 + id.aa;
            por_id
                .entry(id)
                .and_modify(|(link, p)| {
                    if *p != do_ano && pasta == do_ano {
                        (*link, *p) = (https.clone(), pasta);
                    }
                })
                .or_insert((https, pasta));
        }
    }
    Ok(por_id
        .into_iter()
        .map(|(id, (link, _))| (id, link))
        .collect())
}

/// O texto do PDF: do cache (D-CCMG-7), ou baixado e guardado nele.
fn texto(rede: Option<&Rede>, textos: &Path, id: &Id, link: &str) -> Result<String> {
    let cache = textos.join(format!("{}.txt", mddoc::slug(&id.titulo())));
    if let Ok(t) = std::fs::read_to_string(&cache) {
        return Ok(t);
    }
    let Some(rede) = rede else {
        bail!("sem o texto no cache (--usecache)");
    };
    let t = pdf::extrair(&rede.get(link)?)?.texto;
    std::fs::write(&cache, &t).with_context(|| format!("gravar {}", cache.display()))?;
    Ok(t)
}

const TOPO: &str = "CONSELHO DE CONTRIBUINTES DO ESTADO DE MINAS GERAIS";
static DISPONIBILIZADO: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^Disponibilizado no Diário Eletrônico em \d{2}/\d{2}/\d{4}").unwrap()
});
/// O pé da página: `25.344/26/1ª 5`.
static NUMERO_PAGINA: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^[\d.]+/\d{2}/(?:\dª|CE)\s+\d{1,3}$").unwrap());
/// O ano tem dois algarismos; a fonte também escreve "24.267/0026/2ª".
static CABECALHO: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^Acórdão:\s*([\d.]+)/(?:\d{2})?(\d{2})/(\dª|CE)").unwrap());
/// A fonte também junta à linha o "Presidente" da assinatura ao lado ("Presidente Sala das Sessões, …").
static SALA: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^(?:Presidente\s+)?Sala das Sessões").unwrap());
/// A decisão: "ACORDA a 2ª Câmara de Julgamento…", "ACORDA a Câmara Especial…". Ela tem o título "DECISÃO" na
/// maioria dos PDFs, mas há os que o escrevem "Decisão" ou "DECISÃO/" e os que não têm título.
static ACORDA: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)\bACORDA a (?:[123]ª|Câmara Especial)").unwrap());
static VOTO: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^Voto proferido").unwrap());
/// A linha que fecha a ementa com o resultado: "Lançamento procedente. Decisão unânime.", "Recurso de Revisão
/// conhecido à unanimidade e não provido pelo voto de qualidade.", "… Simples Nacional. Decisões unânimes."
static RESULTADO_EMENTA: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"(?i)decis(?:ão|ões) (?:unânimes?|por maioria|pelo voto)|à unanimidade|por maioria de votos|pelo voto de qualidade",
    )
    .unwrap()
});
/// O começo do resultado, nas fórmulas que o CCMG usa: "Lançamento parcialmente procedente.", "Improcedente a
/// impugnação relativa à exclusão do Simples Nacional.", "Recurso de Revisão conhecido…", "Decadência não
/// reconhecida.". A linha que abre assim começa o parágrafo do resultado quando a decisão está nela ou na linha
/// seguinte (a linha do resultado quebra antes do "Decisões unânimes."), e mesmo sem o ponto final no tema de cima,
/// que a fonte às vezes esquece.
static ABRE_RESULTADO: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(concat!(
        r"^(?:Lançamento (?:[Pp]arcialmente )?(?:[Pp]rocedente|[Ii]mprocedente)",
        r"|Impugnação (?:parcialmente )?(?:procedente|improcedente)",
        r"|(?:Improcedente|Procedente|Parcialmente procedente) a (?:[Ii]mpugnação|responsabilidade)",
        r"|Reclamação (?:deferida|indeferida)",
        r"|Decadência (?:não )?reconhecida",
        r"|Declarado nulo",
        r"|(?:Recursos?|Pedidos?) (?:de Revisão|de Retificação|[Ii]nominados?|da Câmara)\b)",
    ))
    .unwrap()
});

/// O acórdão (D-CCMG-6). `Err(motivo)` quando o PDF não tem texto, não é o acórdão do link, ou falta uma marca: o
/// "Acórdão:" do cabeçalho, a "EMENTA" (que a fonte também escreve "MENTA") e o que a fecha ("RELATÓRIO" ou
/// "DECISÃO"), e o "ACORDA a <colegiado>" da decisão. O corpo termina na "Sala das Sessões"; o PDF que acaba na
/// decisão, sem ela, vai até o fim do texto.
fn ler(bruto: &str, id: &Id) -> Result<Acordao, String> {
    if bruto.chars().filter(|c| c.is_alphanumeric()).count() < MIN_TEXTO {
        return Err("o PDF não tem camada de texto".into());
    }
    let linhas = sem_cabecalho_e_rodape(bruto);
    let i_ac = linhas
        .iter()
        .position(|l| CABECALHO.is_match(l))
        .ok_or("sem o \"Acórdão:\" do cabeçalho")?;
    let c = CABECALHO.captures(&linhas[i_ac]).expect("casou acima");
    let numero: u32 = c[1]
        .replace('.', "")
        .parse()
        .map_err(|_| "número ilegível no cabeçalho")?;
    let aa: u32 = c[2].parse().map_err(|_| "ano ilegível no cabeçalho")?;
    let camara_ok = match id.camara {
        Camara::Primeira => &c[3] == "1ª",
        Camara::Segunda => &c[3] == "2ª",
        Camara::Terceira => &c[3] == "3ª",
        Camara::Especial => &c[3] == "CE",
    };
    if numero != id.numero || aa != id.aa || !camara_ok {
        return Err(format!("o PDF é o acórdão {}/{}/{}", &c[1], &c[2], &c[3]));
    }
    let depois = |de: usize, f: &dyn Fn(&str) -> bool| {
        linhas[de..].iter().position(|l| f(l)).map(|k| de + k)
    };
    let i_em = depois(i_ac, &|l| matches!(l, "EMENTA" | "MENTA")).ok_or("sem \"EMENTA\"")?;
    let i_fim_em = depois(i_em, &|l| l == "RELATÓRIO" || l == "DECISÃO")
        .ok_or("sem o \"RELATÓRIO\" ou a \"DECISÃO\" depois da ementa")?;
    depois(i_fim_em, &|l| ACORDA.is_match(l)).ok_or("sem o \"ACORDA a <colegiado>\" da decisão")?;
    let fim = depois(i_fim_em, &|l| SALA.is_match(l)).unwrap_or(linhas.len() - 1);
    let ementa = paragrafos(&linhas[i_em + 1..i_fim_em]);
    if ementa.is_empty() {
        return Err("a ementa está vazia".into());
    }

    let mut corpo: Vec<&str> = linhas[i_ac..=fim].iter().map(String::as_str).collect();
    let mut k = fim + 1;
    while let Some(i_voto) = depois(k, &|l| VOTO.is_match(l)) {
        let Some(i_fim) = depois(i_voto, &|l| SALA.is_match(l)) else {
            break;
        };
        corpo.push("");
        corpo.extend(linhas[i_voto..=i_fim].iter().map(String::as_str));
        k = i_fim + 1;
    }
    Ok(Acordao {
        ementa,
        corpo: sem_brancos_repetidos(&corpo),
    })
}

/// As linhas do `pdftotext -layout` sem o "CONSELHO DE CONTRIBUINTES…" do alto de cada página e sem o pé (o número
/// do acórdão com o da página, e o carimbo "Disponibilizado no Diário Eletrônico em …", que falta nos mais antigos).
/// As linhas em branco das pontas de cada página saem junto: o parágrafo que a quebra de página partiu continua na
/// linha seguinte.
fn sem_cabecalho_e_rodape(bruto: &str) -> Vec<String> {
    let mut out = Vec::new();
    for p in bruto.split('\u{c}') {
        let p: Vec<String> = p.lines().map(clean).collect();
        let mut ini = 0;
        while ini < p.len() && p[ini].is_empty() {
            ini += 1;
        }
        if ini < p.len() && p[ini] == TOPO {
            ini += 1;
        }
        let mut fim = p.len();
        loop {
            while fim > ini && p[fim - 1].is_empty() {
                fim -= 1;
            }
            if fim > ini
                && (DISPONIBILIZADO.is_match(&p[fim - 1]) || NUMERO_PAGINA.is_match(&p[fim - 1]))
            {
                fim -= 1;
            } else {
                break;
            }
        }
        while ini < fim && p[ini].is_empty() {
            ini += 1;
        }
        out.extend(p[ini..fim].iter().cloned());
    }
    out
}

/// A ementa em parágrafos. O PDF não separa os temas por linha em branco: um tema novo começa na linha depois de um
/// ponto final que abre com duas palavras em caixa alta ("MERCADORIA – SAÍDA…"), e a linha do resultado ("Lançamento
/// procedente. Decisão unânime.") também começa um parágrafo, inclusive quando a decisão quebra para a linha de
/// baixo ou o tema de cima não tem ponto final ([`ABRE_RESULTADO`]).
fn paragrafos(linhas: &[String]) -> Vec<String> {
    let linhas: Vec<&String> = linhas.iter().filter(|l| !l.is_empty()).collect();
    let mut out: Vec<String> = Vec::new();
    for (i, l) in linhas.iter().enumerate() {
        let resultado = RESULTADO_EMENTA.is_match(l);
        let abre_resultado = ABRE_RESULTADO.is_match(l)
            && (resultado
                || linhas
                    .get(i + 1)
                    .is_some_and(|prox| RESULTADO_EMENTA.is_match(&format!("{l} {prox}"))));
        match out.last_mut() {
            Some(p) if !((p.ends_with('.') && (abre_tema(l) || resultado)) || abre_resultado) => {
                p.push(' ');
                p.push_str(l);
            }
            _ => out.push((*l).clone()),
        }
    }
    out
}

/// A linha começa com duas palavras em caixa alta, de duas letras ou mais, antes da primeira minúscula.
fn abre_tema(linha: &str) -> bool {
    let ate_minuscula: String = linha.chars().take_while(|c| !minuscula(*c)).collect();
    ate_minuscula
        .split_whitespace()
        .filter(|t| t.chars().filter(|c| c.is_alphabetic()).count() >= 2)
        .count()
        >= 2
}

/// Letra minúscula; `º` e `ª` (que o Unicode conta como minúsculas) não contam.
fn minuscula(c: char) -> bool {
    c.is_lowercase() && c != 'º' && c != 'ª'
}

/// O assunto (D-CCMG-6): o trecho em caixa alta do 1º tema, até o 1º ponto ou a 1ª palavra com minúscula, sem o
/// separador do fim ("RESPONSABILIDADE TRIBUTÁRIA - SÓCIO - ELEIÇÃO ERRÔNEA"). Se o tema não abre em caixa alta, a
/// 1ª frase, até 300 caracteres.
fn assunto(tema: &str) -> String {
    let mut palavras = Vec::new();
    for t in tema.split_whitespace() {
        if t.chars().any(minuscula) {
            break;
        }
        palavras.push(t);
        if t.ends_with('.') {
            break;
        }
    }
    let caixa_alta = palavras
        .join(" ")
        .trim_end_matches(['.', '-', '–', ' '])
        .to_string();
    if caixa_alta.chars().filter(|c| c.is_alphabetic()).count() >= 2 {
        return caixa_alta;
    }
    let frase = tema.split_inclusive(". ").next().unwrap_or(tema).trim();
    match frase.char_indices().nth(300) {
        Some((i, _)) => format!("{}…", sem_marca_partida(&frase[..i])),
        None => frase.to_string(),
    }
}

/// As linhas juntas, com uma linha em branco no máximo entre dois trechos.
fn sem_brancos_repetidos(linhas: &[&str]) -> String {
    let mut out: Vec<&str> = Vec::new();
    for l in linhas {
        if l.is_empty() && out.last().is_none_or(|u| u.is_empty()) {
            continue;
        }
        out.push(l);
    }
    out.join("\n")
}

/// O `.md` (D-CCMG-6, D-CCMG-9): o assunto no cabeçalho, a trilha das matérias, a ementa inteira no resumo. O CPF e o
/// CNPJ saem antes de o assunto ser cortado.
fn documento(
    id: &Id,
    link: &str,
    trilha: &str,
    a: &Acordao,
) -> (DocHeader, Option<String>, String) {
    let mut marcas = Marcas::default();
    // Os temas juntos: o número partido na linha pode ter ficado em dois.
    let mut resumo = marcas.tirar(&a.ementa.join("\n"));
    let tema = resumo.lines().next().unwrap_or_default();
    let mut h = mddoc::cabecalho_jurisprudencia(&id.titulo(), &assunto(tema), link);
    h.trilha = trilha.to_string();
    let mut corpo = a.corpo.clone();
    marcas.fechar(&mut [&mut h.ementa, &mut resumo, &mut corpo]);
    (h, Some(resumo), corpo)
}

#[cfg(test)]
mod tests {
    use super::*;

    const CALENDARIO: &str = include_str!("../tests/fixtures/mg-diario-calendario.json");
    const DIA: &str = include_str!("../tests/fixtures/mg-diario-dia.html");
    const DIA_SEM: &str = include_str!("../tests/fixtures/mg-diario-dia-sem-decisao.html");
    const CAMARA: &str = include_str!("../tests/fixtures/mg-acordao-camara.txt");
    const CE: &str = include_str!("../tests/fixtures/mg-acordao-ce.txt");

    fn id(link: &str) -> Id {
        Id::do_link(link).unwrap().0
    }

    #[test]
    fn a_identidade_sai_do_nome_do_arquivo() {
        let b = "http://www.fazenda.mg.gov.br/secretaria/conselho_contribuintes/acordaos";
        let (i, pasta) = Id::do_link(&format!("{b}/2026/1/25293261.pdf")).unwrap();
        assert_eq!(
            (i.titulo(), i.chave(), pasta),
            ("Acórdão 25.293/26/1ª".into(), "25293/26/1".into(), 2026)
        );
        let (i, _) = Id::do_link(&format!("{b}/2026/s/609026ce.pdf")).unwrap();
        assert_eq!(
            (i.titulo(), i.chave()),
            ("Acórdão 6.090/26/CE".into(), "6090/26/ce".into())
        );
        assert_eq!(
            id(&format!("{b}/2020/2/22482202.pdf")).titulo(),
            "Acórdão 22.482/20/2ª"
        );
        assert_eq!(
            id(&format!("{b}/2021/3/23947213.pdf")).titulo(),
            "Acórdão 23.947/21/3ª"
        );
        assert_eq!(
            id("/export/sites/fazenda/secretaria/conselho_contribuintes/acordaos/2025/1/24953251.pdf").chave(),
            "24953/25/1"
        );
        assert!(
            Id::do_link(&format!("{b}/2026/1/609026ce.pdf")).is_none(),
            "pasta 1 com sufixo ce"
        );
        assert!(
            Id::do_link(&format!("{b}/2026/s/25293261.pdf")).is_none(),
            "pasta s com sufixo 1"
        );
        assert!(Id::do_link(&format!("{b}/2026/1/relatorio.pdf")).is_none());
    }

    #[test]
    fn o_calendario_fica_com_2020_em_diante_em_ordem() {
        assert_eq!(
            datas_do_calendario(CALENDARIO).unwrap(),
            ["2020-01-13", "2025-08-01", "2026-01-12", "2026-12-11"]
        );
        assert!(
            datas_do_calendario(r#"{"data1":"06-03-2014"}"#).is_err(),
            "nenhuma de 2020+"
        );
        assert!(
            datas_do_calendario(r#"{"data1":"2026-12-11"}"#).is_err(),
            "outro formato"
        );
    }

    #[test]
    fn o_dia_da_os_pdfs_sem_repetir_e_o_dia_sem_decisao_da_nada() {
        assert_eq!(
            links_do_dia(DIA).unwrap(),
            [
                "http://www.fazenda.mg.gov.br/secretaria/conselho_contribuintes/acordaos/2025/2/23983252.pdf",
                "http://www.fazenda.mg.gov.br/secretaria/conselho_contribuintes/acordaos/2025/s/591625ce.pdf",
            ]
        );
        assert!(links_do_dia(DIA_SEM).unwrap().is_empty());
    }

    #[test]
    fn o_dia_fora_da_forma_e_erro() {
        assert!(links_do_dia("<html><body>Erro interno</body></html>").is_err());
        assert!(
            links_do_dia(&DIA_SEM.replace("Nenhuma decisão encontrada para este dia", "")).is_err()
        );
        assert!(
            format!(
                "{:#}",
                links_do_dia(&DIA.replace(">PTA<", ">Processo<")).unwrap_err()
            )
            .contains("cabeçalho")
        );
        assert!(
            links_do_dia(&DIA.replace("href=\"http://www.fazenda", "data-x=\"")).is_err(),
            "sem o PDF"
        );
    }

    #[test]
    fn um_acordao_por_identidade_em_https_e_na_pasta_do_ano_do_numero() {
        let b = "http://www.fazenda.mg.gov.br/secretaria/conselho_contribuintes/acordaos";
        let mut diario = Diario::default();
        diario.datas.insert(
            "2020-12-29".into(),
            vec![
                format!("{b}/2020/1/24073221.pdf"),
                format!("{b}/2020/2/22482192.pdf"),
            ],
        );
        diario.datas.insert(
            "2022-03-01".into(),
            vec![format!("{b}/2022/1/24073221.pdf")],
        );
        diario.datas.insert(
            "2026-07-17".into(),
            vec![format!("{b}/2026/2/24153262.pdf")],
        );
        diario.datas.insert(
            "2026-07-22".into(),
            vec![format!("{b}/2026/2/24153262.pdf")],
        );
        diario.datas.insert("2026-08-01".into(), vec![]);
        let a = acordaos(&diario).unwrap();
        let resumo: Vec<(String, &str)> = a.iter().map(|(i, l)| (i.titulo(), l.as_str())).collect();
        let https = b.replacen("http://", "https://", 1);
        assert_eq!(
            resumo,
            [
                (
                    "Acórdão 24.073/22/1ª".into(),
                    format!("{https}/2022/1/24073221.pdf").as_str()
                ),
                (
                    "Acórdão 24.153/26/2ª".into(),
                    format!("{https}/2026/2/24153262.pdf").as_str()
                ),
            ],
            "o /19 fica fora; o da pasta 2020 perde para a do ano do número; o republicado é um só"
        );
        diario
            .datas
            .insert("2026-09-01".into(), vec![format!("{b}/2026/2/aviso.pdf")]);
        assert!(acordaos(&diario).is_err());
    }

    #[test]
    fn o_acordao_de_camara_sai_sem_cabecalho_rodape_e_assinaturas_e_com_o_voto_vencido() {
        let i = id("https://x/acordaos/2023/2/23354232.pdf");
        let a = ler(CAMARA, &i).unwrap();
        assert_eq!(
            assunto(&a.ementa[0]),
            "RESPONSABILIDADE TRIBUTÁRIA – SÓCIO - COMPROVAÇÃO DO PODER DE GERÊNCIA - CORRETA A ELEIÇÃO"
        );
        assert_eq!(
            a.ementa,
            [
                "RESPONSABILIDADE TRIBUTÁRIA – SÓCIO - COMPROVAÇÃO DO PODER DE GERÊNCIA - CORRETA A ELEIÇÃO. O \
                 sócio-administrador responde pelos créditos tributários, por força do art. 135, inciso III do CTN.",
                "MERCADORIA - SAÍDA DESACOBERTADA - CARTÃO DE CRÉDITO E/OU DÉBITO. Constatada a saída de mercadorias \
                 desacobertadas, apurada mediante confronto com os extratos das administradoras de cartões. \
                 Procedimento tecnicamente idôneo, nos termos do art. 194 do RICMS/02.",
                "SIMPLES NACIONAL - EXCLUSÃO - AUSÊNCIA DE IMPUGNAÇÃO. Exclusão da Autuada do Regime do Simples \
                 Nacional, nos termos da Lei Complementar nº 123/06.",
                "Lançamento parcialmente procedente. Decisão por maioria de votos.",
            ]
        );
        assert!(
            a.corpo
                .starts_with("Acórdão: 23.354/23/2ª Rito: Sumário\nPTA/AI: 01.000000000-00\n")
        );
        for fora in [
            TOPO,
            "Disponibilizado no Diário",
            "23.354/23/2ª 1",
            "Relator",
            "Presidente",
            "Conselheira\n",
        ] {
            assert!(
                !a.corpo.contains(fora),
                "{fora:?} ficou no corpo:\n{}",
                a.corpo
            );
        }
        assert!(
            a.corpo
                .contains("idôneo, nos termos do art. 194 do\nRICMS/02."),
            "a quebra de página some"
        );
        assert!(a.corpo.contains(
            "\nSala das Sessões, 23 de fevereiro de 2023.\n\nVoto proferido pela Conselheira"
        ));
        assert!(
            a.corpo
                .ends_with("Sala das Sessões, 23 de fevereiro de 2023.")
        );
        assert_eq!(
            a.corpo.matches("PTA/AI:").count(),
            1,
            "o cabeçalho repetido do voto sai"
        );
    }

    #[test]
    fn o_acordao_da_ce_tem_a_ementa_de_um_tema_e_o_resultado_que_quebra_linha() {
        let i = id("https://x/acordaos/2024/s/577524ce.pdf");
        let a = ler(CE, &i).unwrap();
        assert_eq!(
            assunto(&a.ementa[0]),
            "RECURSO DE REVISÃO - NÃO CONHECIMENTO - DIVERGÊNCIA JURISPRUDENCIAL NÃO COMPROVADA"
        );
        assert_eq!(a.ementa.len(), 2);
        assert_eq!(
            a.ementa[1],
            "Recurso de Revisão conhecido à unanimidade e não provido pelo voto de qualidade."
        );
        assert!(
            a.corpo
                .ends_with("Sala das Sessões, 09 de fevereiro de 2024.")
        );
    }

    #[test]
    fn pdf_de_outro_acordao_ou_sem_marca_fica_fora() {
        let i = id("https://x/acordaos/2024/s/577524ce.pdf");
        assert_eq!(
            ler(CE, &id("https://x/acordaos/2024/s/577624ce.pdf")).unwrap_err(),
            "o PDF é o acórdão 5.775/24/CE"
        );
        assert!(
            ler(CE, &id("https://x/acordaos/2024/1/5775241.pdf")).is_err(),
            "outra câmara"
        );
        assert!(ler(&CE.replace("EMENTA", "Ementa"), &i).is_err());
        assert!(
            ler(
                &CE.replace("RELATÓRIO\n", "VOTO\n")
                    .replace("DECISÃO\n", "VOTO\n"),
                &i
            )
            .is_err()
        );
        assert_eq!(
            ler(&CE.replace("ACORDA a Câmara", "ACORDA o Conselho"), &i).unwrap_err(),
            "sem o \"ACORDA a <colegiado>\" da decisão"
        );
        assert_eq!(
            ler("CONSELHO", &i).unwrap_err(),
            "o PDF não tem camada de texto"
        );
    }

    #[test]
    fn as_grafias_reais_da_fonte_entram() {
        let i = id("https://x/acordaos/2023/2/23354232.pdf");
        let a = ler(CAMARA, &i).unwrap();
        for (grafia, texto) in [
            ("MENTA", CAMARA.replacen("EMENTA", "MENTA", 1)),
            (
                "ano com 4 algarismos",
                CAMARA.replacen("23.354/23/2ª", "23.354/0023/2ª", 1),
            ),
            ("Decisão", CAMARA.replace("DECISÃO\n", "Decisão\n")),
            ("DECISÃO/", CAMARA.replace("DECISÃO\n", "DECISÃO/\n")),
            ("sem o título da decisão", CAMARA.replace("DECISÃO\n", "")),
        ] {
            let b = ler(&texto, &i).unwrap_or_else(|e| panic!("{grafia}: {e}"));
            assert_eq!(b.ementa, a.ementa, "{grafia}");
            assert!(
                b.corpo
                    .ends_with("Sala das Sessões, 23 de fevereiro de 2023."),
                "{grafia}:\n{}",
                b.corpo
            );
        }

        let presidente = ler(
            &CAMARA.replacen("Sala das Sessões", "Presidente Sala das Sessões", 1),
            &i,
        )
        .unwrap();
        assert!(presidente.corpo.contains(
            "\nPresidente Sala das Sessões, 23 de fevereiro de 2023.\n\nVoto proferido pela Conselheira"
        ));
        assert!(!presidente.corpo.contains("Relator"));

        let ce = id("https://x/acordaos/2024/s/577524ce.pdf");
        let (antes, _) = CE.split_once("Sala das Sessões").unwrap();
        let (_, pe) = CE.split_once("CS/P").unwrap();
        let sem_sala = ler(&format!("{antes}\nCS/P{pe}"), &ce).unwrap();
        assert!(
            sem_sala.corpo.ends_with("em negar-lhe provimento.\n\nCS/P"),
            "{}",
            sem_sala.corpo
        );
    }

    #[test]
    fn o_assunto_e_a_caixa_alta_do_primeiro_tema() {
        assert_eq!(
            assunto(
                "CRÉDITO TRIBUTÁRIO - DECADÊNCIA - Nos termos do art. 173 do CTN, o prazo é de 5 anos."
            ),
            "CRÉDITO TRIBUTÁRIO - DECADÊNCIA"
        );
        assert_eq!(
            assunto("ICMS/ST – ALÍQUOTA. A alíquota é de 18%."),
            "ICMS/ST – ALÍQUOTA"
        );
        assert_eq!(
            assunto("ITCD – LEI Nº 14.941/03 – ISENÇÃO. Texto."),
            "ITCD – LEI Nº 14.941/03 – ISENÇÃO"
        );
        assert_eq!(
            assunto("Exclusão da sócia do polo passivo. Sem prova de gerência."),
            "Exclusão da sócia do polo passivo."
        );
    }

    #[test]
    fn um_tema_novo_precisa_de_ponto_final_e_duas_palavras_em_caixa_alta() {
        let l = |s: &[&str]| s.iter().map(|x| x.to_string()).collect::<Vec<_>>();
        assert_eq!(
            paragrafos(&l(&[
                "ITCD - CAUSA MORTIS - FALTA DE RECOLHIMENTO/RECOLHIMENTO A",
                "MENOR – SUCESSÃO. Constatou-se a falta de recolhimento.",
                "ICMS - FALTA DE RECOLHIMENTO - ANTECIPAÇÃO. Corretas as exigências de",
                "ICMS/ST e da multa, nos termos do art.",
                "56 da Lei nº 6.763/75. Mantida a decisão.",
                "RICMS/02. Exigências mantidas.",
                "CRÉDITO DE ICMS - APROVEITAMENTO INDEVIDO. Infração caracterizada.",
                "Decadência não reconhecida. Decisão unânime.",
            ])),
            [
                "ITCD - CAUSA MORTIS - FALTA DE RECOLHIMENTO/RECOLHIMENTO A MENOR – SUCESSÃO. Constatou-se a falta de \
                 recolhimento.",
                "ICMS - FALTA DE RECOLHIMENTO - ANTECIPAÇÃO. Corretas as exigências de ICMS/ST e da multa, nos termos \
                 do art. 56 da Lei nº 6.763/75. Mantida a decisão. RICMS/02. Exigências mantidas.",
                "CRÉDITO DE ICMS - APROVEITAMENTO INDEVIDO. Infração caracterizada.",
                "Decadência não reconhecida. Decisão unânime.",
            ]
        );
    }

    #[test]
    fn o_resultado_e_um_paragrafo_mesmo_quebrado_ou_sem_o_ponto_do_tema() {
        let l = |s: &[&str]| s.iter().map(|x| x.to_string()).collect::<Vec<_>>();
        // A decisão só vem na linha seguinte, e no plural.
        assert_eq!(
            paragrafos(&l(&[
                "SIMPLES NACIONAL - EXCLUSÃO. Correta a exclusão do regime, nos termos da",
                "Lei Complementar nº 123/06.",
                "Lançamento parcialmente procedente. Improcedente a impugnação relativa à",
                "exclusão do Simples Nacional. Decisões unânimes.",
            ])),
            [
                "SIMPLES NACIONAL - EXCLUSÃO. Correta a exclusão do regime, nos termos da Lei Complementar nº 123/06.",
                "Lançamento parcialmente procedente. Improcedente a impugnação relativa à exclusão do Simples \
                 Nacional. Decisões unânimes.",
            ]
        );
        // O tema de cima sem o ponto final.
        assert_eq!(
            paragrafos(&l(&[
                "ICMS - FALTA DE RECOLHIMENTO. Corretas as exigências da Lei nº 6.763/75",
                "Lançamento procedente. Decisão unânime.",
            ])),
            [
                "ICMS - FALTA DE RECOLHIMENTO. Corretas as exigências da Lei nº 6.763/75",
                "Lançamento procedente. Decisão unânime.",
            ]
        );
        assert_eq!(
            paragrafos(&l(&[
                "RESPONSABILIDADE TRIBUTÁRIA - SÓCIO. Correta a eleição.",
                "Procedente a responsabilidade tributária imputada aos Coobrigados. Decisão",
                "unânime.",
            ])),
            [
                "RESPONSABILIDADE TRIBUTÁRIA - SÓCIO. Correta a eleição.",
                "Procedente a responsabilidade tributária imputada aos Coobrigados. Decisão unânime.",
            ]
        );
        // A linha seguinte só conta para quem abre com a fórmula do resultado: a frase do tema fica no tema.
        assert_eq!(
            paragrafos(&l(&[
                "ITCD - DOAÇÃO. Falta de entrega da declaração.",
                "Correta a exigência da penalidade do art. 25 da citada lei.",
                "Lançamento procedente. Decisão unânime.",
                "RESTITUIÇÃO - TAXA. Pedido de restituição.",
                "Contudo, não há elementos nos autos. Impugnação improcedente. Decisão",
                "unânime.",
            ])),
            [
                "ITCD - DOAÇÃO. Falta de entrega da declaração. Correta a exigência da penalidade do art. 25 da \
                 citada lei.",
                "Lançamento procedente. Decisão unânime.",
                "RESTITUIÇÃO - TAXA. Pedido de restituição. Contudo, não há elementos nos autos. Impugnação \
                 improcedente. Decisão unânime.",
            ]
        );
    }

    /// Sem caixa alta, o assunto é cortado em 300 caracteres: o número que fica no corte sai antes, inteiro.
    #[test]
    fn o_numero_sai_antes_de_o_assunto_ser_cortado() {
        let i = id("https://x/acordaos/2024/s/577524ce.pdf");
        let mut a = ler(CE, &i).unwrap();
        a.corpo = "CPF 111.444.777-35, CPF 529.982.247-25 e CNPJ 11.222.333/0001-81.".into();
        for (antes, fim) in [(286, " CNPJ [CNPJ 1]…"), (290, " CNPJ…")] {
            let antes = "a".repeat(antes);
            a.ementa = vec![
                format!("{antes} CNPJ 11.222.333/0001-81 fim. Texto."),
                "CPF 529.982.247-25.".into(),
            ];
            let (h, resumo, corpo) = documento(&i, "https://x/d.pdf", "", &a);
            assert_eq!(h.ementa, format!("{antes}{fim}"));
            assert_eq!(
                resumo.unwrap(),
                format!("{antes} CNPJ [CNPJ 1] fim. Texto.\nCPF [CPF 1].")
            );
            assert_eq!(corpo, "CPF [CPF 2], CPF [CPF 1] e CNPJ [CNPJ 1].");
        }
        // O ponto do número, no fim da linha, abre outro tema.
        a.ementa = vec![
            "MULTA - CNPJ 11.222.".into(),
            "333/0001-81 - SÓCIO. Texto.".into(),
        ];
        let (h, ..) = documento(&i, "https://x/d.pdf", "", &a);
        assert_eq!(h.ementa, "MULTA - CNPJ [CNPJ 1] - SÓCIO");
    }

    #[test]
    fn o_md_tem_o_assunto_a_trilha_e_a_ementa_no_resumo() {
        let i = id("https://x/acordaos/2024/s/577524ce.pdf");
        let a = ler(CE, &i).unwrap();
        let (h, resumo, corpo) = documento(
            &i,
            "https://x/d.pdf",
            "RECURSO DE REVISÃO > NÃO CONHECIMENTO",
            &a,
        );
        assert_eq!(h.titulo, "Acórdão 5.775/24/CE");
        assert_eq!(mddoc::slug(&h.titulo), "acordao-5-775-24-ce");
        assert_eq!(h.ementa, assunto(&a.ementa[0]));
        assert_eq!(
            (h.link.as_str(), h.trilha.as_str()),
            ("https://x/d.pdf", "RECURSO DE REVISÃO > NÃO CONHECIMENTO")
        );
        assert!(h.resumo_info.is_none(), "o resumo não vem de LLM");
        assert_eq!(resumo.as_deref(), Some(a.ementa.join("\n").as_str()));
        assert_eq!(corpo, a.corpo.replace("000.000.000-00", "[CPF 1]"));
    }
}
