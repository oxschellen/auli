//! acordaos — os acórdãos do CRF/AM, o Conselho de Recursos Fiscais do Amazonas, a segunda instância administrativa da AM
//! (o par do TARF do RS e do DF, do TAT de SC e do MS, do CCRF do PR, do TIT de SP, do CCMG de MG, do TATE de PE, do CCMT
//! de MT, do CERF do ES e do CONSEF da BA). Estudo e decisões D-CRFAM-1..12: `docs/ESTUDO-AM-Consultas-Acordaos.md`.
//!
//! FONTE (D-CRFAM-3) — a Consulta de Decisões do CRF: a lista, em JSON, por `POST /crf/rest/site/decisoes`, vai à rede
//! inteira em toda rodada, porque o acórdão entra nela semanas ou meses depois da sessão. O PDF é pedido uma vez, e só o
//! do acórdão que ainda não tem `.md`; o cache guarda o XHTML do `pdftotext -bbox-layout`, não o PDF.
//!
//! RECORTE (D-CRFAM-1, D-CRFAM-2) — as sessões de 2020 em diante que estão no sistema atual. Os 12 acórdãos do começo de
//! 2020 que só existem no sistema antigo ficam de fora.
//!
//! IDENTIDADE (D-CRFAM-4, D-CRFAM-5) — (órgão, número, ano) da lista ("068/2026-1ªC"), conferida com a linha "ACÓRDÃO N°:"
//! do PDF. O título é `Acórdão CRF/AM 1ª Câmara nº 68/2026`.
//!
//! DOCUMENTO (D-CRFAM-6, D-CRFAM-7) — `ementa` = a ementa do PDF; `## resumo` = o resultado, o recurso, o processo, o
//! órgão, a sessão e a votação, e a ementa, sem LLM; `## corpo` = o cabeçalho, a ementa, o relatório, o voto e a decisão,
//! sem o rodapé das páginas, a lista de quem participou e as assinaturas. O resultado é o que a decisão diz da ação fiscal
//! ou da restituição ("julgar improcedente a ação fiscal"), nunca o "provido", que fala do recurso. O `link` é o PDF
//! (D-CRFAM-11).
//!
//! LEITURA (D-CRFAM-8) — o PDF deixa um vão depois da letra C que os leitores tomam por espaço ("REC URSO"); a distância
//! entre as palavras o desfaz. Ver [`juntar_partidas`].
//!
//! IMAGEM (D-CRFAM-9) — o PDF que é imagem entra com o que a lista tem: os campos, a ementa e o resultado que ela disser.
//!
//! PARTES (D-CRFAM-10, a regra da D-TARFDF-9) — o nome não é gravado: o cabeçalho e o "Vistos" dizem "o contribuinte". O de
//! pessoa que a ementa e o corpo repetem vira "[NOME OMITIDO]", a placa, "[PLACA OMITIDA]", e o CPF e o CNPJ,
//! `[CPF 1]` e `[CNPJ 1]` (`kit::pessoais`); o de empresa no meio do texto fica, e o do relator e o dos auditores também.
//!
//! GUARDAS — param a rodada sem gravar nada: a lista com menos de [`MIN_ACORDAOS`], sem os de um ano, com uma linha repetida
//! ou cuja soma das páginas não bate com o total; mais de [`MAX_FORA`] em 100 de fora; mais de [`MAX_IMAGENS`] em 100 em
//! imagem. Fica de fora, com o motivo na saída, o PDF que não se lê, a linha da lista fora do formato e o número que está
//! em duas linhas. Depois de [`MAX_FALHAS_SEGUIDAS`] PDFs seguidos que não baixam, a rodada grava os já lidos e termina em
//! erro; o que não baixou volta na seguinte.

use std::collections::{HashMap, HashSet};
use std::io::Write;
use std::path::Path;
use std::process::{Command, Stdio};
use std::sync::LazyLock;
use std::thread::sleep;
use std::time::Duration;

use anyhow::{Context, Result, anyhow, bail};
use regex::Regex;
use serde::Deserialize;

use auli_contract::mddoc::{self, DocHeader};
use auli_scraper_kit::html::{Opcoes, html_para_texto};
use auli_scraper_kit::pessoais::{
    Marcas, NOME_OMITIDO, pessoas, pessoas_do_texto, sem_dados_pessoais,
};
use auli_scraper_kit::{build_agent, cache, clean};

const LISTA: &str = "https://sistemas.sefaz.am.gov.br/crf/rest/site/decisoes";
const PDF: &str = "https://sistemas.sefaz.am.gov.br/crf/consultas/decisao/documento/";
const DOCS_DIR: &str = "../data/am/docs/acordaos";
const CACHE: &str = "acordaos";
/// Antes de cada pedido (D-FROTA-ROBOTS).
const CORTESIA: Duration = Duration::from_secs(1);
const TENTATIVAS: u32 = 3;
/// O maior PDF medido tem 2 MB.
const LIMITE: u64 = 50 * 1024 * 1024;
/// O corte de ano (D-CRFAM-1), no filtro da sessão.
const ANO_MINIMO: u32 = 2020;
const POR_PAGINA: usize = 100;
/// Guarda contra lista truncada: 882 em 25/12/2026.
const MIN_ACORDAOS: usize = 850;
const MAX_FALHAS_SEGUIDAS: usize = 5;
/// Mais acórdãos de fora que isto, em 100 da lista: o formato mudou.
const MAX_FORA: usize = 2;
/// Mais PDFs em imagem que isto, em 100 da lista: o `pdftotext` deixou de ler o texto. Nos 178 medidos, 6 em 100.
const MAX_IMAGENS: usize = 10;
/// O PDF com menos texto que isto, além da assinatura e do rodapé, é imagem.
const MIN_TEXTO: usize = 300;

type Doc = (DocHeader, Option<String>, String);
/// (título, motivo) de cada um.
type Motivos = Vec<(String, String)>;

pub fn run(data_dir: &str, use_cache: bool) -> Result<()> {
    let agente = (!use_cache).then(|| build_agent(crate::faqs::UA, Some(Duration::from_secs(120))));
    let (itens, fora_da_lista) = lista(|inicio| pagina(agente.as_ref(), data_dir, inicio))?;
    println!("📇 Lista do CRF/AM: {} acórdãos.", itens.len());

    let dir = Path::new(DOCS_DIR);
    let novos: Vec<&Item> = itens
        .iter()
        .filter(|i| {
            !dir.join(format!("{}.md", mddoc::slug(&i.chave.titulo())))
                .exists()
        })
        .collect();
    let Leitura {
        docs,
        imagens,
        avisos,
        fora,
        falhas,
    } = ler_todos(&novos, itens.len(), fora_da_lista, |item| {
        caixas_do_pdf(agente.as_ref(), data_dir, item)
    })?;
    mostrar("⤫ ", &fora);
    mostrar("⚠️ ", &avisos);
    println!(
        "📚 {} sem .md → {} documentos ({imagens} de PDF em imagem, só com a ementa da lista), {} de fora.",
        novos.len(),
        docs.len(),
        fora.len()
    );

    std::fs::create_dir_all(dir).with_context(|| format!("criar {DOCS_DIR}"))?;
    let (criados, _) = mddoc::escrever_lote_se_ausente_com_resumo(dir, &docs)?;
    println!(
        "✅ árvore {}: {criados} novo(s), {} já existente(s) (pulados). Rode `scripts/build-packs.sh am acordaos` para \
         indexar.",
        dir.display(),
        itens.len() - novos.len()
    );
    if !falhas.is_empty() {
        mostrar("❌", &falhas);
        bail!(
            "{} PDF(s) não baixaram; a próxima rodada continua daqui",
            falhas.len()
        );
    }
    Ok(())
}

/// O que a rodada leu.
#[derive(Debug, Default)]
struct Leitura {
    docs: Vec<Doc>,
    /// Quantos dos `docs` são de PDF em imagem.
    imagens: usize,
    avisos: Motivos,
    fora: Motivos,
    falhas: Motivos,
}

/// Lê os PDFs dos acórdãos `novos`; `caixas` baixa um (ou o tira do cache). Depois de [`MAX_FALHAS_SEGUIDAS`] sem baixar em
/// sequência, devolve os já lidos. É erro ter mais de [`MAX_FORA`] em 100 dos `total` da lista de fora, contados os
/// `fora` dela, ou mais de [`MAX_IMAGENS`] em imagem.
fn ler_todos(
    novos: &[&Item],
    total: usize,
    fora: Motivos,
    caixas: impl Fn(&Item) -> Result<String>,
) -> Result<Leitura> {
    let mut l = Leitura {
        fora,
        ..Leitura::default()
    };
    let mut seguidas = 0usize;
    for item in novos {
        let titulo = item.chave.titulo();
        let xhtml = match caixas(item) {
            Ok(x) => x,
            Err(e) => {
                l.falhas.push((titulo, format!("{e:#}")));
                seguidas += 1;
                if seguidas == MAX_FALHAS_SEGUIDAS {
                    // Os mais novos vêm primeiro: parar sem gravar deixaria 5 PDFs quebrados na fonte barrarem todos.
                    eprintln!(
                        "❌ {MAX_FALHAS_SEGUIDAS} PDFs falharam em sequência: a leitura para aqui."
                    );
                    break;
                }
                continue;
            }
        };
        seguidas = 0;
        match ler(&linhas(&xhtml), item.chave) {
            Ok(None) => {
                l.imagens += 1;
                l.docs.push(documento_da_lista(item));
            }
            Ok(Some(ac)) => {
                if let Some(a) = conferir_resultado(item, &ac) {
                    l.avisos.push((titulo, a));
                }
                l.docs.push(documento(item, &ac));
            }
            Err(e) => l.fora.push((titulo, format!("{e:#}"))),
        }
    }
    if l.fora.len() * 100 > total * MAX_FORA {
        mostrar("⤫ ", &l.fora);
        bail!(
            "{} de {total} acórdãos de fora: o formato mudou? Nada foi gravado",
            l.fora.len()
        );
    }
    if l.imagens * 100 > total * MAX_IMAGENS {
        bail!(
            "{} de {total} acórdãos com o PDF em imagem: o pdftotext deixou de ler o texto? Nada foi gravado",
            l.imagens
        );
    }
    Ok(l)
}

fn mostrar(marca: &str, itens: &[(String, String)]) {
    for (titulo, motivo) in itens {
        eprintln!("{marca} {titulo}: {motivo}");
    }
}

// ───────────────────────────── rede ─────────────────────────────

/// Uma página da lista, sempre da rede (e gravada no cache) ou, no `--usecache`, do cache.
fn pagina(agente: Option<&ureq::Agent>, data_dir: &str, inicio: usize) -> Result<String> {
    let chave = format!("{LISTA}?start={inicio}");
    let Some(agente) = agente else {
        return cache::read(data_dir, CACHE, &chave)
            .ok_or_else(|| anyhow!("cache miss para {chave} (modo --usecache, sem rede)"));
    };
    let form = [
        // Sem o `draw`, a API responde 400.
        ("draw", "1".to_string()),
        ("start", inicio.to_string()),
        ("length", POR_PAGINA.to_string()),
        ("ordem", "recentes".to_string()),
        ("dtSessaoInicio", format!("{ANO_MINIMO}0101")),
    ];
    let corpo = tentar(&chave, || {
        agente
            .post(LISTA)
            .send_form(form.iter().map(|(k, v)| (*k, v.as_str())))
            .and_then(|mut r| r.body_mut().with_config().limit(LIMITE).read_to_vec())
    })?;
    let texto = String::from_utf8(corpo).context("a lista do CRF não está em UTF-8")?;
    cache::write(data_dir, CACHE, &chave, &texto);
    Ok(texto)
}

/// O XHTML do PDF de um acórdão: do cache, se já veio inteiro; senão da rede.
fn caixas_do_pdf(agente: Option<&ureq::Agent>, data_dir: &str, item: &Item) -> Result<String> {
    let url = &item.link();
    if let Some(t) = cache::read(data_dir, CACHE, url).filter(|t| inteiro(t)) {
        return Ok(t);
    }
    let Some(agente) = agente else {
        bail!("cache miss (modo --usecache, sem rede)");
    };
    let pdf = tentar(url, || {
        agente
            .get(url)
            .call()
            .and_then(|mut r| r.body_mut().with_config().limit(LIMITE).read_to_vec())
    })?;
    let xhtml = caixas(&pdf)?;
    guardar(data_dir, item, &xhtml);
    Ok(xhtml)
}

/// Põe o XHTML no cache, se ele se lê: o que não se lê é pedido de novo na rodada seguinte, que vê se a fonte o corrigiu.
fn guardar(data_dir: &str, item: &Item, xhtml: &str) {
    if ler(&linhas(xhtml), item.chave).is_ok() {
        cache::write(data_dir, CACHE, &item.link(), xhtml);
    }
}

/// O XHTML vai até o fim: a rodada interrompida no meio da gravação deixa no cache só o começo dele.
fn inteiro(xhtml: &str) -> bool {
    xhtml.trim_end().ends_with("</html>")
}

/// A cortesia antes do pedido e as tentativas. Resposta vazia conta como falha.
fn tentar(url: &str, pedir: impl Fn() -> Result<Vec<u8>, ureq::Error>) -> Result<Vec<u8>> {
    println!("Fetching: {url}");
    let mut ultimo = anyhow!("sem tentativa");
    for tentativa in 1..=TENTATIVAS {
        sleep(CORTESIA * tentativa);
        match pedir() {
            Ok(b) if !b.is_empty() => return Ok(b),
            Ok(_) => ultimo = anyhow!("resposta vazia"),
            Err(e) => ultimo = anyhow!(e),
        }
        if tentativa < TENTATIVAS {
            eprintln!("⚠️  {url}: tentativa {tentativa} falhou ({ultimo}); retentando…");
        }
    }
    Err(ultimo.context(format!("falha ao buscar {url}")))
}

/// O XHTML do `pdftotext -bbox-layout` (poppler-utils), com a posição de cada palavra. O poppler lê a entrada inteira antes
/// de escrever.
fn caixas(pdf: &[u8]) -> Result<String> {
    // O PDF cortado perto do fim passa pelo `pdftotext` sem erro, com menos texto.
    let fim = &pdf[pdf.len().saturating_sub(1024)..];
    if !pdf.starts_with(b"%PDF") || !fim.windows(5).any(|w| w == b"%%EOF") {
        bail!("o corpo não é um PDF inteiro");
    }
    let mut p = Command::new("pdftotext")
        .args(["-bbox-layout", "-enc", "UTF-8", "-", "-"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .context("pdftotext não rodou — instale o poppler-utils")?;
    p.stdin.take().unwrap().write_all(pdf)?;
    let saida = p.wait_with_output()?;
    if !saida.status.success() {
        bail!(
            "pdftotext falhou: {}",
            String::from_utf8_lossy(&saida.stderr).trim()
        );
    }
    String::from_utf8(saida.stdout).context("pdftotext devolveu texto fora de UTF-8")
}

// ───────────────────────────── a lista ─────────────────────────────

/// (ano, número, órgão) de um acórdão; o órgão é o número da câmara, e o 0 é o Pleno.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
struct Chave {
    ano: u32,
    numero: u32,
    orgao: u32,
}

impl Chave {
    /// De "068/2026-1ªC" (a lista) ou "068/2026 - 1ª CÂMARA" (o PDF).
    fn de(s: &str) -> Option<Self> {
        static NUMERO: LazyLock<Regex> = LazyLock::new(|| {
            Regex::new(r"^(\d{1,4})\s*/\s*(\d{4})\s*-\s*(?:PLENO|([1-9])\s*ª\s*C(?:ÂMARA)?)$")
                .unwrap()
        });
        let c = NUMERO.captures(s.trim())?;
        Some(Self {
            ano: c[2].parse().ok()?,
            numero: c[1].parse().ok()?,
            orgao: c.get(3).map_or(Some(0), |o| o.as_str().parse().ok())?,
        })
    }

    fn orgao(self) -> String {
        match self.orgao {
            0 => "Pleno".to_string(),
            n => format!("{n}ª Câmara"),
        }
    }

    fn titulo(self) -> String {
        format!(
            "Acórdão CRF/AM {} nº {}/{}",
            self.orgao(),
            self.numero,
            self.ano
        )
    }
}

#[derive(Deserialize)]
struct Pagina {
    #[serde(rename = "recordsTotal")]
    total: usize,
    data: Vec<serde_json::Value>,
}

/// Uma linha da lista, como a API a devolve.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Linha {
    nr_acordao: String,
    cd_verificador_acordao: String,
    cd_processo: String,
    nm_interessada: String,
    nm_tipo_recurso: String,
    nm_tipo_processo: String,
    nm_relator: String,
    dt_sessao_fmt: String,
    /// A ementa, cortada em 600 caracteres.
    trecho_html: String,
}

#[derive(Debug, Clone)]
struct Item {
    chave: Chave,
    linha: Linha,
    ementa: String,
}

impl Item {
    fn novo(linha: serde_json::Value) -> Result<Self> {
        static VERIFICADOR: LazyLock<Regex> =
            LazyLock::new(|| Regex::new(r"^[0-9A-F]+(?:\.[0-9A-F]+)+$").unwrap());
        let linha: Linha = serde_json::from_value(linha).context("linha da lista sem um campo")?;
        let chave = Chave::de(&linha.nr_acordao)
            .ok_or_else(|| anyhow!("número fora do formato na lista: {}", linha.nr_acordao))?;
        if !VERIFICADOR.is_match(&linha.cd_verificador_acordao) {
            bail!(
                "código verificador fora do formato na lista: {} ({})",
                linha.cd_verificador_acordao,
                linha.nr_acordao
            );
        }
        let ementa = clean(&html_para_texto(&linha.trecho_html, Opcoes::default()));
        Ok(Self {
            chave,
            linha,
            ementa,
        })
    }

    fn link(&self) -> String {
        format!("{PDF}{}", self.linha.cd_verificador_acordao)
    }

    fn e_restituicao(&self) -> bool {
        self.linha.nm_tipo_processo == "RESTITUIÇÃO"
    }
}

/// A lista inteira, e o que fica de fora dela, com o motivo: a linha fora do formato e o número que está em duas linhas,
/// porque ela não diz de qual dos dois PDFs ele é. `pagina` devolve o JSON da página que começa num registro.
fn lista(pagina: impl Fn(usize) -> Result<String>) -> Result<(Vec<Item>, Motivos)> {
    let mut linhas = Vec::new();
    let mut total = 1;
    while linhas.len() < total {
        let p: Pagina = serde_json::from_str(&pagina(linhas.len())?)
            .context("a lista do CRF não é o JSON esperado")?;
        if p.data.is_empty() || !linhas.is_empty() && p.total != total {
            bail!(
                "a lista do CRF diz {} acórdãos (dizia {total}) e a página do {} traz {}",
                p.total,
                linhas.len(),
                p.data.len()
            );
        }
        total = p.total;
        linhas.extend(p.data);
    }
    // Se a ordem muda entre um pedido e outro, uma linha vem em duas páginas e outra não vem em nenhuma.
    let diferentes = linhas
        .iter()
        .map(|l| l.to_string())
        .collect::<HashSet<_>>()
        .len();
    if linhas.len() != total || diferentes != total {
        bail!(
            "a lista do CRF diz {total} acórdãos e traz {} linhas, {diferentes} diferentes",
            linhas.len()
        );
    }

    let mut itens: Vec<Item> = Vec::new();
    let mut fora = Motivos::new();
    for l in linhas {
        match Item::novo(l) {
            Ok(i) => itens.push(i),
            Err(e) => fora.push(("linha da lista".to_string(), format!("{e:#}"))),
        }
    }
    let mut vezes: HashMap<Chave, usize> = HashMap::new();
    for i in &itens {
        *vezes.entry(i.chave).or_default() += 1;
    }
    itens.retain(|i| {
        let unico = vezes[&i.chave] == 1;
        if !unico {
            fora.push((
                i.chave.titulo(),
                format!("o número está em duas linhas da lista: {}", i.link()),
            ));
        }
        unico
    });
    conferir(&itens)?;
    Ok((itens, fora))
}

/// A lista tem [`MIN_ACORDAOS`] ou mais e todos os anos, de [`ANO_MINIMO`] ao mais novo.
fn conferir(itens: &[Item]) -> Result<()> {
    if itens.len() < MIN_ACORDAOS {
        bail!(
            "a lista do CRF traz {} acórdãos (< {MIN_ACORDAOS}): veio truncada?",
            itens.len()
        );
    }
    let anos: HashSet<u32> = itens.iter().map(|i| i.chave.ano).collect();
    let ultimo = anos.iter().copied().max().unwrap_or(ANO_MINIMO);
    if let Some(ano) = (ANO_MINIMO..ultimo).find(|a| !anos.contains(a)) {
        bail!("a lista do CRF não traz acórdão de {ano}");
    }
    Ok(())
}

// ───────────────────────────── o PDF ─────────────────────────────

#[derive(Debug, Clone, PartialEq)]
struct Palavra {
    x0: f64,
    x1: f64,
    texto: String,
}

/// As linhas do PDF, com uma vazia entre os parágrafos: sem a assinatura digital, que é escrita na vertical nas margens,
/// sem o rodapé das páginas e com as palavras partidas unidas.
fn linhas(xhtml: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for pagina in xhtml.split("<page ").skip(1) {
        let altura = attr(pagina, "height");
        // (topo, base, palavras) de cada linha do poppler.
        let mut pecas: Vec<(f64, f64, Vec<Palavra>)> = Vec::new();
        for l in pagina.split("<line ").skip(1) {
            let (y0, y1) = (attr(l, "yMin"), attr(l, "yMax"));
            if y1 - y0 > VERTICAL || y0 > PE * altura {
                continue;
            }
            pecas.push((y0, y1, juntar_partidas(palavras(l), y1 - y0)));
        }
        pecas.sort_by(|a, b| a.0.total_cmp(&b.0));

        // O rótulo e o valor do cabeçalho, e a chamada de nota ("[5]") acima da linha, são peças da mesma linha.
        let mut anterior: Option<(f64, f64)> = None;
        let mut linhas: Vec<(bool, Vec<Palavra>)> = Vec::new();
        for (y0, y1, ps) in pecas {
            let junto = anterior.is_some_and(|(a0, a1)| {
                a1.min(y1) - y0.max(a0) > MESMA_LINHA * (a1 - a0).min(y1 - y0)
            });
            match linhas.last_mut() {
                Some((_, l)) if junto => l.extend(ps),
                _ => {
                    let paragrafo =
                        anterior.is_some_and(|(a0, a1)| y0 - a0 > PARAGRAFO * (a1 - a0));
                    linhas.push((paragrafo, ps));
                }
            }
            anterior = Some((y0, y1));
        }
        // O parágrafo pode continuar na página seguinte.
        if out.last().is_some_and(|l| l.ends_with(['.', ':', ';'])) {
            out.push(String::new());
        }
        for (paragrafo, mut ps) in linhas {
            if paragrafo {
                out.push(String::new());
            }
            ps.sort_by(|a, b| a.x0.total_cmp(&b.x0));
            out.push(clean(&texto(&ps)));
        }
    }
    out
}

/// A linha mais alta que isto, em pontos, está na vertical: é a assinatura digital. As outras têm até 15.
const VERTICAL: f64 = 30.0;
/// Abaixo disto, da altura da página, está o rodapé, que já mudou de texto duas vezes. Nos 178 PDFs medidos, o texto vai
/// até 0,845 e o rodapé começa em 0,890.
const PE: f64 = 0.87;
/// Duas peças com mais que isto da altura em comum estão na mesma linha.
const MESMA_LINHA: f64 = 0.4;
/// A linha que começa mais que isto abaixo da anterior, em alturas dela, abre um parágrafo.
const PARAGRAFO: f64 = 1.45;

/// O número de um atributo da 1ª tag do trecho (`xMin="28.5"`); 0 se falta.
fn attr(tag: &str, nome: &str) -> f64 {
    tag.split_once(&format!("{nome}=\""))
        .and_then(|(_, resto)| resto.split('"').next()?.parse().ok())
        .unwrap_or(0.0)
}

/// As palavras de uma linha do `-bbox-layout`.
fn palavras(linha: &str) -> Vec<Palavra> {
    linha
        .split("<word ")
        .skip(1)
        .filter_map(|w| {
            let texto = w.split_once('>')?.1.split_once("</word>")?.0;
            Some(Palavra {
                x0: attr(w, "xMin"),
                x1: attr(w, "xMax"),
                texto: desescapar(texto),
            })
        })
        .collect()
}

/// As cinco entidades que o poppler escapa no XHTML.
fn desescapar(s: &str) -> String {
    s.replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&apos;", "'")
        .replace("&amp;", "&")
}

fn texto(ps: &[Palavra]) -> String {
    let ts: Vec<&str> = ps.iter().map(|p| p.texto.as_str()).collect();
    ts.join(" ")
}

/// Une as palavras que o gerador do PDF partiu depois da letra C ("REC" + "URSO", "C" + "onselho"): o vão falso é menor que
/// 0,7 do vão comum da linha (D-CRFAM-8). Na linha com menos de dois vãos para comparar, é falso o menor que um espaço, que
/// tem 1/4 da altura da linha, e o que separa um "C" sozinho de uma minúscula.
fn juntar_partidas(ps: Vec<Palavra>, altura: f64) -> Vec<Palavra> {
    let mut vaos: Vec<f64> = ps
        .windows(2)
        .filter(|w| !w[0].texto.ends_with('C'))
        .map(|w| w[1].x0 - w[0].x1)
        .collect();
    vaos.sort_by(f64::total_cmp);
    let n = vaos.len();
    let comum = (n > 1).then(|| (vaos[(n - 1) / 2] + vaos[n / 2]) / 2.0);
    let mut out: Vec<Palavra> = Vec::with_capacity(ps.len());
    for p in ps {
        if let Some(a) = out.last_mut()
            && a.texto.ends_with('C')
        {
            let vao = p.x0 - a.x1;
            let falso = match comum {
                Some(m) => vao < 0.7 * m,
                None => {
                    vao < 0.22 * altura || a.texto == "C" && p.texto.starts_with(char::is_lowercase)
                }
            };
            if falso {
                a.texto.push_str(&p.texto);
                a.x1 = p.x1;
                continue;
            }
        }
        out.push(p);
    }
    out
}

/// O que se lê de um PDF com texto.
#[derive(Debug, PartialEq)]
struct Acordao {
    /// Os campos do cabeçalho, na ordem ("ACÓRDÃO N°", "PROCESSO N°", …).
    campos: Vec<(String, String)>,
    ementa: String,
    /// Do RELATÓRIO à decisão, sem a lista de quem participou e as assinaturas.
    texto: Vec<String>,
    /// O parágrafo da decisão ("Vistos, relatados e discutidos os autos …"). Vazio no 27/2024 do Pleno, em que a fonte
    /// repetiu o voto no lugar dela.
    decisao: String,
}

/// Lê as linhas de um PDF. `None` = o PDF é imagem. Erro, com o motivo, se falta uma das marcas do acórdão ou se o número não
/// é o `esperado`.
fn ler(ls: &[String], esperado: Chave) -> Result<Option<Acordao>> {
    static CAMPO: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"^(\p{Lu}{5,12}(?: N°)?)\s*:\s*(.*)$").unwrap());
    static FIM: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"^(?:Participa\p{L}+ do julgamento|Sala de reuni[ãa]o)").unwrap()
    });
    if ls.iter().map(|l| l.chars().count()).sum::<usize>() < MIN_TEXTO {
        return Ok(None);
    }
    let marca = |nome: &str, de: usize| {
        ls[de..]
            .iter()
            .position(|l| l == nome)
            .map(|i| de + i)
            .ok_or_else(|| anyhow!("sem a linha \"{nome}\""))
    };
    let i_ementa = marca("EMENTA", 0)?;
    let i_relatorio = marca("RELATÓRIO", i_ementa)?;
    let i_acordao = ls
        .iter()
        .rposition(|l| l == "ACÓRDÃO")
        .filter(|i| *i > i_relatorio)
        .ok_or_else(|| anyhow!("sem a linha \"ACÓRDÃO\" depois do relatório: PDF cortado?"))?;
    // Sem a decisão, não há a lista de quem participou, e as assinaturas vêm depois do voto.
    let fim = ls[i_acordao..]
        .iter()
        .position(|l| FIM.is_match(l))
        .or_else(|| {
            let voto = ls[i_acordao..].iter().rposition(|l| l == "É o voto.")?;
            Some(voto + 1)
        })
        .map(|i| i_acordao + i)
        .ok_or_else(|| anyhow!("sem a lista de quem participou do julgamento"))?;

    let mut campos: Vec<(String, String)> = Vec::new();
    for l in ls[..i_ementa].iter().filter(|l| !l.is_empty()) {
        if let Some(c) = CAMPO.captures(l) {
            campos.push((c[1].to_string(), c[2].to_string()));
        } else if let Some((_, v)) = campos.last_mut() {
            // O valor que continua na linha seguinte; antes do 1º campo está o timbre.
            v.push(' ');
            v.push_str(l);
        }
    }
    let numero = campos
        .iter()
        .find(|(r, _)| r == "ACÓRDÃO N°")
        .map(|(_, v)| v.as_str())
        .ok_or_else(|| anyhow!("sem o campo \"ACÓRDÃO N°\""))?;
    if Chave::de(numero) != Some(esperado) {
        bail!("o PDF é do acórdão {numero}");
    }
    let ementa = junto(&ls[i_ementa + 1..i_relatorio]);
    if ementa.is_empty() {
        bail!("a ementa está vazia");
    }
    let decisao = junto(&ls[i_acordao + 1..fim]);
    Ok(Some(Acordao {
        campos,
        ementa,
        texto: ls[i_relatorio..fim].to_vec(),
        decisao: if decisao.contains("acordam os membros") {
            decisao
        } else {
            String::new()
        },
    }))
}

/// As linhas num parágrafo só.
fn junto(ls: &[String]) -> String {
    clean(&ls.join(" "))
}

// ───────────────────────────── um documento por acórdão ─────────────────────────────

/// O documento do acórdão com texto (D-CRFAM-7).
fn documento(item: &Item, ac: &Acordao) -> Doc {
    // A ementa da lista, quando é a mesma, não tem as palavras partidas que restam na do PDF.
    let sem_espacos = |s: &str| s.split_whitespace().collect::<String>();
    let ementa = if sem_espacos(&item.ementa) == sem_espacos(&ac.ementa) {
        &item.ementa
    } else {
        &ac.ementa
    };
    let mut corpo: Vec<String> = ac.campos.iter().map(|(r, v)| format!("{r}: {v}")).collect();
    corpo.push(format!("EMENTA: {ementa}"));
    corpo.push(String::new());
    corpo.extend(ac.texto.iter().cloned());
    let da_ementa = resultado_da_ementa(ementa, item.e_restituicao());
    let resultado = if ac.decisao.is_empty() {
        da_ementa.map(|r| format!("Resultado: {r}."))
    } else {
        Some(
            // Quando a ementa diz outro resultado, uma das duas errou a palavra (no 27/2024 da 1ª Câmara, a decisão).
            match resultado_da_decisao(&ac.decisao, item.e_restituicao())
                .filter(|d| da_ementa.is_none_or(|e| tipo(&e) == tipo(d)))
            {
                Some(r) => format!("Resultado: {r}."),
                None => format!("Decisão: {}.", palavras_da_decisao(&ac.decisao)),
            },
        )
    };
    let votos = votacao(&ac.decisao).or_else(|| votacao(ementa));
    montar(item, ementa, resultado, votos, corpo)
}

/// O documento do acórdão cujo PDF é imagem (D-CRFAM-9): os campos e a ementa da lista.
fn documento_da_lista(item: &Item) -> Doc {
    let l = &item.linha;
    let mut corpo: Vec<String> = [
        ("ACÓRDÃO N°", &l.nr_acordao),
        ("RECURSO", &l.nm_tipo_recurso),
        ("PROCESSO N°", &l.cd_processo),
        ("INTERESSADA", &l.nm_interessada),
        ("RELATOR", &l.nm_relator),
        ("EMENTA", &item.ementa),
    ]
    .iter()
    .map(|(r, v)| format!("{r}: {v}"))
    .collect();
    corpo.push(String::new());
    corpo.push(format!(
        "O inteiro teor deste acórdão é uma imagem, sem texto, e está só no PDF do link.{}",
        if item.ementa.ends_with("...") {
            " A ementa acima está incompleta: a lista do CRF só traz o começo dela."
        } else {
            ""
        }
    ));
    let resultado =
        resultado_da_ementa(&item.ementa, item.e_restituicao()).map(|r| format!("Resultado: {r}."));
    montar(item, &item.ementa, resultado, votacao(&item.ementa), corpo)
}

const CONTRIBUINTE: &str = "o contribuinte";

/// O valor de uma linha das partes sem os nomes ("AUDITORIA TRIBUTÁRIA / o contribuinte"). O nome que não é o da
/// interessada nem o de um órgão conhecido sai sem que se diga de quem é.
fn papeis(valor: &str, interessada: &str) -> String {
    static ORGAO: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"^(?:AUDITORIA (?:TRIBUT|P[ÚU]BLICA)|FAZENDA P[ÚU]BLICA|PRODACE\b|SEFAZ\b|REPRESENTA[ÇC][ÃA]O FISCAL|PROCURADORIA|PGE\b)")
            .unwrap()
    });
    let primeira = |s: &str| s.split_whitespace().next().map(str::to_uppercase);
    let mut papeis: Vec<&str> = valor
        .split(" / ")
        .map(|p| match p.trim() {
            p if ORGAO.is_match(p) => p,
            p if primeira(p) == primeira(interessada) => CONTRIBUINTE,
            _ => NOME_OMITIDO,
        })
        .collect();
    papeis.dedup();
    papeis.join(" / ")
}

/// O corpo com o papel no lugar do nome nas linhas das partes, do acórdão e dos que o voto transcreve, e na abertura da
/// decisão ("em que é interessada a empresa FULANA LTDA, acordam os membros").
fn sem_as_partes(corpo: &str, interessada: &str) -> String {
    static LINHA: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"(?im)^(RECORRENTE|RECORRIDA|INTERESSAD[AO])\s*:[ \t]*(\S.*)$").unwrap()
    });
    static VISTOS: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"(?s)(\sem\s+que\s+(?:é|são)\s+)interessad[oa]s?\s.{1,300}?(\s*,\s*acordam\s+os\s+membros)")
            .unwrap()
    });
    let corpo = LINHA.replace_all(corpo, |c: &regex::Captures| {
        format!("{}: {}", &c[1], papeis(&c[2], interessada))
    });
    VISTOS
        .replace_all(&corpo, format!("${{1}}interessado {CONTRIBUINTE}${{2}}"))
        .into_owned()
}

/// As pessoas que o texto apresenta de um jeito que o kit não lê: "o espólio de Fulano de Tal", "a cedente, Fulana de Tal".
/// Num ITCMD, são a família do contribuinte.
fn apresentadas(corpo: &str) -> Vec<Regex> {
    static QUEM: LazyLock<Regex> = LazyLock::new(|| {
        let nome =
            r"(\p{Lu}[\p{L}'’]+(?:\s+(?:(?:d[aeo]s?|e)\s+)?(?:\p{Lu}\.\s?)*\p{Lu}[\p{L}'’]+)+)";
        Regex::new(&format!(
            r"\b(?:[Ee]sp[óo]lio de|falecimento de|cedente,|vi[úu]va|herdeir[oa]|doadores,|procuradora? de|representad[oa] por|representante|minorit[áa]ri[oa]|REQUERENTE:)\s+{nome}|{nome}\s+\((?:herdeir|vi[úu]v)"
        ))
        .unwrap()
    });
    pessoas(
        QUEM.captures_iter(corpo)
            .filter_map(|c| c.get(1).or(c.get(2)))
            .map(|m| m.as_str()),
    )
}

/// O resumo é a linha do resultado e do julgamento, e a ementa. É aqui que os nomes, as placas, os CPFs e os CNPJs saem de tudo.
fn montar(
    item: &Item,
    ementa: &str,
    resultado: Option<String>,
    votos: Option<&str>,
    corpo: Vec<String>,
) -> Doc {
    // O kit toma por pessoa o começo de "FICTÍCIA EXEMPLO E EMPREENDIMENTOS LTDA".
    static EMPRESA: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"(?i)\b(?:ltda|s\s?[/.]?\s?a|eireli)\b\.?(?:\s*-?\s*(?:me|epp))?$").unwrap()
    });
    static PLACA: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"(?i)(\bplacas?\s+[a-z]{3})\s*[-–]\s*(\d[a-z\d]\d{2}\b)").unwrap()
    });
    // Nos acórdãos do STF que o voto transcreve.
    static ADVOGADO: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"ADV\.\s?\(A/S\)\s*:\s*(.+)").unwrap());
    let interessada = item.linha.nm_interessada.trim();
    let corpo = sem_as_partes(&corpo.join("\n"), interessada);
    let mut nomes = if EMPRESA.is_match(interessada) {
        Vec::new()
    } else {
        pessoas([interessada])
    };
    nomes.extend(pessoas(
        ADVOGADO
            .captures_iter(&corpo)
            .filter_map(|c| c.get(1))
            .map(|m| m.as_str()),
    ));
    // Quem o corpo apresenta sai também da ementa.
    nomes.extend(pessoas_do_texto(&corpo));
    nomes.extend(apresentadas(&corpo));
    let limpo = |t: &str| {
        // O kit não lê a placa com o travessão entre espaços ("placa ABC – 1234").
        let t = PLACA.replace_all(t, "$1-$2");
        sem_dados_pessoais(&t, &nomes)
    };
    let ementa = limpo(ementa);
    let mut linha: Vec<String> = resultado.map(|r| limpo(&r)).into_iter().collect();
    linha.push(julgado(item));
    linha.extend(votos.map(|v| format!("Votação: {v}.")));
    let mut resumo = format!("{}\n\n{ementa}", linha.join(" "));
    let mut corpo = limpo(&corpo);
    let mut h = mddoc::cabecalho_jurisprudencia(&item.chave.titulo(), &ementa, &item.link());
    Marcas::default().fechar(&mut [&mut h.ementa, &mut resumo, &mut corpo]);
    (h, Some(resumo), corpo)
}

/// "Recurso de ofício em auto de infração, julgado pela 1ª Câmara em 05/10/2026."
fn julgado(item: &Item) -> String {
    let (recurso, julgado) = match item.linha.nm_tipo_recurso.as_str() {
        "VOLUNTÁRIO" => ("Recurso voluntário".to_string(), "julgado"),
        "DE OFÍCIO" => ("Recurso de ofício".to_string(), "julgado"),
        "VOLUNTÁRIO / DE OFÍCIO" => ("Recursos voluntário e de ofício".to_string(), "julgados"),
        "REVISTA" => ("Recurso de revista".to_string(), "julgado"),
        "REVISÃO DE OFÍCIO" => ("Revisão de ofício".to_string(), "julgada"),
        "EXTRAORDINÁRIO" => ("Recurso extraordinário".to_string(), "julgado"),
        outro => (format!("Recurso {}", outro.to_lowercase()), "julgado"),
    };
    let processo = match item.linha.nm_tipo_processo.as_str() {
        "AÇÃO FISCAL" => "auto de infração".to_string(),
        "RESTITUIÇÃO" => "pedido de restituição".to_string(),
        outro => outro.to_lowercase(),
    };
    format!(
        "{recurso} em {processo}, {julgado} {} {} em {}.",
        if item.chave.orgao == 0 {
            "pelo"
        } else {
            "pela"
        },
        item.chave.orgao(),
        item.linha.dt_sessao_fmt
    )
}

/// O que a decisão diz da ação fiscal ou da restituição (D-CRFAM-6). `None` quando ela não o diz, ou quando o diz de um
/// jeito que não dá para traduzir: vale o que está nela, palavra por palavra.
fn resultado_da_decisao(decisao: &str, restituicao: bool) -> Option<String> {
    // Só o verbo dela: "a decisão que julgou procedente" é a de que se recorreu.
    static JULGAR: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"\bjulga(?:r|ndo)\s+(.*)").unwrap());
    static OBJETO: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"(?i)ação fiscal|\bainf\b|auto de infração|(restitui)").unwrap()
    });
    let d = da_praxe(decisao).to_lowercase();
    let d = &d[..d.find("nos termos do voto").unwrap_or(d.len())];
    if let Some(todo) = nao_conhecido(d) {
        return todo.then(|| "recurso não conhecido".to_string());
    }
    let dito = JULGAR.captures(d)?.get(1)?.as_str();
    if OBJETO.captures(dito)?.get(1).is_some() != restituicao {
        return None;
    }
    desfecho(dito, restituicao)
}

/// O que a ementa diz: o item do recurso ("5- RECURSO DE OFÍCIO CONHECIDO E IMPROVIDO.") e, depois dele, o do resultado
/// ("6- IMPROCEDENTE.").
fn resultado_da_ementa(ementa: &str, restituicao: bool) -> Option<String> {
    static ITEM: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\s\d{1,2}\s*[-–.]\s*").unwrap());
    static DITO: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"^(?:ainf?\s+)?(?:parcialmente|procedente|improcedente|nul[oa]|nulidade)\b")
            .unwrap()
    });
    let ementa = ementa.to_lowercase();
    let itens: Vec<&str> = ITEM.split(&ementa).collect();
    let recurso = itens.iter().rposition(|i| i.contains("conhec"))?;
    if let Some(todo) = nao_conhecido(itens[recurso]) {
        return todo.then(|| "recurso não conhecido".to_string());
    }
    let dito = itens[recurso..].iter().find(|i| DITO.is_match(i))?;
    desfecho(dito, restituicao)
}

/// Se o texto diz que o recurso não foi conhecido: `Some(false)` quando conhece de um e não de outro.
fn nao_conhecido(texto: &str) -> Option<bool> {
    let nao = texto.matches("não conhec").count();
    (nao > 0).then(|| nao == texto.matches("conhec").count())
}

/// A oração do resultado: até a vírgula ou o que descreve o processo.
fn oracao(dito: &str) -> &str {
    let fim = dito.find([',', ';', '.']).unwrap_or(dito.len());
    &dito[..dito.find(" que deu origem").map_or(fim, |i| i.min(fim))]
}

/// "improcedente a ação fiscal que deu origem …" → "cobrança cancelada (ação fiscal improcedente)". `None` se o texto diz
/// dois resultados ou fala de outra coisa: do recurso, de uma preliminar, da multa, da decisão anterior.
fn desfecho(dito: &str, restituicao: bool) -> Option<String> {
    static DITO: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(
            r"\b(parcialmente\s+(?:im)?procedente|(?:im)?procedente,?\s+em\s+parte|(?:im)?proced(?:ente|ência)|nul[oa]|nulidade)\b",
        )
        .unwrap()
    });
    static OUTRA_COISA: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(
            r"\b(?:não|preliminar|alega|argui|rejei|afast|recurso|impugna|defesa|embargos|multa|pena|ite(?:m|ns)\b|exigência)",
        )
        .unwrap()
    });
    // "nulo o acórdão", "pela nulidade da decisão proferida …", "nulo / refaz decisão auditoria tributária".
    static ANTERIOR: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"\bnul(?:[oa]|idade)\b[^,.]*?\b(?:decisão|acórdão|julgamento)\b").unwrap()
    });
    static SEM_REFAZER: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"\bsem\b[^,.]*\brefaz").unwrap());
    static NAO_REFAZ: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"\b(?:não|nem|veda|impossib|invi[áa]|imped|incab|prejudica)").unwrap()
    });
    if OUTRA_COISA.is_match(oracao(dito)) {
        return None;
    }
    let quais: HashSet<usize> = DITO
        .captures_iter(dito)
        .map(|c| match &c[1] {
            d if d.starts_with("nul") => 3,
            "improcedente" | "improcedência" => 2,
            "procedente" | "procedência" => 0,
            _ => 1,
        })
        .collect();
    let [qual] = quais.into_iter().collect::<Vec<_>>()[..] else {
        return None;
    };
    let em_parte = dito.contains("em parte") || dito.contains("parcial");
    if qual != 1 && em_parte || qual == 3 && (restituicao || ANTERIOR.is_match(dito)) {
        return None;
    }
    if restituicao {
        return Some(
            [
                "restituição concedida (pedido procedente)",
                "restituição concedida em parte (pedido parcialmente procedente)",
                "restituição negada (pedido improcedente)",
            ][qual]
                .to_string(),
        );
    }
    // "Sem prejuízo do refazimento" quer dizer que o Fisco pode refazer.
    let refazimento = if !dito.contains("refaz") {
        ""
    } else if dito.contains("sem prejuízo") {
        ", com refazimento"
    } else if SEM_REFAZER.is_match(dito) {
        ", sem refazimento"
    } else if NAO_REFAZ.is_match(dito) {
        ""
    } else {
        ", com refazimento"
    };
    Some(match qual {
        0 => "cobrança mantida (ação fiscal procedente)".to_string(),
        1 => "cobrança mantida em parte (ação fiscal parcialmente procedente)".to_string(),
        2 => "cobrança cancelada (ação fiscal improcedente)".to_string(),
        _ => format!("cobrança anulada{refazimento} (ação fiscal nula)"),
    })
}

/// O que vem depois de "acordam os membros": antes estão o processo e o nome da parte.
fn da_praxe(decisao: &str) -> &str {
    decisao
        .split_once("acordam os membros")
        .map_or(decisao, |(_, d)| d)
}

/// As palavras da decisão, sem a praxe: de "conhecer o recurso …" a "nos termos do voto".
fn palavras_da_decisao(decisao: &str) -> &str {
    let d = da_praxe(decisao);
    let d = d.find(", em ").map_or(d, |i| &d[i + 5..]);
    d[..d.find("nos termos do voto").unwrap_or(d.len())].trim_end_matches([',', '.', ' '])
}

/// A votação da decisão ("por unanimidade") ou da ementa ("DECISÃO UNÂNIME", "DECISÃO POR MAIORIA DOS VOTOS"). `None` quando
/// há uma para a preliminar e outra para o mérito.
fn votacao(texto: &str) -> Option<&'static str> {
    let t = da_praxe(texto).to_lowercase();
    let unanime = t.contains("por unanimidade") || t.contains("decisão unânime");
    match (t.contains("por maioria"), unanime) {
        (true, false) => Some("por maioria"),
        (false, true) => Some("por unanimidade"),
        _ => None,
    }
}

/// O aviso para conferir a olho: o PDF não traz a decisão, ela não se traduz, ou ela e a ementa dizem resultados diferentes.
fn conferir_resultado(item: &Item, ac: &Acordao) -> Option<String> {
    let da_ementa = resultado_da_ementa(&ac.ementa, item.e_restituicao());
    if ac.decisao.is_empty() {
        return Some(format!(
            "o PDF não traz a decisão; o resultado saiu da ementa: {}",
            da_ementa.as_deref().unwrap_or("nenhum")
        ));
    }
    let Some(d) = resultado_da_decisao(&ac.decisao, item.e_restituicao()) else {
        return Some("o resultado não se traduz; ficam as palavras da decisão".to_string());
    };
    let e = da_ementa?;
    (tipo(&d) != tipo(&e))
        .then(|| format!("a decisão diz \"{d}\" e a ementa, \"{e}\"; ficam as palavras da decisão"))
}

/// O resultado sem o detalhe: "cobrança anulada, sem refazimento (ação fiscal nula)" → "cobrança anulada".
fn tipo(resultado: &str) -> &str {
    resultado
        .split([',', '('])
        .next()
        .unwrap_or_default()
        .trim()
}

#[cfg(test)]
mod tests {
    use super::*;

    // O XHTML real de dois PDFs (`pdftotext -bbox-layout`), sem o miolo do relatório e do voto, com os nomes das partes e
    // dos conselheiros, os números dos autos e o CPF trocados por fictícios. As posições das palavras são as do PDF.
    const DE_OFICIO: &str = include_str!("../tests/fixtures/am-crf-0039-2022.xhtml");
    const PARTIDAS: &str = include_str!("../tests/fixtures/am-crf-0049-2020.xhtml");

    const EMENTA: &str = "1- ICMS. 2- AÇÃO FISCAL. 3- FALTA DE RECOLHIMENTO DE ICMS COM SUBSTITUIÇÃO TRIBUTÁRIA - \
                          DOCUMENTO FISCAL INIDÔNEO (INTUITO DE FRAUDE). 4- COMPROVADO NOS AUTOS QUE O DIREITO À \
                          CONSTITUIÇÃO DO CRÉDITO TRIBUTÁRIO JÁ HAVIA SIDO ATINGIDO PELA DECADÊNCIA. 5- RECURSO DE OFÍCIO \
                          CONHECIDO E IMPROVIDO. 6- IMPROCEDENTE. 7- DECISÃO UNÂNIME.";

    /// A linha da lista de um acórdão, com os nomes dos campos da API.
    fn linha(numero: &str, ementa: &str) -> String {
        serde_json::json!({
            "idJulgamento": 1,
            "nrAcordao": numero,
            "cdVerificadorAcordao": "0A1B.2C3D.4E5F.6071",
            "cdProcesso": "01.01.014101.012345/2019-00",
            "nmInteressada": "EMPRESA FICTICIA DE TRANSPORTES E CARGAS LTDA",
            "nmGrupoDeliberativo": "1ª CÂMARA",
            "nmTipoRecurso": "DE OFÍCIO",
            "nmTipoProcesso": "AÇÃO FISCAL",
            "nmRelator": "FULANO BELTRANO DE TAL",
            "dtSessaoFmt": "06/06/2022",
            "trechoHtml": ementa,
            "trechoDaEmenta": null,
        })
        .to_string()
    }

    fn item(numero: &str, ementa: &str) -> Item {
        Item::novo(serde_json::from_str(&linha(numero, ementa)).unwrap()).unwrap()
    }

    fn pagina_de(total: usize, linhas: &[String]) -> String {
        format!(
            "{{\"draw\":1,\"recordsTotal\":{total},\"recordsFiltered\":{total},\"data\":[{}]}}",
            linhas.join(",")
        )
    }

    /// O acórdão de número `i` de uma lista de 2020 a 2026.
    fn numero(i: usize) -> String {
        format!("{:03}/{}-1ªC", i / 7 + 1, 2020 + i % 7)
    }

    /// A página que começa em `inicio` de uma lista de `total`, com os números de [`numero`].
    fn pagina_boa(total: usize, inicio: usize) -> String {
        let fim = (inicio + POR_PAGINA).min(total);
        let ls: Vec<String> = (inicio..fim)
            .map(|i| linha(&numero(i), "1- ICMS."))
            .collect();
        pagina_de(total, &ls)
    }

    /// (cabeçalho, resumo, corpo) do documento de um PDF.
    fn doc(item: &Item, xhtml: &str) -> (DocHeader, String, String) {
        let ac = ler(&linhas(xhtml), item.chave).unwrap().unwrap();
        let (h, r, c) = documento(item, &ac);
        (h, r.unwrap(), c)
    }

    fn erro<T>(r: Result<T>) -> String {
        format!("{:#}", r.err().expect("devia falhar"))
    }

    // ───────────── a lista ─────────────

    #[test]
    fn o_numero_da_lista_e_o_do_pdf_sao_a_mesma_chave() {
        let c = |s: &str| Chave::de(s).map(|c| (c.ano, c.numero, c.orgao));
        assert_eq!(c("068/2026-1ªC"), Some((2026, 68, 1)));
        assert_eq!(c("068/2026 - 1ª CÂMARA"), Some((2026, 68, 1)));
        assert_eq!(c("013/2026-3ªC"), Some((2026, 13, 3)));
        assert_eq!(c("005/2021-PLENO"), Some((2021, 5, 0)));
        assert_eq!(c("004/2021 - PLENO"), Some((2021, 4, 0)));
        assert_eq!(c("068/2026"), None);
        assert_eq!(c("068/26-1ªC"), None);
    }

    #[test]
    fn o_titulo_traz_o_orgao_e_o_numero_sem_zeros() {
        let t = |s: &str| Chave::de(s).unwrap().titulo();
        assert_eq!(t("068/2026-1ªC"), "Acórdão CRF/AM 1ª Câmara nº 68/2026");
        assert_eq!(t("005/2021-PLENO"), "Acórdão CRF/AM Pleno nº 5/2021");
    }

    #[test]
    fn a_lista_inteira_vem_em_paginas() {
        let (itens, fora) = lista(|i| Ok(pagina_boa(882, i))).unwrap();
        assert_eq!(fora, []);
        assert_eq!(itens.len(), 882);
        assert_eq!(
            itens[0].link(),
            "https://sistemas.sefaz.am.gov.br/crf/consultas/decisao/documento/0A1B.2C3D.4E5F.6071"
        );
    }

    #[test]
    fn a_lista_que_nao_fecha_para_a_rodada() {
        // A página vazia antes do fim.
        let e = erro(lista(|i| {
            Ok(if i < 800 {
                pagina_boa(882, i)
            } else {
                pagina_de(882, &[])
            })
        }));
        assert!(e.contains("a página do 800 traz 0"), "{e}");
        // O total que muda no meio.
        let e = erro(lista(|i| Ok(pagina_boa(882 + i / 500, i))));
        assert!(e.contains("diz 883 acórdãos (dizia 882)"), "{e}");
        // O mesmo acórdão em duas páginas.
        let e = erro(lista(|i| {
            Ok(pagina_boa(882, i).replace(&numero(800), &numero(0)))
        }));
        assert!(e.contains("traz 882 linhas, 881 diferentes"), "{e}");
        // Truncada, e sem um ano.
        let e = erro(lista(|i| Ok(pagina_boa(MIN_ACORDAOS - 1, i))));
        assert!(e.contains("veio truncada"), "{e}");
        let e = erro(lista(|i| {
            Ok(pagina_boa(882, i).replace("/2023-1ªC", "/2024-2ªC"))
        }));
        assert!(e.contains("não traz acórdão de 2023"), "{e}");
        assert!(lista(|i| Ok(pagina_boa(MIN_ACORDAOS, i))).is_ok());
        // A API responde 200 com uma página de erro.
        assert!(erro(lista(|_| Ok("<html>".to_string()))).contains("JSON esperado"));
    }

    #[test]
    fn a_linha_torta_e_o_numero_repetido_ficam_de_fora_sem_parar_a_rodada() {
        let com = |de: String, para: &str| {
            let (itens, fora) = lista(|i| Ok(pagina_boa(882, i).replace(&de, para))).unwrap();
            assert_eq!(itens.len() + fora.len(), 882);
            fora
        };
        // O número sem o "ª", e um campo que veio nulo.
        let fora = com(numero(3), "001/2023-1C");
        assert!(
            fora.len() == 1 && fora[0].1.contains("001/2023-1C"),
            "{fora:?}"
        );
        let n = format!("\"{}\"", numero(3));
        let fora = com(n.clone(), &format!("{n},\"nmRelator\":null"));
        assert!(
            fora.len() == 1 && fora[0].1.contains("sem um campo"),
            "{fora:?}"
        );
        // O mesmo número em dois PDFs: a lista não diz qual está errado.
        let repetido = format!("\"{}\",\"outroPdf\":true", numero(1));
        let n = format!("\"{}\"", numero(8));
        let (itens, fora) = lista(|i| Ok(pagina_boa(882, i).replace(&n, &repetido))).unwrap();
        assert_eq!((itens.len(), fora.len()), (880, 2));
        assert!(fora[0].1.contains("duas linhas"), "{fora:?}");
    }

    #[test]
    fn a_linha_fora_do_formato_e_erro() {
        let novo =
            |l: String| Item::novo(serde_json::from_str(&l).unwrap()).map(|i| i.chave.titulo());
        assert!(erro(novo(linha("068/2026-CRF", ""))).contains("068/2026-CRF"));
        let sem_codigo = linha("068/2026-1ªC", "").replace("0A1B.2C3D.4E5F.6071", "../0A1B");
        assert!(erro(novo(sem_codigo)).contains("código verificador"));
    }

    #[test]
    fn a_ementa_da_lista_sai_sem_o_html() {
        let i = item(
            "068/2026-1ªC",
            "1- ITCMD. 2- C&Eacute;LULA &quot;A&quot;.<br/> 3- MULTA.",
        );
        assert_eq!(i.ementa, "1- ITCMD. 2- CÉLULA \"A\". 3- MULTA.");
    }

    // ───────────── o PDF ─────────────

    /// As palavras de uma linha: (o vão antes dela, o texto), com 5 pontos por letra.
    fn em_linha(ps: &[(f64, &str)]) -> Vec<Palavra> {
        let mut x = 0.0;
        ps.iter()
            .map(|(vao, t)| {
                let x0 = x + vao;
                x = x0 + 5.0 * t.chars().count() as f64;
                Palavra {
                    x0,
                    x1: x,
                    texto: t.to_string(),
                }
            })
            .collect()
    }

    #[test]
    fn a_palavra_partida_depois_do_c_e_unida_pelo_vao() {
        let j = |ps: &[(f64, &str)]| texto(&juntar_partidas(em_linha(ps), 12.0));
        // O vão falso vai até 0,6 do comum da linha; o de verdade começa em 0,8.
        assert_eq!(
            j(&[
                (0.0, "5-"),
                (4.0, "REC"),
                (2.4, "URSO"),
                (4.0, "DE"),
                (4.0, "OFÍC"),
                (0.5, "IO")
            ]),
            "5- RECURSO DE OFÍCIO"
        );
        assert_eq!(
            j(&[
                (0.0, "da"),
                (4.0, "LC"),
                (3.2, "nº"),
                (4.0, "19/97"),
                (4.0, "e")
            ]),
            "da LC nº 19/97 e"
        );
        // Só depois do C, por menor que seja o vão.
        assert_eq!(
            j(&[(0.0, "a"), (4.0, "DA"), (1.0, "LEI"), (4.0, "é")]),
            "a DA LEI é"
        );
        // A palavra partida duas vezes.
        assert_eq!(
            j(&[
                (0.0, "e"),
                (4.0, "C"),
                (0.4, "ONHEC"),
                (0.4, "IDO"),
                (4.0, "E"),
                (4.0, "OUTRO")
            ]),
            "e CONHECIDO E OUTRO"
        );
        // Na linha curta não há vão com que comparar: vale 1/4 da altura, e o "C" sozinho antes de uma minúscula.
        assert_eq!(j(&[(0.0, "REC"), (2.0, "URSO")]), "RECURSO");
        assert_eq!(j(&[(0.0, "LC"), (3.0, "19/97")]), "LC 19/97");
        assert_eq!(j(&[(0.0, "C"), (3.0, "âmara")]), "Câmara");
    }

    #[test]
    fn as_linhas_saem_sem_a_margem_e_sem_o_rodape() {
        let ls = linhas(DE_OFICIO);
        let t = ls.join("\n");
        for sobra in [
            "Assinado digitalmente por",
            "Avenida",
            "Fone",
            "CEP",
            "Folha",
            "Secretaria de",
        ] {
            assert!(!t.contains(sobra), "sobrou {sobra}");
        }
        // O rótulo e o valor, duas peças do PDF, são uma linha; o "FAZENDA" do rodapé sai, e o do cabeçalho fica.
        assert!(ls.contains(&"ACÓRDÃO N°: 039/2022 - 1ªC".to_string()));
        assert!(ls.contains(&"RECORRIDA: FAZENDA PÚBLICA ESTADUAL".to_string()));
        assert!(!ls.contains(&"FAZENDA".to_string()));
        // O rodapé sai pela posição, diga o que disser.
        let outro = DE_OFICIO.replace(">Avenida<", ">Rua<");
        assert!(!linhas(&outro).join("\n").contains("Rua"));
        // As mesmas palavras no meio da página são texto.
        let no_meio = DE_OFICIO.replace(">julgado.<", ">FAZENDA<");
        assert!(linhas(&no_meio).contains(&"FAZENDA".to_string()));
        // A chamada da nota é uma peça um pouco acima da linha, e entra no lugar dela.
        assert!(t.contains("f. Artigo 107, §1º [1] , inciso II [2] , alínea \"a\" [3] ;"));
        // Uma linha vazia entre os parágrafos, e nenhuma dentro deles.
        assert!(
            t.contains("\n\nVistos, relatados e discutidos os autos deste Processo, em que é interessada a\nempresa")
        );
        // O parágrafo que acabou no fim da página não se junta ao da seguinte; o que não acabou continua.
        assert!(t.contains("(observadas as\nalterações posteriores);\n\nA penalidade"));
        assert!(linhas(PARTIDAS).join("\n").contains("do RICMS,\n"));
    }

    #[test]
    fn o_cpf_e_o_cnpj_ganham_a_marca() {
        assert!(DE_OFICIO.contains("123.456.789-09"));
        let xhtml = DE_OFICIO.replace(">UNÂNIME.<", ">11.222.333/0001-81.<");
        let (h, resumo, corpo) = doc(&item("039/2022-1ªC", EMENTA), &xhtml);
        for campo in [&h.ementa, &resumo, &corpo] {
            assert!(campo.contains("DECISÃO [CNPJ 1]."), "{campo}");
        }
        assert!(corpo.contains("CPF [CPF 1] (fl. 01)"));
        assert!(!corpo.contains("123.456.789"));
        // A conta é uma só, e começa na ementa.
        let mut i = item("039/2022-1ªC", "ICMS. CPF 529.982.247-25.");
        i.linha.cd_processo = "1, do CPF 111.444.777-35".into();
        let (h, _, corpo) = documento_da_lista(&i);
        assert!(h.ementa.ends_with("CPF [CPF 1]."), "{}", h.ementa);
        assert!(
            corpo.contains("PROCESSO N°: 1, do CPF [CPF 2]\n"),
            "{corpo}"
        );
    }

    #[test]
    fn o_pdf_sem_texto_e_imagem_e_o_cortado_e_erro() {
        let chave = Chave::de("039/2022-1ªC").unwrap();
        // Só as páginas, com o rodapé e a assinatura: é o que sobra num PDF escaneado.
        let imagem: Vec<&str> = DE_OFICIO
            .lines()
            .filter(|l| {
                !l.starts_with("<line ")
                    || l.contains("Assinado")
                    || l.contains(">Avenida<")
                    || l.contains(">Folha:<")
            })
            .collect();
        assert_eq!(ler(&linhas(&imagem.join("\n")), chave).unwrap(), None);

        let ls = linhas(DE_OFICIO);
        let sem = |quais: &[&str]| -> Vec<String> {
            let fica = |l: &&String| !quais.iter().any(|q| l.starts_with(q));
            ls.iter().filter(fica).cloned().collect()
        };
        assert!(erro(ler(&sem(&["EMENTA"]), chave)).contains("\"EMENTA\""));
        assert!(erro(ler(&sem(&["RELATÓRIO"]), chave)).contains("\"RELATÓRIO\""));
        assert!(erro(ler(&sem(&["ACÓRDÃO"]), chave)).contains("PDF cortado"));
        assert!(erro(ler(&sem(&["ACÓRDÃO N°"]), chave)).contains("sem o campo"));
        assert!(
            erro(ler(&sem(&["Participaram", "Sala de", "É o voto"]), chave))
                .contains("quem participou")
        );
        // A decisão é a do último "ACÓRDÃO", e não a de um transcrito antes dela.
        let transcrito = DE_OFICIO.replace(">VOTO<", ">ACÓRDÃO<");
        let ac = ler(&linhas(&transcrito), chave).unwrap().unwrap();
        assert!(ac.decisao.starts_with("Vistos, relatados e discutidos"));
        // O PDF de outro acórdão.
        let e = erro(ler(&ls, Chave::de("039/2022-2ªC").unwrap()));
        assert!(e.contains("o PDF é do acórdão 039/2022 - 1ªC"), "{e}");
    }

    // ───────────── o documento ─────────────

    #[test]
    fn o_acordao_com_texto() {
        let (h, resumo, corpo) = doc(&item("039/2022-1ªC", EMENTA), DE_OFICIO);
        assert_eq!(h.titulo, "Acórdão CRF/AM 1ª Câmara nº 39/2022");
        assert_eq!(h.ementa, EMENTA);
        assert!(h.link.ends_with("/documento/0A1B.2C3D.4E5F.6071"));
        assert_eq!(h.trilha, "");
        // O voto conclui "julgando procedente o AINF": vale a decisão, que a ementa confirma.
        assert!(corpo.contains("julgando procedente o AINF"));
        assert_eq!(
            resumo,
            format!(
                "Resultado: cobrança cancelada (ação fiscal improcedente). Recurso de ofício em auto de infração, julgado \
                 pela 1ª Câmara em 06/06/2022. Votação: por unanimidade.\n\n{EMENTA}"
            )
        );
        assert!(corpo.starts_with(
            "ACÓRDÃO N°: 039/2022 - 1ªC\nRECURSO: DE OFÍCIO\nPROCESSO N°: 01.01.014101.012345/2019-00\nRECORRENTE: \
             AUDITORIA TRIBUTÁRIA\nRECORRIDA: FAZENDA PÚBLICA ESTADUAL\nINTERESSADA: o contribuinte\nRELATOR: FULANO BELTRANO DE TAL\nEMENTA: 1- ICMS."
        ));
        assert!(corpo.contains("7- DECISÃO UNÂNIME.\n\nRELATÓRIO\n\nA sociedade"));
        assert!(corpo.contains("\n\nVOTO\n") && corpo.contains("\n\nACÓRDÃO\n\nVistos,"));
        // O fim do julgado, sem quem participou, o local, a data e as assinaturas.
        assert!(
            corpo
                .trim_end()
                .ends_with("que passa a fazer parte deste\njulgado.")
        );
    }

    /// O documento do 39/2022 com outra interessada, no cabeçalho, no texto e na ementa, e um parágrafo a mais no relatório.
    fn com_a_parte(nome: &str, paragrafo: &str) -> (DocHeader, String, String) {
        let ementa = EMENTA.replace("COMPROVADO", &format!("A CONTRIBUINTE {nome} COMPROVOU"));
        let mut i = item("039/2022-1ªC", &ementa);
        i.linha.nm_interessada = nome.to_string();
        let mut ac = ler(&linhas(DE_OFICIO), i.chave).unwrap().unwrap();
        let troca = |t: &str| t.replace("EMPRESA FICTICIA DE TRANSPORTES E CARGAS LTDA", nome);
        for (_, v) in &mut ac.campos {
            *v = troca(v);
        }
        ac.ementa = ementa;
        ac.texto = ac.texto.iter().map(|l| troca(l)).collect();
        ac.texto.insert(1, paragrafo.to_string());
        let (h, r, c) = documento(&i, &ac);
        (h, r.unwrap(), c)
    }

    #[test]
    fn o_nome_da_pessoa_sai_de_tudo() {
        let (h, resumo, corpo) = com_a_parte(
            "BELTRANA EXEMPLO DE TAL",
            "O imóvel foi doado pelo Sr. Sicrano Modelo da Silva. Vendido o veículo de placa ABC – 1234, Beltrana \
             Exemplo Tal pediu a baixa.",
        );
        for t in [&h.titulo, &h.ementa, &resumo, &corpo] {
            assert!(!t.to_lowercase().contains("beltrana exemplo"), "{t}");
        }
        assert!(
            h.ementa
                .contains("4- A CONTRIBUINTE [NOME OMITIDO] COMPROVOU")
        );
        assert!(resumo.contains("4- A CONTRIBUINTE [NOME OMITIDO] COMPROVOU"));
        assert!(corpo.contains(
            "doado pelo Sr. [NOME OMITIDO]. Vendido o veículo de placa [PLACA OMITIDA], [NOME"
        ));
        assert!(corpo.contains("\nINTERESSADA: o contribuinte\nRELATOR: FULANO BELTRANO DE TAL\n"));
        assert!(corpo.contains("em que é interessado o contribuinte , acordam os membros da"));
        assert!(corpo.contains("conselheiro(a) Fulano Carlos de Tal, que passa"));
    }

    /// Num ITCMD, a família do contribuinte.
    #[test]
    fn quem_o_texto_apresenta_sem_tratamento_tambem_sai() {
        let limpo = |t: &str| sem_dados_pessoais(t, &apresentadas(t));
        for (t, esperado) in [
            (
                "contra o Espólio de Beltrano Exemplo, pelo falecimento de SICRANO MODELO e outros",
                "contra o Espólio de [NOME OMITIDO], pelo falecimento de [NOME OMITIDO] e outros",
            ),
            (
                "A cedente, Fulana de O.T. Modelo, doou à herdeira Sicrana T. Modelo.",
                "A cedente, [NOME OMITIDO], doou à herdeira [NOME OMITIDO].",
            ),
            (
                "pelos doadores, Fulana Modelo, viúva meeira, e Beltrano de Tal (herdeiro)",
                "pelos doadores, [NOME OMITIDO], viúva meeira, e [NOME OMITIDO] (herdeiro)",
            ),
            (
                "procurador de Fulana Modelo, sócia da Fictícia Ltda., representada por Sicrana Exemplo",
                "procurador de [NOME OMITIDO], sócia da Fictícia Ltda., representada por [NOME OMITIDO]",
            ),
        ] {
            assert_eq!(limpo(t), esperado);
        }
        for t in [
            "a interessada FICTICIA MODELO COMERCIO LTDA",
            "COBRANÇA CONTRA O ESPÓLIO DE QUEM DEVIA. O HERDEIRO NÃO RESPONDE",
        ] {
            assert_eq!(limpo(t), t);
        }
        // E o documento passa por aqui.
        let (_, _, corpo) = com_a_parte("FICTICIA LTDA", "Contra o espólio de Sicrano Exemplo.");
        assert!(
            corpo.contains("Contra o espólio de [NOME OMITIDO]."),
            "{corpo}"
        );
    }

    #[test]
    fn o_nome_da_empresa_so_sai_das_linhas_das_partes() {
        // O kit sozinho deixaria "[NOME OMITIDO] E EMPREENDIMENTOS LTDA".
        let nome = "FICTICIA EXEMPLO E EMPREENDIMENTOS LTDA";
        let (h, _, corpo) = com_a_parte(nome, "");
        assert!(
            h.ementa
                .contains(&format!("A CONTRIBUINTE {nome} COMPROVOU"))
        );
        assert!(corpo.contains(&format!("A sociedade empresária {nome} , já qualificada")));
        assert!(corpo.contains("\nINTERESSADA: o contribuinte\n"));
        assert!(corpo.contains("em que é interessado o contribuinte , acordam os membros da"));
        assert_eq!(corpo.matches(nome).count(), 2);
    }

    #[test]
    fn as_partes_e_os_advogados_dos_acordaos_transcritos_saem() {
        let (_, _, corpo) = com_a_parte(
            "OUTRA FICTICIA S/A",
            "RECORRENTE: PROCURADORIA DA DÍVIDA ATIVA\n\nINTERESSADA: B E L EXEMPLO DROGARIA\n\nRecorrente: OUTRA FICTICIA \
             S/A CCA:\nADV.(A/S) : SICRANA MODELO TERCEIRA E OUTRO(A/S)\nADV.(A/S) : ADVOGADO-GERAL DO ESTADO",
        );
        assert!(
            corpo.contains(
                "RECORRENTE: PROCURADORIA DA DÍVIDA ATIVA\n\nINTERESSADA: [NOME OMITIDO]\n\nRecorrente: o contribuinte\n\
                 ADV.(A/S) : [NOME OMITIDO](A/S)\nADV.(A/S) : ADVOGADO-GERAL DO ESTADO"
            ),
            "{corpo}"
        );
    }

    #[test]
    fn a_linha_da_parte_diz_o_papel() {
        let p = |v: &str| papeis(v, "OUTRA FICTICIA DO NORTE S A");
        assert_eq!(p("OUTRA FICTICIA DO NORTE S A"), "o contribuinte");
        // A mesma parte, escrita de outro jeito.
        assert_eq!(p("OUTRA FICTICIA NORTE SA"), "o contribuinte");
        assert_eq!(
            p("AUDITORIA TRIBUTÁRIA / OUTRA FICTICIA DO NORTE S A"),
            "AUDITORIA TRIBUTÁRIA / o contribuinte"
        );
        for orgao in ["FAZENDA PÚBLICA ESTADUAL", "PRODACE", "SEFAZ-SER"] {
            assert_eq!(p(orgao), orgao);
        }
        // Não se sabe quem é: o nome sai, e o papel não se inventa.
        assert_eq!(p("FAZENDA MODELO LTDA"), "[NOME OMITIDO]");
    }

    #[test]
    fn a_ementa_do_pdf_vale_e_a_da_lista_so_quando_e_a_mesma() {
        // A do PDF está sem as palavras partidas.
        let (h, resumo, _) = doc(
            &item("049/2020-1ªC", "1- MULTA. 2- OUTRA REDAÇÃO."),
            PARTIDAS,
        );
        assert!(h.ementa.starts_with("1- MULTA. 2- AINF. 3- DESCUMPRIMENTO"));
        assert!(h.ementa.ends_with(
            "5- RECURSO VOLUNTÁRIO / DE OFÍCIO CONHECIDO E PROVIDO. 6- PARCIALMENTE PROCEDENTE. 7- DECISÃO UNÂNIME."
        ));
        assert!(resumo.starts_with(
            "Resultado: cobrança mantida em parte (ação fiscal parcialmente procedente)."
        ));
        // Quando só os espaços mudam, fica a da lista.
        let da_lista = h.ementa.replace("UNICA", "UNIC A");
        let (h, _, corpo) = doc(&item("049/2020-1ªC", &da_lista), PARTIDAS);
        assert_eq!(h.ementa, da_lista);
        assert!(corpo.contains(&format!("EMENTA: {da_lista}")));
    }

    #[test]
    fn sem_a_decisao_o_resultado_sai_da_ementa_e_ha_aviso() {
        // No 27/2024 do Pleno, a fonte repetiu o voto no lugar da decisão, e as assinaturas vêm logo depois.
        let ls = linhas(DE_OFICIO);
        let i = ls.iter().rposition(|l| l == "ACÓRDÃO").unwrap();
        let f = ls.iter().position(|l| l.starts_with("SICRANO")).unwrap();
        let v = ls
            .iter()
            .rposition(|l| l.starts_with("Diante do que"))
            .unwrap();
        let mut torto = ls[..=i].to_vec();
        torto.extend(ls[v..i].iter().cloned());
        torto.extend(ls[f..].iter().cloned());
        let it = item("039/2022-1ªC", EMENTA);
        let ac = ler(&torto, it.chave).unwrap().unwrap();
        assert_eq!(ac.decisao, "");
        let (_, resumo, corpo) = documento(&it, &ac);
        assert!(
            resumo
                .unwrap()
                .starts_with("Resultado: cobrança cancelada (ação fiscal improcedente). Recurso")
        );
        assert!(corpo.trim_end().ends_with("É o voto."), "{corpo}");
        assert!(
            conferir_resultado(&it, &ac)
                .unwrap()
                .contains("saiu da ementa: cobrança cancelada")
        );
    }

    #[test]
    fn o_pdf_em_imagem_entra_com_o_que_a_lista_tem() {
        let mut i = item("039/2022-1ªC", EMENTA);
        i.linha.nm_interessada = "BELTRANA FICTICIA - CPF 123.456.789-09".into();
        let (h, resumo, corpo) = documento_da_lista(&i);
        assert_eq!(h.ementa, EMENTA);
        assert!(resumo.unwrap().starts_with(
            "Resultado: cobrança cancelada (ação fiscal improcedente). Recurso de ofício em auto de infração, julgado pela \
             1ª Câmara em 06/06/2022. Votação: por unanimidade.\n\n1- ICMS."
        ));
        assert!(corpo.starts_with(
            "ACÓRDÃO N°: 039/2022-1ªC\nRECURSO: DE OFÍCIO\nPROCESSO N°: 01.01.014101.012345/2019-00\nINTERESSADA: \
             o contribuinte\nRELATOR: FULANO BELTRANO DE TAL\nEMENTA: 1- ICMS."
        ));
        assert!(corpo.contains("é uma imagem, sem texto") && !corpo.contains("incompleta"));
        // A ementa cortada pela lista, que não chega ao resultado.
        let (_, resumo, corpo) = documento_da_lista(&item(
            "039/2022-1ªC",
            "1- ICMS. 2- AÇÃO FISCAL. 3- FALTA DE...",
        ));
        assert!(
            resumo
                .unwrap()
                .starts_with("Recurso de ofício em auto de infração, julgado")
        );
        assert!(corpo.contains("A ementa acima está incompleta"));
    }

    #[test]
    fn o_que_foi_julgado() {
        let j = |recurso: &str, processo: &str, numero: &str| {
            let mut i = item(numero, "");
            i.linha.nm_tipo_recurso = recurso.into();
            i.linha.nm_tipo_processo = processo.into();
            julgado(&i)
        };
        assert_eq!(
            j("VOLUNTÁRIO / DE OFÍCIO", "AÇÃO FISCAL", "001/2023-2ªC"),
            "Recursos voluntário e de ofício em auto de infração, julgados pela 2ª Câmara em 06/06/2022."
        );
        assert_eq!(
            j("REVISÃO DE OFÍCIO", "RESTITUIÇÃO", "001/2023-PLENO"),
            "Revisão de ofício em pedido de restituição, julgada pelo Pleno em 06/06/2022."
        );
        assert_eq!(
            j("RECONSIDERAÇÃO", "CONSULTA", "001/2023-1ªC"),
            "Recurso reconsideração em consulta, julgado pela 1ª Câmara em 06/06/2022."
        );
    }

    // ───────────── o resultado ─────────────

    /// A decisão como o CRF a escreve; o nome da parte vem antes e não conta.
    fn decisao(d: &str) -> String {
        format!(
            "Vistos, relatados e discutidos os autos deste Processo, em que é interessada a empresa FICTICIA NULIDADE \
             PROCEDENTE LTDA, acordam os membros da 1ª Câmara do Conselho de Recursos Fiscais, por unanimidade, em {d}, \
             nos termos do voto do(a) conselheiro(a) Fulano de Tal, que passa a fazer parte deste julgado."
        )
    }

    #[test]
    fn o_resultado_e_o_que_a_decisao_diz_da_acao_fiscal() {
        let r = |d: &str| resultado_da_decisao(&decisao(d), false);
        let sim = |d: &str, esperado: &str| assert_eq!(r(d).as_deref(), Some(esperado), "{d}");
        let da_restituicao = |d: &str, esperado: &str| {
            let r = resultado_da_decisao(&decisao(d), true);
            assert_eq!(r.as_deref(), Some(esperado), "{d}");
            // O processo é um auto de infração, e a decisão fala de restituição: não se traduz.
            assert_eq!(resultado_da_decisao(&decisao(d), false), None, "{d}");
        };
        // O recurso de ofício provido mantém ou cancela a cobrança: "provido" não diz.
        let provido = "conhecer o recurso de ofício e dar-lhe provimento, para reformar a decisão de Primeira Instância e";
        let acao = "a ação fiscal que deu origem ao presente processo";
        sim(
            &format!("{provido} julgar procedente {acao}"),
            "cobrança mantida (ação fiscal procedente)",
        );
        sim(
            &format!("{provido} julgar improcedente {acao}"),
            "cobrança cancelada (ação fiscal improcedente)",
        );
        sim(
            &format!("{provido} julgar parcialmente procedente {acao}"),
            "cobrança mantida em parte (ação fiscal parcialmente procedente)",
        );
        sim(
            &format!(
                "dar-lhe provimento, para julgar em Instância Única pela improcedência d{acao}"
            ),
            "cobrança cancelada (ação fiscal improcedente)",
        );
        sim(
            &format!("negar-lhe provimento e julgar pela procedência d{acao}"),
            "cobrança mantida (ação fiscal procedente)",
        );
        sim(
            &format!(
                "{provido} para julgar o AINF Nulo, com a possibilidade de refazimento d{acao}"
            ),
            "cobrança anulada, com refazimento (ação fiscal nula)",
        );
        sim(
            &format!("{provido} julgar nula {acao}"),
            "cobrança anulada (ação fiscal nula)",
        );
        sim(
            &format!("{provido} julgar pela nulidade do AINF sem refazimento {acao}"),
            "cobrança anulada, sem refazimento (ação fiscal nula)",
        );
        sim(
            &format!("{provido} julgar nulo com refazimento {acao}"),
            "cobrança anulada, com refazimento (ação fiscal nula)",
        );
        da_restituicao(
            &format!(
                "{provido} julgar procedente a restituição que deu origem ao presente processo"
            ),
            "restituição concedida (pedido procedente)",
        );
        da_restituicao(
            &format!("{provido} julgar parcialmente procedente a restituição"),
            "restituição concedida em parte (pedido parcialmente procedente)",
        );
        da_restituicao(
            &format!("{provido} julgar improcedente a restituição"),
            "restituição negada (pedido improcedente)",
        );
        for d in [
            "não conhecer o recurso de revista, por falta de divergência",
            "não conhecer o recurso voluntário, mantendo a decisão que julgou procedente a ação fiscal",
            "não conhecer o recurso voluntário e julgar procedente a ação fiscal",
        ] {
            sim(d, "recurso não conhecido");
        }
    }

    #[test]
    fn o_refazimento_que_a_nulidade_deixa_ou_nao() {
        let r = |d: &str| {
            resultado_da_decisao(
                &decisao(&format!("dar-lhe provimento, para julgar {d}")),
                false,
            )
        };
        let com = "cobrança anulada, com refazimento (ação fiscal nula)";
        let sem = "cobrança anulada, sem refazimento (ação fiscal nula)";
        let calado = "cobrança anulada (ação fiscal nula)";
        for (d, esperado) in [
            // O 28/2024 da 2ª Câmara: o "sem" é do prejuízo, e não do refazimento.
            (
                "nulo, sem prejuízo do refazimento da ação fiscal, o Auto de Infração",
                com,
            ),
            (
                "nula a ação fiscal, com a possibilidade de refazimento",
                com,
            ),
            ("nula a ação fiscal, sem recomendar o seu refazimento", sem),
            ("nula a ação fiscal, vedado o refazimento", calado),
            (
                "nula a ação fiscal, não sendo possível o refazimento",
                calado,
            ),
        ] {
            assert_eq!(r(d).as_deref(), Some(esperado), "{d}");
        }
    }

    #[test]
    fn a_decisao_que_nao_se_traduz_fica_com_as_palavras_dela() {
        for d in [
            // O verbo é o da decisão de que se recorreu.
            "dar-lhe provimento, para reformar a decisão que julgou procedente a ação fiscal e cancelar o AINF",
            // Dois recursos ou dois resultados.
            "conhecer o recurso de ofício e não conhecer o recurso voluntário, e julgar improcedente a ação fiscal",
            "julgar procedente a ação fiscal quanto ao 1º AINF e improcedente quanto ao 2º",
            "julgar parcialmente nula a ação fiscal",
            "julgar pela procedência parcial da ação fiscal",
            "julgar nula a decisão de Primeira Instância que manteve a ação fiscal",
            // Não é a ação fiscal.
            "julgar improcedente a preliminar de nulidade da ação fiscal",
            "julgar improcedente o recurso, mantendo a ação fiscal",
            "julgar pela não ocorrência de nulidade do AINF",
            "julgar improcedente o pedido",
            "converter o julgamento em diligência",
        ] {
            assert_eq!(resultado_da_decisao(&decisao(d), false), None, "{d}");
        }
        for d in [
            "julgar procedente, em parte, a ação fiscal",
            "julgar parcialmente improcedente a ação fiscal",
        ] {
            assert_eq!(
                resultado_da_decisao(&decisao(d), false).as_deref(),
                Some("cobrança mantida em parte (ação fiscal parcialmente procedente)"),
                "{d}"
            );
        }
        assert_eq!(
            resultado_da_decisao(
                &decisao("julgar improcedente a ação fiscal, com a restituição do que foi pago"),
                false
            )
            .as_deref(),
            Some("cobrança cancelada (ação fiscal improcedente)")
        );
    }

    #[test]
    fn a_anulacao_da_decisao_anterior_fica_com_as_palavras_dela() {
        for d in [
            "conhecer o recurso de ofício e dar-lhe provimento, para julgar nula a decisão de Primeira Instância",
            "conhecer o recurso revisão de ofício e dar-lhe provimento, para reformar a decisão de Primeira Instância e \
             julgar nulo o acórdão",
            "conhecer o recurso de ofício e dar-lhe provimento, para reformar a decisão de Primeira Instância e julgar \
             pela nulidade da decisão proferida pela auditoria tributária",
        ] {
            assert_eq!(resultado_da_decisao(&decisao(d), false), None, "{d}");
            assert_eq!(palavras_da_decisao(&decisao(d)), d);
        }
        let xhtml = PARTIDAS
            .replace(">parcialmente<", ">nula<")
            .replace(">procedente<", "><")
            .replace(">ação<", ">decisão<");
        let (_, resumo, _) = doc(&item("049/2020-1ªC", ""), &xhtml);
        assert!(
            resumo.starts_with(
                "Decisão: conhecer o recurso voluntário / de ofício e dar-lhe provimento, para reformar a decisão de \
                 Primeira Instância e julgar nula a decisão fiscal que deu origem ao presente processo. Recurso de ofício"
            ),
            "{resumo}"
        );
    }

    #[test]
    fn o_resultado_da_ementa_esta_num_item_dela() {
        let r = |e: &str, restituicao: bool| resultado_da_ementa(e, restituicao);
        let com = |fim: &str| {
            format!(
                "1- ICMS. 2- AINF. 3- PROCEDENTE A ALEGAÇÃO DA DEFESA. 4- NULIDADE NÃO ARGUIDA NO PRAZO, {fim}"
            )
        };
        let sim = |fim: &str, esperado: &str| {
            assert_eq!(r(&com(fim), false).as_deref(), Some(esperado), "{fim}");
        };
        sim(
            "5- RECURSO VOLUNTÁRIO CONHECIDO E IMPROVIDO. 6- PROCEDENTE. 7- DECISÃO UNÂNIME.",
            "cobrança mantida (ação fiscal procedente)",
        );
        sim(
            "5- RECURSO DE OFÍCIO CONHECIDO E IMPROVIDO. 6- AINF IMPROCEDENTE. 7- DECISÃO UNÂNIME.",
            "cobrança cancelada (ação fiscal improcedente)",
        );
        sim(
            "5- RECURSO CONHECIDO E PROVIDO. 6- NULO / COM REFAZIMENTO. 7- DECISÃO UNÂNIME.",
            "cobrança anulada, com refazimento (ação fiscal nula)",
        );
        // O não conhecido vale mais que o item do resultado, que é o da decisão de que se recorreu.
        sim(
            "5- RECURSO DE REVISTA NÃO CONHECIDO. 6- PROCEDENTE. 7- DECISÃO UNÂNIME.",
            "recurso não conhecido",
        );
        assert_eq!(
            r("1- ITCMD. 2- RESTITUIÇÃO. 5- RECURSO DE OFÍCIO CONHECIDO E IMPROVIDO. 6- PROCEDENTE.", true).as_deref(),
            Some("restituição concedida (pedido procedente)")
        );
        // O item do resultado vem depois do item do recurso; o que vem antes é a tese.
        for calada in [
            "1- ICMS. 4- NULIDADE DO AINF ALEGADA PELA...",
            "1- ICMS. 4- NULIDADE DO AINF POR FALTA DE PROVA. 5- RECURSO VOLUNTÁRIO CONHECIDO E IMPROVIDO. 7- DECISÃO UNÂNIME.",
            "1- ICMS. 5- RECURSO VOLUNTÁRIO CONHECIDO E IMPROVIDO. 6- NULIDADE DO AINF REJEITADA.",
            "1- ICMS. 5- RECURSO VOLUNTÁRIO NÃO CONHECIDO E RECURSO DE OFÍCIO CONHECIDO E PROVIDO. 6- PROCEDENTE.",
        ] {
            assert_eq!(r(calada, false), None, "{calada}");
        }
        sim(
            "4- PEDIDO DE PERÍCIA NÃO CONHECIDO. 5- RECURSO VOLUNTÁRIO CONHECIDO E IMPROVIDO. 6- PROCEDENTE.",
            "cobrança mantida (ação fiscal procedente)",
        );
        sim(
            "5- REVISÃO DE OFÍCIO NÃO CONHECIDA. 6- PROCEDENTE.",
            "recurso não conhecido",
        );
        // A ementa cortada pela lista não chega ao item.
        assert_eq!(
            r(
                "1- ICMS. 2- AÇÃO FISCAL. 3- PEDIDO QUE O FISCO JULGOU PROCEDENTE E...",
                false
            ),
            None
        );
        assert_eq!(
            r(
                "1- ICMS. 5- RECURSO DE OFÍCIO CONHECIDO E PROVIDO. 6- NULO / REFAZ DECISÃO AUDITORIA TRIBUTÁRIA.",
                false
            ),
            None
        );
    }

    #[test]
    fn a_votacao_sai_da_decisao_ou_da_ementa() {
        assert_eq!(votacao(&decisao("conhecer")), Some("por unanimidade"));
        let maioria = decisao("conhecer").replace("por unanimidade", "por maioria de votos");
        assert_eq!(votacao(&maioria), Some("por maioria"));
        assert_eq!(votacao(EMENTA), Some("por unanimidade"));
        assert_eq!(
            votacao("7- DECISÃO POR MAIORIA DOS VOTOS."),
            Some("por maioria")
        );
        assert_eq!(votacao("1- ICMS."), None);
        let duas = decisao("rejeitar a preliminar e, por maioria de votos, conhecer");
        assert_eq!(votacao(&duas), None);
    }

    #[test]
    fn a_ementa_que_discorda_da_decisao_deixa_o_resumo_sem_resultado() {
        let i = item("039/2022-1ªC", "");
        let (_, resumo, _) = doc(&i, DE_OFICIO);
        assert!(
            resumo.starts_with("Resultado: cobrança cancelada"),
            "{resumo}"
        );
        let (_, resumo, _) = doc(&i, &DE_OFICIO.replace(">improcedente<", ">procedente<"));
        assert!(
            resumo.starts_with("Decisão: conhecer o recurso de ofício")
                && resumo.contains("julgar procedente a ação fiscal")
                && resumo.contains("6- IMPROCEDENTE."),
            "{resumo}"
        );
    }

    #[test]
    fn a_ementa_que_discorda_da_decisao_vira_aviso() {
        let i = item("039/2022-1ªC", EMENTA);
        let mut ac = ler(&linhas(DE_OFICIO), i.chave).unwrap().unwrap();
        assert_eq!(conferir_resultado(&i, &ac), None);
        ac.ementa = EMENTA.replace("6- IMPROCEDENTE", "6- PROCEDENTE");
        let a = conferir_resultado(&i, &ac).unwrap();
        assert!(
            a.contains("a decisão diz \"cobrança cancelada")
                && a.contains("a ementa, \"cobrança mantida"),
            "{a}"
        );
        ac.decisao = decisao("julgar nula a decisão de Primeira Instância");
        assert!(
            conferir_resultado(&i, &ac)
                .unwrap()
                .contains("não se traduz")
        );
        // "Sem refazimento", que só um dos dois diz, não é divergência.
        ac.decisao = decisao("julgar nula a ação fiscal");
        ac.ementa = "6- NULO / SEM REFAZIMENTO. 7- UNÂNIME.".replace("6- ", "5- X. 6- ");
        assert_eq!(conferir_resultado(&i, &ac), None);
    }

    // ───────────── a rodada ─────────────

    fn doze(ementa: &str) -> Vec<Item> {
        (0..12)
            .map(|n| {
                let mut i = item("039/2022-1ªC", ementa);
                i.linha.cd_verificador_acordao = n.to_string();
                i
            })
            .collect()
    }

    #[test]
    fn cinco_falhas_seguidas_param_e_as_isoladas_nao() {
        let itens = doze(EMENTA);
        let novos: Vec<&Item> = itens.iter().collect();
        let falha = |quais: &'static [usize]| {
            move |i: &Item| {
                let n: usize = i.linha.cd_verificador_acordao.parse().unwrap();
                if quais.contains(&n) {
                    bail!("HTTP 503")
                }
                Ok(DE_OFICIO.to_string())
            }
        };
        let l = ler_todos(&novos, 882, vec![], falha(&[1, 2, 3, 4, 6, 7, 8, 9])).unwrap();
        assert_eq!((l.docs.len(), l.falhas.len(), l.imagens), (4, 8, 0));
        assert!(l.falhas[0].1.contains("503"));
        // A 5ª seguida para a leitura, e o que já se leu é gravado.
        let l = ler_todos(&novos, 882, vec![], falha(&[3, 4, 5, 6, 7])).unwrap();
        assert_eq!((l.docs.len(), l.falhas.len()), (3, 5));
    }

    #[test]
    fn mais_de_dois_por_cento_da_lista_sem_as_marcas_para() {
        let itens = doze(EMENTA);
        let novos: Vec<&Item> = itens.iter().collect();
        let ruins = |quantos: usize| {
            move |i: &Item| {
                let n: usize = i.linha.cd_verificador_acordao.parse().unwrap();
                Ok(if n < quantos {
                    DE_OFICIO.replace(">RELATÓRIO<", ">PAUTA<")
                } else {
                    DE_OFICIO.to_string()
                })
            }
        };
        let l = ler_todos(&novos, 100, vec![], ruins(2)).unwrap();
        assert_eq!((l.docs.len(), l.fora.len()), (10, 2));
        let e = erro(ler_todos(&novos, 100, vec![], ruins(3)));
        assert!(e.contains("o formato mudou"), "{e}");
        // O que a lista já deixou de fora conta.
        let da_lista = vec![("linha da lista".to_string(), "sem número".to_string())];
        assert!(ler_todos(&novos, 100, da_lista.clone(), ruins(1)).is_ok());
        assert!(ler_todos(&novos, 100, da_lista, ruins(2)).is_err());
    }

    #[test]
    fn mais_de_dez_por_cento_da_lista_em_imagem_para() {
        let itens = doze(EMENTA);
        let novos: Vec<&Item> = itens.iter().collect();
        let em_imagem =
            |_: &Item| Ok("<page width=\"595\" height=\"842\"></page></html>".to_string());
        assert_eq!(
            ler_todos(&novos, 120, vec![], em_imagem).unwrap().imagens,
            12
        );
        let e = erro(ler_todos(&novos, 119, vec![], em_imagem));
        assert!(e.contains("deixou de ler"), "{e}");
    }

    #[test]
    fn so_o_que_se_le_inteiro_fica_e_vale_no_cache() {
        let dir = std::env::temp_dir().join(format!("auli-am-cache-{}", std::process::id()));
        let d = dir.to_str().unwrap();
        let i = item("039/2022-1ªC", EMENTA);
        let xhtml = format!("{DE_OFICIO}</html>");
        // O PDF de outro acórdão não é guardado.
        guardar(d, &item("040/2022-1ªC", EMENTA), &xhtml);
        assert!(erro(caixas_do_pdf(None, d, &i)).contains("cache miss"));
        guardar(d, &i, &xhtml);
        assert_eq!(caixas_do_pdf(None, d, &i).unwrap(), xhtml);
        // A gravação interrompida.
        cache::write(d, CACHE, &i.link(), &xhtml[..xhtml.len() / 2]);
        assert!(erro(caixas_do_pdf(None, d, &i)).contains("cache miss"));
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn o_pdf_cortado_e_o_cache_pela_metade_nao_valem() {
        assert!(erro(caixas(b"<html>erro</html>")).contains("PDF inteiro"));
        assert!(erro(caixas(b"%PDF-1.7\n1 0 obj\nstream")).contains("PDF inteiro"));
        // A marca do fim está nele: quem o recusa é o `pdftotext`.
        assert!(!erro(caixas(b"%PDF-1.7\n%%EOF\n")).contains("PDF inteiro"));
        assert!(inteiro("<html>\n</html>\n"));
        assert!(!inteiro("<html>\n<page width=\"595\""));
    }
}
