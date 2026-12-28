//! acordaos — os acórdãos do CRF-PB, o Conselho de Recursos Fiscais da Paraíba, a segunda instância administrativa da PB
//! (o par do TARF do RS e do DF, do TAT de SC e do MS, do CCRF do PR, do TIT de SP e do CONSEF da BA), e as súmulas dele.
//! Estudo e decisões D-CRFPB-1..12: `docs/ESTUDO-PB-Consultas-Acordaos.md`.
//!
//! FONTE (D-CRFPB-2, D-CRFPB-3) — a categoria "Acórdãos" da Legislação no site da SEFAZ (Joomla), uma pasta por ano, lida
//! pelo RSS, de 20 em 20. Os endereços das pastas saem do menu da busca da Legislação. A listagem inteira vai à rede em
//! toda rodada: há acórdão na pasta de outro ano e postagem fora de ordem. O texto é o do PDF anexo ao artigo, quando há
//! um, e o da própria página quando não há (quase todos os de 2020). O cache guarda um ou outro.
//!
//! RECORTE (D-CRFPB-1, D-CRFPB-6) — os de número de 2020 em diante, do Tribunal Pleno e das duas Câmaras, com todos os
//! tipos de recurso.
//!
//! IDENTIDADE (D-CRFPB-4, D-CRFPB-5) — (número, ano) do título na listagem, que é uma série quase sem buracos. O PDF
//! confere: o número dele só vale quando o da listagem está fora da série (o "90398/2022", que é o 398/2022). O número em
//! mais de um artigo é a republicação do mesmo processo: vale o de id maior, o postado por último. O 322/2021, cujo artigo
//! traz o PDF do 321/2021, fica fora. O texto sem o número do processo fica com o do título da listagem, e só entra quando
//! a decisão e o voto citam o mesmo auto de infração: o 443/2020 traz a decisão do 442/2020 e fica fora. O título é
//! `Acórdão CRF/PB nº 505/2026`.
//!
//! DOCUMENTO (D-CRFPB-7, D-CRFPB-8, D-CRFPB-10) — `ementa` = a manchete em maiúsculas; `## resumo` = o resultado, o
//! recurso, a câmara, a sessão e a votação, os parágrafos da ementa e a decisão, sem LLM; `## corpo` = o cabeçalho, a
//! ementa, a decisão, o relatório e o voto, sem a moldura das páginas, as assinaturas e a linha do autuante. O resultado é
//! o que a decisão diz do auto de infração ("julgou IMPROCEDENTE o Auto de Infração"), nunca o "provimento", que fala do
//! recurso; o fim do voto confere, e o voto sobre o auto de infração de outra empresa cala o resultado. O `link` é a página
//! do artigo.
//!
//! PARTES (D-CRFPB-9) — os nomes das partes e dos advogados não são gravados: a linha da parte diz o papel ("Recorrente: o
//! contribuinte"), e a do advogado sai. Um rótulo do cabeçalho que a leitura não conhece também sai (pode nomear uma
//! parte), e a rodada avisa. O nome de pessoa que o texto repete, também na tela do cadastro colada no acórdão, vira "[NOME
//! OMITIDO]", a placa de veículo, "[PLACA OMITIDA]", o e-mail, "[e-mail omitido]", o telefone, "[telefone omitido]", e o CPF,
//! o CNPJ e a chave de nota fiscal, `[CPF 1]`, `[CNPJ 1]` e `[CHAVE_NFE 1]` ([`Marcas`]); o nome de empresa no meio do texto
//! fica. As linhas da tabela de vendas a pessoas físicas também saem.
//!
//! SÚMULAS (D-CRFPB-11) — as 4 vigentes, ratificadas em 2019, transcritas do Diário Oficial em [`SUMULAS`].
//!
//! GUARDAS — param a rodada sem gravar nada: o menu sem a pasta de um ano, a pasta vazia, a página da listagem que não é
//! o RSS, menos de [`MIN_ACORDAOS`] números; mais de [`MAX_FORA`] em 100 sem as marcas do acórdão. Com
//! [`MAX_FALHAS_SEGUIDAS`] documentos seguidos que não baixam, a rodada não pede os outros, grava os lidos e termina em
//! erro. O título e o documento que não se leem ficam de fora, com o motivo na saída, e voltam na rodada seguinte, como o
//! que não baixou. O acórdão que já está na árvore não é pedido de novo.

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::path::Path;
use std::sync::LazyLock;
use std::thread::sleep;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use anyhow::{Context, Result, anyhow, bail};
use regex::Regex;
use ureq::Agent;

use auli_contract::mddoc::{self, DocHeader};
use auli_scraper_kit::html::{Opcoes, html_para_texto};
use auli_scraper_kit::http::{GetOpts, get_string};
use auli_scraper_kit::pessoais::{Marcas, pessoas, pessoas_do_texto, sem_dados_pessoais};
use auli_scraper_kit::{build_agent, cache, clean, decode_entities, pdf};

const HOST: &str = "https://www.sefaz.pb.gov.br";
/// A busca da Legislação: o menu dela tem a pasta de cada ano ("Ac. 2026" → `401-ac-2026`).
const MENU: &str = "https://www.sefaz.pb.gov.br/search-legislacao";
const DOCS_DIR: &str = "../data/pb/docs/acordaos";
const CACHE: &str = "acordaos";
/// O que segue o endereço, no cache, do artigo que não se leu como acórdão.
const RECUSADO: &str = "#recusado";
/// Antes de cada pedido (D-FROTA-ROBOTS).
const CORTESIA: Duration = Duration::from_secs(1);
/// O corte de ano (D-CRFPB-1), no ano do número do acórdão.
const ANO_MINIMO: u32 = 2020;
/// O RSS é sempre de 20 em 20, e a página depois da última vem sem nenhum `<item>`.
const POR_PAGINA: usize = 20;
/// Guarda contra a paginação que não acaba: a maior pasta tem 36 páginas.
const MAX_PAGINAS: usize = 200;
/// Guarda contra listagem truncada: 4.433 números em 25/12/2026.
const MIN_ACORDAOS: usize = 4_400;
const MAX_FALHAS_SEGUIDAS: usize = 5;
/// Mais documentos sem as marcas do acórdão que isto, em 100, e mais que [`FORA_TOLERADOS`]: o formato mudou.
const MAX_FORA: usize = 2;
/// Na rodada de poucos acórdãos, um ou dois ruins não são o formato que mudou.
const FORA_TOLERADOS: usize = 3;
/// Teto do PDF; o maior da amostra tem 1,3 MB.
const LIMITE_PDF: u64 = 50 * 1024 * 1024;

type Doc = (DocHeader, Option<String>, String);

pub fn run(data_dir: &str, use_cache: bool) -> Result<()> {
    let agente = (!use_cache).then(|| build_agent(crate::UA, Some(Duration::from_secs(120))));
    let (listados, mut avisos) = listar(|url| pagina(agente.as_ref(), data_dir, url))?;
    let (escolhidos, de_dois_processos) = escolher(listados);
    avisos.extend(de_dois_processos);
    if escolhidos.len() < MIN_ACORDAOS {
        bail!(
            "a listagem do CRF-PB traz {} acórdãos (< {MIN_ACORDAOS}): veio truncada?",
            escolhidos.len()
        );
    }
    println!(
        "📇 Listagem do CRF-PB: {} acórdãos de {ANO_MINIMO} em diante. Números sem artigo: {}.",
        escolhidos.len(),
        buracos(&escolhidos)
    );

    let dir = Path::new(DOCS_DIR);
    let (pendentes, republicados) = pendentes(&escolhidos, &gravados(dir)?);
    avisos.extend(republicados);
    println!(
        "📥 {} já na árvore, {} a ler.",
        escolhidos.len() - pendentes.len(),
        pendentes.len()
    );

    let Leitura {
        lidos,
        fora,
        falhas,
        sem_cache,
        nao_pedidos,
    } = ler_todos(&pendentes, escolhidos.len() - pendentes.len(), |link| {
        documento_do_artigo(agente.as_ref(), data_dir, link)
    })?;
    let mut docs: Vec<Doc> = Vec::new();
    for (chave, l) in identificar(lidos, &escolhidos, &mut avisos) {
        avisos.extend(l.ac.avisos().map(|a| format!("{}: {a}", chave.titulo())));
        docs.push(documento(chave, l));
    }
    for a in &avisos {
        println!("⚠️  {a}");
    }
    mostrar("⤫ ", &fora);
    if sem_cache > 0 {
        println!("📦 {sem_cache} acórdãos não estão no cache (modo --usecache, sem rede).");
    }
    println!(
        "📚 {} acórdãos lidos, {} fora por não ter as marcas do acórdão.",
        docs.len(),
        fora.len()
    );

    docs.extend(SUMULAS.iter().map(sumula));
    std::fs::create_dir_all(dir).with_context(|| format!("criar {DOCS_DIR}"))?;
    let (criados, pulados) = mddoc::escrever_lote_se_ausente_com_resumo(dir, &docs)?;
    println!(
        "✅ árvore {}: {criados} novo(s), {pulados} já existente(s) (pulados), com as {} súmulas. Rode \
         `scripts/build-packs.sh pb acordaos` para indexar.",
        dir.display(),
        SUMULAS.len()
    );
    if !falhas.is_empty() {
        mostrar("❌", &falhas);
        bail!(
            "{} acórdão(s) não baixaram, e {nao_pedidos} não foram pedidos; a próxima rodada continua deles",
            falhas.len()
        );
    }
    Ok(())
}

fn mostrar(marca: &str, itens: &[(String, String)]) {
    for (link, motivo) in itens {
        eprintln!("{marca} {link}: {motivo}");
    }
}

// ───────────────────────────── rede ─────────────────────────────

/// Uma página da listagem (ou o menu), sempre da rede (e gravada no cache) ou, no `--usecache`, do cache.
fn pagina(agente: Option<&Agent>, data_dir: &str, url: &str) -> Result<String> {
    let Some(agente) = agente else {
        return cache::read(data_dir, CACHE, url)
            .ok_or_else(|| anyhow!("cache miss para {url} (modo --usecache, sem rede)"));
    };
    let texto = da_rede(agente, url)?;
    cache::write(data_dir, CACHE, url, &texto);
    Ok(texto)
}

fn da_rede(agente: &Agent, url: &str) -> Result<String> {
    sleep(CORTESIA);
    get_string(
        agente,
        url,
        &GetOpts {
            log_prefix: "PB",
            ..Default::default()
        },
    )
}

/// O texto de um acórdão, como veio.
#[derive(Debug, Clone, PartialEq)]
enum Fonte {
    /// O miolo do artigo, em HTML.
    Pagina(String),
    /// O texto do PDF anexo (`pdftotext -layout`).
    Pdf(String),
}

/// O acórdão de um artigo: o PDF anexo ou, sem anexo, a página (D-CRFPB-3). `None`, só no `--usecache`, é o que ainda não
/// está no cache.
fn documento_do_artigo(
    agente: Option<&Agent>,
    data_dir: &str,
    link: &str,
) -> Result<Option<Fonte>> {
    if let Some(fonte) = do_cache(data_dir, link) {
        return Ok(Some(fonte));
    }
    let Some(agente) = agente else {
        return Ok(do_cache(data_dir, &format!("{link}{RECUSADO}")));
    };
    let miolo = miolo(&da_rede(agente, link)?)?;
    let fonte = match anexo(&miolo) {
        Some(url) => Fonte::Pdf(pdf::extrair(&baixar_pdf(agente, &url)?)?.texto),
        None => Fonte::Pagina(miolo),
    };
    guardar(data_dir, link, &fonte);
    Ok(Some(fonte))
}

/// O cache guarda uma coisa só por artigo, o texto do PDF ou o miolo da página, sob o endereço do artigo: o nome do PDF
/// traz o nome da parte. O que não se lê como acórdão fica à parte, só para o `--usecache`: o artigo pode ter sido
/// postado pela metade ou com o arquivo errado, e é pedido de novo na rodada seguinte.
fn guardar(data_dir: &str, link: &str, fonte: &Fonte) {
    let recusado = if ler(fonte, &mut Marcas::default()).is_err() {
        RECUSADO
    } else {
        ""
    };
    match fonte {
        Fonte::Pdf(t) => cache::write(data_dir, CACHE, &format!("{link}{recusado}#pdf"), t),
        Fonte::Pagina(m) => cache::write(data_dir, CACHE, &format!("{link}{recusado}"), m),
    }
}

fn do_cache(data_dir: &str, link: &str) -> Option<Fonte> {
    cache::read(data_dir, CACHE, &format!("{link}#pdf"))
        .map(Fonte::Pdf)
        .or_else(|| cache::read(data_dir, CACHE, link).map(Fonte::Pagina))
}

fn baixar_pdf(agente: &Agent, url: &str) -> Result<Vec<u8>> {
    println!("Fetching: {url}");
    let mut ultimo = anyhow!("sem tentativa");
    for tentativa in 1..=3 {
        sleep(CORTESIA * tentativa);
        let lido = agente
            .get(url)
            .call()
            .and_then(|mut r| r.body_mut().with_config().limit(LIMITE_PDF).read_to_vec());
        match lido {
            Ok(b) if b.starts_with(b"%PDF") => return Ok(b),
            Ok(_) => ultimo = anyhow!("a resposta não é um PDF"),
            Err(e) => ultimo = anyhow!(e.to_string()),
        }
        eprintln!("⚠️  PB: tentativa {tentativa} falhou ({ultimo})");
    }
    Err(ultimo.context(format!("falha ao buscar {url}")))
}

/// O miolo do artigo, do corpo ao aviso do rodapé, sem a moldura do site (~110 KB, quase tudo menu).
fn miolo(html: &str) -> Result<String> {
    let ini = html.find("<div class=\"com-content-article__body\">");
    let fim = html.find("<div id=\"content-bottom\">");
    match (ini, fim) {
        (Some(i), Some(f)) if i < f => Ok(html[i..f].to_string()),
        _ => bail!("a página não traz o corpo do artigo"),
    }
}

/// O endereço do PDF do acórdão: o anexo do artigo ou, desde dezembro de 2026, um link no texto para `/images/anexos/`.
/// No anexo o endereço vem cru, com espaço, acento e parênteses; no link, já codificado. Sem um PDF, vale a página.
fn anexo(miolo: &str) -> Option<String> {
    static ANEXO: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(
            r#"(?i)href="(?:https?://www\.sefaz\.pb\.gov\.br)?(/attachments/article/[^"]+|/images/[^"]+\.pdf)""#,
        )
        .unwrap()
    });
    static CODIFICADO: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"%[0-9A-Fa-f]{2}").unwrap());
    // O mesmo endereço vem duas vezes, no ícone e no nome do arquivo.
    let mut anexos: Vec<String> = ANEXO
        .captures_iter(miolo)
        // O Joomla escreve o apóstrofo com um zero à esquerda, que o kit não conhece.
        .map(|c| decode_entities(&c[1]).replace("&#039;", "'"))
        .collect();
    anexos.dedup();
    if anexos.len() > 1 {
        eprintln!(
            "⚠️  {} anexos no mesmo artigo; vale o primeiro PDF",
            anexos.len()
        );
    }
    let caminho = anexos.iter().find(|a| a.to_lowercase().ends_with(".pdf"))?;
    if CODIFICADO.is_match(caminho) {
        return Some(format!("{HOST}{caminho}"));
    }
    let mut url = String::from(HOST);
    for b in caminho.bytes() {
        if b.is_ascii_alphanumeric() || b"/-_.~".contains(&b) {
            url.push(b as char);
        } else {
            url.push_str(&format!("%{b:02X}"));
        }
    }
    Some(url)
}

// ───────────────────────────── a listagem ─────────────────────────────

/// (ano, número) de um acórdão.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
struct Chave {
    ano: u32,
    numero: u32,
}

impl Chave {
    fn titulo(self) -> String {
        format!("Acórdão CRF/PB nº {self}")
    }
}

impl std::fmt::Display for Chave {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "{}/{}", self.numero, self.ano)
    }
}

/// "ACÓRDÃO Nº 505/2026", "ACÓRDÃO Nº.000531/2020", "ACÓRDÃO Nº 000020//2022", "ACÓRDÃO Nº 0000141/2021".
static NUMERO: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)^AC[ÓO]RD[ÃA]O\s*(?:N\s*[º°o.]*)?\s*0*(\d{1,6})\s*/{1,2}\s*(\d{4})\b").unwrap()
});

fn chave(titulo: &str) -> Option<Chave> {
    let c = NUMERO.captures(titulo)?;
    Some(Chave {
        ano: c[2].parse().ok()?,
        numero: c[1].parse().ok()?,
    })
}

/// Um artigo da listagem.
#[derive(Debug, Clone, PartialEq)]
struct Entrada {
    chave: Chave,
    /// O id do artigo no Joomla: cresce a cada postagem.
    id: u32,
    link: String,
    /// Os dígitos do "PROCESSO Nº" do título, quando ele o tem.
    processo: Option<String>,
}

/// O id do artigo no endereço: `…/18289-acordao-no-505-2026-…`.
fn id_do_link(link: &str) -> Option<u32> {
    link.rsplit('/').next()?.split('-').next()?.parse().ok()
}

/// As pastas dos anos, de [`ANO_MINIMO`] em diante, do menu da busca da Legislação. Falta a de um ano já passado: erro.
fn pastas(menu: &str, corrente: u32) -> Result<BTreeMap<u32, String>> {
    static PASTA: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r#"href="(/legislacao/58-acordaos/\d+-ac-(\d{4}))""#).unwrap());
    let mut out = BTreeMap::new();
    for c in PASTA.captures_iter(menu) {
        let ano: u32 = c[2].parse()?;
        if ano >= ANO_MINIMO {
            out.insert(ano, format!("{HOST}{}", &c[1]));
        }
    }
    if let Some(ano) = (ANO_MINIMO..corrente).find(|a| !out.contains_key(a)) {
        bail!("o menu da Legislação não traz a pasta dos acórdãos de {ano}");
    }
    Ok(out)
}

/// As entradas de uma página do RSS e, à parte, as de título que não se lê. A página que não é o RSS é erro.
fn entradas(rss: &str) -> Result<(Vec<Entrada>, Vec<String>)> {
    static ITEM: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"(?s)<item>\s*<title>(.*?)</title>\s*<link>(.*?)</link>").unwrap()
    });
    static PROCESSO: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"(?i)PROCESSO\s*N\s*[º°o.]*\s*(\d[\d.]*-?\d?)").unwrap());
    if !rss.contains("<rss") || !rss.contains("</channel>") {
        bail!(
            "a página da listagem não é o RSS: \"{}\"",
            trecho(rss.trim())
        );
    }
    let mut itens = Vec::new();
    let mut ilegiveis = Vec::new();
    for c in ITEM.captures_iter(rss) {
        let titulo = clean(&decode_entities(&c[1]));
        let link = decode_entities(c[2].trim());
        let (Some(chave), Some(id)) = (chave(&titulo), id_do_link(&link)) else {
            ilegiveis.push(format!(
                "{link}: título sem o número, \"{}\"",
                trecho(&titulo)
            ));
            continue;
        };
        let processo = PROCESSO
            .captures(&titulo)
            .map(|p| p[1].chars().filter(char::is_ascii_digit).collect());
        itens.push(Entrada {
            chave,
            id,
            link,
            processo,
        });
    }
    if itens.len() + ilegiveis.len() != rss.matches("<item>").count() {
        bail!("a listagem tem um <item> sem título ou sem link");
    }
    Ok((itens, ilegiveis))
}

/// A listagem inteira: cada pasta, de 20 em 20, até a página sem nenhuma entrada. `buscar` traz uma página.
fn listar(buscar: impl Fn(&str) -> Result<String>) -> Result<(Vec<Entrada>, Vec<String>)> {
    let (mut out, mut avisos) = (Vec::new(), Vec::new());
    for (ano, pasta) in pastas(&buscar(MENU)?, ano_corrente())? {
        let mut acabou = false;
        let mut ids = BTreeSet::new();
        for p in 0..MAX_PAGINAS {
            let url = format!("{pasta}?format=feed&type=rss&start={}", p * POR_PAGINA);
            let (itens, ilegiveis) = entradas(&buscar(&url)?).with_context(|| url)?;
            if itens.is_empty() && ilegiveis.is_empty() {
                // A pasta do ano corrente pode estar vazia nos primeiros dias de janeiro.
                if p == 0 && ano < ano_corrente() {
                    bail!("a pasta dos acórdãos de {ano} veio vazia");
                }
                acabou = true;
                break;
            }
            // O artigo que aparece em duas páginas: a ordem mudou, e outro pode ter passado de uma para a outra sem ser visto.
            if itens.iter().filter(|e| !ids.insert(e.id)).count() > 0 {
                avisos.push(format!(
                    "a pasta de {ano} mudou durante a leitura (página {}): um acórdão pode ter ficado de fora; rode de novo",
                    p + 1
                ));
            }
            out.extend(itens);
            avisos.extend(ilegiveis);
        }
        if !acabou {
            bail!("a pasta dos acórdãos de {ano} não acaba em {MAX_PAGINAS} páginas");
        }
    }
    Ok((out, avisos))
}

/// Um artigo por número, o de id maior (D-CRFPB-4), só dos números de [`ANO_MINIMO`] em diante. O número em artigos de
/// processos diferentes é um erro de digitação da fonte, e vira aviso.
fn escolher(listados: Vec<Entrada>) -> (BTreeMap<Chave, Entrada>, Vec<String>) {
    let mut out: BTreeMap<Chave, Entrada> = BTreeMap::new();
    let mut avisos = Vec::new();
    for e in listados {
        if e.chave.ano < ANO_MINIMO {
            continue;
        }
        let Some(outra) = out.get(&e.chave) else {
            out.insert(e.chave, e);
            continue;
        };
        let (fica, sai) = if e.id > outra.id {
            (&e, outra)
        } else {
            (outra, &e)
        };
        if fica.processo.is_some() && sai.processo.is_some() && fica.processo != sai.processo {
            avisos.push(format!(
                "{} está em dois artigos, de processos diferentes: vale {}, e não {}",
                e.chave.titulo(),
                fica.link,
                sai.link
            ));
        }
        if e.id > outra.id {
            out.insert(e.chave, e);
        }
    }
    (out, avisos)
}

/// O número está na série do ano: há um vizinho dele na listagem.
fn na_serie(k: Chave, listados: &BTreeMap<Chave, Entrada>) -> bool {
    [k.numero.wrapping_sub(1), k.numero + 1]
        .iter()
        .any(|&numero| listados.contains_key(&Chave { numero, ..k }))
}

/// Os números que faltam na série de cada ano, até o último que tem vizinho: "408/2020, 485/2026".
fn buracos(listados: &BTreeMap<Chave, Entrada>) -> String {
    let anos: BTreeSet<u32> = listados.keys().map(|k| k.ano).collect();
    let mut faltam = Vec::new();
    for ano in anos {
        let ultimo = listados
            .keys()
            .filter(|k| k.ano == ano && na_serie(**k, listados))
            .map(|k| k.numero)
            .max()
            .unwrap_or(0);
        faltam.extend(
            (1..ultimo)
                .map(|numero| Chave { ano, numero })
                .filter(|k| !listados.contains_key(k))
                .map(|k| k.to_string()),
        );
    }
    if faltam.is_empty() {
        "nenhum".to_string()
    } else {
        faltam.join(", ")
    }
}

/// O que já está na árvore: o id do artigo no `link` de cada acórdão, pela chave do título.
fn gravados(dir: &Path) -> Result<HashMap<Chave, u32>> {
    let mut out = HashMap::new();
    if !dir.is_dir() {
        return Ok(out);
    }
    for arquivo in std::fs::read_dir(dir)? {
        let caminho = arquivo?.path();
        if caminho.extension().is_none_or(|e| e != "md") {
            continue;
        }
        let texto = std::fs::read_to_string(&caminho)?;
        let (h, _, _) = mddoc::parse_doc(&texto).with_context(|| caminho.display().to_string())?;
        // A súmula não tem chave.
        if let Some(k) = h.titulo.strip_prefix("Acórdão CRF/PB nº ").and_then(|n| {
            let (numero, ano) = n.split_once('/')?;
            Some(Chave {
                ano: ano.parse().ok()?,
                numero: numero.parse().ok()?,
            })
        }) {
            let id = id_do_link(&h.link)
                .ok_or_else(|| anyhow!("{}: link sem o id do artigo", caminho.display()))?;
            out.insert(k, id);
        }
    }
    Ok(out)
}

/// Os acórdãos que ainda não estão na árvore, pelo id do artigo ou pelo número, do mais novo ao mais velho: os que não
/// baixam nunca ficam no fim, e não impedem os novos. O número cujo artigo mudou depois da coleta vira aviso: o `.md` não é
/// regravado.
fn pendentes<'a>(
    escolhidos: &'a BTreeMap<Chave, Entrada>,
    gravados: &HashMap<Chave, u32>,
) -> (Vec<&'a Entrada>, Vec<String>) {
    let ids: BTreeSet<u32> = gravados.values().copied().collect();
    let mut avisos = Vec::new();
    let pendentes = escolhidos
        .values()
        .rev()
        .filter(|e| match gravados.get(&e.chave) {
            _ if ids.contains(&e.id) => false,
            Some(id) => {
                avisos.push(format!(
                    "{} foi republicado ({}); o .md tem o texto do artigo {id}. Para trocar, apague o .md e rode de novo",
                    e.chave.titulo(),
                    e.link
                ));
                false
            }
            None => true,
        })
        .collect();
    (pendentes, avisos)
}

fn ano_corrente() -> u32 {
    let dias = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_secs() / 86_400);
    // O ano médio do calendário gregoriano: erra no máximo um dia, na virada.
    1970 + (dias as f64 / 365.2425) as u32
}

// ───────────────────────────── a leitura ─────────────────────────────

/// Um acórdão lido e o artigo de onde veio.
struct Lido<'a> {
    entrada: &'a Entrada,
    ac: Acordao,
    /// As dos CPFs que a leitura já tirou; [`documento`] continua a conta.
    marcas: Marcas,
}

/// O que a rodada leu; `fora` e `falhas` são (link, motivo).
#[derive(Default)]
struct Leitura<'a> {
    lidos: Vec<Lido<'a>>,
    fora: Vec<(String, String)>,
    falhas: Vec<(String, String)>,
    /// Os que o `--usecache` não achou no cache.
    sem_cache: usize,
    /// Os que não foram pedidos, depois de [`MAX_FALHAS_SEGUIDAS`] falhas em sequência.
    nao_pedidos: usize,
}

/// Lê os acórdãos; `fonte` traz o texto de um. Com [`MAX_FALHAS_SEGUIDAS`] sem baixar em sequência, não pede os outros.
/// Erro com mais de [`MAX_FORA`] em 100 sem as marcas do acórdão, contados os `na_arvore`: os que não se leem voltam em
/// toda rodada, e numa de poucos acórdãos novos seriam quase todos.
fn ler_todos<'a>(
    pendentes: &[&'a Entrada],
    na_arvore: usize,
    fonte: impl Fn(&str) -> Result<Option<Fonte>>,
) -> Result<Leitura<'a>> {
    let mut l = Leitura::default();
    let mut seguidas = 0usize;
    for (i, &entrada) in pendentes.iter().enumerate() {
        let fonte = match fonte(&entrada.link) {
            Ok(Some(f)) => f,
            Ok(None) => {
                l.sem_cache += 1;
                continue;
            }
            Err(e) => {
                l.falhas.push((entrada.link.clone(), format!("{e:#}")));
                seguidas += 1;
                if seguidas == MAX_FALHAS_SEGUIDAS {
                    l.nao_pedidos = pendentes.len() - i - 1;
                    break;
                }
                continue;
            }
        };
        seguidas = 0;
        let mut marcas = Marcas::default();
        match ler(&fonte, &mut marcas) {
            Ok(ac) => l.lidos.push(Lido {
                entrada,
                ac,
                marcas,
            }),
            Err(e) => l.fora.push((entrada.link.clone(), format!("{e:#}"))),
        }
    }
    let lidos = na_arvore + l.lidos.len() + l.fora.len();
    if l.fora.len() > FORA_TOLERADOS && l.fora.len() * 100 > lidos * MAX_FORA {
        mostrar("⤫ ", &l.fora);
        bail!(
            "{} de {lidos} acórdãos sem as marcas do acórdão: o formato mudou? Nada foi gravado",
            l.fora.len()
        );
    }
    Ok(l)
}

/// O artigo do 322/2021 traz o PDF do 321/2021, que não pode ser citado com o número dele. (id do artigo, número do PDF).
const ARQUIVO_TROCADO: (u32, Chave) = (
    10810,
    Chave {
        ano: 2021,
        numero: 321,
    },
);

/// A chave de cada acórdão lido (D-CRFPB-4): a do título da listagem, salvo quando ela está fora da série e o PDF diz
/// outra. O número repetido depois disso fica com o artigo de id maior.
fn identificar<'a>(
    lidos: Vec<Lido<'a>>,
    listados: &BTreeMap<Chave, Entrada>,
    avisos: &mut Vec<String>,
) -> BTreeMap<Chave, Lido<'a>> {
    let mut out: BTreeMap<Chave, Lido> = BTreeMap::new();
    for mut l in lidos {
        let da_lista = l.entrada.chave;
        if l.ac.numero.map(|n| (l.entrada.id, n)) == Some(ARQUIVO_TROCADO) {
            avisos.push(format!(
                "{}: o anexo é o do acórdão {}; o {da_lista} fica fora",
                l.entrada.link, ARQUIVO_TROCADO.1
            ));
            continue;
        }
        let chave = match l.ac.numero {
            Some(do_pdf) if do_pdf != da_lista => {
                let fica = if na_serie(da_lista, listados) {
                    da_lista
                } else {
                    do_pdf
                };
                avisos.push(format!(
                    "{}: a listagem diz {da_lista} e o PDF diz {do_pdf}; fica {fica}",
                    l.entrada.link
                ));
                fica
            }
            _ => da_lista,
        };
        if !l.ac.cabecalho.first().is_some_and(|c| PROCESSO.is_match(c)) {
            let processo = l.entrada.processo.as_deref().filter(|p| p.len() == 11);
            if let Some(p) = processo {
                let linha = format!("PROCESSO Nº {}-{}", &p[..10], &p[10..]);
                l.ac.cabecalho.insert(0, linha);
            }
            avisos.push(format!(
                "{}: o texto do {chave} não traz o número do processo; {}",
                l.entrada.link,
                processo.map_or("fica sem ele", |_| "fica o do título da listagem")
            ));
        }
        // O número é o do ano da sessão: em 7 de 2021, o texto diz "25 de janeiro de 2020".
        if let Some(d) =
            l.ac.sessao
                .take_if(|d| !d.ends_with(&chave.ano.to_string()))
        {
            avisos.push(format!(
                "{}: o {chave} diz que a sessão foi em {d}; fica sem a data",
                l.entrada.link
            ));
        }
        if out.get(&chave).is_none_or(|o| o.entrada.id < l.entrada.id) {
            out.insert(chave, l);
        }
    }
    out
}

// ───────────────────────────── o documento ─────────────────────────────

/// O que se lê de um acórdão.
#[derive(Debug, PartialEq)]
struct Acordao {
    /// O da linha "ACÓRDÃO Nº" do cabeçalho; quase nenhuma página de 2020 a tem.
    numero: Option<Chave>,
    /// Os campos do cabeçalho, um por item, com o papel no lugar do nome das partes.
    cabecalho: Vec<String>,
    /// Os rótulos do cabeçalho que a leitura não conhece; a linha deles não é gravada.
    desconhecidos: Vec<String>,
    orgao: Option<&'static str>,
    recurso: Option<Recurso>,
    /// A ementa: a manchete em maiúsculas e os parágrafos da tese.
    manchete: String,
    teses: Vec<String>,
    /// De "A C O R D A M" às intimações, um parágrafo por item.
    decisao: Vec<String>,
    sessao: Option<String>,
    /// De "Vistos, relatados…" à data da sessão, e do primeiro relatório ou voto ao fim do último.
    texto: String,
    /// O que a decisão diz da cobrança.
    resultado: Resultado,
    /// O aviso de que a decisão e o voto citam autos de infração diferentes.
    outro_auto: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum Recurso {
    Oficio,
    Voluntario,
    OficioEVoluntario,
    Embargos,
    Agravo,
}

impl Recurso {
    fn por_extenso(self) -> &'static str {
        match self {
            Recurso::Oficio => "Recurso de ofício",
            Recurso::Voluntario => "Recurso voluntário",
            Recurso::OficioEVoluntario => "Recursos de ofício e voluntário",
            Recurso::Embargos => "Embargos de declaração",
            Recurso::Agravo => "Agravo",
        }
    }
}

/// O que a decisão diz da cobrança (D-CRFPB-7).
#[derive(Debug, Clone, PartialEq)]
enum Resultado {
    Dito(Cobranca),
    /// A decisão diz uma coisa e a manchete ou o voto, outra, ou o voto é sobre o auto de outra empresa: o texto da decisão
    /// pode ser o de outro processo.
    Diverge(String),
    NaoDito,
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum Cobranca {
    Mantida,
    EmParte,
    Cancelada,
    Anulada,
}

impl Cobranca {
    /// Do "procedente", "improcedência", "parcialmente improcedente" (que é o mesmo que parcialmente procedente), "nulo".
    fn de(dito: &str) -> Self {
        let d = dito.to_lowercase();
        if d.contains("parc") || d.contains("parte") {
            Cobranca::EmParte
        } else if d.contains("improc") {
            Cobranca::Cancelada
        } else if d.contains("nul") {
            Cobranca::Anulada
        } else {
            Cobranca::Mantida
        }
    }

    fn por_extenso(self) -> &'static str {
        match self {
            Cobranca::Mantida => "cobrança mantida (auto de infração procedente)",
            Cobranca::EmParte => {
                "cobrança mantida em parte (auto de infração parcialmente procedente)"
            }
            Cobranca::Cancelada => "cobrança cancelada (auto de infração improcedente)",
            Cobranca::Anulada => "cobrança anulada (auto de infração nulo)",
        }
    }
}

/// "PROCESSO Nº" e, em 5, "PProcesso nº", "PROCESSO: 1234567890-1" ou "PROCESSO N1234567890-1".
static PROCESSO: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)^P?PROCESSO\s*(?:N\s*[º°o.]|[N:]\s*\d{10}-\d)").unwrap());
/// Onde começa o cabeçalho sem o "PROCESSO Nº": na câmara ou na linha de quem recorre.
static SEM_PROCESSO: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)^(?:(?:Primeira|Segunda)\s+C[âa]mara\s+de\s+Julgamento$|Recorrente\s*:)")
        .unwrap()
});
/// "Relator: CONS.º", "Relatores(as): CONS.ª", "Relatora CONS.ª" e, depois dela, a "Conselheira Divergente: CONS.ª".
static RELATOR: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"(?i)^(?:Relator(?:a|es)?\b(?:[^:]{0,25}:|\s+CONS[.ªº°])|Conselheir[oa]\s+Divergente\s*:)",
    )
    .unwrap()
});
static VISTOS: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)^Vistos\b").unwrap());
/// "A C O R D A M", "ACORDAM" e, em um, "C O R D A M".
static ACORDAM: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?im)^(?:A\s*)?C\s*O\s*R\s*D\s*A\s*M\b").unwrap());
/// A decisão que a página traz sem o começo: "unanimidade e de acordo com o voto da relatora pelo recebimento…", "Recursos
/// Fiscais, à unanimidade e de acordo com o voto do relator…".
static DECISAO_CORTADA: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)^(?:(?:Recursos\s+)?Fiscais,\s+à\s+)?unanimidade\s+e\s+de\s+acordo\s+com\s+o\s+voto\b")
        .unwrap()
});
static PRI: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)^P\s*\.\s*R\s*\.\s*[IE]\s*\.?$").unwrap());
static INTIMACOES: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)^(?:Intima[çc]|Publique-se)").unwrap());
/// "Segunda Câmara de Julgamento, Sessão realizada por meio de videoconferência, em 12 de fevereiro de 2025."; até junho
/// de 2020, "Tribunal Pleno, Sala das Sessões Pres. …, em 12 de junho de 2020.".
static SESSAO: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"(?i)^(?:(?:Primeira|Segunda|[12]\s*ª)\s+C[âa]mara|Tribunal\s+Pleno|Sala)\b.{0,40}?\bsess(?:[ãa]o|[õo]es)\b|^Sess[ãa]o\s+realizada",
    )
    .unwrap()
});
static PARTICIPARAM: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)^Particip(?:aram|ou)\s+d[oa]").unwrap());
/// O título do relatório ou do voto que vem primeiro: "RELATÓRIO", "RELATÓRIO VOTO DIVERGENTE", "RELATÓRIO (voto
/// divergente)", "VOTO", "VOTO VISTA". O voto divergente vem antes do relatório do relator vencido. Com minúscula, é o fim
/// de "Eis o relatório." na linha de baixo.
static RELATORIO_OU_VOTO: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"^(?:R(?i:\s*E\s*L\s*A\s*T\s*[ÓO]\s*R\s*I\s*O)|V\s*O\s*T\s*O)(?:\W+(?i:voto|divergente|vistas?))*\W*$",
    )
    .unwrap()
});

/// O fim do relatório: "Eis o relatório.", "Este é o relatório.", "Eis o breve relato.".
static FIM_DO_RELATORIO: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)\brelat(?:[óo]ri)?o\W*$").unwrap());

/// As linhas do PDF sem a moldura das páginas: o que se repete no alto ou no pé de 6 em cada 10, com os números trocados
/// por um só símbolo (o nome da Secretaria, "ACÓRDÃO 505/2026", o número da página, o endereço do Conselho, que já teve
/// 4 formas). Sai só o que está na ponta da página. Um parágrafo pode continuar na página seguinte. Em 7 acórdãos as
/// páginas são de dois modelos, e a moldura de um deles não chega às 6: essa sai pela forma.
fn sem_moldura(texto: &str) -> Vec<String> {
    // Em maiúsculas e sem o "Nº": "Acórdão 255/2019" é uma citação do voto.
    static DO_CONSELHO: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(
            r"^(?:Conselho de Recursos Fiscais [-–] CRF(?:/PB)?|(?:R\. Gama e Melo|Av\. Pres\. Epitácio Pessoa|PISO E2 SHOPPING).*João Pessoa/PB|SECRETARIA DE ESTADO|DA FAZENDA|ACÓRDÃO \d+/\d{4}|Página \d+ de \d+)$",
        )
        .unwrap()
    });
    static CARIMBO: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"(?i)^(?:Documento assinado por:|IDENTIFICADOR:\s*[0-9A-F]{4}\.)").unwrap()
    });
    static DIGITOS: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\d+").unwrap());
    let forma = |l: &str| DIGITOS.replace_all(l, "9").replace(' ', "");
    let paginas: Vec<Vec<String>> = texto
        .split('\u{c}')
        .map(|p| {
            p.lines()
                .map(clean)
                .filter(|l| !CARIMBO.is_match(l))
                .collect::<Vec<String>>()
        })
        .filter(|p| p.iter().any(|l| !l.is_empty()))
        .collect();
    let mut vezes: HashMap<String, usize> = HashMap::new();
    for p in &paginas {
        let cheias: Vec<&String> = p.iter().filter(|l| !l.is_empty()).collect();
        let pontas: BTreeSet<String> = cheias
            .iter()
            .take(8)
            .chain(cheias.iter().rev().take(5))
            .map(|l| forma(l))
            .collect();
        for f in pontas {
            *vezes.entry(f).or_default() += 1;
        }
    }
    let minimo = (paginas.len() * 6).div_ceil(10).max(3);
    let da_moldura = |l: &String| {
        l.is_empty()
            || DO_CONSELHO.is_match(l)
            || vezes.get(&forma(l)).is_some_and(|n| *n >= minimo)
    };
    let mut out = Vec::new();
    for p in &paginas {
        let ini = p.iter().position(|l| !da_moldura(l)).unwrap_or(p.len());
        let fim = p
            .iter()
            .rposition(|l| !da_moldura(l))
            .map_or(ini, |i| i + 1);
        out.extend_from_slice(&p[ini..fim]);
    }
    out
}

/// Lê um acórdão. Erro, com o motivo, se falta uma das marcas dele. O CPF sai antes de tudo, porque é ao lado da marca dele
/// que se acham alguns nomes; as `marcas` seguem com o acórdão até o [`documento`].
fn ler(fonte: &Fonte, marcas: &mut Marcas) -> Result<Acordao> {
    let ls: Vec<String> = match fonte {
        Fonte::Pdf(t) if t.trim().is_empty() => bail!("PDF sem texto"),
        Fonte::Pdf(t) => sem_moldura(&marcas.sem_cpf(t)),
        // Na página, cada linha é um parágrafo. Em 97, uma delas começa por um "#" que sobrou do editor do site.
        Fonte::Pagina(m) => marcas
            .sem_cpf(&html_para_texto(m, Opcoes::default()))
            .lines()
            .map(|l| l.trim_start_matches('#').trim_start())
            .flat_map(decisao_em_paragrafo)
            .flat_map(|l| [l.to_string(), String::new()])
            .collect(),
    };
    if let (Fonte::Pagina(_), Some(motivo)) = (fonte, sem_texto_na_origem(&ls)) {
        bail!(motivo);
    }
    let ls = sem_empresario_da_tela(ls);
    let achar = |marca: &Regex, de: usize| {
        ls[de..]
            .iter()
            .position(|l| marca.is_match(l))
            .map(|i| de + i)
    };

    // O cabeçalho vai do "PROCESSO Nº" à linha do relator, a última quando há duas. Em duas páginas de 2020 a manchete
    // também vem antes dele. Em 3 de 2020 falta o "PROCESSO Nº", e o que se acha é o de outro acórdão, citado no voto.
    let fim_do_cabecalho = achar(&VISTOS, 0).unwrap_or(ls.len());
    let com_processo = achar(&PROCESSO, 0).filter(|i| *i < fim_do_cabecalho);
    let i_processo = com_processo
        .or_else(|| achar(&SEM_PROCESSO, 0).filter(|i| *i < fim_do_cabecalho))
        .ok_or_else(|| anyhow!("sem o \"PROCESSO Nº\""))?;
    let decisao_cortada = || {
        let vistos = achar(&VISTOS, i_processo)?;
        let i = vistos + 1 + ls[vistos + 1..].iter().position(|l| !l.is_empty())?;
        DECISAO_CORTADA.is_match(&ls[i]).then_some(i)
    };
    let i_acordam = decisao_cortada()
        .or_else(|| achar(&ACORDAM, i_processo))
        .ok_or_else(|| anyhow!("sem o \"A C O R D A M\""))?;
    let i_vistos = achar(&VISTOS, i_processo).map_or(i_acordam, |i| i.min(i_acordam));
    let i_relator = ls[i_processo..i_vistos]
        .iter()
        .rposition(|l| RELATOR.is_match(l))
        .map(|i| i_processo + i)
        .ok_or_else(|| anyhow!("sem o relator"))?;
    let mut i_ementa = fim_do_paragrafo(&ls, i_relator).min(i_vistos);
    // Em 3 PDFs não há linha vazia entre o relator, que acaba em ponto, e a manchete.
    if ementa(&ls[i_ementa..i_vistos]).0.is_empty() {
        let ponto = ls[i_relator..i_ementa]
            .iter()
            .position(|l| l.ends_with('.'));
        i_ementa = ponto.map_or(i_ementa, |n| i_relator + n + 1);
    }
    let campos = campos(&uma_parte_por_linha(&ls[i_processo..i_ementa]));
    let cab = sem_partes(&campos);
    // O voto também transcreve cabeçalhos de outros acórdãos. O "Recorrida:" com um parágrafo inteiro depois não é a linha
    // de uma parte, e as palavras dele ("Lei nº", "obrigação acessória") sairiam do texto como nomes.
    let das_partes: Vec<String> = ls
        .split(|l| l.is_empty())
        .flat_map(self::campos)
        .filter(|c| c.chars().count() <= MAX_LINHA_DA_PARTE)
        .chain(campos.iter().cloned())
        .map(|c| ANOTACAO.replace_all(&c, " ").into_owned())
        .collect();
    let valores: Vec<&str> = das_partes
        .iter()
        .filter_map(|c| parte(c))
        .map(|(_, valor)| valor)
        .filter(|v| !ORGAO_DA_FAZENDA.is_match(v) && !e_o_autuante(v, &campos))
        .chain(cab.desconhecidos.iter().map(|(_, valor)| valor.as_str()))
        .filter(|v| !so_uma_empresa(v))
        .collect();
    let mut nomes = pessoas(valores.iter().copied());
    // "FULANO DE TAL ME (FICTÍCIA CARNES LTDA)"
    let das_pessoas: Vec<&str> = valores
        .iter()
        .flat_map(|v| v.split('(').next().unwrap_or_default().split(','))
        .filter(|v| !pessoas([*v]).is_empty())
        .collect();
    let nota = nota_colada(&das_pessoas);
    let inteiro = ls.join("\n");
    nomes.extend(pessoas(outras_grafias(&das_pessoas, &inteiro)));
    nomes.extend(pessoas_do_texto(&inteiro));
    nomes.extend(pessoas_do_texto(&outras_apresentacoes(&inteiro)));
    let limpo = |t: &str| sem_contato(&sem_dados_pessoais(&nota.replace_all(t, "$1 $2"), &nomes));
    // De uma vez: o carimbo no meio da página deixa linhas vazias, e o nome fica em dois parágrafos.
    let limpos = |ps: &[String]| -> Vec<String> {
        limpo(&ps.join("\n\n"))
            .split("\n\n")
            .filter(|p| !p.is_empty())
            .map(str::to_string)
            .collect()
    };
    let (manchete, teses) = ementa(&ls[i_ementa..i_vistos]);
    if manchete.is_empty() {
        bail!("depois do relator não vem a manchete em maiúsculas");
    }

    let titulo = achar(&RELATORIO_OU_VOTO, i_acordam);
    let participaram =
        achar(&PARTICIPARAM, i_acordam).filter(|i| titulo.is_none_or(|titulo| *i < titulo));
    // O relatório sem título, ou com ele escrito de outra forma ("RELTÓRIO", "1 RELATÓRIO"), vem depois de quem participou
    // e, se há o título do voto, acaba logo antes dele: "Eis o relatório.".
    let fim = titulo.unwrap_or(ls.len());
    let sem_titulo = participaram
        .map(|i| &ls[fim_do_paragrafo(&ls, i)..fim])
        .filter(|antes| titulo.is_none() || FIM_DO_RELATORIO.is_match(&junto(antes)))
        .map(|antes| fim - relatorio_sem_titulo(antes, &ls[i_processo..i_vistos]).len());
    let i_relatorio = sem_titulo
        .or(titulo)
        .ok_or_else(|| anyhow!("sem o RELATÓRIO e sem o VOTO"))?;
    let i_participaram = participaram.unwrap_or(i_relatorio);
    let fecho = &ls[i_acordam..i_participaram];
    let n_decisao = fecho
        .iter()
        .position(|l| INTIMACOES.is_match(l) || PRI.is_match(l) || SESSAO.is_match(l))
        .unwrap_or(fecho.len());
    let decisao = paragrafos(&fecho[..n_decisao]);
    let n_sessao = fecho[n_decisao..]
        .iter()
        .position(|l| SESSAO.is_match(l))
        .map_or(n_decisao, |i| fim_da_sessao(fecho, n_decisao + i));
    let decisao_junta = decisao.join(" ");

    let voto = &ls[i_relatorio..];
    if com_processo.is_none() && !do_mesmo_auto(&decisao_junta, &junto(voto)) {
        bail!("sem o \"PROCESSO Nº\", e a decisão e o voto não são do mesmo auto de infração");
    }
    // O voto acaba na última linha da sessão; depois da assinatura ainda pode haver notas de rodapé, que ficam.
    let n_voto = voto
        .iter()
        .rposition(|l| SESSAO.is_match(l))
        .map_or(voto.len(), |i| fim_da_sessao(voto, i));
    let mut texto: Vec<String> = ls[i_vistos..i_acordam + n_sessao]
        .iter()
        .filter(|l| !PRI.is_match(l))
        .cloned()
        .collect();
    texto.push(String::new());
    texto.extend_from_slice(&voto[..n_voto]);
    texto.push(String::new());
    texto.extend_from_slice(sem_assinatura(&voto[n_voto..]));
    match fonte {
        Fonte::Pagina(_) => texto.retain(|l| !l.is_empty()),
        Fonte::Pdf(_) => {
            texto = sem_vendas_a_pessoas(&texto);
            texto.dedup_by(|a, b| a.is_empty() && b.is_empty());
        }
    }

    let tudo = junto(voto);
    let outro_auto = outro_auto(&decisao_junta, &tudo);
    let recurso = recurso(&campos, &decisao_junta, &manchete);
    let resultado = match (resultado(&decisao_junta, &manchete, &tudo), &outro_auto) {
        // O agravo só decide se o recurso ou a impugnação veio no prazo. O "julgou procedente o Auto" é o da 1ª instância.
        _ if recurso == Some(Recurso::Agravo) => Resultado::NaoDito,
        (Resultado::Dito(_), Some(o)) if o.de_outra_empresa => {
            Resultado::Diverge("o voto é sobre o auto de outra empresa".to_string())
        }
        (r, _) => r,
    };
    Ok(Acordao {
        numero: campos.iter().find_map(|c| chave(c)),
        orgao: camara(
            campos.iter().find_map(|c| orgao(c)),
            orgao(&junto(&fecho[n_decisao..])).or_else(|| orgao(&junto(fecho))),
            orgao(&junto(
                &ls[i_participaram..fim_do_paragrafo(&ls, i_participaram)],
            )),
        ),
        recurso,
        resultado,
        outro_auto: outro_auto.map(|o| o.aviso),
        sessao: datas(&junto(fecho)).pop(),
        cabecalho: cab.linhas,
        desconhecidos: cab.desconhecidos.into_iter().map(|(r, _)| r).collect(),
        manchete: limpo(&manchete),
        teses: limpos(&teses),
        decisao: limpos(&decisao),
        // Inteiro: o nome pode estar partido entre duas linhas.
        texto: limpo(&texto.join("\n")),
    })
}

/// A decisão que a página cola no parágrafo de cima, ou depois de um marcador ("- A C O R D A M os membros"), começa um
/// parágrafo.
fn decisao_em_paragrafo(l: &str) -> Vec<&str> {
    match l.find("A C O R D A M os membros") {
        Some(i) if l[..i].contains(char::is_alphanumeric) => vec![&l[..i], &l[i..]],
        Some(i) => vec![&l[i..]],
        None => vec![l],
    }
}

/// O motivo do artigo que só traz o aviso padrão do site: nem o texto nem o PDF estão na origem. Em 2 há um anexo em Word,
/// que o coletor não lê.
fn sem_texto_na_origem(ls: &[String]) -> Option<&'static str> {
    static AVISO: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(
            r"(?i)^(?:EMENTA DO AC[ÓO]RD[ÃA]O PUBLICADA|O INTEIRO TEOR DO AC[ÓO]RD[ÃA]O|Anexos:$)",
        )
        .unwrap()
    });
    static WORD: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)\.docx?\b").unwrap());
    let mut resto = ls.iter().filter(|l| !l.is_empty() && !AVISO.is_match(l));
    match (resto.next(), resto.next()) {
        (None, _) => Some("sem texto e sem PDF na origem"),
        (Some(l), None) if WORD.is_match(l) => {
            Some("sem texto e sem PDF na origem; o anexo é um arquivo do Word")
        }
        _ => None,
    }
}

/// A decisão e o voto citam o mesmo auto de infração. É o que confirma o acórdão sem o número do processo: o 443/2020 traz
/// o cabeçalho e a decisão do 442/2020, com o relatório e o voto de outra empresa.
fn do_mesmo_auto(decisao: &str, voto: &str) -> bool {
    !numeros(&AUTO_DE_INFRACAO, decisao).is_disjoint(&numeros(&AUTO_DE_INFRACAO, voto))
}

static AUTO_DE_INFRACAO: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\d{8}\.\d{2}\.\d{8,10}/\d{4}-\d{2}").unwrap());

/// Os números que a marca acha no texto, mesmo partidos no fim da linha.
fn numeros(marca: &Regex, texto: &str) -> BTreeSet<String> {
    let texto: String = texto.split_whitespace().collect();
    marca
        .find_iter(&texto)
        .map(|n| n.as_str().to_string())
        .collect()
}

struct OutroAuto {
    aviso: String,
    /// As inscrições estaduais que a decisão e o voto citam também são outras.
    de_outra_empresa: bool,
}

/// A decisão e o voto citam autos de infração, e nenhum é o mesmo. São 5: em 2 o voto é o de outra empresa (270/2020 e
/// 200/2021), e nos outros a empresa é a mesma ou o texto não diz outra.
fn outro_auto(decisao: &str, voto: &str) -> Option<OutroAuto> {
    static INSCRICAO: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"\d{2}\.\d{3}\.\d{3}-\d").unwrap());
    let diferentes = |marca: &Regex| {
        let (d, v) = (numeros(marca, decisao), numeros(marca, voto));
        (!d.is_empty() && !v.is_empty() && d.is_disjoint(&v)).then_some((d, v))
    };
    let (d, v) = diferentes(&AUTO_DE_INFRACAO)?;
    let lista = |n: BTreeSet<String>| n.into_iter().collect::<Vec<_>>().join(", ");
    Some(OutroAuto {
        aviso: format!(
            "a decisão cita o auto de infração {} e o voto cita {}",
            lista(d),
            lista(v)
        ),
        de_outra_empresa: diferentes(&INSCRICAO).is_some(),
    })
}

/// A maior linha de parte com só os nomes tem 152 caracteres; o menor parágrafo que começa como uma, 180.
const MAX_LINHA_DA_PARTE: usize = 170;
/// O que a linha de uma parte diz além do nome, e que o kit tomaria por outro nome.
static ANOTACAO: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"(?i)\bnova\s+raz[ãa]o(?:\s+social)?\b|\bI\.?\s?E\.?\s+BAIXADA\b|\bCCICMS\b(?:\s+n[º°o])?",
    )
    .unwrap()
});

/// A linha depois do parágrafo que começa em `i`.
fn fim_do_paragrafo(ls: &[String], i: usize) -> usize {
    ls[i..]
        .iter()
        .position(String::is_empty)
        .map_or(ls.len(), |n| i + n)
}

/// A linha depois da data da sessão, que começa em `i` e pode continuar nas seguintes.
fn fim_da_sessao(ls: &[String], i: usize) -> usize {
    (i + 1..=ls.len().min(i + 4))
        .find(|f| !datas(&junto(&ls[i..*f])).is_empty())
        .unwrap_or(i + 1)
}

/// O texto sem as linhas da tabela que lista vendas a pessoas físicas, com o nome partido em volta do CPF. São 3.599 em
/// um acórdão; no lugar de cada sequência delas fica um aviso. Nas listas de notas fiscais de outros 2 ("04/02/2020 FULANO DE
/// TAL [CPF 1]"), sai só o nome.
fn sem_vendas_a_pessoas(ls: &[String]) -> Vec<String> {
    const OMITIDAS: &str = "[vendas a pessoas físicas omitidas]";
    // A data e o valor ou, na linha que a quebra da página rearruma, o período e o CPF.
    static VENDA: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"\d{2}/\d{2}/\d{4}\s+[\d.]+,\d{2}|(?:^|[^/\d])\d{2}/\d{4} \[CPF \d+\]").unwrap()
    });
    static EMITENTE: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"(\d{2}/\d{2}/\d{4} )\p{Lu}[\p{Lu} ]+( \[CPF \d+\])").unwrap()
    });
    let mut out: Vec<String> = Vec::new();
    for p in ls.split(|l| l.is_empty()).filter(|p| !p.is_empty()) {
        let venda = p.len() <= 8
            && p.iter().any(|l| l.contains("[CPF "))
            && p.iter().any(|l| VENDA.is_match(l));
        if !venda {
            out.extend(
                p.iter()
                    .map(|l| EMITENTE.replace(l, "${1}[NOME OMITIDO]$2").into_owned()),
            );
        } else if out.iter().rev().nth(1).is_some_and(|l| l == OMITIDAS) {
            continue;
        } else {
            out.push(OMITIDAS.to_string());
        }
        out.push(String::new());
    }
    out
}

/// O texto sem o nome do empresário individual na tela do cadastro colada no acórdão. A tabela parte o nome em até 3 linhas,
/// que ficam entre a de cima do "EMPRESÁRIO" e a de baixo do "(INDIVIDUAL)":
///
/// ```text
/// FULANO DE EMPRESÁRIO UNIDADE
/// 01/01/2009 --- ATIVO MATRIZ NORMAL PATOS
/// EXEMPLO ME (INDIVIDUAL) PRODUTIVA
/// ```
fn sem_empresario_da_tela(mut ls: Vec<String>) -> Vec<String> {
    // O nome vai do começo da linha, ou das datas dela, à coluna seguinte.
    static NOME: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(
            r"^((?:(?:\d{2}/\d{2}/\d{4}|\d{2}:\d{2}:\d{2}|---|a) )*)(\p{Lu}+(?: \p{Lu}+)*?)((?: -)?(?: (?:ME|EPP))?)( (?:EMPRES[ÁA]RIO|UNIDADE|ATIVO|SUSPENSO|CANCELADO|BAIXADO|\(INDIVIDUAL\)|\[CPF).*)?$",
        )
        .unwrap()
    });
    static OUTRA_COLUNA: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"^(?:EM |EMPRES|SOCIEDADE|LIMITADA|UNIDADE|PRODUTIVA|ATIVO|SUSPENSO|CANCELADO|BAIXADO|MATRIZ|FILIAL|SIMPLES|NACIONAL|NORMAL|FONTE)")
            .unwrap()
    });
    let cheias: Vec<usize> = (0..ls.len()).filter(|i| !ls[*i].is_empty()).collect();
    for (n, i) in cheias.iter().enumerate() {
        if !ls[*i].contains("EMPRESÁRIO") {
            continue;
        }
        let Some(fim) =
            (n..cheias.len().min(n + 4)).find(|j| ls[cheias[*j]].contains("(INDIVIDUAL)"))
        else {
            continue;
        };
        // Em duas páginas, cada coluna é um parágrafo, e a da situação ("ATIVO") vem entre o nome e o "EMPRESÁRIO".
        let ini = n.saturating_sub(if n > 0 && ls[cheias[n - 1]] == "ATIVO" {
            2
        } else {
            1
        });
        for j in ini..=(fim + 1).min(cheias.len() - 1) {
            let l = &ls[cheias[j]];
            if let Some(c) = NOME.captures(l)
                && !OUTRA_COLUNA.is_match(&c[2])
                // Na linha de baixo, o nome vem só; com outra coluna, é o de outra empresa.
                && (j <= fim || c.get(4).is_none())
            {
                let resto = c.get(4).map_or("", |m| m.as_str());
                ls[cheias[j]] = format!("{}[NOME OMITIDO]{}{resto}", &c[1], &c[3]);
            }
        }
    }
    ls
}

/// O que vem depois do nome e do cargo de quem assina ("Fulano de Tal" / "Conselheiro Relator").
fn sem_assinatura(ls: &[String]) -> &[String] {
    static CARGO: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"(?i)^\W*(?:Conselheir[oa]|Relatora?|Presidente|Assessora?)\b.{0,40}$").unwrap()
    });
    let cargo = ls.iter().take(12).rposition(|l| CARGO.is_match(l));
    &ls[cargo.map_or(0, |i| i + 1)..]
}

/// O relatório sem título: o que vem depois da assinatura do assessor e, no PDF, da cópia do cabeçalho e da ementa, que
/// tem as linhas quebradas em outros pontos.
fn relatorio_sem_titulo<'a>(ls: &'a [String], cabecalho: &[String]) -> &'a [String] {
    let cabecalho = cabecalho.concat().replace(' ', "");
    let ls = sem_assinatura(ls);
    let relator = ls.iter().take(40).position(|l| RELATOR.is_match(l));
    let ls = &ls[relator.map_or(0, |i| fim_do_paragrafo(ls, i))..];
    let n = ls
        .iter()
        .position(|l| !cabecalho.contains(&l.replace(' ', "")));
    &ls[n.unwrap_or(ls.len())..]
}

/// O cabeçalho com a linha de cada parte começando no rótulo e com os dois-pontos dele. Em 18, o rótulo vem no meio da
/// linha de outro campo ("Recorrente: FULANO - ME Recorrida GERÊNCIA …"), repetido ou escrito de outra forma ("1a
/// Recorrente", "1ª.Recorrente").
fn uma_parte_por_linha(ls: &[String]) -> Vec<String> {
    static ROTULO: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(
            r"(?i)(?:(\d)\s*[ªº°a]\.?\s*)?((?:Recorr?ente|Rorrente|Recorr?id[oa]|Embarg[ae]nte|Embargad[oa])s?)\s*[:;]*\s*",
        )
        .unwrap()
    });
    ls.iter()
        .flat_map(|l| {
            let l = ROTULO.replace_all(l, |c: &regex::Captures| {
                let m = c.get(0).unwrap();
                if m.start() == 0 && parte(m.as_str()).is_some_and(|(_, valor)| valor.is_empty()) {
                    return m.as_str().to_string();
                }
                let ordem = c
                    .get(1)
                    .map_or(String::new(), |d| format!("{}ª ", d.as_str()));
                format!("\n{ordem}{}: ", &c[2])
            });
            l.split('\n')
                .map(|l| l.trim().to_string())
                .collect::<Vec<_>>()
        })
        .collect()
}

/// Os campos do cabeçalho, com o valor que continua na linha seguinte.
fn campos(ls: &[String]) -> Vec<String> {
    static CAMPO: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(
            r"(?i)^(?:PROCESSOS?\s*N|AC[ÓO]RD[ÃA]O\s*N|Relatora?\s+CONS[.ªº°]|TRIBUNAL\s+PLENO|(?:PRIMEIRA|SEGUNDA|[12]\s*ª)\s+C[ÂA]MARA|RECURSOS?\s+(?:DE|VOLUNT|HIER)|(?:\d\s*[ªº°]\s*)?\p{L}[\p{L} ().ªº°/]{3,45}:)",
        )
        .unwrap()
    });
    let mut out: Vec<String> = Vec::new();
    for l in ls.iter().filter(|l| !l.is_empty()) {
        match out.last_mut() {
            Some(campo) if !CAMPO.is_match(l) => *campo = junto(&[campo.clone(), l.clone()]),
            _ => out.push(l.clone()),
        }
    }
    out
}

/// O cabeçalho sem os nomes das partes (D-CRFPB-9).
#[derive(Debug, Default)]
struct Cabecalho {
    linhas: Vec<String>,
    /// (rótulo, valor) das linhas de rótulo que a leitura não conhece: podem nomear alguém.
    desconhecidos: Vec<(String, String)>,
}

/// O rótulo e o valor da linha de uma parte.
fn parte(campo: &str) -> Option<(&str, &str)> {
    static PARTE: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(
            r"(?i)^((?:\d\s*[ªº°]\s*)?(?:Recorr?ente|Rorrente|Recorr?id[oa]|Embarg[ae]nte|Embargad[oa]|Agravante|Agravad[oa]|Impugnante|Impugnad[oa]|Suscitante|Suscitad[oa]|Autuad[oa]|Interessad[oa]|(?:Respons[áa]ve(?:l|is)\s+)?Solid[áa]ri[oa]|Respons[áa]ve(?:l|is))s?(?:\s*\([ao]s?\))?)\s*:\s*(.*)$",
        )
        .unwrap()
    });
    let c = PARTE.captures(campo)?;
    Some((c.get(1)?.as_str(), c.get(2)?.as_str()))
}

/// A parte é o auditor que autuou, como em 5 embargos. O nome dele não sai do texto.
fn e_o_autuante(valor: &str, campos: &[String]) -> bool {
    static AUTUANTE: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"(?i)^Autuante:\s*(\p{L}+\s[\p{L}\s]+?)\W*$").unwrap());
    let valor = valor.to_uppercase();
    // No começo: numa linha, o nome dele caiu depois do da empresa.
    let valor = valor.trim_start_matches("SR.º ");
    campos
        .iter()
        .filter_map(|c| AUTUANTE.captures(c))
        .any(|c| valor.starts_with(&c[1].to_uppercase()))
}

/// A linha de cada parte diz o papel dela; a do autuante, a do advogado e a de rótulo desconhecido saem.
fn sem_partes(campos: &[String]) -> Cabecalho {
    static FICA: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"(?i)^(?:P?PROCESSO|AC[ÓO]RD[ÃA]O|TRIBUNAL|(?:PRIMEIRA|SEGUNDA|[12]\s*ª)\s+C[ÂA]MARA|RECURSO|(?:GEJUP\s+)?(?:Reparti[çc][ãa]o\s+)?Preparadora|Relator(?:a|es)?\b|Conselheir[oa]\s+Divergente|(?:Voto\s+)?Vistas?\s*:|Voto\s+Divergente\s*:)")
            .unwrap()
    });
    static SAI: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"(?i)^(?:(?:Fisca(?:l|is)\s+)?Au?tuante|Notificante|Autora?\b|Advogad)")
            .unwrap()
    });
    let mut out = Cabecalho::default();
    for c in campos {
        if FICA.is_match(c) {
            // Em duas páginas de 2020 há uma segunda linha do relator, "Relatora: ###".
            if !c.ends_with("###") {
                out.linhas.push(c.clone());
            }
        } else if let Some((rotulo, valor)) = parte(c) {
            if valor.is_empty() {
                continue;
            }
            let r = rotulo.to_lowercase();
            out.linhas.push(if ORGAO_DA_FAZENDA.is_match(valor) {
                c.clone()
            } else if FAZENDA.is_match(valor) {
                format!("{rotulo}: a Fazenda Pública Estadual")
            } else if e_o_autuante(valor, campos) {
                format!("{rotulo}: o autuante")
            } else if r.starts_with("respons") || r.starts_with("solid") {
                format!("{rotulo}: o responsável solidário")
            } else {
                format!("{rotulo}: o contribuinte")
            });
        } else if !SAI.is_match(c) {
            let (rotulo, valor) = c.split_once(':').unwrap_or((c, c));
            out.desconhecidos
                .push((rotulo.trim().to_string(), valor.to_string()));
        }
    }
    out
}

/// A linha com o nome de uma empresa só, do começo ao "LTDA" ou "S/A" do fim, sem parêntese ("FULANO DE TAL EPP (FICTÍCIA
/// CONFECÇÕES LTDA)" nomeia uma pessoa). O kit partiria "FICTÍCIA CARNES E CEREAIS LTDA" no "e" e tiraria do texto a
/// primeira metade, como se fosse uma pessoa.
fn so_uma_empresa(valor: &str) -> bool {
    static EMPRESA: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(
            r"(?i)^[^(]*\b(?:LTDA|EIRELI|S\s?[./]\s?A)\b[\s.)–-]*(?:(?:ME|EPP|EM\s+RECUPERA[ÇC][ÃA]O\s+JUDICIAL)[\s.]*)?$",
        )
        .unwrap()
    });
    EMPRESA.is_match(valor)
}

/// Os nomes que o texto escreve com outra grafia que a da linha da parte ("DICSON" e "DIXON") ou sem um dos sobrenomes:
/// duas palavras ou mais são iguais, e as outras começam pelas mesmas duas letras.
fn outras_grafias<'a>(partes: &[&str], texto: &'a str) -> Vec<&'a str> {
    // Em separado, para a maiúscula do começo da frase ("Contra FULANO DE TAL") não entrar no nome.
    static SEQUENCIAS: LazyLock<[Regex; 2]> = LazyLock::new(|| {
        [
            r"\p{Lu}[\p{Lu}']+(?:\s+\p{Lu}[\p{Lu}']+){1,7}",
            r"\p{Lu}[\p{Ll}']+(?:\s+(?:(?:d[aeo]s?|e|\p{Lu}\.)\s+)*\p{Lu}[\p{Ll}']+){1,7}",
        ]
        .map(|r| Regex::new(r).unwrap())
    });
    let palavras = |s: &str| -> Vec<String> {
        let sem_acentos: String = s
            .to_lowercase()
            .chars()
            .map(|c| match c {
                'á' | 'à' | 'â' | 'ã' => 'a',
                'é' | 'ê' => 'e',
                'í' => 'i',
                'ó' | 'ô' | 'õ' => 'o',
                'ú' | 'ü' => 'u',
                'ç' => 'c',
                c => c,
            })
            .collect();
        sem_acentos
            .split(|c: char| !c.is_alphabetic())
            .filter(|p| p.len() > 3)
            .map(str::to_string)
            .collect()
    };
    let nomes: Vec<Vec<String>> = partes.iter().map(|v| palavras(v)).collect();
    let outra_grafia = |s: &[String], nome: &[String]| {
        s != nome
            && (s.len() == nome.len() || s.len() + 1 == nome.len())
            && s.iter().filter(|p| nome.contains(p)).count() >= 2
            && s.iter()
                .all(|p| nome.iter().any(|q| p.chars().take(2).eq(q.chars().take(2))))
    };
    SEQUENCIAS
        .iter()
        .flat_map(|r| r.find_iter(texto))
        .map(|m| m.as_str())
        .filter(|s| {
            let s = palavras(s);
            nomes.iter().any(|n| outra_grafia(&s, n))
        })
        .collect()
}

/// A nota de rodapé colada ao nome de uma parte ou de quem o "Sr." apresenta ("FULANO DE TAL3"): com ela o nome não seria
/// achado.
fn nota_colada(partes: &[&str]) -> Regex {
    let palavras: String = partes
        .iter()
        .flat_map(|v| v.split(|c: char| !c.is_alphabetic()))
        .filter(|p| p.chars().count() > 3)
        .map(|p| format!("|{p}"))
        .collect();
    Regex::new(&format!(
        r"(?i)\b(sra?[.ªº°]*\s+(?:\p{{L}}+\s+){{1,6}}\p{{L}}+?{palavras})(\d{{1,2}})\b"
    ))
    .unwrap()
}

/// O texto com as palavras que o kit conhece no lugar das que ele não conhece, só para achar os nomes: quem vem com o CPF ou
/// a OAB depois de outra qualificação, o empresário individual ("FULANO DE TAL - ME", cuja firma é o nome dele), os
/// advogados entre parênteses, o dono da CNH e o do cadastro.
fn outras_apresentacoes(texto: &str) -> String {
    const PARTE: &str = r"d[oa]\s+(?:autuad[oa]|recorrente|empresa|contribuinte)\b";
    static TROCAS: LazyLock<Vec<(Regex, &str)>> = LazyLock::new(|| {
        [
            (r"\bC\.?F\.?P\b", "CPF"),
            // "Fulano de Tal, brasileiro, advogado, inscrito no CPF", "FULANO DE TAL, com inscrição no CPF"
            (
                r",(?:\s+(?:brasileir|procurador|advogad|casad|solteir|empres[áa]ri)[oa]?,?)*\s+(?:regularmente\s+)?(?:com\s+inscri[çc][ãa]o|inscrit[oa])\s+(?:n[oa]|nos\s+quadros\s+da)\s+(?:CPF|OAB)",
                ", CPF",
            ),
            (r"/OAB|,\s+CRC\b", ", OAB"),
            // O sobrenome, que o kit toma pelo fim de uma razão social.
            (r"\bSA, CPF", "SÁ, CPF"),
            (r"\bJr\.", "Jr"),
            // Na mesma linha. Sem o hífen e com um número depois, é um produto ("BOMBOM FICTÍCIO ME 1806.90.00"). Uma
            // página cola a palavra seguinte ("FULANO DE TAL MEEm relação").
            (
                r"(?m)(\p{Lu}{2})(?: ?[-–] ?(?:ME|EPP)\b| (?:ME|EPP)(?:Em\b|\b(?: ?[^\d\s]|$)))",
                "$1, CPF ",
            ),
            // O kit toma o procurador da empresa pelo do Estado.
            (
                &format!(r"\b(?:advogad|patron|procurador)[oae]?s?\s+{PARTE}\s+\("),
                "advogados (",
            ),
            (&format!(r"\bprocurador[ae]?s?\s+{PARTE}"), "advogados;"),
            (r"\bProcurador(?:a|\(a\))?:", "Advogado:"),
            // A quem a intimação vai. O kit só conhece o "Sr."; o "Dr." em geral é também o de quem julga.
            (
                r"\b(e|aos?|à|[Aa]/[Cc](?:\s+de)?|nome\s+d[oa]|Bela?\.)\s+Dr(a?)\.",
                "$1 Sr$2.",
            ),
            (r"\bBela?\.", "Dr."),
            (r"\bCNH\s+d[eo]\b", "motorista"),
            (r"\bNome/Raz[ãa]o Social:", "Advogado:"),
        ]
        .map(|(de, para)| (Regex::new(de).unwrap(), para))
        .into()
    });
    TROCAS.iter().fold(texto.to_string(), |t, (de, para)| {
        de.replace_all(&t, *para).into_owned()
    })
}

/// O texto sem e-mail, que no do advogado e no do contador traz o nome deles, e sem telefone: o com o DDD entre parênteses
/// e o que segue o rótulo ("fone: 3333-4444"), que tem o hífen, para "Fax: fls. 1234" não ser um.
fn sem_contato(texto: &str) -> String {
    static EMAIL: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"[\w.+-]+@(?:[\w-]+-\n)?[\w-]+(?:\.[\w-]+)+").unwrap());
    static TELEFONE: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(
            r"(?i)(\b(?:(?:tele)?fones?|fax|tel|whatsapp)\b\.?[\s:]*(?:n[º°o.]*\s*)?(?:para\s+contato\s*:\s*)?)(?:0?\d{2}[\s–-]*)?9?\d{4}\s*[-–]\s*\d{3,4}\b|\(\s?0?\d{2}\s?\)\s*9?[.\s]?\d{4}[\s.–-]{0,3}\d{3,4}\b",
        )
        .unwrap()
    });
    let t = EMAIL.replace_all(texto, "[e-mail omitido]");
    TELEFONE
        .replace_all(&t, "${1}[telefone omitido]")
        .into_owned()
}

/// O órgão que ocupa a linha de uma parte: a GEJUP, que julga em 1ª instância e a digitação escreve de muitas formas ("GER.
/// EXECUTIVA", "GERENÊNCIA DXECUTIVA"), o Secretário Executivo da Receita, que julga a consulta, o próprio Conselho, a
/// Secretaria e, no agravo, a repartição preparadora, que também aparece na linha da parte deixada em branco.
static ORGAO_DA_FAZENDA: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)^(?:GEJUP|GER(?:[ÊE]\p{L}*IA)?\.?\s*(?:E?EX(?:\.|E[CU])|DXEC|DE\s+JULG)|SECRET[ÁA]RI[OA]\s+(?:EXECUTIV[OA]|DE\s+ESTADO)\s+DA\s+(?:RECEITA|FAZENDA)|SUBG(?:\.|ER[ÊE]NCIA)\s+D[AE]\s+(?:REC|FISC)|CONSELHO\s+DE\s+RECURSOS|(?:CENTRO|UNIDADE)\s+DE\s+ATENDIMENTO|REPARTI[ÇC][ÃA]O\s+PREPARADORA)")
        .unwrap()
});
/// "FAZENDA PÚBLICA ESTADUAL", mas não a "FAZENDA FICTÍCIA LTDA.". Também a "GERÊNCIA" que o editor do site separou do
/// resto do nome.
static FAZENDA: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)^(?:(?:A\s+)?FAZENDA\s+(?:P[ÚU]BLICA|ESTADUAL|DO\s+ESTADO)|GER[ÊE]NCIA)\b")
        .unwrap()
});

/// A câmara do cabeçalho. Quando a linha da sessão e a de quem participou dizem as duas a mesma outra (5 acórdãos), vale
/// ela, salvo se o cabeçalho diz o Tribunal Pleno: em 19 de 2023 elas dizem "Segunda Câmara", e votaram os 7 do Pleno.
fn camara(
    cabecalho: Option<&'static str>,
    sessao: Option<&'static str>,
    participaram: Option<&'static str>,
) -> Option<&'static str> {
    match cabecalho {
        Some("Tribunal Pleno") => cabecalho,
        Some(_) if sessao.is_none() || sessao != participaram => cabecalho,
        _ => sessao,
    }
}

fn orgao(s: &str) -> Option<&'static str> {
    static ORGAO: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"(?i)\b(Tribunal\s+P(?:le|el)no|Primeira\s+C[âa]mara|Segunda\s+C[âa]mara|1\s*ª\s*C[âa]mara|2\s*ª\s*C[âa]mara)\b")
            .unwrap()
    });
    let c = ORGAO.captures(s)?[1].to_lowercase();
    Some(if c.starts_with("tribunal") {
        "Tribunal Pleno"
    } else if c.starts_with('p') || c.starts_with('1') {
        "Primeira Câmara de Julgamento"
    } else {
        "Segunda Câmara de Julgamento"
    })
}

/// O tipo do recurso (D-CRFPB-6): o da linha de quem recorre, salvo quando ela falta ou quando a decisão diz outro e a
/// manchete não a confirma (o cabeçalho de cerca de 60 é o de outro processo ou troca o recorrente e a recorrida).
fn recurso(campos: &[String], decisao: &str, manchete: &str) -> Option<Recurso> {
    static MERITO: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)m[ée]rito").unwrap());
    let do_cabecalho = quem_recorre(campos);
    let conhecido = MERITO.split(decisao).next().and_then(recurso_no_texto);
    match conhecido {
        Some(_) if do_cabecalho.is_none() || recurso_no_texto(manchete) != do_cabecalho => {
            conhecido
        }
        _ => do_cabecalho,
    }
}

/// O recurso que o texto nomeia: "pelo recebimento do recurso hierárquico, por regular, e do voluntário".
fn recurso_no_texto(texto: &str) -> Option<Recurso> {
    static EMBARGOS: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)\bembargos\b").unwrap());
    static AGRAVO: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)\bagravo\b").unwrap());
    static OFICIO: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(
            r"(?i)\brecursos?\s+(?:volunt[áa]rios?,?\s+e\s+)?(?:de\s+of[íi]cio|hier[áa]rqu)|\be\s+(?:de\s+of[íi]cio|hier[áa]rqu)",
        )
        .unwrap()
    });
    static VOLUNTARIO: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"(?i)\bvolunt[áa]rios?\b").unwrap());
    if EMBARGOS.is_match(texto) {
        return Some(Recurso::Embargos);
    }
    if AGRAVO.is_match(texto) {
        return Some(Recurso::Agravo);
    }
    match (OFICIO.is_match(texto), VOLUNTARIO.is_match(texto)) {
        (true, true) => Some(Recurso::OficioEVoluntario),
        (true, false) => Some(Recurso::Oficio),
        (false, true) => Some(Recurso::Voluntario),
        (false, false) => None,
    }
}

/// O tipo do recurso pela linha de quem recorre: o de quem julgou em 1ª instância é o recurso de ofício.
fn quem_recorre(campos: &[String]) -> Option<Recurso> {
    static QUEM: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(
            r"(?i)^(?:\d\s*[ªº°]\s*)?(Recorr?ente|Rorrente|Embarg[ae]nte|Agravante)s?\s*:\s*(.*)$",
        )
        .unwrap()
    });
    let (mut oficio, mut voluntario) = (false, false);
    for c in campos.iter().filter_map(|c| QUEM.captures(c)) {
        match c[1].to_lowercase().as_str() {
            "embargante" | "embargente" => return Some(Recurso::Embargos),
            "agravante" => return Some(Recurso::Agravo),
            _ if ORGAO_DA_FAZENDA.is_match(&c[2]) => oficio = true,
            // O recurso da Fazenda não é nenhum dos dois.
            _ if FAZENDA.is_match(&c[2]) => {}
            _ => voluntario = true,
        }
    }
    match (oficio, voluntario) {
        (true, true) => Some(Recurso::OficioEVoluntario),
        (true, false) => Some(Recurso::Oficio),
        (false, true) => Some(Recurso::Voluntario),
        (false, false) => None,
    }
}

/// A manchete (as linhas em maiúsculas do começo) e os parágrafos da tese, cada um com o seu traço.
fn ementa(ls: &[String]) -> (String, Vec<String>) {
    let em_maiusculas = |l: &String| {
        let letras = l.chars().filter(|c| c.is_alphabetic());
        let (total, maiusculas) = letras.fold((0usize, 0usize), |(t, m), c| {
            (t + 1, m + usize::from(c.is_uppercase()))
        });
        maiusculas * 10 >= total * 8
    };
    let n = ls
        .iter()
        .position(|l| !em_maiusculas(l))
        .unwrap_or(ls.len());
    let mut com_quebras: Vec<String> = Vec::new();
    for l in &ls[n..] {
        if l.starts_with(['-', '–', '•']) {
            com_quebras.push(String::new());
        }
        com_quebras.push(l.clone());
    }
    (junto(&ls[..n]), paragrafos(&com_quebras))
}

/// Os parágrafos, separados por linha vazia.
fn paragrafos(ls: &[String]) -> Vec<String> {
    ls.split(|l| l.is_empty())
        .filter(|p| !p.is_empty())
        .map(junto)
        .collect()
}

/// As linhas num parágrafo só. A palavra composta partida no hífen volta a ser uma.
fn junto(ls: &[String]) -> String {
    let mut out = String::new();
    for l in ls.iter().filter(|l| !l.is_empty()) {
        let partida = out
            .strip_suffix('-')
            .is_some_and(|o| o.ends_with(char::is_alphabetic));
        if !out.is_empty() && !partida {
            out.push(' ');
        }
        out.push_str(l);
    }
    out
}

/// As datas por extenso, na ordem: "12 de fevereiro de 2025" → "12/02/2025".
fn datas(s: &str) -> Vec<String> {
    static DATA: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"(?i)\b(\d{1,2})\s*[º°ªo]?\s+de\s+(\p{L}+)\s+de\s+(\d{4})\b").unwrap()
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
    DATA.captures_iter(s)
        .filter_map(|c| {
            let dia: u32 = c[1].parse().ok().filter(|d| (1..=31).contains(d))?;
            let mes = MESES.iter().position(|m| *m == c[2].to_lowercase())? + 1;
            Some(format!("{dia:02}/{mes:02}/{}", &c[3]))
        })
        .collect()
}

fn trecho(s: &str) -> String {
    s.chars().take(80).collect()
}

// ───────────────────────────── o resultado ─────────────────────────────

/// "parc…": "parcialmente", "parcial" e o que a digitação faz dos dois ("PARCIALMETNE").
const DITO: &str = r"parc\p{L}*\s+(?:im)?procedentes?|(?:im)?procedentes?\s*,?\s*em\s+parte|improcedentes?|procedentes?|nul[oa]s?";
const AUTO: &str = r"(?:Autos?\s+(?:de\s+)?Infra|lan[çc]amento|Notifica[çc][ãa]o\s+Fiscal|Representa[çc][ãa]o\s+Fiscal)";
/// Entre o resultado e o auto. Só isto: em "nula a intimação do Auto" e "improcedente a impugnação contra o Auto" o
/// resultado não é o do auto.
const ENTRE: &str = r"(?:\s*,?\s*(?:por\s+v[íi]cios?\s+(?:de\s+forma|formal|material)(?:\s+e\s+(?:formal|material))?|de\s+of[íi]cio))?\s*,?\s+(?:[oa]s?\s+)?(?:presentes?\s+|referid[oa]s?\s+)?";

/// O resultado da cobrança (D-CRFPB-7), conferido com a manchete e com as conclusões do voto (há mais de uma quando o
/// acórdão traz um voto divergente, e a vencedora é a que bate com a decisão).
fn resultado(decisao: &str, manchete: &str, voto: &str) -> Resultado {
    static CONCLUSAO: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"\b(?:VOTO|Voto)\s*,?\s+(?:pel|no\s+sentido|por)").unwrap());
    let da_manchete = na_manchete(manchete);
    let Some(dito) = veredito(decisao, da_manchete) else {
        return Resultado::NaoDito;
    };
    if let Some(m) = da_manchete.filter(|m| *m != dito) {
        return Resultado::Diverge(format!(
            "a decisão diz {} e a manchete diz {}",
            dito.por_extenso(),
            m.por_extenso()
        ));
    }
    let conclusoes: Vec<Cobranca> = CONCLUSAO
        .find_iter(voto)
        .filter_map(|m| {
            let resto: String = voto[m.start()..].chars().take(2_500).collect();
            let fim = resto.find("Intima").unwrap_or(resto.len());
            veredito(&resto[..fim], da_manchete)
        })
        .collect();
    match conclusoes.last() {
        Some(v) if !conclusoes.contains(&dito) => Resultado::Diverge(format!(
            "a decisão diz {} e o voto diz {}",
            dito.por_extenso(),
            v.por_extenso()
        )),
        _ => Resultado::Dito(dito),
    }
}

/// O que um dispositivo diz do auto de infração. O "julgou …" é o da decisão recorrida: vale só quando ela foi mantida.
/// Quando foi alterada ("alterar, quanto aos valores, a decisão que julgou parcialmente procedente o Auto") ou anulada, ou
/// quando o dispositivo não diz o que fez dela, vale a manchete, salvo a que diz "procedente" quando a recorrida já tinha
/// cancelado uma parte. Dois resultados diferentes no mesmo dispositivo: nenhum.
fn veredito(dispositivo: &str, da_manchete: Option<Cobranca>) -> Option<Cobranca> {
    static JULGA: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(&format!(
            r"(?i)\b(?:((?:julg|declar|consider)(?:ou|aram))|(?:julg|declar|consider)(?:ar|ando|o|a|ado|ada))\s*,?\s*(?:[\p{{L}}\d]+,?\s+){{0,5}}?({DITO}){ENTRE}{AUTO}"
        ))
        .unwrap()
    });
    // "mantendo a procedência do Auto de Infração".
    static SUBSTANTIVO: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(&format!(
            r"(?i)\b(?:mant(?:er|endo|enho|ém)|declar(?:ar|ando|o)|reconhec(?:er|endo|o)|decret(?:ar|ando|o))\s+a\s+((?:parcial\s+)?(?:im)?proced[êe]ncia(?:\s+parcial)?|nulidade)\s+d[oa]s?\s+{AUTO}"
        ))
        .unwrap()
    });
    static DA_RECORRIDA: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"(?i)\bque,?\s+(?:\p{L}+\s+){0,2}$").unwrap());
    static MANTIDA: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(
            r"(?i)\b(?:(mant|inalterad|ratific|confirm)|alter|reform|modific|corrig|retific|a?nul|cass|invalid|desconstitu|revog)",
        )
        .unwrap()
    });
    // "não reconhecer a nulidade do Auto", "a sentença pela qual foi julgado procedente o Auto".
    static NEGADO: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"(?i)\b(?:n[ãa]o|ser|foi|foram)\s+$").unwrap());
    let mut ditos: Vec<Cobranca> = Vec::new();
    let mut alterada = None;
    for c in JULGA.captures_iter(dispositivo) {
        let antes = &dispositivo[..c.get(0).unwrap().start()];
        if NEGADO.is_match(antes) {
            continue;
        }
        if (c.get(1).is_some() || DA_RECORRIDA.is_match(antes))
            && MANTIDA
                .captures_iter(antes)
                .last()
                .is_none_or(|m| m.get(1).is_none())
        {
            alterada = Some(Cobranca::de(&c[2]));
            continue;
        }
        ditos.push(Cobranca::de(&c[2]));
    }
    ditos.extend(
        SUBSTANTIVO
            .captures_iter(dispositivo)
            .filter(|c| !NEGADO.is_match(&dispositivo[..c.get(0).unwrap().start()]))
            .map(|c| Cobranca::de(&c[1])),
    );
    match ditos.first() {
        Some(d) => ditos.iter().all(|o| o == d).then_some(*d),
        None => {
            let recorrida = alterada?;
            da_manchete.filter(|m| (recorrida, *m) != (Cobranca::EmParte, Cobranca::Mantida))
        }
    }
}

/// "AUTO DE INFRAÇÃO PARCIALMENTE PROCEDENTE".
fn na_manchete(manchete: &str) -> Option<Cobranca> {
    static NA_MANCHETE: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(&format!(
            r"(?i)\b(?:AUTOS?\s+DE\s+INFRA[ÇC][ÃA]O|LAN[ÇC]AMENTO)\s*[-–]?\s*(?:JULGADO\s+)?({DITO})\b"
        ))
        .unwrap()
    });
    NA_MANCHETE
        .captures_iter(manchete)
        .last()
        .map(|c| Cobranca::de(&c[1]))
}

// ───────────────────────────── o .md ─────────────────────────────

impl Acordao {
    /// O que o mantenedor deve olhar.
    fn avisos(&self) -> impl Iterator<Item = String> {
        let diverge = match &self.resultado {
            Resultado::Diverge(d) => Some(format!("{d}; o resumo só repete a decisão")),
            _ => None,
        };
        let sem = |falta: bool, o_que: &str| falta.then(|| format!("sem {o_que} no texto"));
        [
            diverge,
            sem(self.sessao.is_none(), "a data da sessão"),
            sem(self.orgao.is_none(), "a câmara"),
            sem(self.recurso.is_none(), "o tipo do recurso"),
            self.outro_auto.clone(),
        ]
        .into_iter()
        .flatten()
        .chain(
            self.desconhecidos
                .iter()
                .map(|r| format!("a linha \"{r}\" do cabeçalho não foi gravada")),
        )
    }
}

/// O documento de um acórdão (D-CRFPB-8). Sem o resultado por extenso, a decisão vem antes das teses.
fn documento(chave: Chave, l: Lido) -> Doc {
    let ac = &l.ac;
    let mut resumo = vec![primeira_linha(ac)];
    if let Resultado::Dito(_) = ac.resultado {
        resumo.extend(ac.teses.iter().cloned());
        resumo.extend(ac.decisao.iter().cloned());
    } else {
        resumo.push(format!("Decisão: {}", ac.decisao.join("\n\n")));
        resumo.extend(ac.teses.iter().cloned());
    }
    let mut corpo = ac.cabecalho.clone();
    corpo.push(String::new());
    corpo.push(ac.manchete.clone());
    corpo.extend(ac.teses.iter().cloned());
    corpo.push(String::new());
    corpo.push(ac.texto.clone());
    let mut h = mddoc::cabecalho_jurisprudencia(&chave.titulo(), &ac.manchete, &l.entrada.link);
    let mut resumo = resumo.join("\n\n");
    let mut corpo = corpo.join("\n").trim_end().to_string();
    l.marcas
        .fechar(&mut [&mut h.ementa, &mut resumo, &mut corpo]);
    (h, Some(resumo), corpo)
}

/// "Resultado: cobrança cancelada (auto de infração improcedente). Recurso de ofício, julgado pela Segunda Câmara de
/// Julgamento em 12/02/2025. Votação: por unanimidade." Nos embargos, que falam de um acórdão anterior, o recurso vem
/// antes do resultado.
fn primeira_linha(ac: &Acordao) -> String {
    let mut julgado = ac
        .recurso
        .map_or("Processo", Recurso::por_extenso)
        .to_string();
    julgado.push_str(match ac.recurso {
        Some(Recurso::OficioEVoluntario | Recurso::Embargos) => ", julgados",
        _ => ", julgado",
    });
    if let Some(o) = ac.orgao {
        julgado.push_str(if o.starts_with("Tribunal") {
            " pelo "
        } else {
            " pela "
        });
        julgado.push_str(o);
    }
    if let Some(d) = &ac.sessao {
        julgado.push_str(&format!(" em {d}"));
    }
    julgado.push('.');
    let mut partes = vec![julgado];
    if let Resultado::Dito(c) = ac.resultado {
        let onde = usize::from(ac.recurso == Some(Recurso::Embargos));
        partes.insert(onde, format!("Resultado: {}.", c.por_extenso()));
    }
    if let Some(v) = votacao(&ac.decisao.join(" ")) {
        partes.push(format!("Votação: {v}."));
    }
    partes.join(" ")
}

/// `None` também quando a decisão diz as duas ("à unanimidade, conhecer … e, por maioria, dar provimento").
fn votacao(decisao: &str) -> Option<&'static str> {
    let d = decisao.to_lowercase();
    if d.contains("voto de qualidade") || d.contains("voto de desempate") {
        return Some("com voto de qualidade do presidente");
    }
    match (d.contains("unanimidade"), d.contains("maioria")) {
        (true, false) => Some("por unanimidade"),
        (false, true) => Some("por maioria"),
        _ => None,
    }
}

// ───────────────────────────── as súmulas ─────────────────────────────

/// A Portaria nº 00311/2019/SEFAZ, que ratifica as súmulas 01 a 04 e recusa a 05.
const PORTARIA_DAS_SUMULAS: &str = "https://www.sefaz.pb.gov.br/legislacao/43-portarias/259-portarias-2019/8676-portaria-n-00311-2019-sefaz";

/// (número, tema, enunciado, acórdãos), do Anexo Único da portaria, no Diário Oficial Eletrônico da SEFAZ nº 950, de
/// 19/11/2019 (D-CRFPB-11). A página da portaria não traz o anexo.
const SUMULAS: [(u32, &str, &str, &str); 4] = [
    (
        1,
        "DECADÊNCIA",
        "Quando não houver declaração de débito, o prazo decadencial, para o Fisco constituir o crédito tributário, \
         conta-se exclusivamente na forma do art. 173, I, do CTN, nos casos de lançamento por homologação",
        "Acórdãos nºs: 025/2018; 228/2019; 245/2019; 357/2019; 29/2019; 365/2019",
    ),
    (
        2,
        "NOTA FISCAL NÃO LANÇADA",
        "A constatação de falta de registro da entrada de nota fiscal de aquisição impõe ao contribuinte o ônus da prova \
         negativa da aquisição, em razão da presunção legal de omissão de saídas pretéritas de mercadorias tributáveis",
        "Acórdãos nºs: 305/2018; 394/2018; 475/2018; 577/2018; 589/2018; 595/2018",
    ),
    (
        3,
        "DECLARAÇÃO DE INCONSTITUCIONALIDADE",
        "A declaração de inconstitucionalidade de lei não se inclui na competência dos órgãos julgadores administrativos",
        "Acórdãos nºs: 436/2019; 400/2019; 392/2019; 303/2019; 294/2018; 186/2019; 455/2019",
    ),
    (
        4,
        "TEORIA DA APARÊNCIA",
        "Considera-se válida a citação, via postal com AR, quando efetuada no endereço do domicílio tributário, eleito \
         pelo sujeito passivo, e recebida por pessoa que, mesmo sem poder expresso para tanto, assina sem qualquer \
         objeção",
        "Acórdãos nºs: 022/2014; 139/2014; 467/2014; 451/2018; 166/2018",
    ),
];

fn sumula(&(numero, tema, enunciado, acordaos): &(u32, &str, &str, &str)) -> Doc {
    let titulo = format!("Súmula CRF/PB nº {numero}");
    (
        mddoc::cabecalho_jurisprudencia(
            &titulo,
            &format!("{tema}. {enunciado}."),
            PORTARIA_DAS_SUMULAS,
        ),
        Some(format!(
            "Súmula administrativa do Conselho de Recursos Fiscais da Paraíba, ratificada pela Portaria nº \
             00311/2019/SEFAZ.\n\n{enunciado}."
        )),
        format!(
            "{tema}\n\nSÚMULA {numero:02} – {enunciado} ({acordaos}).\n\nAnexo Único da Portaria nº 00311/2019/SEFAZ, de \
             18 de novembro de 2019 (Diário Oficial Eletrônico da SEFAZ/PB nº 950, de 19/11/2019). A súmula ratificada \
             pelo Secretário e publicada vincula a Administração Tributária Estadual, os contribuintes e os responsáveis \
             (art. 3º da Portaria)."
        ),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    // A forma dos documentos reais (`pdftotext -layout`, o miolo do Joomla, o RSS), reduzidos, com os nomes, os números e
    // os CPFs trocados por fictícios.
    const COMUM: &str = include_str!("../tests/fixtures/pb-crf-080-2025.txt");
    const DIVERGENTE: &str = include_str!("../tests/fixtures/pb-crf-0510-2022.txt");
    const EMBARGOS: &str = include_str!("../tests/fixtures/pb-crf-0001-2022.txt");
    const PAGINA: &str = include_str!("../tests/fixtures/pb-crf-pagina-0316-2020.html");
    const LISTAGEM: &str = include_str!("../tests/fixtures/pb-crf-listagem.xml");

    fn k(numero: u32, ano: u32) -> Chave {
        Chave { ano, numero }
    }

    fn entrada(numero: u32, ano: u32, id: u32) -> Entrada {
        Entrada {
            chave: k(numero, ano),
            id,
            link: format!("{HOST}/legislacao/58-acordaos/320-ac-2022/{id}-acordao"),
            processo: Some("1".to_string()),
        }
    }

    fn listados(entradas: &[Entrada]) -> BTreeMap<Chave, Entrada> {
        entradas.iter().map(|e| (e.chave, e.clone())).collect()
    }

    /// Só a leitura, sem o documento.
    fn ler(fonte: &Fonte) -> Result<Acordao> {
        super::ler(fonte, &mut Marcas::default())
    }

    fn pdf(texto: &str) -> Acordao {
        ler(&Fonte::Pdf(texto.to_string())).unwrap()
    }

    /// (cabeçalho, resumo, corpo) do documento de uma fonte.
    fn doc(fonte: Fonte) -> (DocHeader, String, String) {
        let entrada = entrada(80, 2025, 100);
        let fonte = std::cell::Cell::new(Some(fonte));
        let mut l = ler_todos(&[&entrada], 0, |_| Ok(fonte.take())).unwrap();
        let (h, r, c) = documento(k(80, 2025), l.lidos.pop().unwrap());
        (h, r.unwrap(), c)
    }

    // ───────────── a listagem ─────────────

    #[test]
    fn as_formas_do_titulo() {
        assert_eq!(chave("ACÓRDÃO Nº 505/2026 PROCESSO"), Some(k(505, 2026)));
        assert_eq!(chave("ACÓRDÃO Nº.000531/2020"), Some(k(531, 2020)));
        assert_eq!(chave("ACÓRDÃO Nº 000020//2022"), Some(k(20, 2022)));
        assert_eq!(chave("ACÓRDÃO Nº 0000141/2021"), Some(k(141, 2021)));
        assert_eq!(chave("ACÓRDÃO 0128 /2021"), Some(k(128, 2021)));
        assert_eq!(chave("PROCESSO Nº 0000012020-1"), None);
        assert_eq!(k(505, 2026).titulo(), "Acórdão CRF/PB nº 505/2026");
    }

    #[test]
    fn a_pagina_do_rss() {
        let (v, ilegiveis) = entradas(LISTAGEM).unwrap();
        assert_eq!(
            v.iter().map(|e| (e.chave, e.id)).collect::<Vec<_>>(),
            [
                (k(20, 2022), 11020),
                (k(21, 2022), 11021),
                (k(22, 2022), 11022)
            ]
        );
        assert_eq!(v[0].processo.as_deref(), Some("00000420194"));
        assert_eq!(v[1].processo.as_deref(), Some("00000520195"));
        assert_eq!(v[2].processo, None);
        assert!(
            v[0].link
                .ends_with("/11020-acordao-n-000020-2022-processo-n-0000042019-4")
        );
        assert_eq!(ilegiveis.len(), 1);
        assert!(ilegiveis[0].contains("SEM NÚMERO"), "{ilegiveis:?}");
        assert!(entradas("<html>Manutenção</html>").is_err());
        assert!(entradas(&LISTAGEM.replacen("<title>ACÓRDÃO Nº 022/2022</title>", "", 1)).is_err());
    }

    #[test]
    fn as_pastas_dos_anos_saem_do_menu() {
        let menu = |anos: &[u32]| -> String {
            anos.iter()
                .map(|a| {
                    format!(
                        "<a href=\"/legislacao/58-acordaos/{}-ac-{a}\">Ac. {a}</a>",
                        a - 1700
                    )
                })
                .collect()
        };
        let p = pastas(
            &menu(&[2026, 2025, 2024, 2023, 2022, 2021, 2020, 2019]),
            2026,
        )
        .unwrap();
        assert_eq!(p.len(), 7);
        assert_eq!(
            p[&2020],
            format!("{HOST}/legislacao/58-acordaos/320-ac-2020")
        );
        // Em janeiro a pasta do ano novo ainda pode não existir; a de um ano já passado, não.
        assert!(pastas(&menu(&[2025, 2024, 2023, 2022, 2021, 2020]), 2026).is_ok());
        let e = pastas(&menu(&[2026, 2025, 2024, 2022, 2021, 2020]), 2026).unwrap_err();
        assert!(e.to_string().contains("2023"), "{e}");
    }

    #[test]
    fn a_listagem_vai_ate_a_pagina_vazia_de_cada_pasta() {
        let vazia = "<rss><channel></channel></rss>";
        let menu: String = (ANO_MINIMO..=ano_corrente())
            .map(|a| format!("<a href=\"/legislacao/58-acordaos/1-ac-{a}\">"))
            .collect();
        let site = |cheias: usize| {
            let menu = menu.clone();
            move |url: &str| {
                let Some((_, start)) = url.split_once("?format=feed&type=rss&start=") else {
                    return Ok(menu.clone());
                };
                let n: usize = start.parse().unwrap();
                assert_eq!(n % 20, 0);
                Ok(if n / 20 < cheias { LISTAGEM } else { vazia }.to_string())
            }
        };
        let anos = (ano_corrente() - ANO_MINIMO + 1) as usize;
        let (v, avisos) = listar(site(3)).unwrap();
        // A mesma página três vezes: um título ilegível em cada uma, e o aviso da 2ª e da 3ª.
        assert_eq!((v.len(), avisos.len()), (3 * 3 * anos, 5 * anos));
        let mudou = avisos
            .iter()
            .filter(|a| a.contains("mudou durante a leitura"));
        assert_eq!(mudou.count(), 2 * anos);
        assert!(listar(site(0)).unwrap_err().to_string().contains("vazia"));
        assert!(listar(site(MAX_PAGINAS + 1)).is_err());
    }

    #[test]
    fn o_numero_repetido_fica_com_o_artigo_de_id_maior() {
        let mut outro = entrada(9, 2024, 55);
        outro.processo = Some("2".to_string());
        let (v, avisos) = escolher(vec![
            entrada(7, 2024, 30),
            entrada(7, 2024, 40),
            entrada(7, 2024, 35),
            entrada(8, 2024, 50),
            entrada(9, 2024, 51),
            outro,
            entrada(500, 2019, 10),
        ]);
        assert_eq!(
            v.values().map(|e| (e.chave, e.id)).collect::<Vec<_>>(),
            [(k(7, 2024), 40), (k(8, 2024), 50), (k(9, 2024), 55)]
        );
        assert_eq!(avisos.len(), 1, "{avisos:?}");
        assert!(avisos[0].contains("nº 9/2024") && avisos[0].contains("processos diferentes"));
    }

    #[test]
    fn os_buracos_da_serie_nao_contam_o_numero_digitado_errado() {
        let v = listados(&[
            entrada(1, 2022, 1),
            entrada(2, 2022, 2),
            entrada(4, 2022, 4),
            entrada(5, 2022, 5),
            entrada(90398, 2022, 6),
        ]);
        assert_eq!(buracos(&v), "3/2022");
    }

    #[test]
    fn o_que_ja_esta_na_arvore_nao_e_pedido() {
        // O 398/2022 está na listagem como 90398/2022, e na árvore com o número certo.
        let v = listados(&[
            entrada(90398, 2022, 6),
            entrada(4, 2022, 40),
            entrada(5, 2022, 5),
            entrada(6, 2022, 7),
        ]);
        let g = HashMap::from([(k(398, 2022), 6), (k(4, 2022), 4)]);
        let (p, avisos) = pendentes(&v, &g);
        // Do mais novo ao mais velho.
        assert_eq!(p.iter().map(|e| e.id).collect::<Vec<_>>(), [7, 5]);
        assert_eq!(avisos.len(), 1);
        assert!(
            avisos[0].contains("nº 4/2022 foi republicado"),
            "{avisos:?}"
        );
    }

    #[test]
    fn a_arvore_diz_o_artigo_de_cada_acordao() {
        let dir = std::env::temp_dir().join(format!("auli-pb-crf-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        assert!(gravados(&dir).unwrap().is_empty());
        let (h, r, c) = doc(Fonte::Pdf(COMUM.to_string()));
        let docs = [(h, Some(r), c), sumula(&SUMULAS[0])];
        mddoc::escrever_lote_se_ausente_com_resumo(&dir, &docs).unwrap();
        let g = gravados(&dir);
        let _ = std::fs::remove_dir_all(&dir);
        assert_eq!(g.unwrap(), HashMap::from([(k(80, 2025), 100)]));
    }

    // ───────────── o artigo ─────────────

    #[test]
    fn o_miolo_da_pagina_e_o_endereco_do_anexo() {
        let m = miolo(PAGINA).unwrap();
        assert!(m.contains("PROCESSO N&ordm;") && !m.contains("nav") && !m.contains("Textos"));
        assert!(miolo("<html>Manutenção</html>").is_err());
        // O link `file:` da nota de rodapé não é anexo.
        assert_eq!(anexo(&m), None);
        let a = |href: &str| anexo(&format!("<a class=\"at_url strong\" href=\"{href}\">x</a>"));
        assert_eq!(
            a("/attachments/article/16034/ACORDÃO 080 - EXEMPLO &amp; CIA. (FULANO).pdf").unwrap(),
            format!(
                "{HOST}/attachments/article/16034/ACORD%C3%83O%20080%20-%20EXEMPLO%20%26%20CIA.%20%28FULANO%29.pdf"
            )
        );
        // Desde dezembro de 2026: um link no texto, já codificado.
        assert_eq!(
            a("/images/anexos/2026/12/ACORDAO%20476%20-%20EXEMPLO.pdf").unwrap(),
            format!("{HOST}/images/anexos/2026/12/ACORDAO%20476%20-%20EXEMPLO.pdf")
        );
        // O apóstrofo vem como entidade numérica.
        assert_eq!(
            a("/attachments/article/1/ACORDÃO 001 - D&#039;EXEMPLO.pdf").unwrap(),
            format!("{HOST}/attachments/article/1/ACORD%C3%83O%20001%20-%20D%27EXEMPLO.pdf")
        );
        assert_eq!(a("/attachments/article/16034/ACORDAO 080.doc"), None);
        assert_eq!(a("/legislacao/63-leis/lei.html"), None);
    }

    #[test]
    fn o_que_nao_se_le_como_acordao_so_volta_do_cache_sem_a_rede() {
        let dir = std::env::temp_dir().join(format!("auli-pb-cache-{}", std::process::id()));
        let dir = dir.to_str().unwrap();
        let _ = std::fs::remove_dir_all(dir);
        let link = format!("{HOST}/legislacao/58-acordaos/320-ac-2022/1-acordao");
        for ruim in [
            Fonte::Pagina("<p>Em breve.</p>".to_string()),
            Fonte::Pdf("PAUTA DE JULGAMENTO".to_string()),
        ] {
            guardar(dir, &link, &ruim);
            // A rodada com a rede não o acha, e pede o artigo de novo.
            assert_eq!(do_cache(dir, &link), None);
            assert!(documento_do_artigo(None, dir, &link).unwrap().is_some());
        }
        let boa = Fonte::Pdf(COMUM.to_string());
        guardar(dir, &link, &boa);
        let lida = documento_do_artigo(None, dir, &link);
        let _ = std::fs::remove_dir_all(dir);
        assert_eq!(lida.unwrap(), Some(boa));
    }

    #[test]
    fn depois_de_cinco_falhas_seguidas_os_outros_nao_sao_pedidos_e_os_lidos_ficam() {
        let v: Vec<Entrada> = (0..12).map(|i| entrada(i, 2024, i)).collect();
        let v: Vec<&Entrada> = v.iter().collect();
        let falha = |quais: &'static [u32]| {
            move |link: &str| {
                if quais.contains(&id_do_link(link).unwrap()) {
                    bail!("HTTP 503")
                }
                Ok(Some(Fonte::Pdf(COMUM.to_string())))
            }
        };
        let l = ler_todos(&v, 0, falha(&[1, 2, 3, 4, 6, 7, 8, 9])).unwrap();
        assert_eq!((l.lidos.len(), l.falhas.len(), l.nao_pedidos), (4, 8, 0));
        let l = ler_todos(&v, 0, falha(&[3, 4, 5, 6, 7])).unwrap();
        assert_eq!((l.lidos.len(), l.falhas.len(), l.nao_pedidos), (3, 5, 4));
        let l = ler_todos(&v, 0, |_| Ok(None)).unwrap();
        assert_eq!((l.lidos.len(), l.sem_cache), (0, 12));
    }

    #[test]
    fn muitos_sem_as_marcas_param_e_poucos_ficam_fora() {
        let v: Vec<Entrada> = (0..200).map(|i| entrada(i, 2024, i)).collect();
        let v: Vec<&Entrada> = v.iter().collect();
        let ruins = |n: u32| {
            move |link: &str| {
                let ruim = id_do_link(link).unwrap() < n;
                Ok(Some(Fonte::Pdf(
                    if ruim { "pauta" } else { COMUM }.to_string(),
                )))
            }
        };
        assert_eq!(ler_todos(&v, 0, ruins(4)).unwrap().fora.len(), 4);
        assert!(ler_todos(&v, 0, ruins(5)).is_err());
        // Na rodada de 10, 3 ruins ficam de fora sem parar.
        assert_eq!(ler_todos(&v[..10], 0, ruins(3)).unwrap().fora.len(), 3);
        assert!(ler_todos(&v[..10], 0, ruins(4)).is_err());
        // Meses depois, com a árvore cheia: os 4 que nunca se leram voltam com 6 novos, e não param a rodada.
        assert_eq!(ler_todos(&v[..10], 4_400, ruins(4)).unwrap().fora.len(), 4);
    }

    #[test]
    fn a_listagem_vale_mais_que_o_pdf_salvo_fora_da_serie() {
        let e = [
            entrada(80, 2025, 10),
            entrada(81, 2025, 11),
            entrada(90398, 2022, 12),
        ];
        let lidos = |numero: Chave| {
            e.iter()
                .map(|entrada| {
                    let mut ac = pdf(COMUM);
                    ac.numero = Some(numero);
                    Lido {
                        entrada,
                        ac,
                        marcas: Marcas::default(),
                    }
                })
                .collect::<Vec<_>>()
        };
        let mut avisos = Vec::new();
        let v = identificar(lidos(k(80, 2025)), &listados(&e), &mut avisos);
        // O PDF do 81 traz o número do 80 (o modelo do anterior): fica o da listagem. O 90398 não tem vizinho: vale o do
        // PDF, e na disputa pelo 80 fica o artigo de id maior.
        assert_eq!(
            v.iter()
                .map(|(k, l)| (*k, l.entrada.id))
                .collect::<Vec<_>>(),
            [(k(80, 2025), 12), (k(81, 2025), 11)]
        );
        assert_eq!(avisos.len(), 2, "{avisos:?}");
        let v = identificar(lidos(k(398, 2022)), &listados(&e), &mut avisos);
        assert!(v.contains_key(&k(398, 2022)) && v.contains_key(&k(80, 2025)));
    }

    // ───────────── o documento ─────────────

    #[test]
    fn o_arquivo_trocado_fica_fora_e_a_data_de_outro_ano_sai() {
        let e = [
            entrada(322, 2021, ARQUIVO_TROCADO.0),
            entrada(13, 2026, 11),
            entrada(80, 2025, 12),
        ];
        let lidos = |numero: Chave| {
            e.iter()
                .map(|entrada| {
                    let mut ac = pdf(COMUM);
                    ac.numero = (entrada.id == ARQUIVO_TROCADO.0).then_some(numero);
                    Lido {
                        entrada,
                        ac,
                        marcas: Marcas::default(),
                    }
                })
                .collect::<Vec<_>>()
        };
        let mut avisos = Vec::new();
        let v = identificar(lidos(ARQUIVO_TROCADO.1), &listados(&e), &mut avisos);
        assert!(!v.contains_key(&k(322, 2021)));
        assert!(avisos.iter().any(|a| a.contains("o 322/2021 fica fora")));
        // O COMUM foi julgado em 2025.
        assert_eq!(v[&k(13, 2026)].ac.sessao, None);
        assert!(avisos.iter().any(|a| a.contains("em 12/02/2025; fica sem")));
        assert_eq!(v[&k(80, 2025)].ac.sessao.as_deref(), Some("12/02/2025"));
        // Quando o site corrigir o arquivo, o 322 entra.
        let v = identificar(lidos(k(322, 2021)), &listados(&e), &mut avisos);
        assert!(v.contains_key(&k(322, 2021)));
    }

    #[test]
    fn um_recurso_de_oficio_em_pdf() {
        let (h, r, c) = doc(Fonte::Pdf(COMUM.to_string()));
        assert_eq!(h.titulo, "Acórdão CRF/PB nº 80/2025");
        assert_eq!(
            h.ementa,
            "FALTA DE RECOLHIMENTO DO ICMS. OMISSAO DE SAIDAS DE MERCADORIAS TRIBUTAVEIS - LEVANTAMENTO FINANCEIRO. \
             IMPROCEDENCIA. RECURSO DE OFÍCIO. DESPROVIMENTO."
        );
        let p: Vec<&str> = r.split("\n\n").collect();
        assert_eq!(
            p[0],
            "Resultado: cobrança cancelada (auto de infração improcedente). Recurso de ofício, julgado pela Segunda \
             Câmara de Julgamento em 12/02/2025. Votação: por unanimidade."
        );
        assert!(
            p[1].starts_with("- A documentação") && p[1].ends_with("não comprova as denúncias.")
        );
        assert!(p[2].starts_with("- Contribuinte com inscrição"));
        assert_eq!(p.len(), 4);
        assert!(
            p[3].starts_with("A C O R D A M")
                && p[3].ends_with("em desfavor de [NOME OMITIDO] [CPF 1].")
        );
        // A decisão atravessa a página: a moldura não fica no meio dela.
        assert!(
            p[3].contains(
                "que julgou improcedente o Auto de Infração de Estabelecimento nº 93300008"
            )
        );
        assert_eq!(pdf(COMUM).numero, Some(k(80, 2025)));

        assert!(c.starts_with(
            "PROCESSO Nº 12345678909 - e-processo nº 2024.000012345-6\nACÓRDÃO Nº 080/2025\n"
        ));
        assert!(c.contains(
            "Recorrente: GERÊNCIA EXECUTIVA DE JULGAMENTO DE PROCESSOS FISCAIS - GEJUP\n"
        ));
        assert!(c.contains("Recorrida: o contribuinte\nRepartição Preparadora: CENTRO"));
        assert!(c.contains("Relator: CONS.º FULANO DE TAL DOS EXEMPLOS E MODELOS.\n\nFALTA DE"));
        for sai in [
            "Autuante",
            "SICRANO",
            "MARIA EXEMPLO",
            "Advogado",
            "BELTRANO",
            "P.R.E.",
            "Participaram",
            "CEP",
            "SECRETARIA DE ESTADO",
            "Conselheiro Relator",
            "Modelos\n",
            "11144477735",
        ] {
            assert!(!c.contains(sai), "ficou {sai}");
        }
        assert!(c.contains("Intimações necessárias a cargo da repartição preparadora, na\nforma"));
        assert!(c.contains("videoconferência, em 12 de fevereiro de 2025.\n\nRELATÓRIO\n"));
        assert_eq!(c.matches("FALTA DE RECOLHIMENTO DO ICMS").count(), 1);
        // A nota de rodapé depois da assinatura fica.
        assert!(c.ends_with("a declaração de inconstitucionalidade."));
    }

    #[test]
    fn um_numero_tem_uma_marca_so_no_documento_inteiro() {
        // O CPF do autuante sai com a linha dele, e não deixa buraco na conta. O último, partido pelo carimbo, só se lê
        // depois de a moldura sair, e não pode levar a marca de outro.
        let texto = COMUM
            .replace("Autuante: SICRANO DE EXEMPLO", "Autuante: SICRANO DE EXEMPLO 529.982.247-25")
            .replace("IMPROCEDENCIA.", "IMPROCEDENCIA. CNPJ 11.222.333/0001-81.")
            .replace("- Contribuinte com", "- Contribuinte de CNPJ 11.222.333/0001-81 com")
            .replace(
                "Em exame o recurso de ofício.",
                "Em exame a chave 43260111222333000181550010000012341123456780, do CNPJ 11222333000181, e os CPFs \
                 111.222.333-44 e 222.333.444-\nIDENTIFICADOR: 0A1B.2C3D.4E5F.6A7B\n55.",
            );
        let (h, r, c) = doc(Fonte::Pdf(texto));
        assert!(
            h.ementa
                .contains("IMPROCEDENCIA. CNPJ [CNPJ 1]. RECURSO DE OFÍCIO."),
            "{}",
            h.ementa
        );
        assert!(
            r.contains("- Contribuinte de CNPJ [CNPJ 1] com inscrição")
                && r.ends_with("em desfavor de [NOME OMITIDO] [CPF 1]."),
            "{r}"
        );
        assert!(
            c.contains(
                "Em exame a chave [CHAVE_NFE 1], do CNPJ [CNPJ 1], e os CPFs [CPF 2] e [CPF 3]."
            ),
            "{c}"
        );
    }

    #[test]
    fn a_moldura_que_so_algumas_paginas_tem_sai_pela_forma() {
        let pagina =
            |alto: &str, texto: &str, pe: &str| format!("{alto}\n\n{texto}\n\n{pe}\n\u{c}");
        let comum = |texto: &str| {
            pagina(
                "SECRETARIA DE ESTADO DA FAZENDA\nACÓRDÃO 080/2025 080/2025",
                texto,
                "Conselho de Recursos Fiscais - CRF - PB",
            )
        };
        let conselho = "Conselho de Recursos Fiscais";
        let texto = [
            comum("um"),
            comum("dois"),
            comum("três"),
            comum("quatro"),
            comum("cinco"),
            comum("seis"),
            pagina(
                "SECRETARIA DE ESTADO\nDA FAZENDA\nACÓRDÃO 080/2025",
                "sete",
                &format!("{conselho} – CRF/PB\nAv. Pres. Epitácio Pessoa 1457 - 3º andar - João Pessoa/PB"),
            ),
            pagina(
                "",
                "oito",
                &format!("{conselho} - CRF\nPISO E2 SHOPPING TAMBIÁ, Rua Dep. Odon Bezerra, 184 - João Pessoa/PB"),
            ),
            pagina(
                "",
                "nove",
                "R. Gama e Melo, 21, Varadouro - CEP 58010-450 - João Pessoa/PB\nPágina 9 de 10",
            ),
            // A citação e o endereço da parte ficam.
            pagina("Acórdão 255/2019", "dez", "Av. Fictícia, 1 - João Pessoa/PB"),
        ]
        .concat();
        let linhas = sem_moldura(&texto);
        let cheias: Vec<&str> = linhas
            .iter()
            .map(String::as_str)
            .filter(|l| !l.is_empty())
            .collect();
        assert_eq!(
            cheias.join("|"),
            "um|dois|três|quatro|cinco|seis|sete|oito|nove|Acórdão 255/2019|dez|Av. Fictícia, 1 - João Pessoa/PB"
        );
    }

    #[test]
    fn o_nome_que_o_carimbo_parte_em_dois_paragrafos_sai_do_resumo() {
        let (_, r, _) = doc(Fonte::Pdf(COMUM.replacen(
            "em desfavor de MARIA\n",
            "em desfavor de MARIA\n   IDENTIFICADOR: 0A1B.2C3D.4E5F.6A7B\n\n\n\n",
            1,
        )));
        assert!(r.ends_with("em desfavor de [NOME OMITIDO] [CPF 1]."), "{r}");
        // Em 4 a ementa é só a manchete.
        let (antes, teses) = COMUM.split_once("- A documentação").unwrap();
        let sem_teses = format!("{antes}{}", &teses[teses.find("Vistos").unwrap()..]);
        assert_eq!(pdf(&sem_teses).teses, Vec::<String>::new());
    }

    #[test]
    fn dois_recursos_com_voto_divergente() {
        let ac = pdf(DIVERGENTE);
        assert_eq!(
            primeira_linha(&ac),
            "Resultado: cobrança mantida em parte (auto de infração parcialmente procedente). Recursos de ofício e \
             voluntário, julgados pelo Tribunal Pleno em 28/02/2022. Votação: por maioria."
        );
        assert_eq!(ac.decisao.len(), 2);
        // O carimbo da assinatura digital também cai no meio da página.
        assert!(ac.decisao[0].contains("quanto aos valores, a decisão singular"));
        assert_eq!(
            ac.decisao[1],
            "Cancelo, por indevido, o montante de R$ 500,00."
        );
        assert_eq!(ac.numero, Some(k(510, 2022)));
        assert!(ac.cabecalho.last().unwrap().contains("Voto Divergente"));
        let texto = &ac.texto;
        assert!(texto.contains("VOTO DIVERGENTE"));
        assert!(!texto.contains("Documento assinado") && !texto.contains("IDENTIFICADOR"));
        assert!(!texto.contains("28.02.2022") && !texto.contains("Conselheira Relatora"));
    }

    #[test]
    fn o_texto_comeca_no_primeiro_relatorio_ou_voto() {
        let titulo = |t: &str| {
            pdf(&DIVERGENTE.replacen(
                "RELATÓRIO\n",
                &format!("{t}\n\n  Peço vênia para divergir.\n\n  RELATÓRIO\n"),
                1,
            ))
            .texto
        };
        // O voto vencedor vem antes do relatório do relator vencido.
        for t in [
            "RELATÓRIO DIVERGENTE",
            "RELATÓRIO VOTO DIVERGENTE",
            "RELATÓRIO (voto divergente)",
            "VOTO-DIVERGENTE",
            "VOTO VISTA",
            "V O T O",
        ] {
            let texto = titulo(t);
            assert!(texto.contains("Peço vênia") && texto.contains("Em exame os recursos."));
        }
        assert!(!titulo("RELATÓRIO DE ITENS CRUZADOS").contains("Peço vênia"));
        // Sem o título do relatório, e sem nenhum título.
        let t = COMUM.replace("RELATÓRIO", "");
        assert!(pdf(&t).texto.contains("Em exame o recurso de ofício."));
        let t = pdf(&t.replace(" VOTO\n", "\n")).texto;
        assert!(t.contains("O processo iniciou-se") && t.contains("Em exame o recurso de ofício."));
        assert!(!t.contains("BELTRANA DE EXEMPLO E SICRANA"));
    }

    #[test]
    fn o_relatorio_sem_titulo_ou_com_ele_escrito_de_outra_forma() {
        // A cópia do cabeçalho e da ementa, que vem depois da decisão, tem outras letras e outras quebras de linha.
        let (decisao, resto) = COMUM.split_at(COMUM.find("Participaram").unwrap());
        let resto = resto
            .replace(
                "SICRANA DE EXEMPLO.",
                "SICRANA DE EXEMPLO.\n\n    FULANO DE EXEMPLO\n    Assessor\n",
            )
            .replace("PROCESSO Nº 12345678909", "Processo nº 12345678909")
            .replace(
                "SAIDAS DE MERCADORIAS TRIBUTAVEIS - LEVANTAMENTO\n                        FINANCEIRO.",
                "SAIDAS DE MERCADORIAS\n                        TRIBUTAVEIS - LEVANTAMENTO FINANCEIRO.",
            )
            .replace(
                "3 de março de 2024.",
                "3 de março de 2024.\n\n            Eis o\nrelatório.",
            );
        let texto = |titulo: &str, voto: &str| {
            let resto = resto
                .replace("RELATÓRIO\n", &format!("{titulo}\n"))
                .replace(" VOTO\n", &format!(" {voto}\n"));
            pdf(&format!("{decisao}{resto}")).texto
        };
        let com_titulo = texto("RELATÓRIO", "VOTO");
        assert!(
            com_titulo.contains("de 2025.\n\nRELATÓRIO\n\nO processo iniciou-se")
                && com_titulo.contains("Eis o\nrelatório.\nVOTO\n")
        );
        assert_eq!(texto("", "VOTO"), com_titulo.replace("RELATÓRIO\n\n", ""));
        for titulo in ["RELTÓRIO", "RELATÒRIO", "1 RELATÓRIO"] {
            let esperado = com_titulo.replace("RELATÓRIO", titulo);
            assert_eq!(texto(titulo, "VOTO"), esperado);
            // Sem o título do voto, como em 6.
            assert_eq!(
                texto(titulo, "2 VOTO"),
                esperado.replace("\nVOTO\n", "\n2 VOTO\n")
            );
        }

        // A ementa do relator vencido, que vem no lugar da cópia, não é o relatório.
        let outra = COMUM.replacen("IMPROCEDENCIA.", "TESE VENCEDORA.", 1);
        assert_eq!(pdf(&outra).texto, pdf(COMUM).texto);

        // Na página de 2020 vem antes dele a assinatura do assessor, e sobra um "#".
        const TITULO: &str = "<h2>Relat&oacute;rio</h2>";
        let pagina = |titulo: &str| {
            let html = PAGINA
                .replace(
                    TITULO,
                    &format!("<p>FULANO DE EXEMPLO<br />Assessor Jur&iacute;dico</p>{titulo}"),
                )
                .replace(
                    "o recurso.</p>",
                    "o recurso.</p><p>Eis o relat&oacute;rio.</p>",
                );
            ler(&Fonte::Pagina(miolo(&html).unwrap())).unwrap().texto
        };
        let com_titulo = pagina(TITULO);
        assert!(com_titulo.contains("de 2020.\nRelatório\nInfração"));
        assert_eq!(pagina("<p>#Relat&oacute;rio</p>"), com_titulo);
        assert_eq!(pagina("<p>#</p>"), com_titulo.replace("Relatório\n", ""));
    }

    #[test]
    fn a_camara_do_cabecalho_e_a_de_quem_julgou() {
        let com = |cabecalho: &str, sessao: &str, participaram: &str| {
            pdf(&COMUM
                .replace("SEGUNDA CÂMARA DE JULGAMENTO", cabecalho)
                .replace(
                    "Segunda Câmara de Julgamento, Sessão",
                    &format!("{sessao}, Sessão"),
                )
                .replace(
                    "os membros da Segunda\nCâmara de Julgamento",
                    &format!("os membros {participaram}"),
                ))
            .orgao
            .unwrap()
        };
        const PRIMEIRA: &str = "Primeira Câmara de Julgamento";
        const SEGUNDA: &str = "Segunda Câmara de Julgamento";
        const PLENO: &str = "Tribunal Pleno";
        // O cabeçalho do modelo de outra câmara.
        assert_eq!(
            com(
                "SEGUNDA CÂMARA DE JULGAMENTO",
                PRIMEIRA,
                "da Primeira\nCâmara de Julgamento"
            ),
            PRIMEIRA
        );
        assert_eq!(
            com("PRIMEIRA CÂMARA DE JULGAMENTO", PLENO, "do Tribunal Pleno"),
            PLENO
        );
        // Só uma das duas linhas diz outra.
        assert_eq!(
            com(
                "SEGUNDA CÂMARA DE JULGAMENTO",
                PRIMEIRA,
                "da Segunda\nCâmara de Julgamento"
            ),
            SEGUNDA
        );
        // No Pleno, a decisão montada no modelo de uma câmara.
        assert_eq!(
            com(
                "TRIBUNAL PLENO",
                SEGUNDA,
                "da Segunda\nCâmara de Julgamento"
            ),
            PLENO
        );
        assert_eq!(com("TRIBUNAL PELNO", PRIMEIRA, "do Tribunal Pleno"), PLENO);
    }

    #[test]
    fn a_data_e_a_da_sessao_com_um_so_participante() {
        let ac = pdf(&COMUM
            .replace(
                "Participaram do presente julgamento os membros",
                "Participou do presente julgamento o membro",
            )
            .replace(
                "RELATÓRIO\n",
                "Citada a decisão de 3 de março de 2021.\n\n RELATÓRIO\n",
            ));
        assert_eq!(ac.sessao.as_deref(), Some("12/02/2025"));
    }

    #[test]
    fn o_recurso_que_a_decisao_e_a_manchete_dizem_vale_mais_que_o_cabecalho() {
        let voluntario = ["Recorrente: FICTÍCIA LTDA".to_string()];
        let r =
            |campos: &[String], decisao: &str, manchete: &str| recurso(campos, decisao, manchete);
        let oficio = "pelo recebimento do recurso hierárquico, por regular, e, quanto ao mérito, pelo provimento";
        assert_eq!(
            r(&voluntario, oficio, "RECURSO DE OFÍCIO PROVIDO."),
            Some(Recurso::Oficio)
        );
        assert_eq!(r(&voluntario, oficio, ""), Some(Recurso::Oficio));
        // A manchete confirma o cabeçalho.
        assert_eq!(
            r(&voluntario, oficio, "RECURSO VOLUNTÁRIO PROVIDO."),
            Some(Recurso::Voluntario)
        );
        assert_eq!(
            r(&voluntario, "conhecer e prover", "RECURSO DE OFÍCIO"),
            Some(Recurso::Voluntario)
        );
        // Sem a linha de quem recorre.
        assert_eq!(r(&[], oficio, ""), Some(Recurso::Oficio));
        for (decisao, tipo) in [
            (oficio, Some(Recurso::Oficio)),
            (
                "recebimento do recurso de ofício, por regular, e do voluntário, por tempestivo",
                Some(Recurso::OficioEVoluntario),
            ),
            (
                "recebimento dos recursos voluntário e de ofício",
                Some(Recurso::OficioEVoluntario),
            ),
            (
                "recebimento dos Embargos de Declaração",
                Some(Recurso::Embargos),
            ),
            ("recebimento do recurso de agravo", Some(Recurso::Agravo)),
            // Depois do mérito, o recurso é o que a decisão recorrida julgou.
            ("no mérito, pelo provimento do recurso voluntário", None),
        ] {
            assert_eq!(r(&[], decisao, "RECURSO VOLUNTÁRIO"), tipo, "{decisao}");
        }
    }

    #[test]
    fn embargos_sem_resultado_da_cobranca() {
        let ac = pdf(EMBARGOS);
        assert_eq!(ac.numero, Some(k(1, 2022)));
        assert_eq!(ac.resultado, Resultado::NaoDito);
        // A data é a última antes do "Participaram", e não a do julgamento anulado.
        assert_eq!(ac.sessao.as_deref(), Some("18/01/2022"));
        let (_, r, _) = doc(Fonte::Pdf(EMBARGOS.to_string()));
        let p: Vec<&str> = r.split("\n\n").collect();
        assert_eq!(
            p[0],
            "Embargos de declaração, julgados pelo Tribunal Pleno em 18/01/2022. Votação: por unanimidade."
        );
        assert!(
            p[1].starts_with("Decisão: A C O R D A M") && p[1].contains("a nulidade do julgamento")
        );
        // Com a frase, o resumo diz primeiro que são embargos.
        let mut ac = ac;
        ac.resultado = Resultado::Dito(Cobranca::Mantida);
        assert!(primeira_linha(&ac).starts_with(
            "Embargos de declaração, julgados pelo Tribunal Pleno em 18/01/2022. Resultado: cobrança mantida ("
        ));
    }

    #[test]
    fn o_agravo_nao_diz_o_resultado_da_cobranca() {
        // "manter inalterada a decisão do CENTRO…, que considerou intempestivo o recurso contra a que julgou improcedente".
        let ac = pdf(&COMUM
            .replace("RECURSO DE OFÍCIO", "RECURSO DE AGRAVO")
            .replace("Recurso de Ofício", "Recurso de Agravo"));
        assert_eq!(ac.recurso, Some(Recurso::Agravo));
        assert_eq!(ac.resultado, Resultado::NaoDito);
    }

    #[test]
    fn uma_pagina_de_2020() {
        let f = Fonte::Pagina(miolo(PAGINA).unwrap());
        let ac = ler(&f).unwrap();
        assert_eq!(
            (ac.numero, ac.sessao.as_deref()),
            (None, Some("01/06/2020"))
        );
        let (h, r, c) = doc(f);
        assert!(h.ementa.ends_with("AUTO DE INFRAÇÃO PROCEDENTE."));
        assert!(r.starts_with(
            "Resultado: cobrança mantida (auto de infração procedente). Recurso voluntário, julgado pela Primeira Câmara"
        ));
        assert!(c.starts_with(
            "PROCESSO Nº 0000032018-3\nPRIMEIRA CÂMARA DE JULGAMENTO\nRecorrente: o contribuinte\n"
        ));
        // A cópia da manchete antes do cabeçalho sai, com a linha "Relatora: ###", as assinaturas e o link `file:`.
        assert_eq!(c.matches("LIVROS PRÓPRIOS").count(), 1);
        for sai in ["###", "Conselheira", "file:", "Autuante", "Participaram"] {
            assert!(!c.contains(sai), "ficou {sai}");
        }
        assert!(c.contains(
            "em 1º de junho de 2020.\nRelatório\nInfração ICMS\nEm exame[1] o recurso.\nVoto\n"
        ));
        assert!(c.ends_with("[1] Nota de rodapé."));
    }

    #[test]
    fn sem_uma_das_marcas_o_acordao_fica_fora() {
        let e = |t: &str| ler(&Fonte::Pdf(t.to_string())).unwrap_err().to_string();
        assert!(e(" \n").contains("sem texto"));
        let sem_cabecalho = COMUM
            .replace("PROCESSO N", "Processamento")
            .replace("CÂMARA DE JULGAMENTO", "")
            .replace("Recorrente:", "");
        assert_eq!(e(&sem_cabecalho), "sem o \"PROCESSO Nº\"");
        assert!(e(&COMUM.replace("Relator: ", "")).contains("relator"));
        assert!(e(&COMUM.replace("A C O R D A M", "Decidem")).contains("A C O R D A M"));
        let sem_titulos = COMUM.replace("RELATÓRIO", "").replace(" VOTO\n", "\n");
        assert!(e(&sem_titulos.replace("Participaram", "Presentes")).contains("RELATÓRIO"));
        let sem_manchete = COMUM.replace(
            "FALTA DE RECOLHIMENTO",
            "Falta de recolhimento de um tributo",
        );
        assert!(e(&sem_manchete).contains("manchete"));
        // Em um dos acórdãos falta o "A".
        assert!(ler(&Fonte::Pdf(COMUM.replace("A C O R D A M", "C O R D A M"))).is_ok());
    }

    // ───────────── as formas trocadas ─────────────

    const PROCESSO_DO_COMUM: &str = "PROCESSO Nº 12345678909 - e-processo nº 2024.000012345-6";

    /// A [`PAGINA`] com um trecho trocado por outro.
    fn pagina_com(de: &str, para: &str) -> Fonte {
        assert!(PAGINA.contains(de), "{de}");
        Fonte::Pagina(miolo(&PAGINA.replace(de, para)).unwrap())
    }

    #[test]
    fn o_numero_do_processo_escrito_de_outra_forma() {
        for linha in [
            "PProcesso nº 1234567890-1",
            "PROCESSO: 1234567890-1",
            "PROCESSO N1234567890-1",
        ] {
            let ac = pdf(&COMUM.replacen(PROCESSO_DO_COMUM, linha, 1));
            assert_eq!(ac.cabecalho[0], linha);
            assert_eq!(ac.numero, Some(k(80, 2025)));
        }
        assert!(!PROCESSO.is_match("processo: identificação das operações promovidas"));
    }

    #[test]
    fn a_linha_do_relator_escrita_de_outra_forma() {
        let do_comum = "Relator: CONS.º FULANO DE TAL DOS EXEMPLOS E\nMODELOS.";
        for linha in [
            "Relatora CONS.ª FULANA DE TAL",
            "Relatora CONSª. FULANA DE TAL",
            "Relatores(as): CONS.ª FULANA DE TAL.",
        ] {
            let ac = pdf(&COMUM.replacen(do_comum, linha, 1));
            assert_eq!(ac.cabecalho.last().unwrap(), linha);
            assert!(ac.manchete.starts_with("FALTA DE RECOLHIMENTO"));
            assert_eq!(ac.avisos().count(), 0);
        }
        assert!(!RELATOR.is_match("Relator considerar que o caso em análise"));
        // Sem linha vazia entre o relator e a manchete.
        let ac = pdf(&COMUM.replacen("MODELOS.\n\n", "MODELOS.\n", 1));
        assert_eq!(ac.manchete, pdf(COMUM).manchete);
        assert_eq!(ac.cabecalho, pdf(COMUM).cabecalho);
    }

    #[test]
    fn a_conselheira_divergente_faz_parte_do_cabecalho() {
        let ac = ler(&pagina_com(
            "FULANA DE TAL<br />Relatora: ###",
            "FULANA DE TAL<br />Conselheira Divergente: CONS.&ordf; BELTRANA DE EXEMPLO",
        ))
        .unwrap();
        assert_eq!(
            ac.cabecalho.last().unwrap(),
            "Conselheira Divergente: CONS.ª BELTRANA DE EXEMPLO"
        );
        assert!(ac.manchete.starts_with("FALTA DE LANÇAMENTO"));
        assert!(ac.desconhecidos.is_empty());
    }

    #[test]
    fn quem_pediu_vista_faz_parte_do_cabecalho_e_fica_no_texto() {
        for (linha, fiscal) in [
            ("Voto Vista", "Autuante:"),
            ("Voto Vistas", "Fiscal Autuante:"),
            ("Vista", "FISCAIS AUTUANTES:"),
            ("Vistas", "Autuantes:"),
            ("Voto Divergente", "Fiscais Autuantes:"),
        ] {
            let linha = format!("{linha}: CONS.º BELTRANO MODELO DE EXEMPLO.");
            let ac = pdf(&COMUM
                .replace("MODELOS.\n", &format!("MODELOS.\n{linha}\n"))
                .replace("Autuante:", fiscal)
                .replace(
                    "Em exame",
                    "Pediu vista o CONS.º BELTRANO MODELO DE EXEMPLO. Lavrou o auto SICRANO DE EXEMPLO. Em exame",
                ));
            assert_eq!(ac.cabecalho.last(), Some(&linha));
            assert!(ac.desconhecidos.is_empty());
            assert!(
                ac.texto.contains(
                    "CONS.º BELTRANO MODELO DE EXEMPLO. Lavrou o auto SICRANO DE EXEMPLO."
                )
            );
        }
    }

    #[test]
    fn a_decisao_colada_no_paragrafo_de_cima_ou_num_marcador() {
        let normal = ler(&pagina_com("P.R.I.", "P.R.I.")).unwrap();
        let ac = ler(&pagina_com("A C O R D A M os", "- . A C O R D A M os")).unwrap();
        assert_eq!(ac, normal);
        let ac = ler(&pagina_com(
            "A C O R D A M os",
            "A tese repetidaA C O R D A M os",
        ))
        .unwrap();
        assert_eq!(ac.decisao, normal.decisao);
        assert_eq!(ac.resultado, Resultado::Dito(Cobranca::Mantida));
        assert!(
            ac.texto
                .contains("etc...\nA tese repetida\nA C O R D A M os membros")
        );
    }

    #[test]
    fn a_decisao_sem_o_comeco_e_a_que_vem_logo_depois_do_vistos() {
        let inicio =
            "A C O R D A M os membros da Primeira C&acirc;mara de Julgamento, &agrave; unanimidade";
        for cortada in [
            "unanimidade",
            "Fiscais, &agrave; unanimidade",
            "Recursos Fiscais, &agrave; unanimidade",
        ] {
            // O voto pode transcrever a decisão de outro acórdão.
            let html = PAGINA
                .replace(inicio, cortada)
                .replace("Em exame", "A C O R D A M a maioria. Em exame");
            let ac = ler(&Fonte::Pagina(miolo(&html).unwrap())).unwrap();
            assert!(
                ac.decisao[0].starts_with(&cortada.replace("&agrave;", "à"))
                    && ac.decisao[0].contains("unanimidade e de acordo com o VOTO"),
                "{:?}",
                ac.decisao
            );
            assert_eq!(ac.resultado, Resultado::Dito(Cobranca::Mantida));
            assert_eq!(ac.sessao.as_deref(), Some("01/06/2020"));
        }
        let e = |para: &str| ler(&pagina_com(inicio, para)).unwrap_err().to_string();
        assert!(e("Decidem").contains("A C O R D A M"));
        assert!(e("Em exame.</p><p>unanimidade").contains("A C O R D A M"));
    }

    #[test]
    fn sem_o_processo_no_texto_vale_o_da_listagem_se_o_auto_e_o_mesmo() {
        let sem_processo = |cabecalho: &str, auto_do_voto: &str| {
            let html = PAGINA
                .replace(
                    "PROCESSO N&ordm; 0000032018-3<br />PRIMEIRA C&Acirc;MARA DE JULGAMENTO<br />",
                    cabecalho,
                )
                .replace(
                    "procedente o Auto de Infra&ccedil;&atilde;o.</p>",
                    &format!(
                        "procedente o Auto de Infra&ccedil;&atilde;o n&ordm; {auto_do_voto}.</p><p>Processo n&ordm; \
                         9999992017-9, citado.</p>"
                    ),
                );
            ler(&Fonte::Pagina(miolo(&html).unwrap()))
        };
        const DA_DECISAO: &str = "93300008.09.00000003/2018-00";
        let camara = "PRIMEIRA C&Acirc;MARA DE JULGAMENTO<br />";
        let e = [entrada(80, 2020, 10)];
        let com_a_listagem = |processo: Option<&str>, ac: Acordao| {
            let mut e = e[0].clone();
            e.processo = processo.map(str::to_string);
            let mut avisos = Vec::new();
            let lidos = vec![Lido {
                entrada: &e,
                ac,
                marcas: Marcas::default(),
            }];
            let v = identificar(lidos, &listados(&[e.clone()]), &mut avisos);
            let lido = v.into_values().next().unwrap();
            (lido.ac.cabecalho, avisos)
        };
        let ac = sem_processo(camara, DA_DECISAO).unwrap();
        let (cabecalho, avisos) = com_a_listagem(Some("00000320183"), ac);
        assert_eq!(
            cabecalho[..2],
            ["PROCESSO Nº 0000032018-3", "PRIMEIRA CÂMARA DE JULGAMENTO"]
        );
        assert!(
            avisos[0].contains("fica o do título da listagem"),
            "{avisos:?}"
        );
        // O número colado no resto de outra linha: o cabeçalho começa em quem recorre.
        let colado = "t&iacute;tulo)PROCESSO N&ordm; 0000032018-3 PRIMEIRA C&Acirc;MARA<br />";
        let ac = sem_processo(colado, DA_DECISAO).unwrap();
        assert_eq!(ac.orgao, Some("Primeira Câmara de Julgamento"));
        assert_eq!(ac.cabecalho[0], "Recorrente: o contribuinte");
        // Sem o número também na listagem, ou com um que não é o de um processo.
        for processo in [None, Some("123")] {
            let ac = sem_processo(camara, DA_DECISAO).unwrap();
            let (cabecalho, avisos) = com_a_listagem(processo, ac);
            assert_eq!(cabecalho[0], "PRIMEIRA CÂMARA DE JULGAMENTO");
            assert!(avisos[0].contains("fica sem ele"), "{avisos:?}");
        }
        // A decisão de um acórdão com o voto de outro.
        let e = sem_processo(camara, "93300008.09.00000004/2018-00").unwrap_err();
        assert!(e.to_string().contains("mesmo auto de infração"), "{e}");
        // Com o número no texto, a listagem não o muda.
        let (cabecalho, avisos) = com_a_listagem(Some("00000999999"), pdf(COMUM));
        assert_eq!(cabecalho[0], PROCESSO_DO_COMUM);
        assert!(!avisos.iter().any(|a| a.contains("número do processo")));
    }

    #[test]
    fn o_artigo_so_com_o_aviso_do_site_diz_que_nao_tem_texto() {
        let aviso = "<p>EMENTA DO ACÓRDÃO PUBLICADA NO DIÁRIO OFICIAL ELETRÔNICO.<br /><br />O INTEIRO TEOR DO ACÓRDÃO \
                     DISPONIBILIZADO NA INTERNET NÃO SUBSTITUI O TEXTO OFICIAL.</p>";
        let e = |resto: &str| {
            ler(&Fonte::Pagina(format!("{aviso}{resto}")))
                .unwrap_err()
                .to_string()
        };
        assert_eq!(e(""), "sem texto e sem PDF na origem");
        let word = "sem texto e sem PDF na origem; o anexo é um arquivo do Word";
        assert_eq!(
            e("<p><a href=\"/x\">ACORDAO 1 - FICTICIA.docx</a> (DOCX, 9 kB)</p>"),
            word
        );
        assert_eq!(
            e(
                "<table><caption>Anexos:</caption><tr><td>ACORDAO 1.(FULANO).doc</td><td>9 kB</td></tr></table>"
            ),
            word
        );
        // Com um texto, ainda que curto, ou num PDF, o motivo é o que falta nele.
        assert_eq!(e("<p>Julgado em sessão.</p>"), "sem o \"PROCESSO Nº\"");
        let no_pdf = Fonte::Pdf("O INTEIRO TEOR DO ACÓRDÃO".to_string());
        assert_eq!(
            ler(&no_pdf).unwrap_err().to_string(),
            "sem o \"PROCESSO Nº\""
        );
    }

    // ───────────── o resultado ─────────────

    #[test]
    fn a_decisao_de_outro_processo_vira_aviso() {
        // A manchete diz outra coisa.
        let ac = pdf(&COMUM.replace("IMPROCEDENCIA.", "AUTO DE INFRAÇÃO PROCEDENTE."));
        assert!(matches!(&ac.resultado, Resultado::Diverge(d) if d.contains("manchete")));
        assert!(!primeira_linha(&ac).contains("Resultado"));
        assert_eq!(ac.avisos().count(), 1);
        // O voto diz outra coisa.
        let ac = pdf(&COMUM.replace(
            "que julgou improcedente o Auto de",
            "que julgou procedente o Auto de",
        ));
        assert!(
            matches!(&ac.resultado, Resultado::Diverge(d) if d.contains("o voto diz cobrança mantida ("))
        );
        assert_eq!(pdf(COMUM).avisos().count(), 0);
    }

    #[test]
    fn o_voto_sobre_outro_auto_vira_aviso_e_so_o_de_outra_empresa_cala_o_resultado() {
        let auto = "93300008.09.00000001/2024-00";
        let (antes, voto) = COMUM.split_once("RELATÓRIO").unwrap();
        // O número do outro auto vem partido no fim da linha.
        let voto = voto.replace(auto, "93300008.09.0000\n0002/2024-00");
        let com = |na_decisao: &str, no_voto: &str| {
            let antes = antes.replace(auto, &format!("{auto}, {na_decisao}"));
            let voto = voto.replace("Em exame", &format!("Em exame, {no_voto},"));
            pdf(&format!("{antes}RELATÓRIO{voto}"))
        };
        let outra = com("CCICMS nº 16.000.001-1", "CCICMS nº 16.000.002-2");
        assert_eq!(
            outra.resultado,
            Resultado::Diverge("o voto é sobre o auto de outra empresa".to_string())
        );
        assert!(!primeira_linha(&outra).contains("Resultado"));
        let avisos: Vec<String> = outra.avisos().collect();
        assert_eq!(
            avisos,
            [
                "o voto é sobre o auto de outra empresa; o resumo só repete a decisão",
                "a decisão cita o auto de infração 93300008.09.00000001/2024-00 e o voto cita \
                 93300008.09.00000002/2024-00",
            ]
        );
        // A mesma empresa, ou a decisão que não diz a inscrição: só o aviso.
        for (na_decisao, no_voto) in [
            ("CCICMS nº 16.000.001-1", "CCICMS nº 16.000.\n001-1"),
            ("já lido", "CCICMS nº 16.000.002-2"),
        ] {
            let ac = com(na_decisao, no_voto);
            assert_eq!(ac.resultado, Resultado::Dito(Cobranca::Cancelada));
            assert_eq!(ac.avisos().count(), 1, "{no_voto}");
        }
        // O mesmo auto, ainda que o voto cite outros e outra empresa.
        let ac = com(
            "CCICMS nº 16.000.001-1",
            &format!("o auto {auto}, CCICMS nº 16.000.002-2"),
        );
        assert_eq!(ac.avisos().count(), 0);
    }

    #[test]
    fn o_veredito_de_cada_forma_da_decisao() {
        use Cobranca::*;
        let v = |d: &str| veredito(d, None);
        let casos = [
            (
                "para manter a sentença que julgou procedente o Auto de Infração nº 1",
                Some(Mantida),
            ),
            (
                "mantendo inalterada a decisão que julgou nulo, por vício formal, o Auto de Infração",
                Some(Anulada),
            ),
            (
                "reformando a sentença e julgar PARCIALMENTE PROCEDENTE o Auto de Infração",
                Some(EmParte),
            ),
            (
                "mantendo a decisão para julgar parcialmente procedente o Auto Infração de Estabelecimento",
                Some(EmParte),
            ),
            (
                "para reformar a decisão que julgou improcedente o Auto de Infração nº 1, julgando procedente, em parte, o Auto de Infração",
                Some(EmParte),
            ),
            (
                "julgando parcialmente improcedente o Auto de Infração",
                Some(EmParte),
            ),
            (
                "julgar improcedente a 1ª acusação e parcialmente procedente o Auto de Infração",
                Some(EmParte),
            ),
            (
                "mantendo a procedência do Auto de Infração nº 1",
                Some(Mantida),
            ),
            (
                "para declarar a nulidade do Auto de Infração",
                Some(Anulada),
            ),
            ("para declarar, de ofício, a nulidade do julgamento", None),
            (
                "para anular o Termo de Revelia do processo relativo ao Auto de Infração",
                None,
            ),
            // A decisão recorrida só foi alterada: sem a manchete, não se sabe.
            (
                "para alterar a decisão que julgou procedente o Auto de Infração",
                None,
            ),
            // O resultado é o da decisão recorrida, que foi anulada ou de que não se diz o destino.
            (
                "pelo provimento, para declarar nula a decisão singular que julgou procedente o Auto de Infração",
                None,
            ),
            (
                "mantida a tempestividade, para anular a sentença que julgou improcedente o Auto de Infração",
                None,
            ),
            (
                "homologar a desistência do recurso contra a decisão que julgou procedente o Auto de Infração",
                None,
            ),
            (
                "modificar o Acórdão nº 1/2020, que deu provimento ao recurso e julgou nulo o Auto de Infração",
                None,
            ),
            // O resultado é o de outra coisa.
            (
                "julgar improcedente a impugnação apresentada contra o Auto de Infração",
                None,
            ),
            ("declarar nula a intimação do Auto de Infração", None),
            ("não reconhecer a nulidade do Auto de Infração", None),
            ("e não declarar nulo o Auto de Infração", None),
            (
                "conhecer do recurso contra a sentença pela qual foi julgado procedente o Auto de Infração",
                None,
            ),
            (
                "rejeitar o pedido para que seja declarado nulo o Auto de Infração",
                None,
            ),
            // Não conhecido o recurso, fica a decisão recorrida.
            (
                "pelo não conhecimento do recurso, mantendo a decisão que julgou procedente o Auto de Infração",
                Some(Mantida),
            ),
            // O que a digitação faz do "parcialmente", e o que vem entre o resultado e o auto.
            (
                "que julgou PARCIAL PROCEDENTE o Auto de Infração, para manter a sentença que julgou PARCIALMETNE PROCEDENTE o Auto de Infração",
                Some(EmParte),
            ),
            (
                "julgar nulo, por vícios formal e material, o Auto de Infração",
                Some(Anulada),
            ),
            (
                "julgando IMPROCEDENTE, de ofício, o Auto de Infração",
                Some(Cancelada),
            ),
            // Dois autos com resultados diferentes.
            (
                "julgar procedente o Auto de Infração nº 1; e julgar nulo o Auto de Infração nº 2",
                None,
            ),
        ];
        for (d, esperado) in casos {
            assert_eq!(v(d), esperado, "{d}");
        }
        assert_eq!(
            veredito(
                "para alterar a decisão que julgou procedente o Auto de Infração",
                Some(EmParte)
            ),
            Some(EmParte)
        );
        // A recorrida já tinha cancelado uma parte: o "procedente" da manchete não diz o que restou.
        assert_eq!(
            veredito(
                "para alterar a decisão que julgou parcialmente procedente o Auto de Infração",
                Some(Mantida)
            ),
            None
        );
    }

    #[test]
    fn a_votacao_que_a_decisao_diz() {
        assert_eq!(
            votacao("A C O R D A M à unanimidade"),
            Some("por unanimidade")
        );
        assert_eq!(votacao("A C O R D A M a maioria"), Some("por maioria"));
        assert_eq!(
            votacao("por maioria, com o voto de qualidade do presidente"),
            Some("com voto de qualidade do presidente")
        );
        assert_eq!(
            votacao("à unanimidade, conhecer do recurso e, por maioria, dar provimento"),
            None
        );
    }

    // ───────────── os nomes ─────────────

    /// O [`COMUM`] com outra linha no lugar da recorrida e outra frase no voto.
    fn com(parte: &str, voto: &str) -> Acordao {
        pdf(&COMUM
            .replace("Recorrida: MARIA EXEMPLO DE TAL 11144477735", parte)
            .replace("Em exame o recurso de ofício.", voto))
    }

    #[test]
    fn a_linha_da_parte_diz_o_papel() {
        let ac = com(
            "1ª Recorrida: FAZENDA PÚBLICA ESTADUAL\n2ª Recorrida: FAZENDA FICTÍCIA LTDA.\nResponsável Solidário: \
             BELTRANA DE EXEMPLO\nTerceiro: ZULMIRA MODELO DE EXEMPLO",
            "Zulmira Modelo de Exemplo pediu vista.",
        );
        let c = ac.cabecalho.join("\n");
        assert!(c.contains(
            "1ª Recorrida: a Fazenda Pública Estadual\n2ª Recorrida: o contribuinte\nResponsável Solidário: o \
             responsável solidário\nRepartição"
        ));
        let com_ponto = com("Recorrida: GERÊNCIA. EXECUTIVA DE JULGAMENTO", "Em exame.");
        assert!(
            com_ponto
                .cabecalho
                .iter()
                .any(|c| c.ends_with("GERÊNCIA. EXECUTIVA DE JULGAMENTO"))
        );
        // A linha de rótulo que a leitura não conhece sai, com aviso, e o nome dela sai do texto.
        assert!(!c.contains("ZULMIRA"));
        assert!(ac.texto.contains("[NOME OMITIDO] pediu vista."));
        assert_eq!(ac.desconhecidos, ["Terceiro"]);
        assert!(ac.avisos().any(|a| a.contains("Terceiro")));
    }

    #[test]
    fn o_orgao_da_fazenda_escrito_de_outra_forma_e_a_empresa_de_nome_parecido() {
        let linha = |valor: &str| {
            let c = com(&format!("Recorrida: {valor}"), "Em exame.").cabecalho;
            c.into_iter().find(|c| c.starts_with("Recorrida")).unwrap()
        };
        for orgao in [
            "GER. EXECUTIVA DE JULG. DE PROCESSOS FISCAIS – GEJUP",
            "GERÊNCIA DE JULGAMENTO DE PROCESSOS FISCAIS",
            "GERÊNCIA EX. DE JULGAMENTO",
            "GERÊNCIA.EXECUTIVA DE JULGAMENTO",
            "GERÊNIA EXECUTIVA DE JULGAMENTO",
            "GEREÊNCIA EXEUTIVA. DE JULGAMENTO",
            "GERÊNCIA EEXECUTIVA DE JULGAMENTO",
            "GERÊNCIA DXECUTIVA DE JULGAMENTO",
            "SECRETÁRIO EXECUTIVO DA RECEITA DA SECRETARIA DE ESTADO DA FAZENDA",
            "SECRETARIA EXECUTIVA DA FAZENDA",
            "SECRETARIA DE ESTADO DA FAZENDA - SEFAZ/PB",
            "SUBG. DA REC. DE RENDAS DA GER. REGIONAL",
            "SUBGERÊNCIA DE FISCALIZAÇÃO DE ESTABELECIMENTOS",
            "CONSELHO DE RECURSOS FISCAIS - CRF/PB",
        ] {
            assert_eq!(linha(orgao), format!("Recorrida: {orgao}"));
        }
        // A "GERÊNCIA" separada do resto, com um pedaço do nome da parte.
        assert_eq!(
            linha("GERÊNCIA EXEMPLO - ME"),
            "Recorrida: a Fazenda Pública Estadual"
        );
        for contribuinte in [
            "FAZENDA FICTÍCIA LTDA",
            "UNIDADE TÊXTIL FICTÍCIA",
            "GERFICTÍCIA AÇOS LONGOS S/A",
            "GERÔNIMO DE EXEMPLO ME",
            "GERENCIADORA FICTÍCIA EXECUTIVA LTDA",
            "CENTRO DE ENSINO FICTÍCIO",
            "CENTRO DE SERVIÇOS FICTÍCIO LTDA",
            "LAB FICTÍCIO DO ESTADO DA PARAÍBA S.A.",
            "SECRETARIA DE SAÚDE DE FICTÍCIA",
            "FICTÍCIA LTDA - GEJUP",
        ] {
            assert_eq!(
                linha(contribuinte),
                "Recorrida: o contribuinte",
                "{contribuinte}"
            );
        }
    }

    #[test]
    fn quem_recorre_diz_o_tipo_do_recurso() {
        let de = |linhas: &[&str]| {
            let linhas: Vec<String> = linhas.iter().map(|l| l.to_string()).collect();
            quem_recorre(&linhas)
        };
        for (linha, tipo) in [
            (
                "Recorrente: GER. EXECUTIVA DE JULG. - GEJUP",
                Some(Recurso::Oficio),
            ),
            (
                "Recorrente: SECRETÁRIO EXECUTIVO DA RECEITA",
                Some(Recurso::Oficio),
            ),
            (
                "Recorrente: FICTÍCIA LTDA - GEJUP",
                Some(Recurso::Voluntario),
            ),
            ("Recorrente: GERÊNCIA EXEMPLO - ME", None),
            ("Embargente: FICTÍCIA LTDA", Some(Recurso::Embargos)),
            ("Impugnante: FICTÍCIA LTDA", None),
        ] {
            assert_eq!(de(&[linha]), tipo, "{linha}");
        }
        assert_eq!(
            de(&[
                "1ªRecorente:GERÊNCIA EXECUTIVA",
                "2ª Rorrente: FICTÍCIA LTDA"
            ]),
            Some(Recurso::OficioEVoluntario)
        );
    }

    #[test]
    fn cada_parte_comeca_uma_linha_do_cabecalho() {
        let partes = |linhas: &str| {
            let c = com(linhas, "Em exame.").cabecalho;
            let ini = c.iter().position(|c| c.contains("GEJUP")).unwrap();
            let fim = c.iter().position(|c| c.starts_with("Reparti")).unwrap();
            c[ini + 1..fim].join("\n")
        };
        let gejup = "GERÊNCIA EXECUTIVA DE JULGAMENTO";
        for (linhas, lidas) in [
            (
                format!("Recorrido: ZULMIRA DE EXEMPLO - ME Recorrida {gejup}"),
                format!("Recorrido: o contribuinte\nRecorrida: {gejup}"),
            ),
            (
                format!("Recorrido: ZULMIRA DE EXEMPLO Recorrida; {gejup}"),
                format!("Recorrido: o contribuinte\nRecorrida: {gejup}"),
            ),
            (
                format!("Recorrido: ZULMIRA DE EXEMPLO 2ª.Recorrida{gejup}"),
                format!("Recorrido: o contribuinte\n2ª Recorrida: {gejup}"),
            ),
            (
                format!("1a Recorrida:: {gejup}"),
                format!("1ª Recorrida: {gejup}"),
            ),
            (
                "Embargado: Embargado: CONSELHO DE RECURSOS FISCAIS".to_string(),
                "Embargado: CONSELHO DE RECURSOS FISCAIS".to_string(),
            ),
            // O que já está certo fica como está.
            (
                format!("1º Recorrido:{gejup}\n2ªRecorrida: FICTÍCIA LTDA"),
                format!("1º Recorrido:{gejup}\n2ªRecorrida: o contribuinte"),
            ),
        ] {
            assert_eq!(partes(&linhas), lidas, "{linhas}");
        }
        // Na linha da câmara.
        let c = com("Recorrida: FICTÍCIA LTDA", "Em exame.").cabecalho;
        let junta = pdf(&COMUM.replace("JULGAMENTO\nRecorrente:", "JULGAMENTO Recorrente"));
        assert_eq!(junta.cabecalho, c);
    }

    #[test]
    fn a_impugnacao_tem_as_partes_dela_e_quem_autuou_nao_e_uma() {
        let ac = com(
            "Impugnante: ZULMIRA MODELO DE EXEMPLO\nImpugnada: SECRETARIA DE ESTADO DA FAZENDA\nSuscitante: FICTÍCIA \
             LTDA\nSuscitado: CENTRO DE ATENDIMENTO AO CIDADÃO\nNotificante: PETRUS DE EXEMPLO\nAutor: SICRANO MODELO",
            "Zulmira Modelo de Exemplo recorreu do que Petrus de Exemplo lavrou.",
        );
        assert!(ac.cabecalho.join("\n").contains(
            "Impugnante: o contribuinte\nImpugnada: SECRETARIA DE ESTADO DA FAZENDA\nSuscitante: o contribuinte\n\
             Suscitado: CENTRO DE ATENDIMENTO AO CIDADÃO\nRepartição"
        ));
        assert_eq!(ac.desconhecidos, Vec::<String>::new());
        // O nome do auditor fica no texto, como o do autuante.
        assert!(
            ac.texto
                .contains("[NOME OMITIDO] recorreu do que Petrus de Exemplo lavrou.")
        );
    }

    #[test]
    fn os_embargos_de_quem_autuou_nao_sao_do_contribuinte() {
        let ac = com(
            "1ª Embargante: PETRUS DE EXEMPLO\n2ª Embargante: ZULMIRA MODELO DE EXEMPLO\nAutuante: PETRUS DE EXEMPLO.",
            "Os embargos de PETRUS DE EXEMPLO e os de ZULMIRA MODELO DE EXEMPLO.",
        );
        assert!(
            ac.cabecalho
                .join("\n")
                .contains("1ª Embargante: o autuante\n2ª Embargante: o contribuinte\nRepartição")
        );
        assert!(
            ac.texto
                .contains("de PETRUS DE EXEMPLO e os de [NOME OMITIDO].")
        );
        for (cabecalho, papel) in [
            (
                "Embargante: Sr.º PETRUS DE EXEMPLO - (FICTÍCIA LTDA)\nAutuante: PETRUS DE EXEMPLO",
                "o autuante",
            ),
            // Sem o nome na linha do autuante, ou com ele depois do da empresa.
            ("Embargante: PETRUS - ME\nAutuante: -", "o contribuinte"),
            (
                "Embargante: FICTÍCIA LTDA PETRUS DE EXEMPLO\nAutuante: PETRUS DE EXEMPLO",
                "o contribuinte",
            ),
        ] {
            let ac = com(cabecalho, "Os embargos.");
            assert!(
                ac.cabecalho
                    .join("\n")
                    .contains(&format!("Embargante: {papel}\nRepartição"))
            );
        }
    }

    #[test]
    fn a_pessoa_sai_do_texto_e_a_empresa_fica() {
        let com = |voto: &str| com("Recorrida: FICTÍCIA CARNES E CEREAIS LTDA - ME", voto).texto;
        // "FICTÍCIA CARNES" não vira uma pessoa por causa do "E".
        let t =
            com("Em exame o recurso da FICTÍCIA CARNES E CEREAIS LTDA - ME, de placa ABC-1234.");
        assert!(
            t.contains("recurso da FICTÍCIA CARNES E CEREAIS LTDA - ME, de placa [PLACA OMITIDA].")
        );
        assert!(so_uma_empresa("FICTÍCIA S/A - EM RECUPERAÇÃO JUDICIAL"));
        assert!(!so_uma_empresa(
            "FULANO DE TAL EPP (FICTÍCIA CONFECÇÕES LTDA)"
        ));
        // A parte de outro acórdão, transcrito no voto, e o e-mail dela.
        let t = com(
            "Cito:\n\nRecorrente: ZULMIRA MODELO DE\nEXEMPLO\nRecorrida: Repartição Preparadora: CENTRO DE \
             ATENDIMENTO\n\nZulmira Modelo de Exemplo recorreu, contato zulmira@exemplo.test.",
        );
        assert!(!t.to_lowercase().contains("zulmira"), "{t}");
        assert!(t.contains("Recorrida: Repartição Preparadora: CENTRO DE ATENDIMENTO"));
        assert!(t.contains("[NOME OMITIDO] recorreu, contato [e-mail omitido]."));
    }

    #[test]
    fn o_nome_da_pessoa_escrito_com_outra_grafia_tambem_sai() {
        let parte = "Recorrida: ZULMIRO DICSON MODELO DE EXEMPLO ME";
        for nome in [
            "ZULMIRO DIXON MODELO DE EXEMPLO",
            "ZÚLMIRO DICSON\nMODELO DE EXENPLO",
            "ZULMIRO MODELO DE EXEMPLO",
            "Zulmiro Dicson de M. Exemplo",
        ] {
            // Só, ou com os outros sócios na mesma linha.
            for parte in [
                parte,
                "Recorrida: PETRUS DE TAL, ZULMIRO DICSON MODELO DE EXEMPLO",
            ] {
                let t = com(
                    parte,
                    &format!("Em desfavor da empresa {nome}, já qualificada."),
                )
                .texto;
                assert!(
                    t.contains("empresa [NOME OMITIDO], já qualificada."),
                    "{parte} {nome}: {t}"
                );
            }
        }
        // Outra pessoa, com três palavras iguais ou com uma só e as outras parecidas, e uma empresa sem o "COMÉRCIO".
        for (parte, nome) in [
            (parte, "PETRUS DICSON MODELO DE EXEMPLO"),
            (parte, "ZULEIDE DIAS MOREIRA DE EXEMPLO"),
            (parte, "MODELO DE EXEMPLO"),
            (parte, "FICTÍCIA CARNES"),
            (
                "Recorrida: FICTÍCIA MODELO CARNES COMÉRCIO",
                "FICTÍCIA MODELO CARNES",
            ),
        ] {
            let t = com(parte, &format!("O voto de {nome}, já lido.")).texto;
            assert!(
                t.contains(&format!("O voto de {nome}, já lido.")),
                "{nome}: {t}"
            );
        }
    }

    #[test]
    fn o_nome_ao_lado_de_uma_empresa_ou_com_a_nota_de_rodape_colada_tambem_sai() {
        let parte = "Recorrida: ZULMIRO DICSON MODELO DE EXEMPLO ME (FICTÍCIA CARNES LTDA)";
        let t = com(
            parte,
            "Contra ZULMIRO DIXON MODELO DE EXEMPLO3, da FICTÍCIA2 CARNES, falou o Sr. Petrus de Tal12, em maio.",
        )
        .texto;
        assert!(
            t.contains("Contra [NOME OMITIDO] 3, da FICTÍCIA2 CARNES, falou o Sr. [NOME OMITIDO] 12, em maio."),
            "{t}"
        );
    }

    #[test]
    fn quem_o_texto_apresenta_de_outra_forma_tambem_sai() {
        let com = |voto: &str| com("Recorrida: FICTÍCIA LTDA", voto).texto;
        let nome = "[NOME OMITIDO]";
        for (voto, lido) in [
            (
                "Petrus de Tal (C.F.P. nº 1) assina.",
                format!("{nome} (C.F.P. nº 1) assina."),
            ),
            (
                "PETRUS DE TAL, brasileiro, advogado, inscrito no CPF sob",
                format!("{nome}, brasileiro, advogado, inscrito no CPF sob"),
            ),
            (
                "PETRUS DE TAL, com inscrição no CPF sob",
                format!("{nome}, com inscrição no CPF sob"),
            ),
            (
                "PETRUS DE TAL, advogado inscrito na OAB, e ZULMIRA MODELO, regularmente inscrita na OAB",
                format!("{nome}, advogado inscrito na OAB, e {nome}, regularmente inscrita na OAB"),
            ),
            (
                "peça: Dra. Zulmira Modelo/OAB-PB 1",
                format!("peça: Dra. {nome}/OAB-PB 1"),
            ),
            (
                "PETRUS DE TAL, inscrito nos quadros da OAB/SP",
                format!("{nome}, inscrito nos quadros da OAB/SP"),
            ),
            (
                "declarações do contabilista da empresa, Petrus de Tal, CRC-PB 1",
                format!("declarações do contabilista da empresa, {nome}, CRC-PB 1"),
            ),
            (
                "a senhora ZULMIRA DA MODELO\nSA, CPF nº 1",
                format!("a senhora {nome}, CPF nº 1"),
            ),
            (
                "a Petrus de Tal Jr. (OAB/PB 1)",
                format!("a {nome}. (OAB/PB 1)"),
            ),
            // O empresário individual.
            (
                "à empresa PETRUS DE TAL – EPP, citada",
                format!("à empresa {nome} – EPP, citada"),
            ),
            (
                "da empresa PETRUS DE TAL ME.",
                format!("da empresa {nome} ME."),
            ),
            (
                "da PETRUS DE TAL MEEm relação",
                format!("da {nome} MEEm relação"),
            ),
            (
                "por PETRUS DE TAL ME\ne outros",
                format!("por {nome} ME\ne outros"),
            ),
            // Quem defende a empresa.
            (
                "aos patronos da empresa (Dr. Petrus de Tal, Dra. Zulmira Modelo e Dr. Beltrano Modelo, fls. 5)",
                format!("aos patronos da empresa (Dr. {nome}, Dra. {nome} e Dr. {nome}, fls. 5)"),
            ),
            (
                "a Sra. Zulmira Modelo, procuradora da autuada,",
                format!("a Sra. {nome}, procuradora da autuada,"),
            ),
            (
                "Procurador: PETRUS DE TAL (OAB/PB 1)",
                format!("Procurador: {nome} (OAB/PB 1)"),
            ),
            (
                "Procurador(a): ZULMIRA MODELO (OAB/PB 1)",
                format!("Procurador(a): {nome} (OAB/PB 1)"),
            ),
            (
                "notificação ao Bel. Dr. Petrus de Tal.",
                format!("notificação ao Bel. Dr. {nome}."),
            ),
            (
                "em nome do Bel. Petrus de Tal,",
                format!("em nome do Bel. {nome},"),
            ),
            (
                "intimação à Dra. Zulmira Modelo.",
                format!("intimação à Dra. {nome}."),
            ),
            (
                "com cópia da CNH de Petrus de Tal,",
                format!("com cópia da CNH de {nome},"),
            ),
            (
                "- Nome/Razão Social: PETRUS DE TAL",
                format!("- Nome/Razão Social: {nome}"),
            ),
        ] {
            let t = com(voto);
            assert!(t.contains(&lido), "{voto}: {t}");
        }
        // Os que ficam: quem julga e quem fala pelo Estado, a empresa e a mercadoria.
        for voto in [
            "a divergência do Dr. Petrus de Tal, já lida",
            "do parecer do Procurador do Estado, Dr. Petrus de Tal, lido",
            "a empresa FICTÍCIA CARNES LTDA - ME, citada",
            "- Nome/Razão Social: FICTÍCIA CARNES LTDA",
            "1806.90.00 BOMBOM FICTÍCIO ME 1806.90.00",
            "os patronos da empresa Fictícia Modelo pediram",
            "14:24 EFD REJEITADO\nEPP Lançamento",
        ] {
            let t = com(voto);
            assert!(t.contains(voto), "{voto}: {t}");
        }
    }

    #[test]
    fn o_empresario_individual_sai_da_tela_do_cadastro() {
        let tela =
            |t: &str| sem_empresario_da_tela(t.lines().map(str::to_string).collect()).join("\n");
        // Partido em duas linhas, em três e inteiro, e com a sociedade depois.
        let t = tela(
            "cadastral jurídica estabelecimento\nZULMIRO EMPRESÁRIO UNIDADE\n01/01/2009 --- ATIVO MATRIZ NORMAL PATOS\n\
             DE EXEMPLO ME (INDIVIDUAL) PRODUTIVA\nZULMIRA\nEMPRESÁRIO UNIDADE JOAO\n01/01/2009 01/02/2010 MODELO DE \
             ATIVO MATRIZ\n(INDIVIDUAL) PRODUTIVA PESSOA\n\nEXEMPLO\nPETRUS MODELO UNIDADE SIMPLES PATOS\n\
             01/01/2009 [CPF 1] ATIVO EMPRESÁRIO (INDIVIDUAL) MATRIZ\nFICTÍCIA CARNES UNIDADE SIMPLES PATOS\n\
             01/01/2012 --- LTDA ATIVO SOCIEDADE EMPRESÁRIA LIMITADA",
        );
        assert_eq!(
            t,
            "cadastral jurídica estabelecimento\n[NOME OMITIDO] EMPRESÁRIO UNIDADE\n01/01/2009 --- ATIVO MATRIZ NORMAL \
             PATOS\n[NOME OMITIDO] ME (INDIVIDUAL) PRODUTIVA\n[NOME OMITIDO]\nEMPRESÁRIO UNIDADE JOAO\n01/01/2009 \
             01/02/2010 [NOME OMITIDO] ATIVO MATRIZ\n(INDIVIDUAL) PRODUTIVA PESSOA\n\n[NOME OMITIDO]\n[NOME OMITIDO] \
             UNIDADE SIMPLES PATOS\n01/01/2009 [CPF 1] ATIVO EMPRESÁRIO (INDIVIDUAL) MATRIZ\nFICTÍCIA CARNES \
             UNIDADE SIMPLES PATOS\n01/01/2012 --- LTDA ATIVO SOCIEDADE EMPRESÁRIA LIMITADA"
        );
        // Na página, uma coluna por parágrafo.
        assert_eq!(
            tela("PATOS\n\nPETRUS MODELO ME\n\nATIVO\n\nEMPRESÁRIO (INDIVIDUAL)\n\nMATRIZ"),
            "PATOS\n\n[NOME OMITIDO] ME\n\nATIVO\n\nEMPRESÁRIO (INDIVIDUAL)\n\nMATRIZ"
        );
        let baixa = "PATOS\nEM PROCEDIMENTO DE BAIXA\nEMPRESÁRIO (INDIVIDUAL)";
        assert_eq!(tela(baixa), baixa);
        // A palavra fora da tela.
        let fora = "FICTÍCIA CARNES\nEMPRESÁRIO RURAL\nPATOS";
        assert_eq!(tela(fora), fora);
        // No acórdão.
        let t = com(
            "Recorrida: FICTÍCIA LTDA",
            "A tela:\n\nZULMIRO EMPRESÁRIO UNIDADE\n01/01/2009 --- ATIVO MATRIZ\nMODELO (INDIVIDUAL) PRODUTIVA",
        )
        .texto;
        assert!(!t.contains("ZULMIRO") && !t.contains("MODELO"), "{t}");
        // Na página, com o CPF ao lado do nome.
        let (_, _, c) = doc(pagina_com(
            " o recurso.",
            " o recurso.</p><p>ZULMIRO MODELO 529.982.247-25 ATIVO</p><p>EMPRES&Aacute;RIO (INDIVIDUAL)",
        ));
        assert!(
            c.contains("[NOME OMITIDO] [CPF 1] ATIVO\nEMPRESÁRIO"),
            "{c}"
        );
    }

    #[test]
    fn o_telefone_e_o_e_mail_saem_do_texto() {
        for (texto, lido) in [
            ("Tel: (83) 3333-4444.", "Tel: [telefone omitido]."),
            (
                "(83)99999-8888 e (083) 9 9999.8888",
                "[telefone omitido] e [telefone omitido]",
            ),
            ("fax: (21)\n3333-\n4444", "fax: [telefone omitido]"),
            (
                "pelo telefone nº 83 – 99999-8888.",
                "pelo telefone nº [telefone omitido].",
            ),
            (
                "fone 3333-4444, Ramal 1",
                "fone [telefone omitido], Ramal 1",
            ),
            (
                "TELEFONE PARA CONTATO: 83 99999-8888",
                "TELEFONE PARA CONTATO: [telefone omitido]",
            ),
            ("FULANA@FICTICIA-\nEXEMPLO.TEST.", "[e-mail omitido]."),
        ] {
            assert_eq!(sem_contato(texto), lido);
        }
        // As folhas, os anos, a posição da NCM e o telefone que é mercadoria.
        for fica in [
            "às fls. 2683-2684",
            "nos exercícios (2016) 2017-2018",
            "telefone celular da posição 8517-1231",
            "o telefone 85171231",
            "por telefone, em 2019, às fls. 1234-1240",
        ] {
            assert_eq!(sem_contato(fica), fica);
        }
        let t = com("Recorrida: FICTÍCIA LTDA", "Fone: (83) 3333-4444.").texto;
        assert!(t.contains("Fone: [telefone omitido]."), "{t}");
    }

    #[test]
    fn o_paragrafo_e_a_anotacao_da_linha_da_parte_nao_sao_nomes() {
        let t = com(
            "Recorrida: ZULMIRA MODELO DE EXEMPLO ME (NOVA RAZÃO SOCIAL: FICTÍCIA CARNES LTDA) (I.E. BAIXADA)",
            "Cito:\n\nRecorrida: INSTITUTO FICTÍCIO – EMENTA – TRIBUTÁRIO – OBRIGAÇÃO ACESSÓRIA – LEI Nº 1 – \
             DESCUMPRIMENTO – MULTA – DECADÊNCIA – PRAZO DO ART. 173, I, DO CTN – INTIMAÇÃO REGULAR DO \
             CONTRIBUINTE – RECURSO DESPROVIDO.\n\nA OBRIGAÇÃO ACESSÓRIA da LEI Nº 1 cabe a ZULMIRA MODELO \
             DE EXEMPLO ME (NOVA RAZÃO SOCIAL: FICTÍCIA CARNES LTDA), I.E. BAIXADA.",
        )
        .texto;
        assert!(
            t.contains("A OBRIGAÇÃO ACESSÓRIA da LEI Nº 1 cabe a [NOME OMITIDO] ME (NOVA RAZÃO SOCIAL: FICTÍCIA CARNES LTDA), I.E. BAIXADA."),
            "{t}"
        );
        let t = com(
            "Recorrida: ZULMIRA MODELO DE EXEMPLO CCICMS: 16.000.000-0",
            "Zulmira Modelo de Exemplo recorreu.",
        )
        .texto;
        assert!(t.contains("[NOME OMITIDO] recorreu."), "{t}");
        // A linha comprida do próprio cabeçalho é a de uma parte.
        let muitas = format!(
            "Recorrida: {}ZULMIRA MODELO DE EXEMPLO",
            "FICTÍCIA CARNES LTDA, ".repeat(9)
        );
        let t = com(&muitas, "Zulmira Modelo de Exemplo recorreu.").texto;
        assert!(t.contains("[NOME OMITIDO] recorreu."), "{t}");
    }

    #[test]
    fn as_vendas_a_pessoas_saem_da_tabela() {
        let venda = "Pessoa Física ZULMIRA MODELO FARELO\n02/2017 111.444.777-35 240041 04/02/2017 7.414,64 1.334,64\n(CPF) DE EXEMPLO\n\n";
        let t = com(
            "Recorrida: FICTÍCIA LTDA",
            &format!(
                "As vendas:\n\n{venda}{venda}Loja FICTÍCIA CARNES LTDA 04/02/2017 7.414,64\n\nO CPF 111.444.777-35 fica."
            ),
        )
        .texto;
        assert!(
            t.contains("As vendas:\n\n[vendas a pessoas físicas omitidas]\n\nLoja FICTÍCIA CARNES"),
            "{t}"
        );
        assert!(!t.contains("ZULMIRA") && t.contains("O CPF [CPF 1] fica."));

        // A linha que atravessa a página traz a mercadoria entre a data e o valor.
        let quebrada = "Pessoa Física 02/2017 111.444.777-35 ZULMIRA MODELO 240041 04/02/2017 FARELO 7.414,64 1.334,64\n(CPF) DE \
                        EXEMPLO\n\n";
        let t = com(
            "Recorrida: FICTÍCIA LTDA",
            &format!("As vendas:\n\n{venda}{quebrada}{venda}O total."),
        )
        .texto;
        assert!(
            t.contains("As vendas:\n\n[vendas a pessoas físicas omitidas]\n\nO total."),
            "{t}"
        );
        // Na lista de notas fiscais, sai só o nome da pessoa.
        let notas = "259 1 06/06/2020 ZULMIRA MODELO DE EXEMPLO 111.444.777-35 Autorizada R$ 987,40\n260 1 07/06/2020 FICTÍCIA \
                     CARNES LTDA Autorizada R$ 285,00";
        let t = com("Recorrida: FICTÍCIA LTDA", notas).texto;
        assert!(
            t.contains("259 1 06/06/2020 [NOME OMITIDO] [CPF 1] Autorizada R$ 987,40\n260 1 07/06/2020 FICTÍCIA CARNES LTDA"),
            "{t}"
        );
    }

    // ───────────── as súmulas ─────────────

    #[test]
    fn as_quatro_sumulas() {
        let docs: Vec<Doc> = SUMULAS.iter().map(sumula).collect();
        let titulos: Vec<&str> = docs.iter().map(|d| d.0.titulo.as_str()).collect();
        assert_eq!(titulos[2], "Súmula CRF/PB nº 3");
        assert_eq!(titulos.len(), 4);
        assert!(
            docs[2]
                .0
                .ementa
                .starts_with("DECLARAÇÃO DE INCONSTITUCIONALIDADE. A declaração")
        );
        assert!(
            docs[2]
                .2
                .contains("SÚMULA 03 – A declaração de inconstitucionalidade de lei não se inclui")
        );
        assert!(
            docs.iter()
                .all(|d| d.0.link.contains("/8676-portaria-n-00311-2019-sefaz"))
        );
    }
}
