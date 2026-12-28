//! acordaos — os acórdãos do Conselho Administrativo Tributário de Goiás (CAT), a segunda instância administrativa de GO
//! (as quatro Câmaras e, acima delas, o Conselho Superior), e as súmulas vigentes do Conselho. O par do TARF do RS e do
//! DF, do TAT de SC e do MS, do CCRF do PR, do TIT de SP, do CCMG de MG, do TATE de PE, do CCMT de MT, do CERF do ES e do
//! CONSEF da BA. Estudo e decisões D-CATGO-1..12: `docs/ESTUDO-GO-Acordaos.md`.
//!
//! FONTE (D-CATGO-2, D-CATGO-3) — a busca de decisões do CAT (`www.sefaz.go.gov.br/CAT/Processos/consultarProcesso/`), um
//! ASP em Windows-1252 que responde por GET, sem sessão. A **lista** (`listarProcessos()`, `Fase=99`) dá o número do
//! acórdão e o processo, uma janela por mês do julgamento; a **ficha** (`consultarProcesso()`) dá os julgamentos do
//! processo, com a decisão. As súmulas vêm da tabela de `goias.gov.br/economia/sumulas/` (D-CATGO-11).
//!
//! RECORTE (D-CATGO-1) — os julgados de 01/01/2020 em diante, pela data do julgamento, de todos os recursos e órgãos da
//! 2ª instância. Os blocos da ficha sem "Nº do Acórdão" (vista, diligência, adiamento, a sentença) ficam de fora.
//!
//! IDENTIDADE (D-CATGO-4, D-CATGO-5) — (número, ano) do "Nº do Acórdão": `00012/26` é o `Acórdão CAT/GO nº 12/2026`. O
//! mesmo número em dois processos: fica o primeiro da lista, e a rodada avisa. A súmula é `Súmula CAT/GO nº 3`.
//!
//! DOCUMENTO (D-CATGO-6, D-CATGO-7, D-CATGO-9, D-CATGO-10) — `ementa` = o começo da ementa; `## resumo` = o resultado
//! sobre a cobrança, o recurso, o órgão, a votação e a data, e a ementa inteira, sem LLM; `## corpo` = o cabeçalho, a
//! ementa e a decisão, sem a abertura, sem quem participou do julgamento e sem o link do vídeo. O resultado só é traduzido
//! quando a decisão diz como ficou o auto de infração (ou a restituição), fora dos votos vencidos; sem isso, com dois
//! resultados diferentes ou com um só de parte da cobrança, o resumo repete a decisão. O `link` é a ficha, com um
//! fragmento de texto que leva ao número. O voto, num `.doc` à parte, não entra (D-CATGO-8).
//!
//! PARTES (D-CATGO-9) — o sujeito passivo e os solidários viram o papel ("o contribuinte"), e o advogado não é gravado. O
//! nome de pessoa que a ementa ou a decisão repetem vira "[NOME OMITIDO]", a placa, "[PLACA OMITIDA]", e o CPF e o
//! CNPJ, `[CPF 1]` e `[CNPJ 1]` (`kit::pessoais`); o de empresa, no meio do texto, fica, e o dos conselheiros também.
//!
//! INCREMENTAL — a lista vai inteira à rede em toda rodada: o número sai até 3 anos depois do julgamento, e aparece num
//! mês antigo. A ficha só é pedida para o processo com acórdão ainda sem `.md`, e só quando a do cache não traz esse
//! acórdão completo: a rodada interrompida retoma de onde parou. O `--usecache` lê tudo do cache, e pula o mês que não
//! está nele.
//!
//! GUARDAS — um registro com problema não para a rodada. O que faltou por causa da rede ou da página (o mês com salto na
//! numeração das linhas, a ficha que não veio, a página das súmulas sem a tabela) é **falha**: o resto é gravado, e a
//! rodada termina em erro, para rodar de novo. O mês que veio vazio é só avisado. O que a fonte publicou sem dar um
//! documento (o número repetido noutro processo, a ficha sem o número da lista, o acórdão sem ementa ou sem decisão) é
//! listado como **fora**. Seguidas [`MAX_FALHAS_SEGUIDAS`] falhas, a rodada não insiste: na lista, para sem gravar nada;
//! nas fichas, grava o que já leu. O `.md` cujo número saiu da fonte é avisado, e nunca apagado.

use std::collections::btree_map::Entry;
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use std::sync::LazyLock;
use std::thread::sleep;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use anyhow::{Context, Result, anyhow, bail};
use encoding_rs::{Encoding, UTF_8, WINDOWS_1252};
use regex::{Captures, Regex};

use auli_contract::mddoc::{self, DocHeader};
use auli_scraper_kit::cache;
use auli_scraper_kit::html::{Opcoes, html_para_texto};
use auli_scraper_kit::pessoais::{
    Marcas, pessoas, pessoas_do_texto, sem_dados_pessoais, sem_marca_partida,
};

const BUSCA: &str = "https://www.sefaz.go.gov.br/CAT/Processos/consultarProcesso/000AppBehind.asp?zion.SystemAction=";
const SUMULAS: &str = "https://goias.gov.br/economia/sumulas/";
const DOCS_DIR: &str = "../data/go/docs/acordaos";
const CACHE: &str = "acordaos";
/// O corte, pela data do julgamento (D-CATGO-1).
const ANO_MINIMO: u32 = 2020;
/// Antes de cada pedido: 2 s, porque este servidor já respondeu 503 a buscas pesadas.
const CORTESIA: Duration = Duration::from_secs(2);
const TENTATIVAS: u32 = 4;
/// A espera antes da 2ª tentativa; dobra a cada uma (30 s, 1 min, 2 min).
const ESPERA: Duration = Duration::from_secs(30);
const MAX_FALHAS_SEGUIDAS: usize = 5;
/// Quantas vezes um mês é lido até aparecerem todas as linhas ([`ler_mes`]).
const MAX_LEITURAS: u32 = 8;
/// Os números que o CAT digitou com o ano errado: foram julgados em 2024 e 2025. Ficam de fora, também quando esse ano
/// chegar.
const ANO_ERRADO: [Id; 3] = [(2027, 827), (2027, 916), (2029, 549)];
/// O tamanho do campo `ementa` (D-CATGO-7).
const MANCHETE_MAX: usize = 500;

/// (ano, número): a ordem é a do acervo.
type Id = (u32, u32);
/// (ano, mês, dia).
type Data = (u32, u32, u32);
type Doc = (DocHeader, Option<String>, String);

pub fn run(data_dir: &str, use_cache: bool) -> Result<()> {
    let agente = (!use_cache)
        .then(|| auli_scraper_kit::build_agent(crate::faqs::UA, Some(Duration::from_secs(60))));
    let agente = agente.as_ref();
    let (mut falhas, mut fora) = (Vec::new(), Vec::new());

    // 1) A lista, mês a mês, antes de pedir qualquer ficha.
    let mut linhas = Vec::new();
    let (mut fora_do_cache, mut seguidas) = (0, 0);
    let mut vazios = Vec::new();
    for (ano, mes) in meses_ate(mes_corrente()) {
        match ler_mes(agente, data_dir, ano, mes) {
            Ok(Some((l, faltam))) => {
                if l.is_empty() {
                    vazios.push(format!("{mes:02}/{ano}"));
                }
                if faltam > 0 {
                    falhas.push(format!(
                        "lista de {mes:02}/{ano}: {faltam} linha(s) repetida(s) no lugar de outra(s)"
                    ));
                }
                linhas.extend(l);
                seguidas = 0;
            }
            Ok(None) => fora_do_cache += 1,
            Err(e) => {
                eprintln!("⚠️  lista de {mes:02}/{ano}: {e:#}");
                falhas.push(format!("lista de {mes:02}/{ano}: {e:#}"));
                seguidas += 1;
                if seguidas == MAX_FALHAS_SEGUIDAS {
                    bail!("{seguidas} meses seguidos sem a lista: nada foi gravado");
                }
            }
        }
    }
    if fora_do_cache > 0 {
        println!("📦 {fora_do_cache} mês(es) sem a lista no cache: pulados.");
    }
    if !vazios.is_empty() {
        println!(
            "⚠️  a busca não deu nenhum acórdão em {} (de 2020 a abril de 2026, todo mês tem)",
            vazios.join(", ")
        );
    }
    let mut donos = donos(&linhas, &mut fora);
    println!(
        "📇 Lista: {} linhas, {} acórdãos de {} processos.",
        linhas.len(),
        donos.len(),
        donos.values().collect::<BTreeSet<_>>().len()
    );
    let sumulas = match pagina(agente, data_dir, "sumulas", SUMULAS, UTF_8, |h| {
        h.contains("</html>")
    })
    .and_then(|h| ler_sumulas(&h))
    {
        Ok(s) => s,
        Err(e) => {
            falhas.push(format!("súmulas: {e:#}"));
            Vec::new()
        }
    };

    // 2) As fichas dos processos que têm acórdão sem `.md`.
    let dir = Path::new(DOCS_DIR);
    std::fs::create_dir_all(dir).with_context(|| format!("criar {DOCS_DIR}"))?;
    let mut pendentes: BTreeMap<String, Vec<Id>> = BTreeMap::new();
    for (&id, processo) in &donos {
        if !dir.join(arquivo(&titulo(id))).exists() {
            pendentes.entry(processo.clone()).or_default().push(id);
        }
    }
    println!("📥 {} ficha(s) a ler.", pendentes.len());
    let mut lidos: BTreeMap<Id, Acordao> = BTreeMap::new();
    let mut seguidas = 0;
    for (i, (processo, ids)) in pendentes.iter().enumerate() {
        if i > 0 && i % 100 == 0 {
            println!("   … {i} de {}", pendentes.len());
        }
        match ficha(agente, data_dir, processo, ids) {
            Ok(blocos) => {
                seguidas = 0;
                da_ficha(processo, ids, &blocos, &mut donos, &mut lidos, &mut fora);
            }
            Err(e) => {
                falhas.push(format!("ficha {processo}: {e:#}"));
                seguidas += 1;
                // No `--usecache` a ficha que falta não é o site fora do ar.
                if seguidas == MAX_FALHAS_SEGUIDAS && agente.is_some() {
                    falhas.push(format!(
                        "{seguidas} fichas seguidas falharam: {} não foram pedidas",
                        pendentes.len() - i - 1
                    ));
                    break;
                }
            }
        }
    }

    // 3) A gravação.
    let sem_resultado = lidos.values().filter(|a| !a.com_resultado).count();
    println!(
        "📚 {} acórdãos lidos, {sem_resultado} sem resultado traduzido (na amostra do estudo, 13%), e {} súmulas vigentes.",
        lidos.len(),
        sumulas.len()
    );
    let da_fonte: BTreeSet<String> = donos
        .keys()
        .map(|&id| titulo(id))
        .chain(sumulas.iter().map(|d| d.0.titulo.clone()))
        .map(|t| arquivo(&t))
        .collect();
    let docs: Vec<Doc> = lidos.into_values().map(|a| a.doc).chain(sumulas).collect();
    let (criados, pulados) = mddoc::escrever_lote_se_ausente_com_resumo(dir, &docs)?;
    println!(
        "✅ árvore {}: {criados} novo(s), {pulados} já existente(s) (pulados). Rode `scripts/build-packs.sh go \
         acordaos` para indexar.",
        dir.display()
    );

    for f in &fora {
        println!("⚠️  fora: {f}");
    }
    // Só com a lista inteira na mão a falta de um número quer dizer alguma coisa.
    if falhas.is_empty() && fora_do_cache == 0 {
        for nome in sairam_da_fonte(dir, &da_fonte)? {
            println!("⚠️  {nome}: não está mais na fonte (o `.md` fica)");
        }
    }
    if !falhas.is_empty() {
        for f in &falhas {
            eprintln!("❌ {f}");
        }
        bail!(
            "{} falha(s): a rodada ficou incompleta; rode de novo, que ela retoma do cache",
            falhas.len()
        );
    }
    Ok(())
}

/// O mês corrente (UTC), pela duração média do mês: na virada pode errar por um ou dois dias, e aí a lista do mês que
/// começa vem vazia, que é aceita, ou entra na rodada seguinte.
fn mes_corrente() -> (u32, u32) {
    let meses = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_secs() / 2_629_746) as u32;
    (1970 + meses / 12, meses % 12 + 1)
}

fn meses_ate(fim: (u32, u32)) -> impl Iterator<Item = (u32, u32)> {
    (ANO_MINIMO..=fim.0)
        .flat_map(|ano| (1..=12).map(move |mes| (ano, mes)))
        .take_while(move |m| *m <= fim)
}

fn titulo((ano, numero): Id) -> String {
    format!("Acórdão CAT/GO nº {numero}/{ano}")
}

fn arquivo(titulo: &str) -> String {
    format!("{}.md", mddoc::slug(titulo))
}

fn sairam_da_fonte(dir: &Path, da_fonte: &BTreeSet<String>) -> Result<Vec<String>> {
    let mut nomes = Vec::new();
    for e in std::fs::read_dir(dir)? {
        let nome = e?.file_name().to_string_lossy().into_owned();
        if nome.ends_with(".md") && !da_fonte.contains(&nome) {
            nomes.push(nome);
        }
    }
    nomes.sort();
    Ok(nomes)
}

// ───────────────────────────── rede ─────────────────────────────

/// Uma página do site, da rede (e gravada no cache, já em UTF-8) ou, no `--usecache`, do cache. Só vale, e só vai para o
/// cache, a página que `inteira` reconhece: o ASP pode responder 200 com um erro no meio.
fn pagina(
    agente: Option<&ureq::Agent>,
    data_dir: &str,
    chave: &str,
    url: &str,
    codificacao: &'static Encoding,
    inteira: fn(&str) -> bool,
) -> Result<String> {
    let Some(agente) = agente else {
        return cache::read(data_dir, CACHE, chave)
            .ok_or_else(|| anyhow!("cache miss para {chave} (modo --usecache, sem rede)"));
    };
    let mut espera = ESPERA;
    let mut ultimo = anyhow!("sem tentativa");
    for tentativa in 1..=TENTATIVAS {
        sleep(CORTESIA);
        match agente
            .get(url)
            .call()
            .and_then(|mut r| r.body_mut().read_to_vec())
        {
            Ok(b) => {
                let html = codificacao.decode(&b).0.into_owned();
                if inteira(&html) {
                    cache::write(data_dir, CACHE, chave, &html);
                    return Ok(html);
                }
                ultimo = anyhow!("a página veio cortada ou não é a esperada");
            }
            Err(e) => ultimo = anyhow!(e),
        }
        if tentativa < TENTATIVAS {
            eprintln!(
                "⚠️  {chave}: tentativa {tentativa} falhou ({ultimo}); de novo em {espera:?}"
            );
            sleep(espera);
            espera *= 2;
        }
    }
    Err(anyhow!("{url}: {TENTATIVAS} tentativas falharam: {ultimo}"))
}

/// As páginas da busca acabam todas na inclusão do rodapé, que o servidor não resolve.
fn da_busca(html: &str) -> bool {
    html.contains("007Foot.asp")
}

// ───────────────────────────── a lista ─────────────────────────────

/// Os comentários das páginas trazem linhas e campos de verdade, desligados.
static COMENTARIO: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?s)<!--.*?-->").unwrap());
/// Uma linha da lista: o processo, a posição na lista e o número do acórdão.
static LINHA: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(concat!(
        r#"onClick="fReport\('(\d+)'\)"[^>]*>\s*<td[^>]*>\s*<strong>\s*(\d+)\s*</strong>\s*</td>"#,
        r"\s*<td[^>]*>\s*<strong>([^<]*)</strong>"
    ))
    .unwrap()
});
/// "00012/26": o número e o ano do acórdão.
static NUMERO: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^0*(\d+)/(\d{2})$").unwrap());

#[derive(Debug, Clone, PartialEq)]
struct Linha {
    processo: String,
    acordao: String,
}

/// (ano, número) do acórdão; `None` também quando o ano está errado na fonte.
fn id(acordao: &str) -> Option<Id> {
    id_ate(acordao, mes_corrente().0)
}

fn id_ate(acordao: &str, ano_corrente: u32) -> Option<Id> {
    let c = NUMERO.captures(acordao)?;
    let id = (2000 + c[2].parse::<u32>().ok()?, c[1].parse().ok()?);
    (id.0 <= ano_corrente && !ANO_ERRADO.contains(&id)).then_some(id)
}

fn url_da_lista(ano: u32, mes: u32, pagina: u32) -> String {
    let ultimo_dia = match mes {
        2 if ano.is_multiple_of(4) => 29,
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        _ => 31,
    };
    format!(
        "{BUSCA}PautaProcesso.listarProcessos()&PautaProcesso.DataInicial=01/{mes:02}/{ano}\
         &PautaProcesso.DataFinal={ultimo_dia}/{mes:02}/{ano}&PautaProcesso.Fase=99&page={pagina}"
    )
}

/// As linhas do mês, sem repetição, e quantas faltam. `None` = o mês não está no cache (só no `--usecache`).
///
/// O site desempata os julgados do mesmo dia de um jeito a cada pedido: um acórdão sai em duas páginas, e outro, em
/// nenhuma (115 das 9.867 linhas na 1ª coleta). A linha repetida denuncia a que falta, e o mês é lido de novo até a conta
/// fechar.
fn ler_mes(
    agente: Option<&ureq::Agent>,
    data_dir: &str,
    ano: u32,
    mes: u32,
) -> Result<Option<(Vec<Linha>, usize)>> {
    let (mut linhas, mut total) = (Vec::new(), 0);
    for vez in 1..=MAX_LEITURAS {
        let Some(lidas) = uma_leitura(agente, data_dir, ano, mes, vez)? else {
            if vez == 1 {
                return Ok(None);
            }
            break;
        };
        total = lidas.len();
        for l in lidas {
            if !linhas.contains(&l) {
                linhas.push(l);
            }
        }
        if linhas.len() >= total {
            break;
        }
    }
    let faltam = total.saturating_sub(linhas.len());
    Ok(Some((linhas, faltam)))
}

/// Uma leitura do mês, de todas as páginas. `None` = não está no cache (só no `--usecache`).
fn uma_leitura(
    agente: Option<&ureq::Agent>,
    data_dir: &str,
    ano: u32,
    mes: u32,
    vez: u32,
) -> Result<Option<Vec<Linha>>> {
    let mut linhas = Vec::new();
    for n in 1.. {
        let chave = match vez {
            1 => format!("lista-{ano}-{mes:02}-p{n}"),
            _ => format!("lista-{ano}-{mes:02}-v{vez}-p{n}"),
        };
        if agente.is_none() && n == 1 && cache::read(data_dir, CACHE, &chave).is_none() {
            return Ok(None);
        }
        let url = url_da_lista(ano, mes, n);
        let html = pagina(agente, data_dir, &chave, &url, WINDOWS_1252, da_busca)?;
        juntar_pagina(&html, &mut linhas).with_context(|| format!("página {n}"))?;
        // Nunca se pede além da última página: o site repete a última.
        if !html.contains(&format!("fPage({})", n + 1)) {
            break;
        }
    }
    Ok(Some(linhas))
}

/// Acrescenta as linhas de uma página às do mês. A coluna "N" segue de 1 ao fim do mês: um salto é linha ou página
/// perdida.
fn juntar_pagina(html: &str, linhas: &mut Vec<Linha>) -> Result<()> {
    let html = COMENTARIO.replace_all(html, "");
    let antes = linhas.len();
    for c in LINHA.captures_iter(&html) {
        let n: usize = c[2].parse()?;
        if n != linhas.len() + 1 {
            bail!("a linha {n} da lista vem depois da {}", linhas.len());
        }
        linhas.push(Linha {
            processo: c[1].to_string(),
            acordao: c[3].trim().to_string(),
        });
    }
    let na_pagina = html.matches("fReport('").count();
    let lidas = linhas.len() - antes;
    if lidas != na_pagina {
        bail!("{na_pagina} linhas na página, mas só {lidas} reconhecidas");
    }
    if lidas == 0 && !html.contains("Não existe Processo para esta solicitação") {
        bail!("nem linhas nem o aviso de que não há processo");
    }
    Ok(())
}

/// O processo de cada acórdão. A linha repetida (o mesmo número e o mesmo processo) conta uma vez.
fn donos(linhas: &[Linha], fora: &mut Vec<String>) -> BTreeMap<Id, String> {
    let mut donos: BTreeMap<Id, String> = BTreeMap::new();
    for l in linhas {
        let Some(id) = id(&l.acordao) else {
            fora.push(format!(
                "processo {}: o número do acórdão na lista é \"{}\"",
                l.processo, l.acordao
            ));
            continue;
        };
        let dono = donos.entry(id).or_insert_with(|| l.processo.clone());
        if *dono != l.processo {
            fora.push(de_dois_processos(id, dono, &l.processo));
        }
    }
    donos
}

fn de_dois_processos(id: Id, dono: &str, outro: &str) -> String {
    format!(
        "{}: o número está em dois processos; fica o do {dono}, e não o do {outro}",
        titulo(id)
    )
}

// ───────────────────────────── a ficha ─────────────────────────────

static LINHA_DA_FICHA: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?s)<tr[^>]*>\s*<td[^>]*>(.*?)</td>\s*<td[^>]*>(.*?)</td>\s*</tr>").unwrap()
});
static JULGAMENTO: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"Data do Julgamento:\s*(\d{2}/\d{2}/\d{4})").unwrap());

/// Um julgamento do processo: os campos da tabela, em texto.
struct Bloco {
    /// A "Data do Julgamento", a mesma da lista.
    data: Data,
    campos: BTreeMap<String, String>,
}

impl Bloco {
    fn campo(&self, nome: &str) -> Option<&str> {
        self.campos
            .get(nome)
            .map(String::as_str)
            .filter(|v| !v.is_empty())
    }

    fn exigir(&self, nome: &str) -> Result<&str> {
        self.campo(nome)
            .ok_or_else(|| anyhow!("sem o campo \"{nome}\""))
    }

    fn id(&self) -> Option<Id> {
        id(self.campo("Nº do Acórdão")?)
    }
}

fn url_da_ficha(processo: &str) -> String {
    format!("{BUSCA}PautaProcesso.consultarProcesso%28%29&PautaProcesso.NumeroProcesso={processo}")
}

/// Os julgamentos do processo: do cache, se a ficha de lá serve ([`do_cache`]), ou da rede.
fn ficha(
    agente: Option<&ureq::Agent>,
    data_dir: &str,
    processo: &str,
    ids: &[Id],
) -> Result<Vec<Bloco>> {
    let chave = format!("ficha-{processo}");
    if agente.is_some()
        && let Some(blocos) = do_cache(data_dir, &chave, ids)
    {
        return Ok(blocos);
    }
    let url = url_da_ficha(processo);
    let html = pagina(agente, data_dir, &chave, &url, WINDOWS_1252, |h| {
        da_busca(h) && JULGAMENTO.is_match(h)
    })?;
    Ok(blocos(&html))
}

/// A ficha do cache, quando ela serve: inteira, e com a ementa e a decisão de cada acórdão pedido. Não serve a que ficou
/// cortada numa queda, nem a baixada antes de o processo ganhar o acórdão ou de o site preencher os campos dele.
fn do_cache(data_dir: &str, chave: &str, ids: &[Id]) -> Option<Vec<Bloco>> {
    let html = cache::read(data_dir, CACHE, chave).filter(|h| da_busca(h))?;
    let blocos = blocos(&html);
    let completo = |b: &Bloco| {
        ["Ementa", "Decisão/Resolução"]
            .iter()
            .all(|c| b.campo(c).is_some())
    };
    ids.iter()
        .all(|id| blocos.iter().any(|b| b.id() == Some(*id) && completo(b)))
        .then_some(blocos)
}

fn blocos(html: &str) -> Vec<Bloco> {
    let html = COMENTARIO.replace_all(html, "");
    let mut out = Vec::new();
    for parte in html.split("<table").skip(1) {
        let Some(data) = JULGAMENTO.captures(parte).and_then(|c| data(&c[1])) else {
            continue;
        };
        let linhas = parte.split_once("</thead>").map_or(parte, |(_, l)| l);
        let campos = LINHA_DA_FICHA
            .captures_iter(linhas)
            .map(|c| {
                let nome = texto(&c[1]).trim_end_matches(':').trim_end().to_string();
                (nome, texto(&c[2]))
            })
            .collect();
        out.push(Bloco { data, campos });
    }
    out
}

/// O texto de um campo. A quebra de linha do fonte separa os itens da ementa; o U+000B é a quebra manual colada do Word.
fn texto(html: &str) -> String {
    let opcoes = Opcoes {
        quebras_do_fonte: true,
        ..Default::default()
    };
    html_para_texto(&html.replace('\u{b}', "\n"), opcoes)
}

fn data(s: &str) -> Option<Data> {
    let mut p = s.split('/').map(|n| n.parse().ok());
    let (dia, mes, ano) = (p.next()??, p.next()??, p.next()??);
    Some((ano, mes, dia))
}

fn por_extenso((ano, mes, dia): Data) -> String {
    format!("{dia:02}/{mes:02}/{ano}")
}

struct Acordao {
    doc: Doc,
    com_resultado: bool,
}

/// Os acórdãos de uma ficha, de 2020 em diante (D-CATGO-3): os que a lista pediu e os outros que ela traz.
fn da_ficha(
    processo: &str,
    pedidos: &[Id],
    blocos: &[Bloco],
    donos: &mut BTreeMap<Id, String>,
    lidos: &mut BTreeMap<Id, Acordao>,
    fora: &mut Vec<String>,
) {
    for &id in pedidos {
        if !blocos
            .iter()
            .any(|b| b.id() == Some(id) && b.data.0 >= ANO_MINIMO)
        {
            fora.push(format!(
                "{}: a ficha do processo {processo} não o traz",
                titulo(id)
            ));
        }
    }
    let nomes = nomes(blocos);
    for b in blocos {
        let Some(id) = b.id().filter(|_| b.data.0 >= ANO_MINIMO) else {
            continue;
        };
        let dono = donos.entry(id).or_insert_with(|| processo.to_string());
        if dono != processo {
            // O da lista já foi avisado; aqui só entra o acórdão que a lista não mostrou.
            let aviso = de_dois_processos(id, dono, processo);
            if !fora.contains(&aviso) {
                fora.push(aviso);
            }
            continue;
        }
        let a = match acordao(processo, id, b, blocos, &nomes) {
            Ok(a) => a,
            Err(e) => {
                fora.push(format!("{} (processo {processo}): {e}", titulo(id)));
                continue;
            }
        };
        match lidos.entry(id) {
            Entry::Vacant(v) => {
                v.insert(a);
            }
            Entry::Occupied(o) if o.get().doc != a.doc => fora.push(format!(
                "{}: duas versões diferentes na ficha do processo {processo}; fica a primeira",
                titulo(id)
            )),
            Entry::Occupied(_) => {}
        }
    }
}

/// O campo das partes corta o nome comprido, a partir de 39 caracteres, às vezes no meio da palavra.
const NOME_CORTADO: usize = 39;
/// O resto do nome cortado, no texto: "E OLIVEIRA", "DE TAL FILHO".
const RESTO_DO_NOME: &str = r"(?-i:(?:\s+(?:(?i:d[aeo]s?|e)\s+)?\p{Lu}\p{L}+)*)";
/// A empresa das partes, que fica quando o texto a repete. O "SA" sem ponto é também um sobrenome.
static EMPRESA: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)\b(?:ltda|limitada|eireli|s\s?[./]\s?a)\b").unwrap());

/// O que vem antes de uma lista de partes no texto: "excluir da lide os solidários FULANO DE TAL, FICTÍCIA LTDA e …".
static ANTES_DA_LISTA: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"\b(?:solid[áa]ri[oa]s?|passivos?|coobrigad[oa]s?|administrativos|contadores|lide)[\s,:]+",
    )
    .unwrap()
});
static ENTRE_PARTES: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"[,;]|\se\s|\sexceto\s").unwrap());
/// "O espólio de Fulano de Tal". Em maiúsculas, "ESPÓLIO DA BASE DE CÁLCULO" não é um nome.
static ESPOLIO: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"\b[Ee]sp[óo]lio\s+(?:de\s+)?(\p{Lu}[\p{L}'’]+(?:\s+(?:(?i:d[aeo]s?|e)\s+)?\p{Lu}[\p{L}'’]+)+)")
        .unwrap()
});

fn espolio(texto: &str) -> Vec<Regex> {
    ESPOLIO
        .captures_iter(texto)
        .flat_map(|c| pessoas([c.get(1).unwrap().as_str()]))
        .collect()
}

/// As pessoas que a decisão põe numa lista de partes, em maiúsculas, no meio das empresas: o campo das partes corta a lista
/// comprida, e o kit só lê a que não tem empresa. Na ementa, o que vem em maiúsculas é também a matéria.
fn das_listas(decisao: &str) -> Vec<Regex> {
    let mut nomes = Vec::new();
    for m in ANTES_DA_LISTA.find_iter(decisao) {
        let lista: Vec<&str> = decisao[m.end()..]
            .split_whitespace()
            .take_while(|p| {
                !p.contains(char::is_lowercase)
                    || ["e", "de", "da", "do", "das", "dos", "exceto"].contains(p)
            })
            .collect();
        nomes.extend(pessoas(
            ENTRE_PARTES
                .split(&lista.join(" "))
                .filter(|p| !EMPRESA.is_match(p)),
        ));
    }
    nomes
}

/// Os nomes de pessoa das partes e dos advogados, de todos os julgamentos do processo (a grafia muda de um para o outro),
/// e os de quem a ementa ou a decisão de um deles apresenta, do mais comprido ao mais curto.
fn nomes(blocos: &[Bloco]) -> Vec<Regex> {
    let mut partes: Vec<&str> = blocos
        .iter()
        .flat_map(|b| ["Sujeito Passivo", "Advogado"].map(|c| b.campo(c).unwrap_or_default()))
        // O CPF às vezes vem colado ao nome.
        .flat_map(|v| v.split(|c: char| matches!(c, ',' | ':') || c.is_ascii_digit()))
        .map(|p| p.trim_matches([' ', '-', '.']))
        .filter(|p| !EMPRESA.is_match(p))
        .collect();
    partes.sort_by_key(|p| (std::cmp::Reverse(p.len()), *p));
    partes.dedup();
    let mut nomes = Vec::new();
    for p in partes {
        match p.rsplit_once(' ') {
            Some((inteiras, _)) if p.chars().count() >= NOME_CORTADO => {
                nomes.extend(
                    pessoas([inteiras])
                        .iter()
                        .map(|n| Regex::new(&format!("{}{RESTO_DO_NOME}", n.as_str())).unwrap()),
                );
            }
            _ => nomes.extend(pessoas([p])),
        }
    }
    for b in blocos {
        let [ementa, decisao] =
            ["Ementa", "Decisão/Resolução"].map(|c| b.campo(c).unwrap_or_default());
        nomes.extend(pessoas_do_texto(ementa));
        nomes.extend(pessoas_do_texto(decisao));
        nomes.extend(espolio(ementa));
        nomes.extend(espolio(decisao));
        // O despacho, sem número, é um texto comprido: "cobra-se do sujeito passivo MULTA FORMAL".
        if b.id().is_some() {
            nomes.extend(das_listas(decisao));
        }
    }
    nomes.sort_by_key(|n| std::cmp::Reverse(n.as_str().len()));
    nomes
}

/// O número do recurso, no fim do campo: "Recurso Voluntário 0268/20".
static NUMERO_DO_RECURSO: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\s+\d+/\d{2,4}$").unwrap());

fn acordao(processo: &str, id: Id, b: &Bloco, todos: &[Bloco], nomes: &[Regex]) -> Result<Acordao> {
    let numero = b.exigir("Nº do Acórdão")?;
    // Antes da manchete e do resultado, que cortam o texto.
    let mut marcas = Marcas::default();
    let mut limpo = |s: &str| marcas.tirar(&sem_dados_pessoais(s, nomes));
    let ementa = &limpo(b.exigir("Ementa")?);
    let decisao = limpo(&decisao(b.exigir("Decisão/Resolução")?));
    let (recurso, orgao) = (b.exigir("Recurso")?, b.exigir("Órgão Julgador")?);
    // Com vista ou adiamento, o julgamento acaba noutra sessão: essa é a data do acórdão (§4.2 do estudo).
    let julgado = b
        .campo("Data efetiva do Julgamento")
        .and_then(data)
        .unwrap_or(b.data);

    let resultado = resultado(&decisao);
    let mut primeira = match &resultado {
        Some(r) => format!("Resultado: {r}."),
        None => {
            let c = decisao
                .split_once("decidiu, ")
                .map_or(&*decisao, |(_, c)| c);
            format!("Decisão: {}", com_ponto(c))
        }
    };
    let tipo = NUMERO_DO_RECURSO.replace(recurso, "");
    primeira.push_str(&format!(" {tipo}"));
    // "Recurso do Contribuinte para o Conselho Superior" já diz o órgão.
    if !tipo.ends_with(orgao) {
        primeira.push_str(&format!("; {orgao}"));
    }
    primeira.push('.');
    let votos = votacao(&decisao);
    if !votos.is_empty() {
        primeira.push_str(&format!(" Votação: {votos}."));
    }
    primeira.push_str(&format!(" Julgamento: {}.", por_extenso(julgado)));

    let mut corpo = vec![
        format!("Processo: {processo}"),
        format!("Recurso: {recurso}"),
        format!("Órgão julgador: {orgao}"),
        format!("Data do julgamento: {}", por_extenso(julgado)),
    ];
    if let Some(v) = b.campo("Sujeito Passivo") {
        let solidarios = if v.contains("SOLIDÁRIO") {
            " e responsável(is) solidário(s)"
        } else {
            ""
        };
        corpo.push(format!("Sujeito passivo: o contribuinte{solidarios}"));
    }
    for (rotulo, campo) in [
        ("Conselheiro relator", "Conselheiro Relator"),
        ("Autor do voto", "Autor do Voto"),
    ] {
        if let Some(v) = b.campo(campo) {
            corpo.push(format!("{rotulo}: {v}"));
        }
    }
    let outros: Vec<String> = todos
        .iter()
        .filter_map(|o| Some((o.id().filter(|&i| i != id)?, o)))
        .map(|(i, o)| {
            let orgao = o.campo("Órgão Julgador").unwrap_or("CAT");
            format!("{} ({orgao}, {})", titulo(i), por_extenso(o.data))
        })
        .collect();
    if !outros.is_empty() {
        corpo.push(format!(
            "Outros acórdãos do processo: {}",
            outros.join("; ")
        ));
    }
    corpo.push(format!("\nEMENTA\n{ementa}\n\nDECISÃO\n{decisao}"));

    let link = format!(
        "{}#:~:text={}",
        url_da_ficha(processo),
        numero.replace('/', "%2F")
    );
    let mut h = mddoc::cabecalho_jurisprudencia(&titulo(id), &manchete(ementa), &link);
    let (mut resumo, mut corpo) = (format!("{primeira}\n\n{ementa}"), corpo.join("\n"));
    marcas.fechar(&mut [&mut h.ementa, &mut resumo, &mut corpo]);
    Ok(Acordao {
        com_resultado: resultado.is_some(),
        doc: (h, Some(resumo), corpo),
    })
}

fn com_ponto(s: &str) -> String {
    let s = s.trim_end();
    if s.ends_with('.') {
        s.to_string()
    } else {
        format!("{s}.")
    }
}

// ───────────────────────────── a ementa ─────────────────────────────

/// O 1º item numerado da ementa ("1. Não se declara…", "I - …") ou a 1ª quebra de linha.
static PRIMEIRO_ITEM: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\n|(?:^|\s)(?:1\s*[.\-–)]|I\s*[\-–)])\s*\S").unwrap());

/// O campo `ementa` (D-CATGO-7): o texto antes do 1º item, em frases inteiras até [`MANCHETE_MAX`]. Se isso der menos de
/// 20 caracteres ("ICMS."), a conta segue pela ementa.
fn manchete(ementa: &str) -> String {
    let inicio = PRIMEIRO_ITEM
        .find(ementa)
        .map_or(ementa, |m| &ementa[..m.start()])
        .trim();
    let corrido = ementa.replace('\n', " ");
    let base = if inicio.chars().count() < 20 {
        corrido.trim()
    } else {
        inicio
    };
    let mut out = String::new();
    for f in frases(base) {
        if !out.is_empty() {
            if out.chars().count() + f.chars().count() + 1 > MANCHETE_MAX {
                break;
            }
            out.push(' ');
        }
        out.push_str(f);
    }
    // Uma frase só, mais longa que o limite: corta na palavra.
    if out.chars().count() > MANCHETE_MAX {
        let cortado: String = out.chars().take(MANCHETE_MAX).collect();
        let fim = cortado.rfind(' ').unwrap_or(cortado.len());
        out = format!("{}…", sem_marca_partida(&cortado[..fim]));
    }
    out
}

/// As frases: acabam no ponto e vírgula ou no ponto antes de um espaço, salvo o ponto que vem de um número ("1. Não se
/// declara") ou de uma letra solta ("José A. Tal") e o da abreviatura, seguido de minúscula ou número ("do art. 71").
fn frases(s: &str) -> Vec<&str> {
    let c: Vec<(usize, char)> = s.char_indices().collect();
    let letra = |i: usize| !c[i].1.is_whitespace() && !c[i].1.is_ascii_digit();
    let (mut out, mut inicio) = (Vec::new(), 0);
    for i in 2..c.len().saturating_sub(2) {
        let abreviatura =
            c[i].1 == '.' && (c[i + 2].1.is_lowercase() || c[i + 2].1.is_ascii_digit());
        if matches!(c[i].1, '.' | ';')
            && c[i + 1].1.is_whitespace()
            && letra(i - 1)
            && letra(i - 2)
            && !abreviatura
        {
            out.push(s[inicio..c[i + 1].0].trim());
            inicio = c[i + 1].0;
        }
    }
    out.push(s[inicio..].trim());
    out
}

// ───────────────────────────── a decisão ─────────────────────────────

/// Até o fim da frase: o ponto antes de uma maiúscula. "n.º 6.930", "fls. 21" e "Jr." no meio da lista de nomes não a
/// fecham; "Jr. Quanto ao mérito", sim.
const ATE_O_FIM_DA_FRASE: &str = r#"(?:[^.]|\.[^\s\p{Lu}"“]|\.\s+[^\s\p{Lu}"“])*"#;

/// "Certificamos que, conforme anotação na pauta de julgamento e nos termos da ata da sessão hoje realizada, " (ou "das
/// atas das sessões realizadas no dia 04/12/2025 e hoje, ").
static ABERTURA: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"(?i)^certificamos que, conforme anotação na pauta[^.]*?\bhoje(?:\s+realizada)?,\s*",
    )
    .unwrap()
});
static PARTICIPARAM: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(&format!(
        r"(?i:participaram do julgamento){ATE_O_FIM_DA_FRASE}\.?\s*"
    ))
    .unwrap()
});
/// O link às vezes vem com erro ("htps://", "https ://") ou falta.
static VIDEO: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)\b(?:a sessão pode ser ass\w+|link)[^.]*?(?:ht+ps?\s*://\S+\s*|:\s*$)")
        .unwrap()
});

/// A decisão sem a abertura, sem quem participou do julgamento e sem o link do vídeo (D-CATGO-7). A frase de quem
/// participou pode vir no meio, porque cada ponto votado tem a sua; a que diz o que cada um votou ("…, que votaram pela
/// ausência do dolo") fica, e também a que segue pelo ponto seguinte sem um ponto final.
fn decisao(texto: &str) -> String {
    let d = ABERTURA.replace(texto, "");
    let d = PARTICIPARAM.replace_all(&d, |c: &Captures| {
        if [" que ", " votos", "provimento"]
            .iter()
            .any(|p| c[0].contains(p))
        {
            c[0].to_string()
        } else {
            String::new()
        }
    });
    let d = VIDEO.replace_all(&d, "");
    let mut letras = d.trim().chars();
    letras
        .next()
        .map_or_else(String::new, |c| c.to_uppercase().chain(letras).collect())
}

/// O voto vencido, da palavra ao fim da frase: "Vencidos os Conselheiros … que votaram pela improcedência…".
static VENCIDOS: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(&format!(
        r"\b(?i:vencid[oa]s?|votou|votaram|voto\s+divergente|manifest(?:ou|aram)-se)\b{ATE_O_FIM_DA_FRASE}"
    ))
    .unwrap()
});
/// Como ficou a cobrança: o estado, com o auto de infração, o lançamento ou o processo logo a seguir. "Procedente a
/// impugnação ao auto de infração" é outra coisa.
static ESTADO: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(concat!(
        r"(?i)\b(parcial(?:mente)?\s+(?:im)?procedente|(?:im)?procedente\s+em\s+parte|(?:im)?procedente|",
        r"procedência\s+parcial|parcial\s+procedência|(?:im)?procedência|",
        r#"nulo(?:\s+["“”']?ab\s+initio["“”']?,?)?)(?:\s+na\s+[íi]ntegra)?\s+d?o\s+(?:presente\s+)?(auto|lançamento|processo)\b"#
    ))
    .unwrap()
});
static AB_INITIO: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)^nulo[^.;]{0,20}\bab\s+initio\b").unwrap());
/// O pedido de restituição: o "parcial provimento" de antes, o verbo e o "em parte".
static RESTITUICAO: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(concat!(
        r"(?i)(?:\b(parcial)\s+provimento\b[^.;]{0,40}?)?\b((in)?deferi(?:r|ndo|u))\b",
        r"(,?\s+(?:parcialmente|em\s+parte),?)?\s+(?:a|o\s+pedido\s+de)\s+restituição\b(\s+(?:parcial|em\s+parte)\b)?"
    ))
    .unwrap()
});
/// O verbo que diz o estado, logo antes dele: "considerar", "julgando totalmente", "declarando, de consequência,",
/// "manter a", "ficando mantida a".
static VERBO: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(concat!(
        r"(?i)\b((?:consider|julg|declar|mant|confirm|torn)\w+|(?:fica(?:ndo)?|sendo)\s+mantida)",
        r"(?:,[^,.;]{0,30},|,?\s+de\s+consequência)?(?:\s+a)?",
        r"(?:\s+(?:total|integral)mente)?\s*$"
    ))
    .unwrap()
});
/// O que vem antes do verbo, quando a decisão não fez o que ele diz: "não considerar", "rejeitar o pedido de julgar".
static RECUSADO: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(concat!(
        r"(?i)(?:\bn[ãa]o|\b(?:pedido|preliminar|arguição|tese|pretensão)\b[^.;,]{0,60}\b(?:de|para|que))",
        r"\s+(?:se\s+)?$"
    ))
    .unwrap()
});
/// A decisão de baixo que esta manteve, e o que vem dela até o verbo: "confirmar a sentença singular que considerou".
static MANTIDA: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(concat!(
        r"(?i)\b(?:(?:confirm|mant|restabelec|restaur|ratific)\w*(?:r|ndo)|(?:fica(?:ndo)?|sendo|foi)\s+mantid[ao])\b",
        r"(?:,[^,.;]{0,30},|\s+assim,?)?(?:\s+\w+mente)?\s+[ao]\s+(?:sentença|decisão|acórdão|julgado|despacho)\b([^.;]*)$"
    ))
    .unwrap()
});
/// "que reformou a sentença que julgou": o estado que vem depois é o que foi desfeito.
static DESFEZ: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)\b(?:reform|anul|cass|desconstitu|invalid|nul)\w*[^.;]*\bque\b").unwrap()
});
/// Na mesma frase, depois do estado: ele é de uma parte da cobrança ou de um dos autuados ("improcedente o auto de infração
/// em relação ao solidário").
static SO_DE_UMA_PARTE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(concat!(
        r"(?i)^[^.;]{0,60}?\b(?:em\s+relação|relativamente|quanto|no\s+tocante|",
        r"no\s+que\s+(?:tange|se\s+refere))\s+(?:a|à|ao|às|aos)\b"
    ))
    .unwrap()
});
/// Na mesma frase, antes do verbo: o recurso foi provido em parte. O auto que a decisão ainda chama de procedente ficou menor
/// ("dar-lhe parcial provimento para considerar procedente o lançamento no valor de …"), ou só a multa baixou.
static PROVIDO_EM_PARTE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(concat!(
        r"(?i)\b(?:parcial\s+provimento|provimento\s+parcial|",
        r"(?:em\s+parte|parcialmente)\s+[ao]\s+(?:sentença|decisão|acórdão|de\s+ofício))\b[^.;]*$"
    ))
    .unwrap()
});
/// A cobrança que acabou sem que a decisão falasse do auto: a remissão da Lei 21.410/22 e a decadência total.
static EXTINTO: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(concat!(
        r"(?i)\b((?:reconhec|declar|acolh)\w+)\s+(?:[aà]\s+)?(?:ocorrência\s+da\s+|preliminar\s+de\s+)?",
        r"(extinto\s+o|extinção\s+do|decadência\s+total\s+do)\s+(crédito\s+tributário|auto\s+de\s+infração)\b"
    ))
    .unwrap()
});
static DECADENCIA: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)\b(?:acolh|acat|reconhec|declar)\w*[^.;]{0,60}\bdecadência\b").unwrap()
});

/// O verbo é o desta decisão ("e considerar", "para indeferir"), ou o da decisão de baixo que ela manteve ("confirmar a
/// sentença singular que considerou")? `antes` é o texto que vem antes dele.
fn desta_decisao(antes: &str, verbo: &str) -> bool {
    let verbo = verbo.to_lowercase();
    if verbo.ends_with('r') || verbo.ends_with("ndo") || verbo.ends_with(" mantida") {
        return !RECUSADO.is_match(antes);
    }
    ["ou", "eve", "iu"].iter().any(|f| verbo.ends_with(f))
        && MANTIDA
            .captures(antes)
            .is_some_and(|c| !DESFEZ.is_match(&c[1]))
}

/// O resultado sobre a cobrança, só quando a decisão o diz (D-CATGO-6), com as palavras dela entre parênteses. Com dois
/// resultados diferentes, ou com um que só vale para uma parte da cobrança, `None`: o resumo repete a decisão.
fn resultado(decisao: &str) -> Option<String> {
    let d = VENCIDOS.replace_all(decisao, "");
    let mut achados: Vec<(&str, String)> = Vec::new();
    for c in ESTADO.captures_iter(&d) {
        let antes = &d[..c.get(0).unwrap().start()];
        let Some(verbo) = VERBO.captures(antes) else {
            continue;
        };
        if !desta_decisao(&antes[..verbo.get(1).unwrap().start()], &verbo[1]) {
            continue;
        }
        if SO_DE_UMA_PARTE.is_match(&d[c.get(0).unwrap().end()..]) {
            return None;
        }
        let (estado, objeto) = (c[1].to_lowercase(), c[2].to_lowercase());
        let objeto = if objeto == "auto" {
            "auto de infração"
        } else {
            &objeto
        };
        if estado.starts_with("nulo") {
            // "Nulo o processo a partir da fl. 20" devolve os autos, e não cancela a cobrança.
            if objeto != "processo" || AB_INITIO.is_match(&d[c.get(1).unwrap().start()..]) {
                achados.push((
                    "nulo",
                    format!("cobrança cancelada: o {objeto} foi declarado nulo"),
                ));
            }
            continue;
        }
        if objeto == "processo" {
            continue;
        }
        let cobranca = if estado.contains("parcial") || estado.contains("em parte") {
            "cobrança mantida em parte"
        } else if estado.starts_with("improced") {
            "cobrança cancelada"
        } else {
            "cobrança mantida"
        };
        if cobranca == "cobrança mantida" && PROVIDO_EM_PARTE.is_match(antes) {
            return None;
        }
        let o = if estado.contains("procedência") {
            "do"
        } else {
            "o"
        };
        achados.push((cobranca, format!("{cobranca} ({estado} {o} {objeto})")));
    }
    for c in RESTITUICAO.captures_iter(&d) {
        if !desta_decisao(&d[..c.get(2).unwrap().start()], &c[2]) {
            continue;
        }
        if SO_DE_UMA_PARTE.is_match(&d[c.get(0).unwrap().end()..]) {
            return None;
        }
        let em_parte = [1, 4, 5].iter().any(|&g| c.get(g).is_some());
        let r = match (c.get(3).is_some(), em_parte) {
            (true, _) => "restituição indeferida",
            (false, true) => "restituição deferida em parte",
            (false, false) => "restituição deferida",
        };
        achados.push((r, r.to_string()));
    }
    if achados.is_empty() {
        let c = EXTINTO.captures(&d)?;
        let m = c.get(0).unwrap();
        return (desta_decisao(&d[..m.start()], &c[1]) && !SO_DE_UMA_PARTE.is_match(&d[m.end()..]))
            .then(|| format!("cobrança extinta ({} {})", &c[2], &c[3]).to_lowercase());
    }
    let (classe, texto) = achados[0].clone();
    // A decadência acolhida já tirou uma parte da cobrança que a decisão chama de procedente.
    let sem_parte = classe == "cobrança mantida" && DECADENCIA.is_match(&d);
    (!sem_parte && achados.iter().all(|a| a.0 == classe)).then_some(texto)
}

static VOTACAO: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)\b(?:por|à)\s+(unanimidade|maioria)\b|\bvotação\s+(unânime)\b").unwrap()
});

/// "por unanimidade", "por maioria" ou as duas, na ordem, porque a decisão vota ponto por ponto; e o voto de desempate.
fn votacao(decisao: &str) -> String {
    let mut votos: Vec<String> = Vec::new();
    for c in VOTACAO.captures_iter(decisao) {
        let v = match c.get(1) {
            Some(m) => format!("por {}", m.as_str().to_lowercase()),
            None => "por unanimidade".to_string(),
        };
        if !votos.contains(&v) {
            votos.push(v);
        }
    }
    let mut out = votos.join(" e ");
    if !out.is_empty() && decisao.to_lowercase().contains("voto de desempate") {
        out.push_str(", com voto de desempate");
    }
    out
}

// ───────────────────────────── as súmulas ─────────────────────────────

static TR: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?s)<tr[^>]*>(.*?)</tr>").unwrap());
static TD: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?s)<td[^>]*>(.*?)</td>").unwrap());
/// O conversor escreveria o endereço do link ao lado do texto dele.
static LINK: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"</?a\b[^>]*>").unwrap());

/// As súmulas vigentes (D-CATGO-11), da tabela da página: número, enunciado, extrato, acórdão de origem e a portaria do
/// efeito vinculante. A cancelada traz "CANCELADA" na coluna do extrato, e fica de fora.
fn ler_sumulas(html: &str) -> Result<Vec<Doc>> {
    let mut docs = Vec::new();
    let mut numero = 0;
    for tr in TR.captures_iter(html) {
        let celulas: Vec<String> = TD
            .captures_iter(&tr[1])
            .map(|c| {
                html_para_texto(&LINK.replace_all(&c[1], ""), Opcoes::default()).replace('\n', " ")
            })
            .collect();
        let [n, enunciado, extrato, origem, vinculante, ..] = celulas.as_slice() else {
            continue;
        };
        numero += 1;
        if n.parse::<u32>().ok() != Some(numero) || enunciado.is_empty() {
            bail!("a linha {numero} da tabela não é a da súmula {numero} (\"{n}\")");
        }
        if extrato.to_uppercase().contains("CANCELADA") {
            continue;
        }
        let mut resumo =
            "Súmula vigente do Conselho Administrativo Tributário do Estado de Goiás".to_string();
        let mut corpo = format!("Súmula nº {numero}\n{enunciado}\n\nOrigem: {origem}");
        if !vinculante.is_empty() {
            resumo.push_str(&format!(
                ", com efeito vinculante para a Receita estadual ({vinculante})"
            ));
            corpo.push_str(&format!(
                "\nEfeito vinculante para a Subsecretaria da Receita Estadual: {vinculante}"
            ));
        }
        resumo.push_str(&format!(".\n\n{enunciado}"));
        let mut h = mddoc::cabecalho_jurisprudencia(
            &format!("Súmula CAT/GO nº {numero}"),
            enunciado,
            SUMULAS,
        );
        Marcas::default().fechar(&mut [&mut h.ementa, &mut resumo, &mut corpo]);
        docs.push((h, Some(resumo), corpo));
    }
    if docs.is_empty() {
        bail!("{SUMULAS}: a página não traz a tabela das súmulas");
    }
    Ok(docs)
}

#[cfg(test)]
mod tests {
    use super::*;

    // Páginas reais da busca do CAT, reduzidas, com os nomes das partes, dos advogados e dos conselheiros, os processos e
    // os números dos acórdãos e dos recursos trocados por fictícios.
    const LISTA: &str = include_str!("../tests/fixtures/go-cat-lista.html");
    const FICHA: &str = include_str!("../tests/fixtures/go-cat-ficha.html");
    // A tabela das súmulas com a 1, a 2 e a cancelada (a 9 da página), aqui como 3.
    const SUMULAS_HTML: &str = include_str!("../tests/fixtures/go-cat-sumulas.html");
    const PROCESSO: &str = "4010000000011";
    const VAZIA: &str =
        "<div class=\"alertMessage\">Não existe Processo para esta solicitação.<br></div>";

    fn linhas(html: &str) -> Vec<Linha> {
        let mut l = Vec::new();
        juntar_pagina(html, &mut l).unwrap();
        l
    }

    fn erro_da_lista(html: &str) -> String {
        juntar_pagina(html, &mut Vec::new())
            .unwrap_err()
            .to_string()
    }

    /// Os acórdãos da ficha de teste, com o que ficou de fora.
    fn da_ficha_de_teste(html: &str, pedidos: &[Id]) -> (BTreeMap<Id, Acordao>, Vec<String>) {
        let (mut lidos, mut fora) = (BTreeMap::new(), Vec::new());
        let mut donos: BTreeMap<Id, String> =
            pedidos.iter().map(|&i| (i, PROCESSO.into())).collect();
        da_ficha(
            PROCESSO,
            pedidos,
            &blocos(html),
            &mut donos,
            &mut lidos,
            &mut fora,
        );
        (lidos, fora)
    }

    fn doc(id: Id) -> Doc {
        let (mut lidos, fora) = da_ficha_de_teste(FICHA, &[id]);
        assert!(fora.is_empty(), "{fora:?}");
        lidos.remove(&id).unwrap().doc
    }

    fn primeira(d: &Doc) -> &str {
        d.1.as_deref().unwrap().lines().next().unwrap()
    }

    /// Uma pasta de dados só deste teste, vazia.
    fn pasta(nome: &str) -> std::path::PathBuf {
        let dir = std::env::temp_dir().join(format!("auli-go-cat-{nome}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn a_lista_traz_o_processo_e_o_numero_de_cada_linha() {
        let l = linhas(LISTA);
        // A linha comentada, com o mesmo `fReport`, não conta.
        assert_eq!(l.len(), 3);
        assert_eq!(l[0].processo, PROCESSO);
        assert_eq!(l[0].acordao, "00012/26");
        assert_eq!(l[1], l[2]);
        assert!(linhas(VAZIA).is_empty());
    }

    #[test]
    fn a_numeracao_das_linhas_segue_de_uma_pagina_para_a_outra() {
        let mut l = linhas(LISTA);
        // A mesma página de novo é o que o site devolve além da última.
        let e = juntar_pagina(LISTA, &mut l).unwrap_err().to_string();
        assert_eq!(e, "a linha 1 da lista vem depois da 3");
        let e = erro_da_lista(&LISTA.replace("<strong>2</strong>", "<strong>5</strong>"));
        assert_eq!(e, "a linha 5 da lista vem depois da 1");
    }

    #[test]
    fn a_pagina_que_nao_se_reconhece_e_erro() {
        let e = erro_da_lista(&LISTA.replace("<strong>3</strong>", "3"));
        assert_eq!(e, "3 linhas na página, mas só 2 reconhecidas");
        let e = erro_da_lista("<p>Service Unavailable</p>");
        assert!(e.starts_with("nem linhas nem o aviso"), "{e}");
    }

    #[test]
    fn a_linha_repetida_conta_uma_vez_e_o_numero_de_dois_processos_e_do_primeiro() {
        let mut l = linhas(LISTA);
        l.push(Linha {
            processo: "4010000000099".into(),
            acordao: "00012/26".into(),
        });
        l.push(Linha {
            processo: "4010000000098".into(),
            acordao: "S/N".into(),
        });
        let mut fora = Vec::new();
        let d = donos(&l, &mut fora);
        assert_eq!(
            d.into_iter().collect::<Vec<_>>(),
            [
                ((2024, 1233), "4010000000022".to_string()),
                ((2026, 12), PROCESSO.to_string())
            ]
        );
        assert_eq!(
            fora,
            [
                "Acórdão CAT/GO nº 12/2026: o número está em dois processos; fica o do 4010000000011, e não o do \
                 4010000000099",
                "processo 4010000000098: o número do acórdão na lista é \"S/N\""
            ]
        );
    }

    #[test]
    fn o_mes_junta_as_paginas_do_cache() {
        let dir = pasta("mes");
        let d = dir.to_str().unwrap();
        assert!(ler_mes(None, d, 2024, 4).unwrap().is_none());
        // O `fPage(2)` da 1ª página pede a 2ª.
        cache::write(d, CACHE, "lista-2024-04-p1", LISTA);
        let e = ler_mes(None, d, 2024, 4).unwrap_err().to_string();
        assert!(e.contains("lista-2024-04-p2"), "{e}");
        let segunda = LISTA
            .replace("<strong>1</strong>", "<strong>4</strong>")
            .replace("<strong>2</strong>", "<strong>5</strong>")
            .replace("<strong>3</strong>", "<strong>6</strong>");
        cache::write(d, CACHE, "lista-2024-04-p2", &segunda);
        // As linhas 2 e 3 são o mesmo acórdão, e a 2ª página repete a 1ª: há 2 diferentes em 6.
        let (l, faltam) = ler_mes(None, d, 2024, 4).unwrap().unwrap();
        assert_eq!((l.len(), faltam), (2, 4));
        // A leitura seguinte traz as que faltavam, e a de depois já não é pedida.
        let outra = |html: &str| {
            LINHA
                .replace_all(html, |c: &Captures| {
                    c[0].replace(&c[1], &format!("40{}", &c[2]))
                })
                .into_owned()
        };
        cache::write(d, CACHE, "lista-2024-04-v2-p1", &outra(LISTA));
        cache::write(d, CACHE, "lista-2024-04-v2-p2", &outra(&segunda));
        cache::write(d, CACHE, "lista-2024-04-v3-p1", "não é para ler");
        let (l, faltam) = ler_mes(None, d, 2024, 4).unwrap().unwrap();
        assert_eq!((l.len(), faltam), (8, 0));
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn o_ano_errado_na_fonte_nao_e_numero() {
        assert_eq!(id("00001/99"), None);
        assert_eq!(id_ate("00826/27", 2026), None);
        assert_eq!(id_ate("00826/27", 2027), Some((2027, 826)));
        assert_eq!(id_ate("00827/27", 2027), None);
    }

    #[test]
    fn a_janela_e_o_mes_inteiro() {
        assert!(url_da_lista(2024, 2, 1).ends_with(
            "PautaProcesso.listarProcessos()&PautaProcesso.DataInicial=01/02/2024&PautaProcesso.DataFinal=29/02/2024\
             &PautaProcesso.Fase=99&page=1"
        ));
        assert!(url_da_lista(2026, 2, 1).contains("DataFinal=28/02/2026"));
        assert!(url_da_lista(2026, 11, 3).contains("DataFinal=30/11/2026"));
        assert!(url_da_lista(2026, 12, 3).contains("DataFinal=31/12/2026"));
        let m: Vec<_> = meses_ate((2021, 2)).collect();
        assert_eq!(m.len(), 14);
        assert_eq!((m[0], m[13]), ((2020, 1), (2021, 2)));
        assert!(mes_corrente() >= (2026, 12));
    }

    #[test]
    fn o_acordao_do_conselho_superior() {
        let d = doc((2026, 12));
        assert_eq!(d.0.titulo, "Acórdão CAT/GO nº 12/2026");
        assert_eq!(
            d.0.ementa,
            "Processual. Recurso do Contribuinte para o Conselho Superior. Inadmissibilidade."
        );
        assert_eq!(
            d.0.link,
            "https://www.sefaz.go.gov.br/CAT/Processos/consultarProcesso/000AppBehind.asp?zion.SystemAction=\
             PautaProcesso.consultarProcesso%28%29&PautaProcesso.NumeroProcesso=4010000000011#:~:text=00012%2F26"
        );
        // O voto vencido, pela improcedência, não conta; a data é a da sessão em que o julgamento acabou.
        assert_eq!(
            primeira(&d),
            "Resultado: cobrança mantida (procedente o auto de infração). Recurso do Contribuinte para o Conselho \
             Superior. Votação: por maioria, com voto de desempate. Julgamento: 04/12/2025."
        );
        assert!(d.1.as_deref().unwrap().ends_with(
            "Inadmissibilidade.\n1. Não se conhece do recurso que não traz a divergência exigida em lei."
        ));
        assert!(d.2.starts_with(
            "Processo: 4010000000011\nRecurso: Recurso do Contribuinte para o Conselho Superior 0902/25\n\
             Órgão julgador: Conselho Superior\nData do julgamento: 04/12/2025\n\
             Sujeito passivo: o contribuinte e responsável(is) solidário(s)\nConselheiro relator: BELTRANA DE TAL\nAutor do voto: CONSELHEIRO SEGUNDO \
             JUNIOR\nOutros acórdãos do processo: Acórdão CAT/GO nº 1232/2024 (2ª Câmara, 10/04/2024); Acórdão CAT/GO \
             nº 1999/2019 (1ª Câmara, 17/09/2019)\n\nEMENTA\nProcessual."
        ), "{}", d.2);
        assert!(d.2.contains(
            "\n\nDECISÃO\nO Conselho Superior do Conselho Administrativo Tributário, integrado pela"
        ));
        assert!(
            d.2.ends_with("nos termos do Decreto n.º 6.930/09."),
            "{}",
            d.2
        );
    }

    #[test]
    fn o_acordao_da_camara_com_dois_pontos_votados() {
        let d = doc((2024, 1232));
        assert_eq!(
            primeira(&d),
            "Resultado: cobrança mantida (procedente o auto de infração). Recurso Voluntário; 2ª Câmara. Votação: por \
             unanimidade. Julgamento: 10/04/2024."
        );
        // Quem participou, no meio da decisão, sai, e o mérito fica.
        assert!(d.2.contains("arguida pela autuada. Quanto ao mérito, também"));
        assert!(!d.2.contains("Autor do voto") && !d.2.contains("Advogado"));
        // Os itens da ementa ficam em linhas.
        assert!(d.2.contains("singular mantida.\n1. Não se declara"));
        assert!(d.0.ementa.ends_with("Decisão singular mantida."));
    }

    #[test]
    fn da_ficha_entram_os_blocos_com_numero_de_2020_em_diante() {
        // O 1232/2024 não foi pedido, mas está na ficha; a decisão sem número, o despacho, a sentença e o de 2019, não.
        let (lidos, fora) = da_ficha_de_teste(FICHA, &[(2026, 12)]);
        assert_eq!(
            lidos.keys().copied().collect::<Vec<_>>(),
            [(2024, 1232), (2026, 12)]
        );
        assert!(fora.is_empty(), "{fora:?}");
        let (_, fora) = da_ficha_de_teste(FICHA, &[(2026, 12), (2026, 13)]);
        assert_eq!(
            fora,
            ["Acórdão CAT/GO nº 13/2026: a ficha do processo 4010000000011 não o traz"]
        );
    }

    #[test]
    fn um_registro_com_problema_nao_leva_os_outros() {
        let sem_ementa = FICHA.replace(">Processual. Recurso do Contribuinte para o Conselho Superior. Inadmissibilidade.\n\n1. Não se conhece do recurso que não traz a divergência exigida em lei.<", "><");
        let (lidos, fora) = da_ficha_de_teste(&sem_ementa, &[(2026, 12)]);
        assert_eq!(lidos.len(), 1);
        assert_eq!(
            fora,
            ["Acórdão CAT/GO nº 12/2026 (processo 4010000000011): sem o campo \"Ementa\""]
        );
        // O número que a lista deu a outro processo.
        let (mut lidos, mut fora) = (BTreeMap::new(), Vec::new());
        let mut donos = BTreeMap::from([((2026, 12), "4010000000099".to_string())]);
        da_ficha(
            PROCESSO,
            &[],
            &blocos(FICHA),
            &mut donos,
            &mut lidos,
            &mut fora,
        );
        assert_eq!(lidos.keys().copied().collect::<Vec<_>>(), [(2024, 1232)]);
        assert_eq!(fora.len(), 1);
        assert!(fora[0].contains("fica o do 4010000000099"), "{fora:?}");
    }

    #[test]
    fn a_ficha_do_cache_so_serve_inteira_e_com_todos_os_pedidos() {
        let dir = pasta("ficha");
        let d = dir.to_str().unwrap();
        let serve = |html: &str, ids: &[Id]| {
            cache::write(d, CACHE, "ficha-1", html);
            do_cache(d, "ficha-1", ids).is_some()
        };
        assert!(serve(FICHA, &[(2026, 12), (2024, 1232)]));
        assert!(!serve(FICHA, &[(2026, 12), (2026, 13)]));
        // Cortada depois do acórdão pedido: o que falta são os outros julgamentos.
        let corte = FICHA.find("01232/24").unwrap();
        assert!(!serve(&FICHA[..corte], &[(2026, 12)]));
        // O acórdão estava lá, mas ainda sem a ementa.
        let sem_ementa = FICHA.replace("Ementa:", "Ementa em revisão:");
        assert!(!serve(&sem_ementa, &[(2026, 12)]));
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn os_nomes_de_pessoa_das_partes_saem() {
        let ficha = |partes: &str, decisao: &str| {
            let html = FICHA
                .replace(
                    "EMPRESA FICTÍCIA COMÉRCIO LTDA - SOLIDÁRIOS: FULANA DE TAL, SICRANO DE TAL 12345678909 - .",
                    partes,
                )
                .replace("Preliminar de nulidade do", "CNPJ 11.222.333/0001-81. Nulidade do")
                .replace("<td>FULANO DE TAL</td>", "<td>FULANO DE TAL (CNPJ 11.444.777/0001-61)</td>")
                .replace("arguida pela autuada", decisao);
            let (lidos, _) = da_ficha_de_teste(&html, &[(2024, 1232)]);
            lidos[&(2024, 1232)].doc.clone()
        };
        let d = ficha(
            "JANDIRA PRIMEIRA DE TAL - SOLIDÁRIOS: FICTÍCIA S CALCADOS E ESPORTES LTDA, OTACÍLIO SEGUNDO - .",
            "arguida por Jandira Primeira Tal (CPF 123.456.789-09), dona do veículo de placa ABC1D23, por Otacilio Segundo, \
             por FICTÍCIA S CALCADOS E ESPORTES LTDA e pelo advogado Advogada Fictícia, vencida a Conselheira Terceira Quarta",
        );
        let limpa = "arguida por [NOME OMITIDO] (CPF [CPF 1]), dona do veículo de placa [PLACA OMITIDA], por [NOME \
                     OMITIDO], por FICTÍCIA S CALCADOS E ESPORTES LTDA e pelo advogado [NOME OMITIDO], vencida a \
                     Conselheira Terceira Quarta";
        assert!(d.2.contains(limpa), "{}", d.2);
        for campo in [&d.0.ementa, d.1.as_ref().unwrap(), &d.2] {
            assert!(campo.contains("Processual. CNPJ [CNPJ 1]."), "{campo}");
        }
        // A conta é uma só, e começa na ementa.
        assert!(d.2.contains(
            "\nSujeito passivo: o contribuinte e responsável(is) solidário(s)\nConselheiro relator: FULANO DE TAL (CNPJ [CNPJ 2])\n"
        ));
        // O CPF colado ao nome.
        let d = ficha(
            "EMPRESA FICTÍCIA LTDA - SOLIDÁRIOS: JANDIRA PRIMEIRA TAL12345678909 - .",
            "arguida por Jandira Primeira Tal",
        );
        assert!(d.2.contains("arguida por [NOME OMITIDO]"), "{}", d.2);
        let d = ficha("EMPRESA FICTÍCIA LTDA - .", "arguida pela autuada");
        assert!(
            d.2.contains("\nSujeito passivo: o contribuinte\n"),
            "{}",
            d.2
        );
        // O campo corta o nome comprido, no meio da palavra ou não; no texto ele vem inteiro, e o "de R$" não é parte dele.
        for (cortado, inteiro) in [
            (
                "JANDIRA PRIMEIRA FICTÍCIA DE TAL E OLIVE",
                "JANDIRA PRIMEIRA FICTÍCIA DE TAL E OLIVEIRA",
            ),
            (
                "JANDIRA PRIMEIRA SEGUNDA FICTÍCIA TAL DE",
                "Jandira Primeira Segunda Fictícia Tal de Terceira Quarta",
            ),
        ] {
            let d = ficha(
                &format!("{cortado} - ."),
                &format!("arguida por {inteiro} de R$ 10,00"),
            );
            assert!(
                d.2.contains("arguida por [NOME OMITIDO] de R$ 10,00"),
                "{}",
                d.2
            );
        }
    }

    /// A manchete acaba na primeira quebra de linha, e o resultado é lido até um ponto.
    #[test]
    fn o_numero_sai_antes_do_que_corta_o_texto() {
        let html = FICHA
            .replace("Preliminar de nulidade do", "CPF 529.982.247-\n25. Nulidade do")
            .replace(
                "a sentença singular que considerou procedente o auto de infração",
                "a sentença singular que, quanto ao sócio de CPF 111.444.777-35, considerou improcedente o auto de \
                 infração; e considerar procedente o auto de infração",
            );
        let (lidos, _) = da_ficha_de_teste(&html, &[(2024, 1232)]);
        let (h, resumo, _) = &lidos[&(2024, 1232)].doc;
        assert!(
            h.ementa.starts_with("Processual. CPF [CPF 1]. Nulidade do"),
            "{}",
            h.ementa
        );
        // São dois resultados diferentes: o resumo repete a decisão.
        let resumo = resumo.as_ref().unwrap();
        assert!(resumo.starts_with("Decisão: "), "{resumo}");
        assert!(
            resumo.contains("quanto ao sócio de CPF [CPF 2], considerou"),
            "{resumo}"
        );
    }

    /// O campo das partes corta a lista comprida; quem ficou de fora dele aparece na decisão.
    #[test]
    fn os_nomes_que_o_campo_das_partes_cortou_tambem_saem() {
        let bloco = |numero: &str, decisao: &str| Bloco {
            data: (2026, 1, 20),
            campos: [("Nº do Acórdão", numero), ("Decisão/Resolução", decisao)]
                .map(|(c, v)| (c.to_string(), v.to_string()))
                .into(),
        };
        let limpa = |blocos: &[Bloco], t: &str| sem_dados_pessoais(t, &nomes(blocos));
        for (decisao, esperado) in [
            (
                "excluir da lide os solidários JANDIRA PRIMEIRA, FICTÍCIA & FILHOS LTDA, OTACÍLIO DE TAL e IMAGINÁRIA S/A.",
                "excluir da lide os solidários [NOME OMITIDO], FICTÍCIA & FILHOS LTDA, [NOME OMITIDO] e IMAGINÁRIA S/A.",
            ),
            (
                "excluir os solidários JANDIRA PRIMEIRA; FICTÍCIA LTDA; OTACÍLIO DE TAL, da lide.",
                "excluir os solidários [NOME OMITIDO]; FICTÍCIA LTDA; [NOME OMITIDO], da lide.",
            ),
            (
                "excluir da lide o sujeito passivo FICTÍCIA TUR PASSAGENS E TURISMO LTDA.",
                "excluir da lide o sujeito passivo FICTÍCIA TUR PASSAGENS E TURISMO LTDA.",
            ),
            (
                "excluir o espólio de Jandira Primeira da lide.",
                "excluir o espólio de [NOME OMITIDO] da lide.",
            ),
            // Em maiúsculas não é nome.
            (
                "manter o solidário na lide. ESPÓLIO DA BASE DE CÁLCULO.",
                "manter o solidário na lide. ESPÓLIO DA BASE DE CÁLCULO.",
            ),
        ] {
            assert_eq!(limpa(&[bloco("00001/26", decisao)], decisao), esperado);
        }
        // Quem a ementa ou a decisão de um julgamento apresenta sai de todos.
        let mut apresenta = bloco("00001/26", "excluir da lide o sócio Jandira Primeira.");
        apresenta.campos.insert(
            "Ementa".into(),
            "Do sócio Otacílio de Tal ao espólio de Sicrana Modelo.".into(),
        );
        assert_eq!(
            limpa(
                &[apresenta],
                "JANDIRA PRIMEIRA, OTACÍLIO DE TAL e SICRANA MODELO"
            ),
            "[NOME OMITIDO], [NOME OMITIDO] e [NOME OMITIDO]"
        );
        // O despacho não tem número, e o que nele vem depois de "sujeito passivo" pode ser a matéria.
        let despacho = bloco(
            "",
            "cobra-se do sujeito passivo MULTA FORMAL prevista em lei.",
        );
        assert_eq!(
            limpa(&[despacho], "Multa formal. MULTA FORMAL."),
            "Multa formal. MULTA FORMAL."
        );
        // O nome comprido antes do curto que ele contém.
        let curto = bloco("00001/26", "excluir o solidário JANDIRA PRIMEIRA, da lide.");
        let comprido = bloco(
            "00002/26",
            "excluir o solidário JANDIRA PRIMEIRA DE TAL, da lide.",
        );
        assert_eq!(
            limpa(&[curto, comprido], "Jandira Primeira de Tal, da lide"),
            "[NOME OMITIDO], da lide"
        );
    }

    #[test]
    fn o_resultado_sobre_a_cobranca() {
        for (decisao, esperado) in [
            (
                "conhecer do recurso, negar-lhe provimento para confirmar a sentença singular que considerou procedente \
                 o auto de infração.",
                Some("cobrança mantida (procedente o auto de infração)"),
            ),
            (
                "reformar a decisão cameral e considerar totalmente procedente o lançamento.",
                Some("cobrança mantida (procedente o lançamento)"),
            ),
            (
                "dar-lhe parcial provimento para reformar em parte a sentença singular e considerar parcialmente \
                 procedente o auto de infração no valor de R$ 1.000,00.",
                Some("cobrança mantida em parte (parcialmente procedente o auto de infração)"),
            ),
            (
                "e considerar procedente em parte o auto de infração.",
                Some("cobrança mantida em parte (procedente em parte o auto de infração)"),
            ),
            (
                "e, no mérito, manter a procedência parcial do auto de infração no valor de R$ 1.000,00.",
                Some("cobrança mantida em parte (procedência parcial do auto de infração)"),
            ),
            (
                "dar-lhe provimento para julgar improcedente o auto de infração.",
                Some("cobrança cancelada (improcedente o auto de infração)"),
            ),
            (
                "acolher a preliminar de nulidade, declarando, de consequência, nulo \"ab initio\" o processo.",
                Some("cobrança cancelada: o processo foi declarado nulo"),
            ),
            (
                "conhecer do pedido, dar-lhe provimento para deferir a restituição na forma pleiteada.",
                Some("restituição deferida"),
            ),
            (
                "conhecer do pedido, negar-lhe provimento para indeferir a restituição pleiteada.",
                Some("restituição indeferida"),
            ),
            (
                "conhecer do pedido, dar-lhe parcial provimento para deferir a restituição no valor de R$ 100,00.",
                Some("restituição deferida em parte"),
            ),
            // O voto vencido diz o contrário, e a frase dele vem depois de um número.
            (
                "manter a decisão que considerou procedente o auto de infração, Decreto n.º 6.930/09. Vencidos os \
                 Conselheiros Fulano e Beltrano Jr, para considerar improcedente o auto de infração.",
                Some("cobrança mantida (procedente o auto de infração)"),
            ),
            (
                "considerar improcedente o auto de infração, vencido o Conselheiro Fulano, para considerar procedente o \
                 lançamento. Por unanimidade de votos, rejeitar o pedido.",
                Some("cobrança cancelada (improcedente o auto de infração)"),
            ),
            // O estado que a decisão desfez não é o resultado.
            (
                "dar-lhe provimento para reformar a sentença singular que considerou nulo o auto de infração, devendo os \
                 autos retornar à Primeira Instância.",
                None,
            ),
            (
                "reformar a sentença que julgou improcedente o lançamento e considerar procedente o lançamento.",
                Some("cobrança mantida (procedente o lançamento)"),
            ),
            // Nulo a partir de um ponto: o processo volta, a cobrança não cai.
            ("declarando nulo o processo a partir da fl. 20.", None),
            (
                "declarando, de consequência, nulo o processo \"ab initio\".",
                Some("cobrança cancelada: o processo foi declarado nulo"),
            ),
            (
                "conhecer do pedido, negar-lhe provimento para confirmar o despacho que indeferiu o pedido de restituição.",
                Some("restituição indeferida"),
            ),
            // O estado é o da decisão de baixo, e só vale quando esta a manteve.
            (
                "reformar a decisão cameral e restabelecer a sentença singular que considerou improcedente o auto de \
                 infração.",
                Some("cobrança cancelada (improcedente o auto de infração)"),
            ),
            (
                "manter a decisão cameral que reformou a sentença singular e considerou improcedente o lançamento.",
                Some("cobrança cancelada (improcedente o lançamento)"),
            ),
            (
                "manter a decisão cameral que anulou a sentença que considerou procedente o auto de infração.",
                None,
            ),
            (
                "anular a sentença singular que considerou procedente o auto de infração, devendo os autos retornar.",
                None,
            ),
            (
                "confirmar a nulidade da sentença que julgou improcedente o auto de infração.",
                None,
            ),
            ("reformar o despacho que indeferiu a restituição.", None),
            (
                "homologar a desistência do recurso contra a decisão que considerou procedente o auto de infração.",
                None,
            ),
            // O pedido que a decisão não atendeu.
            (
                "rejeitar o pedido de julgar improcedente o auto de infração.",
                None,
            ),
            ("não considerar procedente o auto de infração.", None),
            // Procedente é a impugnação ou o pedido, e não o auto.
            ("julgar procedente a impugnação ao auto de infração.", None),
            ("julgar procedente o processo de restituição.", None),
            (
                "considerar procedente o pedido e improcedente o auto de infração.",
                None,
            ),
            (
                "manter o auto de infração, julgando improcedente o recurso.",
                None,
            ),
            (
                "deferir o pedido de diligência no processo de restituição.",
                None,
            ),
            // Só uma parte da cobrança.
            (
                "considerar improcedente o auto de infração em relação ao solidário.",
                None,
            ),
            (
                "acolher a preliminar de decadência no período de janeiro a junho e considerar procedente o auto de \
                 infração.",
                None,
            ),
            (
                "acolher a preliminar de decadência e julgar parcialmente procedente o auto de infração.",
                Some("cobrança mantida em parte (parcialmente procedente o auto de infração)"),
            ),
            (
                "devolver os autos. O Conselheiro Fulano de Tal manifestou-se por considerar improcedente o lançamento.",
                None,
            ),
            // As outras formas de dizer o mesmo.
            (
                "reformar a sentença singular e considerar parcial procedente o auto de infração no valor de R$ 1.000,00.",
                Some("cobrança mantida em parte (parcial procedente o auto de infração)"),
            ),
            (
                "negar-lhe provimento, ficando mantida a procedência do auto de infração.",
                Some("cobrança mantida (procedência do auto de infração)"),
            ),
            (
                "negar-lhe provimento, mantendo assim a decisão cameral que considerou procedente o auto de infração.",
                Some("cobrança mantida (procedente o auto de infração)"),
            ),
            (
                "conhecer do recurso, tornando improcedente o auto de infração.",
                Some("cobrança cancelada (improcedente o auto de infração)"),
            ),
            (
                "acolher a preliminar e declarar de consequência nulo \"ab initio\" o presente processo.",
                Some("cobrança cancelada: o processo foi declarado nulo"),
            ),
            (
                "considerar improcedente na íntegra o auto de infração.",
                Some("cobrança cancelada (improcedente o auto de infração)"),
            ),
            // Provido o recurso em parte, o auto que a decisão chama de procedente ficou menor.
            (
                "dar-lhe parcial provimento para considerar procedente o lançamento no valor de R$ 1.000,00.",
                None,
            ),
            (
                "reformar parcialmente a decisão cameral e considerar procedente o auto de infração.",
                None,
            ),
            // O parcial provimento de outra frase é de outro recurso.
            (
                "conhecer do primeiro recurso, dar-lhe parcial provimento. Conhecer do segundo e manter a sentença que \
                 considerou procedente o auto de infração.",
                Some("cobrança mantida (procedente o auto de infração)"),
            ),
            // A cobrança que acabou sem que a decisão fale do auto.
            (
                "reconhecer a extinção do crédito tributário, com fundamento no art. 1º da Lei 1/20.",
                Some("cobrança extinta (extinção do crédito tributário)"),
            ),
            (
                "acolher a preliminar de decadência total do crédito tributário.",
                Some("cobrança extinta (decadência total do crédito tributário)"),
            ),
            (
                "reformar a decisão singular, declarando extinto o crédito tributário.",
                Some("cobrança extinta (extinto o crédito tributário)"),
            ),
            (
                "reconhecer a extinção do crédito tributário em relação ao solidário.",
                None,
            ),
            (
                "rejeitar o pedido de reconhecer a extinção do crédito tributário.",
                None,
            ),
            // Dois resultados diferentes: não traduz.
            (
                "considerar improcedente o auto de infração e, no mérito do segundo, considerar procedente o auto de infração.",
                None,
            ),
            // Sem o auto nem o lançamento, "procedente" é de outra coisa.
            ("julgar procedente a impugnação.", None),
            ("decidiu que não seria improcedente o lançamento.", None),
            (
                "conhecer do recurso, dar-lhe provimento para excluir o solidário da lide.",
                None,
            ),
        ] {
            assert_eq!(resultado(decisao).as_deref(), esperado, "{decisao}");
        }
    }

    #[test]
    fn sem_resultado_o_resumo_repete_a_decisao() {
        let html = FICHA.replace(
            "confirmar a sentença singular que considerou procedente o auto de infração",
            "excluir da lide a solidária",
        );
        let (lidos, _) = da_ficha_de_teste(&html, &[(2024, 1232)]);
        let a = &lidos[&(2024, 1232)];
        assert!(!a.com_resultado);
        assert_eq!(
            primeira(&a.doc),
            "Decisão: por unanimidade de votos, rejeitar a preliminar de nulidade da peça básica, arguida pela autuada. \
             Quanto ao mérito, também por votação unânime, conhecer do recurso, negar-lhe provimento para excluir da \
             lide a solidária. Recurso Voluntário; 2ª Câmara. Votação: por unanimidade. Julgamento: 10/04/2024."
        );
    }

    #[test]
    fn a_decisao_sem_a_abertura_os_participantes_e_o_video() {
        assert_eq!(
            decisao(
                "Certificamos que, conforme anotação na pauta de julgamento e nos termos da ata da sessão hoje realizada, a \
                 Quarta Câmara decidiu, por maioria de votos, acatar a preliminar. Participaram do julgamento os \
                 Conselheiros Fulana de Tal Jr. e Beltrano de Tal Jr. E, por unanimidade, confirmar a sentença. \
                 Participaram do julgamento os Conselheiros Fulana de Tal e Beltrano de Tal, que votaram pela ausência do \
                 dolo. A sessão pode ser assistida pelo seguinte link:https://www.youtube.com/watch?v=ficticio001"
            ),
            "A Quarta Câmara decidiu, por maioria de votos, acatar a preliminar. E, por unanimidade, confirmar a sentença. \
             Participaram do julgamento os Conselheiros Fulana de Tal e Beltrano de Tal, que votaram pela ausência do \
             dolo."
        );
        assert_eq!(decisao("Outra abertura."), "Outra abertura.");
        for link in [
            "htps://www.youtube.com/watch?v=ficticio001",
            "https ://www.youtube.com/watch?v=ficticio001",
            "https: https://www.youtube.com/watch?v=ficticio001",
            "",
        ] {
            let d = format!(
                "Confirmar a sentença. A sessão pode ser assistida no seguinte link: {link}"
            );
            assert_eq!(decisao(&d), "Confirmar a sentença.", "{link}");
        }
        // Sem o ponto final, a frase de quem participou segue pelo mérito.
        let sem_ponto = "Participaram do julgamento os Conselheiros Fulana de Tal e Beltrano de Tal, e, por maioria de votos, \
                         confirmar a sentença.";
        assert_eq!(decisao(sem_ponto), sem_ponto);
    }

    #[test]
    fn a_votacao() {
        assert_eq!(
            votacao(
                "por maioria de votos, acolher… com voto de desempate… e, por votação unânime, …"
            ),
            "por maioria e por unanimidade, com voto de desempate"
        );
        assert_eq!(
            votacao("à unanimidade… por unanimidade…"),
            "por unanimidade"
        );
        assert_eq!(votacao("decidiu converter em diligência"), "");
    }

    #[test]
    fn a_manchete_e_o_comeco_da_ementa() {
        assert_eq!(
            manchete("ICMS. Obrigação principal. Procedência. 1 - Quando o art. 71 não se aplica."),
            "ICMS. Obrigação principal. Procedência."
        );
        assert_eq!(
            manchete(
                "ITCD. Obrigação principal. Doação.\nDeve ser declarado procedente o lançamento."
            ),
            "ITCD. Obrigação principal. Doação."
        );
        // Um começo curto demais segue pela ementa.
        assert_eq!(
            manchete("ICMS.\nÉ devido o imposto na saída de mercadoria."),
            "ICMS. É devido o imposto na saída de mercadoria."
        );
        // Frases inteiras até o limite; o ponto do número, o da letra solta e o da abreviatura não fecham frase.
        let longa = format!(
            "Processual. A{} fim, do art. 9. B{} fim.",
            "a".repeat(300),
            "b".repeat(300)
        );
        assert_eq!(manchete(&longa), "Processual.");
        let curta = "Processual. Sessão de José A. Tal, do art. 71 da lei. Fim.";
        assert_eq!(
            frases(curta),
            [
                "Processual.",
                "Sessão de José A. Tal, do art. 71 da lei.",
                "Fim."
            ]
        );
        // Uma frase só, longa demais: corta na palavra.
        let uma = "palavra ".repeat(100);
        let m = manchete(&uma);
        assert!(
            m.ends_with("palavra…") && m.chars().count() <= MANCHETE_MAX + 1,
            "{m}"
        );
        // O espaço de dentro da marca não é um fim de palavra.
        let uma = format!("{}ao CPF [CPF 1] tal", "palavra ".repeat(61));
        assert!(manchete(&uma).ends_with("palavra ao CPF…"), "{uma}");
    }

    #[test]
    fn as_sumulas_vigentes() {
        let s = ler_sumulas(SUMULAS_HTML).unwrap();
        let titulos: Vec<_> = s.iter().map(|d| d.0.titulo.as_str()).collect();
        assert_eq!(titulos, ["Súmula CAT/GO nº 1", "Súmula CAT/GO nº 2"]);
        assert!(
            s[0].0
                .ementa
                .starts_with("O fornecimento de alimentação, em bares")
        );
        assert_eq!(s[0].0.link, SUMULAS);
        assert!(s[0].1.as_deref().unwrap().starts_with(
            "Súmula vigente do Conselho Administrativo Tributário do Estado de Goiás, com efeito vinculante para a \
             Receita estadual (PORTARIA Nº 200/25).\n\nO fornecimento"
        ));
        assert!(s[1].1.as_deref().unwrap().starts_with(
            "Súmula vigente do Conselho Administrativo Tributário do Estado de Goiás.\n\nA infração"
        ));
        assert!(
            s[1].2.ends_with("Origem: Acórdão do CONSUP n.º 1689/2018"),
            "{}",
            s[1].2
        );
        assert!(ler_sumulas("<p>manutenção</p>").is_err());
        let salto = SUMULAS_HTML.replace("<strong>02", "<strong>05");
        assert!(ler_sumulas(&salto).is_err());
    }

    #[test]
    fn o_md_que_saiu_da_fonte_e_avisado() {
        let dir = pasta("saiu");
        for id in [(2026, 12), (2026, 13)] {
            std::fs::write(dir.join(arquivo(&titulo(id))), "x").unwrap();
        }
        let da_fonte = BTreeSet::from([arquivo(&titulo((2026, 12)))]);
        assert_eq!(
            sairam_da_fonte(&dir, &da_fonte).unwrap(),
            ["acordao-cat-go-no-13-2026.md"]
        );
        std::fs::remove_dir_all(dir).unwrap();
    }
}
