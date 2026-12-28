//! acordaos — os acórdãos da 2ª instância do TATE/RO (Tribunal Administrativo de Tributos Estaduais de Rondônia), as
//! súmulas e os enunciados dele: o par do TARF do RS, do TAT de SC e do MS e do TATE de PE, com quem divide a sigla.
//! Estudo e decisões D-TATERO-1..12: `docs/ESTUDO-RO-Consultas-Acordaos.md`.
//!
//! RECORTE (D-TATERO-1, D-TATERO-6) — a 1ª e a 2ª Câmara e a Câmara Plena, de 2020 em diante, com todos os tipos de
//! recurso. A 1ª instância, que está nos mesmos posts, fica de fora.
//!
//! FONTES (D-TATERO-2, D-TATERO-3) — de 2020 a 2023, a folha de cada acórdão nos 4 arquivos anuais da página "Consultar
//! Ementas" (Word até 2021, PDF depois); de 2024 em diante, o PDF de cada caso, pelos links dos posts do WordPress do
//! TATE. Os posts de 2021 a 2023 dão o link do PDF de cada folha (D-TATERO-11), e o PDF das Câmaras de 2023, quando tem
//! texto, o relatório e o voto. As listas vão à rede em toda rodada; o cache guarda o texto de cada arquivo, pedido uma
//! vez: o dos casos pelo (processo, órgão, mês), porque o TATE troca os PDFs de nome ("…-MASCARADO.pdf").
//!
//! IDENTIDADE (D-TATERO-4) — (órgão, número, ano) como a folha os escreve, com os erros dela: `Acórdão TATE/RO 1ª Câmara
//! nº 246/2020`. Quando outro caso já tem os mesmos três, o título leva o processo: `… nº 224/2022 (PAT
//! 20182900100001)`. O título que já está na árvore não muda de dono; ver [`titulos`].
//!
//! DOCUMENTO (D-TATERO-7, D-TATERO-8) — a folha é a mesma nos arquivos anuais e no fim de cada PDF, e o leitor é um só
//! ([`ler_folha`]). `ementa` = a manchete em maiúsculas; `## resumo` = o resultado, o recurso, o órgão, a data, a votação
//! e os valores, a ementa e a decisão, sem LLM; `## corpo` = o cabeçalho, o relatório e o voto quando há, a ementa e a
//! decisão, sem o timbre, os rodapés, as assinaturas e o "Termo de assinatura", que tem outro número. O resultado é o que
//! a decisão deixou de pé ("mantendo a decisão … PROCEDENTE", "de procedente para IMPROCEDENTE"), nunca o "provido".
//!
//! ESCANEADOS (D-TATERO-9) — o PDF de 2024 em diante que é uma imagem entra com a ementa curta da lista, o processo e o
//! mês no título e um aviso no corpo.
//!
//! PARTES (D-TATERO-12) — o nome da parte não é gravado: a linha dela diz o papel ("o contribuinte"; [`papel`]). No resto do
//! texto, o nome de pessoa vira "[NOME OMITIDO]" e a placa, "[PLACA OMITIDA]" (o [`auli_scraper_kit::pessoais`]); o CPF e o
//! CNPJ viram `[CPF 1]` e `[CNPJ 1]` ([`Marcas`]). O nome da empresa no meio do texto fica, e o de quem julga ou fala pela
//! Fazenda também.
//!
//! GUARDAS — param a rodada sem gravar nada: arquivo anual ausente ou com menos folhas que [`ANUAIS`]; menos de
//! [`MIN_CASOS`] casos de 2024 em diante nos posts; menos de [`MIN_SUMULAS`] súmulas e enunciados; [`MAX_FALHAS_SEGUIDAS`]
//! arquivos seguidos que não baixam; mais de [`MAX_FORA`] em 100 sem as marcas do acórdão.

use std::collections::{HashMap, HashSet};
use std::io::{Cursor, Read, Write};
use std::path::Path;
use std::sync::LazyLock;
use std::thread::sleep;
use std::time::Duration;

use anyhow::{Context, Result, anyhow, bail};
use regex::Regex;
use serde::Deserialize;

use auli_contract::mddoc::{self, DocHeader};
use auli_scraper_kit::html::{Opcoes, html_para_texto};
use auli_scraper_kit::http::{GetOpts, get_string};
use auli_scraper_kit::pessoais::{
    Marcas, NOME_OMITIDO, juntar_partidos, pessoas, pessoas_do_texto, sem_dados_pessoais,
};
use auli_scraper_kit::{build_agent, cache, clean, docx, pdf};

const API: &str = "https://tate.sefin.ro.gov.br/wp-json/wp/v2";
const DOCS_DIR: &str = "../data/ro/docs/acordaos";
const CACHE: &str = "acordaos";
/// Antes de cada pedido (D-FROTA-ROBOTS).
const CORTESIA: Duration = Duration::from_secs(1);
/// O maior arquivo é o anual de 2021, com ~15 MB.
const LIMITE: u64 = 80 * 1024 * 1024;
/// Os anos com arquivo de ementas e o mínimo de folhas julgadas de cada um (566, 960, 948 e 648 em 25/12/2026).
const ANUAIS: [(u32, usize); 4] = [(2020, 550), (2021, 940), (2022, 930), (2023, 630)];
/// O ano do arquivo anual cujos PDFs também são lidos, pelo relatório e o voto (D-TATERO-3).
const ANO_COM_VOTO: u32 = 2023;
/// Guarda contra lista truncada: 1.013 casos de 2024 em diante em 25/12/2026.
const MIN_CASOS: usize = 950;
/// 7 súmulas e 10 enunciados.
const MIN_SUMULAS: usize = 17;
const POSTS_POR_PEDIDO: usize = 100;
const MAX_FALHAS_SEGUIDAS: usize = 5;
/// Mais PDFs sem as marcas do acórdão que isto, em 100: o formato mudou.
const MAX_FORA: usize = 2;
/// Depois do fim do voto só vem a assinatura; mais que isto é texto, e fica no corpo.
const MAX_ASSINATURA: usize = 700;
/// O que o cache guarda no lugar do texto do PDF que é uma imagem (o cache não guarda texto vazio).
const IMAGEM: &str = "[PDF sem texto]";

type Doc = (DocHeader, Option<String>, String);

pub fn run(data_dir: &str, use_cache: bool) -> Result<()> {
    let fonte = Fonte {
        agente: (!use_cache)
            .then(|| build_agent(crate::ro::USER_AGENT, Some(Duration::from_secs(120)))),
        data_dir,
    };
    let casos = fonte.casos()?;
    let recentes: Vec<&Caso> = casos.iter().filter(|c| c.mes.0 > ANO_COM_VOTO).collect();
    if recentes.len() < MIN_CASOS {
        bail!(
            "os posts do TATE trazem {} casos de {} em diante (< {MIN_CASOS}): a lista veio truncada?",
            recentes.len(),
            ANO_COM_VOTO + 1
        );
    }
    println!(
        "📇 Posts do TATE: {} casos da 2ª instância, {} de {} em diante (o mais novo de {}).",
        casos.len(),
        recentes.len(),
        ANO_COM_VOTO + 1,
        recentes
            .iter()
            .map(|c| c.mes)
            .max()
            .map_or(String::new(), mes_ano)
    );
    let paginas = fonte.paginas()?;

    // 1) As folhas dos arquivos anuais, com o PDF do caso quando o post o tem.
    let mut rodada = Rodada::default();
    for (ano, url) in arquivos_anuais(&paginas)? {
        let texto = fonte
            .texto(&url, &url, texto_do_anual)?
            .ok_or_else(|| anyhow!("{url} não existe mais"))?;
        rodada.anual(ano, &url, &texto, &casos)?;
    }

    rodada.sem_folha(&casos);

    // 2) As súmulas e os enunciados, antes dos PDFs, que levam uma hora.
    let mut docs = Vec::new();
    for url in links_das_sumulas(&paginas)? {
        let texto = fonte
            .texto(&url, &url, texto_do_pdf)?
            .ok_or_else(|| anyhow!("{url} não existe mais"))?;
        docs.push(ler_sumula(&texto, &url).with_context(|| url.clone())?);
    }

    // 3) Os PDFs: os de 2023 completam a folha; os de 2024 em diante são o documento.
    rodada.votos(|c| fonte.texto(&c.chave_do_cache(), c.link(), texto_do_pdf))?;
    rodada.recentes(&recentes, |c| {
        fonte.texto(&c.chave_do_cache(), c.link(), texto_do_pdf)
    })?;

    let dir = Path::new(DOCS_DIR);
    std::fs::create_dir_all(dir).with_context(|| format!("criar {DOCS_DIR}"))?;
    let Rodada {
        julgados,
        escaneados,
        mut avisos,
        fora,
        falhas,
    } = rodada;
    let (julgados, copias) = sem_copias(julgados);
    let titulos = titulos(&julgados, donos(dir)?);
    println!(
        "📚 {} acórdãos ({} cópias juntadas), {} de PDF escaneado, só com a ementa da lista, e {} súmulas e enunciados.",
        julgados.len(),
        copias,
        escaneados.len(),
        docs.len()
    );
    for (j, titulo) in julgados.iter().zip(&titulos) {
        if let Err(motivo) = resultado_final(&j.folha) {
            avisos.push(format!("{titulo}: sem o resultado no resumo ({motivo})"));
        }
        docs.push(documento(j, titulo));
    }
    docs.extend(escaneados.iter().map(|c| documento_escaneado(c)));

    for a in &avisos {
        println!("⚠️  {a}");
    }
    for (rotulo, motivo) in &fora {
        eprintln!("⤫  {rotulo}: {motivo}");
    }
    let (criados, pulados) = mddoc::escrever_lote_se_ausente_com_resumo(dir, &docs)?;
    println!(
        "✅ árvore {}: {criados} novo(s), {pulados} já existente(s) (pulados). Rode `scripts/build-packs.sh ro \
         acordaos` para indexar.",
        dir.display()
    );
    if !falhas.is_empty() {
        for (rotulo, erro) in &falhas {
            eprintln!("❌ {rotulo}: {erro}");
        }
        bail!(
            "{} PDF(s) não baixaram; a próxima rodada tenta só eles",
            falhas.len()
        );
    }
    Ok(())
}

// ───────────────────────────── rede ─────────────────────────────

struct Fonte<'a> {
    /// `None` no `--usecache`.
    agente: Option<ureq::Agent>,
    data_dir: &'a str,
}

impl Fonte<'_> {
    /// Uma lista em JSON: sempre da rede (e gravada no cache) ou, no `--usecache`, do cache.
    fn lista(&self, url: &str) -> Result<String> {
        let Some(agente) = &self.agente else {
            return cache::read(self.data_dir, CACHE, url)
                .ok_or_else(|| anyhow!("cache miss para {url} (modo --usecache, sem rede)"));
        };
        sleep(CORTESIA);
        let texto = get_string(
            agente,
            url,
            &GetOpts {
                log_prefix: "RO",
                limite_bytes: Some(LIMITE),
                ..Default::default()
            },
        )?;
        cache::write(self.data_dir, CACHE, url, &texto);
        Ok(texto)
    }

    /// O texto de um arquivo: do cache, se já veio; senão da rede, e o cache guarda só o texto. `None` = 404.
    fn texto(
        &self,
        chave: &str,
        url: &str,
        extrair: fn(&[u8]) -> Result<String>,
    ) -> Result<Option<String>> {
        if let Some(t) = cache::read(self.data_dir, CACHE, chave) {
            return Ok(Some(t));
        }
        let Some(agente) = &self.agente else {
            bail!("cache miss (modo --usecache, sem rede)");
        };
        let Some(bytes) = baixar(agente, url)? else {
            return Ok(None);
        };
        let texto = extrair(&bytes)?;
        cache::write(self.data_dir, CACHE, chave, &texto);
        Ok(Some(texto))
    }

    /// Os casos da 2ª instância em todos os posts.
    fn casos(&self) -> Result<Vec<Caso>> {
        let categorias: Vec<Categoria> = serde_json::from_str(
            &self.lista(&format!("{API}/categories?per_page=100&_fields=id,name"))?,
        )
        .context("as categorias do WordPress do TATE")?;
        let mut posts: Vec<Post> = Vec::new();
        loop {
            let url = format!(
                "{API}/posts?per_page={POSTS_POR_PEDIDO}&offset={}&_fields=id,date,title,categories,content",
                posts.len()
            );
            let pagina: Vec<Post> = serde_json::from_str(&self.lista(&url)?)
                .with_context(|| format!("os posts do TATE: {url}"))?;
            let n = pagina.len();
            posts.extend(pagina);
            if n < POSTS_POR_PEDIDO {
                break;
            }
        }
        Ok(listar(posts, &categorias))
    }

    /// As páginas com os links dos arquivos anuais, das súmulas e dos enunciados.
    fn paginas(&self) -> Result<Vec<Pagina>> {
        let url = format!(
            "{API}/pages?slug=consultar-ementas,sumulas-do-tate-ro,enunciados-tate-ro&_fields=slug,content"
        );
        serde_json::from_str(&self.lista(&url)?)
            .with_context(|| format!("as páginas do TATE: {url}"))
    }
}

/// Os bytes de um arquivo, com 3 tentativas; `None` = 404.
fn baixar(agente: &ureq::Agent, url: &str) -> Result<Option<Vec<u8>>> {
    println!("Fetching: {url}");
    let mut espera = Duration::from_secs(2);
    let mut ultimo = anyhow!("sem tentativa");
    for tentativa in 1..=3 {
        sleep(CORTESIA);
        match agente
            .get(url)
            .call()
            .and_then(|mut r| r.body_mut().with_config().limit(LIMITE).read_to_vec())
        {
            Ok(b) if !b.is_empty() => return Ok(Some(b)),
            Ok(_) => ultimo = anyhow!("resposta vazia"),
            Err(ureq::Error::StatusCode(404)) => return Ok(None),
            Err(e) => ultimo = anyhow!(e),
        }
        if tentativa < 3 {
            eprintln!("⚠️  RO: tentativa {tentativa} falhou em {url} ({ultimo}); retentando…");
            sleep(espera);
            espera *= 2;
        }
    }
    Err(ultimo.context(url.to_string()))
}

/// O texto de um PDF, ou [`IMAGEM`] com o número de páginas quando ele não tem texto.
fn texto_do_pdf(bytes: &[u8]) -> Result<String> {
    if !bytes.starts_with(b"%PDF") {
        bail!("a resposta não é um PDF");
    }
    let texto = pdf::extrair(bytes)?.texto;
    Ok(
        if texto.split_whitespace().map(str::len).sum::<usize>() < 100 {
            format!("{IMAGEM} {} página(s)", texto.matches('\u{c}').count())
        } else {
            texto
        },
    )
}

/// O arquivo anual: Word até 2021, PDF depois.
fn texto_do_anual(bytes: &[u8]) -> Result<String> {
    if bytes.starts_with(b"PK") {
        docx::texto(&sem_numeracao_none(bytes)?)
    } else {
        texto_do_pdf(bytes)
    }
}

/// O `.docx` com o `document.xml` e o `numbering.xml` só, e sem o número dos níveis de formato `none`: o Word não o
/// escreve, e o [`docx`] do kit recusa o arquivo de 2020 e o de 2021 por causa dele.
fn sem_numeracao_none(docx: &[u8]) -> Result<Vec<u8>> {
    static NIVEL: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r#"(<w:numFmt w:val="none"/>(?:<w:[^>]*>)*?<w:lvlText w:val=")[^"]*""#).unwrap()
    });
    let mut zip = zip::ZipArchive::new(Cursor::new(docx)).context("o arquivo não é um .docx")?;
    let mut saida = zip::ZipWriter::new(Cursor::new(Vec::new()));
    let opcoes =
        zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Stored);
    for nome in ["word/document.xml", "word/numbering.xml"] {
        let mut xml = String::new();
        zip.by_name(nome)?.read_to_string(&mut xml)?;
        saida.start_file(nome, opcoes)?;
        saida.write_all(NIVEL.replace_all(&xml, "${1}\"").as_bytes())?;
    }
    Ok(saida.finish()?.into_inner())
}

// ───────────────────────────── as listas ─────────────────────────────

#[derive(Deserialize)]
struct Categoria {
    id: u32,
    name: String,
}

#[derive(Deserialize)]
struct Rendido {
    rendered: String,
}

#[derive(Deserialize)]
struct Post {
    date: String,
    title: Rendido,
    categories: Vec<u32>,
    content: Rendido,
}

#[derive(Deserialize)]
struct Pagina {
    slug: String,
    content: Rendido,
}

/// Um caso julgado na 2ª instância, como os posts o listam.
#[derive(Debug, Clone, PartialEq)]
struct Caso {
    /// Os dígitos do processo: 14, ou 9 nos de antes de 2009.
    pat: String,
    /// O post é da Câmara Plena; os de 2026 misturam as Câmaras e ela.
    plena: bool,
    /// (ano, mês) da sessão, do título do post.
    mes: (u32, u32),
    /// A ementa curta da lista.
    ementa: String,
    link: Option<String>,
}

impl Caso {
    fn link(&self) -> &str {
        self.link.as_deref().unwrap_or_default()
    }

    /// "caso-20212700100272-2a-2026-07": o PDF pode trocar de nome, e o caso é o mesmo.
    fn chave_do_cache(&self) -> String {
        format!(
            "caso-{}-{}-{}-{:02}",
            self.pat,
            if self.plena { "plena" } else { "2a" },
            self.mes.0,
            self.mes.1
        )
    }

    fn rotulo(&self) -> String {
        format!("PAT {} ({})", escrever_pat(&self.pat), mes_ano(self.mes))
    }
}

fn mes_ano((ano, mes): (u32, u32)) -> String {
    format!("{mes:02}/{ano}")
}

/// Os casos dos posts da 2ª instância e da Câmara Plena, um por (processo, órgão, mês). O mesmo caso com dois PDFs é o
/// mesmo acórdão, posto de novo (os 12 pares de 2024 baixados em 25/12/2026 tinham o mesmo número): fica o do post mais
/// novo.
fn listar(mut posts: Vec<Post>, categorias: &[Categoria]) -> Vec<Caso> {
    static MES: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"\b(\d{2})[./](20\d{2})\b").unwrap());
    static LINHA: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?s)<tr\b.*?</tr>").unwrap());
    static CELULA: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"(?s)<t[dh]\b[^>]*>(.*?)</t[dh]>").unwrap());
    static LINK: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r#"(?s)<a\b[^>]*?href=["'](https?://[^"']+)["'][^>]*>(.*?)</a>"#).unwrap()
    });
    posts.sort_by(|a, b| b.date.cmp(&a.date));
    let mut casos: Vec<Caso> = Vec::new();
    for p in &posts {
        let nomes: Vec<&str> = categorias
            .iter()
            .filter(|c| p.categories.contains(&c.id))
            .map(|c| c.name.as_str())
            .collect();
        let plena = nomes.iter().any(|n| n.starts_with("Câmara Plena"));
        // O "Pautas 2022" está na 2ª instância; um post de dezembro de 2021 está em "Sem categoria".
        if p.title.rendered.contains("Pauta") || nomes.iter().all(|n| n.starts_with("1ª")) {
            continue;
        }
        let Some(m) = MES.captures(&p.title.rendered) else {
            println!("⚠️  post sem o mês no título: \"{}\"", p.title.rendered);
            continue;
        };
        let mes = (m[2].parse().unwrap_or(0), m[1].parse().unwrap_or(0));
        for tr in LINHA.find_iter(&p.content.rendered) {
            let celula = CELULA
                .captures(tr.as_str())
                .map(|c| html_para_texto(&c[1], Opcoes::default()))
                .unwrap_or_default();
            let link = LINK.captures(tr.as_str()).map(|c| {
                (
                    c[1].trim().to_string(),
                    html_para_texto(&c[2], Opcoes::default()),
                )
            });
            let Some(pat) = pat_da_lista(link.as_ref(), &celula) else {
                continue;
            };
            let novo = Caso {
                pat,
                plena,
                mes,
                ementa: ementa_da_lista(&celula),
                link: link.map(|(url, _)| url),
            };
            match casos
                .iter_mut()
                .find(|c| (&c.pat, c.plena, c.mes) == (&novo.pat, novo.plena, novo.mes))
            {
                Some(c) if c.link.is_none() => *c = novo,
                Some(_) => {}
                None => casos.push(novo),
            }
        }
    }
    casos
}

/// O processo de uma linha da lista: o do nome do arquivo, que vale sobre o escrito (23 linhas trazem outro), o do texto
/// do link (também o de 9 dígitos, "01-014382-5") ou o da célula.
fn pat_da_lista(link: Option<&(String, String)>, celula: &str) -> Option<String> {
    static LONGO: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\d{11,16}").unwrap());
    let so_digitos = |s: &str| s.chars().filter(char::is_ascii_digit).collect::<String>();
    let ate_14 = |s: &str| s.chars().take(14).collect::<String>();
    if let Some((url, texto)) = link {
        let nome = url.rsplit('/').next().unwrap_or_default();
        if let Some(m) = LONGO.find(nome) {
            return Some(ate_14(m.as_str()));
        }
        let d = so_digitos(texto);
        if d.len() >= 14 || d.len() == 9 {
            return Some(ate_14(&d));
        }
    }
    let junto = celula.replace(['.', '-', '/', ' '], "");
    LONGO.find(&junto).map(|m| ate_14(m.as_str()))
}

/// A ementa curta da lista, sem o "PAT Nº: …" e o "EMENTA:" do começo.
fn ementa_da_lista(celula: &str) -> String {
    static PAT: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"(?i)^\W*(?:PAT|PROCESSO)?\s*(?:N\s*[°ºo.]*)?\s*:?\s*(?:N\s*[°ºo.]+)?\s*:?\s*[\d.\-/ ]{9,}\s*")
            .unwrap()
    });
    static EMENTA: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)^EMENTA\s*:?\s*").unwrap());
    // O hífen do fim da linha do PDF de onde a ementa foi copiada chega como um caractere de controle.
    let c = clean(&celula.replace('\u{2}', "-"));
    let c = PAT.replace(&c, "");
    EMENTA.replace(&c, "").into_owned()
}

/// Todos os links de uma página, sem repetição.
fn links(paginas: &[Pagina], slug: &str) -> Result<Vec<String>> {
    static HREF: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r#"href=["']([^"']+)["']"#).unwrap());
    let pagina = paginas
        .iter()
        .find(|p| p.slug == slug)
        .with_context(|| format!("a página {slug} do TATE não veio"))?;
    let mut out: Vec<String> = Vec::new();
    for c in HREF.captures_iter(&pagina.content.rendered) {
        if !out.contains(&c[1].to_string()) {
            out.push(c[1].to_string());
        }
    }
    Ok(out)
}

/// O arquivo de ementas de cada ano de [`ANUAIS`]. Avisa quando a página traz o de um ano novo: ele daria a folha dos
/// escaneados (§8 do estudo).
fn arquivos_anuais(paginas: &[Pagina]) -> Result<Vec<(u32, String)>> {
    static ANO: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(20\d{2})").unwrap());
    let do_ano: Vec<(u32, String)> = links(paginas, "consultar-ementas")?
        .into_iter()
        .filter_map(|url| {
            let nome = url.rsplit('/').next()?;
            let ano = ANO.captures(nome)?[1].parse().ok()?;
            nome.to_uppercase()
                .contains("EMENTAS")
                .then_some((ano, url))
        })
        .collect();
    for (ano, url) in do_ano.iter().filter(|(a, _)| *a > ANO_COM_VOTO) {
        println!("⚠️  arquivo de ementas novo, de {ano}, que o coletor não lê: {url}");
    }
    ANUAIS
        .iter()
        .map(|(ano, _)| {
            do_ano
                .iter()
                .find(|(a, _)| a == ano)
                .cloned()
                .with_context(|| {
                    format!("a página \"Consultar Ementas\" não traz o arquivo de {ano}")
                })
        })
        .collect()
}

fn links_das_sumulas(paginas: &[Pagina]) -> Result<Vec<String>> {
    let mut out = links(paginas, "sumulas-do-tate-ro")?;
    out.extend(links(paginas, "enunciados-tate-ro")?);
    out.retain(|u| u.to_lowercase().ends_with(".pdf"));
    if out.len() < MIN_SUMULAS {
        bail!(
            "as páginas das súmulas e dos enunciados trazem {} PDFs (< {MIN_SUMULAS})",
            out.len()
        );
    }
    Ok(out)
}

// ───────────────────────────── a rodada ─────────────────────────────

/// O que a rodada leu; `fora` e `falhas` são (rótulo, motivo).
#[derive(Default)]
struct Rodada<'a> {
    julgados: Vec<Julgado<'a>>,
    /// Os de 2024 em diante com o PDF em imagem.
    escaneados: Vec<&'a Caso>,
    avisos: Vec<String>,
    fora: Vec<(String, String)>,
    falhas: Vec<(String, String)>,
}

/// Um acórdão lido.
#[derive(Debug, Clone)]
struct Julgado<'a> {
    folha: Folha,
    /// O relatório e o voto, do PDF.
    voto: Vec<String>,
    /// Páginas do PDF em branco ou em imagem.
    paginas_sem_texto: usize,
    /// O PDF do caso ou, sem ele, o arquivo anual.
    link: String,
    caso: Option<&'a Caso>,
}

impl<'a> Rodada<'a> {
    /// As folhas julgadas de um arquivo anual. Para a rodada quando o arquivo traz menos que o esperado.
    fn anual(&mut self, ano: u32, url: &str, texto: &str, casos: &'a [Caso]) -> Result<()> {
        let mut lidas = 0;
        let mut retiradas = 0;
        for (pagina, linhas) in folhas(texto) {
            if linhas.iter().any(|l| RETIRADA.is_match(l)) {
                retiradas += 1;
                continue;
            }
            let mut folha = match ler_folha(&linhas, Some(ano)) {
                Ok(f) => f,
                Err(e) => {
                    self.fora.push((
                        format!("ementas de {ano}, {}", trecho(&linhas[0])),
                        format!("{e:#}"),
                    ));
                    continue;
                }
            };
            lidas += 1;
            // O ano da sessão digitado errado: vale o do arquivo.
            if let Some(d) = &mut folha.sessao {
                d.0 = ano;
            }
            let caso = folha
                .sessao
                .and_then(|d| caso_da_folha(casos, &folha.processos, folha.chave.orgao, d));
            // O PDF abre na página da folha; o Word, não.
            let link = if texto.contains('\u{c}') {
                format!("{url}#page={pagina}")
            } else {
                url.to_string()
            };
            self.julgados.push(Julgado {
                folha,
                voto: Vec::new(),
                paginas_sem_texto: 0,
                link,
                caso,
            });
        }
        println!("📄 Ementas de {ano}: {lidas} folhas julgadas, {retiradas} retiradas de pauta.");
        let minimo = ANUAIS
            .iter()
            .find(|(a, _)| *a == ano)
            .map_or(0, |(_, n)| *n);
        if lidas < minimo {
            bail!("o arquivo de ementas de {ano} deu {lidas} folhas (< {minimo}): veio cortado?");
        }
        Ok(())
    }

    /// Avisa dos casos da lista, até [`ANO_COM_VOTO`], sem folha com o mesmo processo nos arquivos anuais: 15 em
    /// 25/12/2026, quase todos com o processo digitado errado na folha (§4.1 do estudo).
    fn sem_folha(&mut self, casos: &[Caso]) {
        let com_folha: HashSet<&String> = self
            .julgados
            .iter()
            .flat_map(|j| &j.folha.processos)
            .collect();
        let sem: Vec<String> = casos
            .iter()
            .filter(|c| c.mes.0 <= ANO_COM_VOTO && c.link.is_some() && !com_folha.contains(&c.pat))
            .map(Caso::rotulo)
            .collect();
        if !sem.is_empty() {
            self.avisos.push(format!(
                "{} casos da lista sem folha com o mesmo processo no arquivo anual: {}",
                sem.len(),
                sem.join(", ")
            ));
        }
    }

    /// O PDF do caso de cada folha dos arquivos anuais: o link (D-TATERO-11) e, em [`ANO_COM_VOTO`], o relatório e o voto
    /// (D-TATERO-3; os da Câmara Plena são imagens, e não são pedidos). A folha cujo PDF não baixou espera a próxima rodada, porque o `.md` gravado sem o voto não seria
    /// refeito.
    fn votos(&mut self, texto: impl Fn(&Caso) -> Result<Option<String>>) -> Result<()> {
        let mut seguidas = 0;
        for mut j in std::mem::take(&mut self.julgados) {
            let caso = j.caso.filter(|c| c.mes.0 == ANO_COM_VOTO && !c.plena);
            let anual = j.link.clone();
            if let Some(c) = j.caso {
                j.link = c.link().to_string();
            }
            if let Some(caso) = caso {
                match self.obter(caso, &mut seguidas, &texto)? {
                    Obtido::Falhou => continue,
                    Obtido::Texto(t) => match ler_pdf(&t) {
                        Ok(p) if p.folha.chave == j.folha.chave => {
                            j.voto = p.voto;
                            j.paginas_sem_texto = p.paginas_sem_texto;
                        }
                        // O mesmo caso publicado com dois números (109 e 127/2023), ou outro acórdão do processo.
                        Ok(p) => {
                            j.link = anual;
                            self.avisos.push(format!(
                                "{}: o PDF é o {}, e a folha do arquivo anual, o {}; fica só a folha",
                                caso.rotulo(),
                                p.folha.chave.titulo(),
                                j.folha.chave.titulo()
                            ));
                        }
                        Err(e) => self.avisos.push(format!(
                            "{}: PDF não lido ({e:#}); fica só a folha",
                            caso.rotulo()
                        )),
                    },
                    Obtido::Imagem => {}
                    Obtido::NaoExiste => j.link = anual,
                }
            }
            self.julgados.push(j);
        }
        Ok(())
    }

    /// Os casos de 2024 em diante. Para a rodada com mais de [`MAX_FORA`] em 100 sem as marcas do acórdão.
    fn recentes(
        &mut self,
        casos: &[&'a Caso],
        texto: impl Fn(&Caso) -> Result<Option<String>>,
    ) -> Result<()> {
        let mut seguidas = 0;
        let mut ilegiveis = 0;
        for &caso in casos {
            if caso.link.is_none() {
                self.fora
                    .push((caso.rotulo(), "a lista não traz o PDF".to_string()));
                continue;
            }
            match self.obter(caso, &mut seguidas, &texto)? {
                Obtido::Falhou => {}
                Obtido::NaoExiste => self.fora.push((
                    caso.rotulo(),
                    format!("link quebrado (404): {}", caso.link()),
                )),
                Obtido::Imagem => self.escaneados.push(caso),
                Obtido::Texto(t) => match ler_pdf(&t) {
                    Ok(p) => {
                        if !p.folha.processos.contains(&caso.pat) {
                            self.avisos.push(format!(
                                "{}: a folha do PDF diz o processo {}",
                                caso.rotulo(),
                                p.folha.pat()
                            ));
                        }
                        self.julgados.push(Julgado {
                            folha: p.folha,
                            voto: p.voto,
                            paginas_sem_texto: p.paginas_sem_texto,
                            link: caso.link().to_string(),
                            caso: Some(caso),
                        });
                    }
                    Err(e) => {
                        ilegiveis += 1;
                        self.fora
                            .push((caso.rotulo(), format!("{e:#}: {}", caso.link())));
                    }
                },
            }
        }
        if ilegiveis * 100 > casos.len() * MAX_FORA {
            for (rotulo, motivo) in &self.fora {
                eprintln!("⤫  {rotulo}: {motivo}");
            }
            bail!(
                "{ilegiveis} de {} PDFs sem as marcas do acórdão: o formato mudou? Nada foi gravado",
                casos.len()
            );
        }
        Ok(())
    }

    /// O PDF de um caso; para a rodada com [`MAX_FALHAS_SEGUIDAS`] sem baixar em sequência.
    fn obter(
        &mut self,
        caso: &Caso,
        seguidas: &mut usize,
        texto: impl Fn(&Caso) -> Result<Option<String>>,
    ) -> Result<Obtido> {
        match texto(caso) {
            Ok(t) => {
                *seguidas = 0;
                Ok(match t {
                    None => Obtido::NaoExiste,
                    Some(t) if t.starts_with(IMAGEM) => Obtido::Imagem,
                    Some(t) => Obtido::Texto(t),
                })
            }
            Err(e) => {
                self.falhas.push((caso.rotulo(), format!("{e:#}")));
                *seguidas += 1;
                if *seguidas == MAX_FALHAS_SEGUIDAS {
                    bail!(
                        "{MAX_FALHAS_SEGUIDAS} PDFs falharam em sequência ({e:#}): nada foi gravado. O texto dos que já \
                         vieram está no cache, e a próxima rodada continua dele"
                    );
                }
                Ok(Obtido::Falhou)
            }
        }
    }
}

enum Obtido {
    Texto(String),
    Imagem,
    NaoExiste,
    Falhou,
}

/// O caso da lista que é o desta folha: o mesmo processo, julgado no mesmo mês ou no vizinho (o processo volta em outros
/// meses, na retificação de julgado); entre dois, o do mesmo órgão.
fn caso_da_folha<'a>(
    casos: &'a [Caso],
    processos: &[String],
    orgao: Orgao,
    (ano, mes, _): (u32, u32, u32),
) -> Option<&'a Caso> {
    let distancia = |c: &Caso| (c.mes.0 * 12 + c.mes.1).abs_diff(ano * 12 + mes);
    casos
        .iter()
        .filter(|c| c.link.is_some() && processos.contains(&c.pat) && distancia(c) <= 1)
        .min_by_key(|c| (distancia(c), c.plena != (orgao == Orgao::Plena)))
}

// ───────────────────────────── a folha do acórdão ─────────────────────────────

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
enum Orgao {
    Primeira,
    Segunda,
    Plena,
}

impl Orgao {
    fn nome(self) -> &'static str {
        match self {
            Orgao::Primeira => "1ª Câmara",
            Orgao::Segunda => "2ª Câmara",
            Orgao::Plena => "Câmara Plena",
        }
    }

    /// "1ª CÂMARA/TATE/SEFIN", "2.ª CÂMARA", "CÂMARA PLENA/TATE", com os espaços perdidos ou não.
    fn ler(s: &str) -> Option<Self> {
        static NUMERO: LazyLock<Regex> =
            LazyLock::new(|| Regex::new(r"([12])[.ªº°AO]{0,3}(?:CAMARA|/?TATE|INST)").unwrap());
        let s = sem_acento(s).replace(' ', "");
        if s.contains("PLEN") {
            return Some(Orgao::Plena);
        }
        let c = NUMERO.captures(&s)?;
        Some(if &c[1] == "1" {
            Orgao::Primeira
        } else {
            Orgao::Segunda
        })
    }
}

/// O número do acórdão como a folha o escreve.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
struct Chave {
    orgao: Orgao,
    numero: u32,
    letra: Option<char>,
    ano: u32,
}

impl Chave {
    fn titulo(&self) -> String {
        let letra = self.letra.map_or(String::new(), |l| format!("-{l}"));
        format!(
            "Acórdão TATE/RO {} nº {}{letra}/{}",
            self.orgao.nome(),
            self.numero,
            self.ano
        )
    }
}

#[derive(Debug, Clone, PartialEq)]
struct Folha {
    chave: Chave,
    /// Os processos da linha "PROCESSO", só os dígitos; 27 folhas julgam mais de um.
    processos: Vec<String>,
    /// Os campos do cabeçalho, na ordem; o primeiro é sempre "PROCESSO".
    campos: Vec<(String, String)>,
    /// "ACÓRDÃO Nº 246/20/1ª CÂMARA/TATE/SEFIN".
    numero_escrito: String,
    ementa: String,
    decisao: String,
    /// As linhas dos valores ("CRÉDITO TRIBUTÁRIO ORIGINAL …").
    credito: Vec<String>,
    /// (ano, mês, dia).
    sessao: Option<(u32, u32, u32)>,
}

impl Folha {
    fn pat(&self) -> String {
        self.processos
            .first()
            .map_or(String::new(), |p| escrever_pat(p))
    }

    fn campo(&self, prefixo: &str) -> &str {
        self.campos
            .iter()
            .find(|(r, _)| r.starts_with(prefixo))
            .map_or("", |(_, v)| v)
    }
}

/// O rótulo do cabeçalho é o de uma parte, e não o do processo ou o de quem julga.
fn e_parte(rotulo: &str) -> bool {
    ["RECORR", "INTERESS", "AUTUAD", "SUJEITO"]
        .iter()
        .any(|p| rotulo.starts_with(p))
}

/// "20182900100001" fica como está; o de 9 dígitos vira "01-014382-5", como o TATE o escreve.
fn escrever_pat(digitos: &str) -> String {
    match digitos.len() {
        9 => format!("{}-{}-{}", &digitos[..2], &digitos[2..8], &digitos[8..]),
        _ => digitos.to_string(),
    }
}

/// O começo de uma folha nos arquivos anuais: "PROCESSO : Nº 2018…", "PROCESSO Nº : 2020…", "PROCESSO 2018…"; no Word em
/// tabela, também os rótulos todos numa célula ("PROCESSO RECURSO RECORRENTE …").
static PROCESSO: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^\W*PROCESSO\b\s*(?:(?:N[^:\d]{0,4})?(?::|\d)|RECURSO\b)").unwrap()
});
/// O carimbo da folha que não foi julgada (D-TATERO-5); às vezes só o número em branco ("ACÓRDÃO Nº XXX/20").
static RETIRADA: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"^\W*(?:(?:PROCESSO\s+)?RETIRAD[OA]|(?:JULGAMENTO\s+)?(?:SUSPENSO|ADIADO)|DILIG[ÊE]NCIA|AC[ÓO]RD[ÃA]O\s*N[^X\d]{0,6}XX)",
    )
    .unwrap()
});
/// "RECURSO : VOLUNTÁRIO Nº 454/19", "RECURSO DE OFÍCIO Nº : 0059/22", "RELATÓRIO Nº: 0048/23/2ª CÂMARA".
static CAMPO: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"^\W*(E-?PAT|PAT|PROCESSO|RECURSOS?|RECORRENTES?|RECORRID[OA]S?|INTERESSAD[OA]S?|AUTUAD[OA]|SUJEITO PASSIVO|RELATORA?|JULGADORA?(?:\s+RELATORA?)?|RELAT[ÓO]RIO|REP(?:RESENTANTE|\.)? FISCAL|PGE)\b([^:]{0,30}):\s*(.*)$",
    )
    .unwrap()
});
/// "ACÓRDÃO Nº 246/20/1ª CÂMARA/TATE/SEFIN", "ACÓRDÃO Nº. 0170/2022/2ª CÂMARA", "ACÓRDÃO Nº 224-A/21/2ª CÂMARA"; com os
/// espaços perdidos nas linhas em negrito de alguns PDFs.
static NUMERO: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"^\W*AC[ÓO]RD[ÃA]O\s*N?[^0-9]{0,14}(\d[\d.]*)\s*-?\s*([A-Z])?\s*[/ .]{1,3}\s*(\d{4}|\d{2})\s*(?:/|\s|$)\s*(.{0,60})",
    )
    .unwrap()
});
/// O número sem o ano ("ACÓRDÃO Nº 12/1ª CÂMARA/TATE/SEFIN"): vale o do arquivo.
static NUMERO_SEM_ANO: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^\W*AC[ÓO]RD[ÃA]O\s*N?[^0-9]{0,14}(\d+)\s*/\s*([12][.ªº°\s]*C[ÂA]MARA.{0,40})")
        .unwrap()
});
static EMENTA: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^\W*E\s*MENE?TA\b\W*").unwrap());
static VISTOS: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)\bVISTOS\s*[,.]?\s*RELATAD").unwrap());
static CREDITO: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^\W*(?:NOVO |VALOR D[OA] )?(?:CR[ÉE]DITOS?\s*TRIBUT|AUTUAÇÃO ORIG)").unwrap()
});
static SESSAO: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)\bSALA\s*D[EA]S?\s*SESS").unwrap());

/// As folhas de um arquivo anual, com a página em que cada uma começa.
fn folhas(texto: &str) -> Vec<(usize, Vec<String>)> {
    let mut out: Vec<(usize, Vec<String>)> = Vec::new();
    for (i, pagina) in texto.split('\u{c}').enumerate() {
        for l in pagina.lines() {
            // As folhas em tabela do Word vêm com as células separadas por "|".
            let l = clean(&l.replace('|', " "));
            if PROCESSO.is_match(&l) {
                out.push((i + 1, Vec::new()));
            }
            if let Some((_, linhas)) = out.last_mut()
                && !l.is_empty()
            {
                linhas.push(l);
            }
        }
    }
    out
}

/// Lê uma folha, da linha "PROCESSO" até a data da sessão. Erro, com o motivo, se falta o número, a ementa ou a decisão.
fn ler_folha(linhas: &[String], ano_do_arquivo: Option<u32>) -> Result<Folha> {
    let i_ementa = linhas
        .iter()
        .position(|l| EMENTA.is_match(l))
        .context("sem a EMENTA")?;
    let i_vistos = linhas
        .iter()
        .rposition(|l| VISTOS.is_match(l))
        .filter(|i| *i >= i_ementa)
        .context("sem o \"Vistos, relatados…\"")?;
    let i_sessao = linhas[i_vistos..]
        .iter()
        .position(|l| SESSAO.is_match(l))
        .map_or(linhas.len(), |k| i_vistos + k);

    // O cabeçalho: os campos, com o valor que continua na linha seguinte, e o número.
    let mut campos: Vec<(String, String)> = Vec::new();
    let mut numero = None;
    for l in &linhas[..i_ementa] {
        if let Some(n) = numero_da_folha(l, ano_do_arquivo) {
            numero = Some((n, l.clone()));
        } else if let Some(c) = CAMPO.captures(l) {
            let rotulo = if &c[1] == "PAT" { "PROCESSO" } else { &c[1] };
            campos.push((rotulo.to_string(), clean(&format!("{} {}", &c[2], &c[3]))));
        } else if numero.is_none()
            && let Some((_, v)) = campos.last_mut()
        {
            v.push(' ');
            v.push_str(l);
        }
    }
    let ((numero, letra, ano, resto), numero_escrito) =
        numero.context("sem o número do acórdão")?;
    let campo = |r: &str| campos.iter().find(|(k, _)| k == r).map(|(_, v)| v.as_str());
    // Sem a câmara no número (5 folhas), vale a da linha "RELATÓRIO".
    let orgao = Orgao::ler(&resto)
        .or_else(|| Orgao::ler(campo("RELATÓRIO")?))
        .with_context(|| format!("sem a câmara: \"{numero_escrito}\""))?;
    let processos = processos(campo("PROCESSO").unwrap_or_default());
    if processos.is_empty() {
        bail!("sem o número do processo");
    }

    // O "Vistos" pode vir no meio da linha.
    let corte = VISTOS.find(&linhas[i_vistos]).map_or(0, |m| m.start());
    let mut ementa = linhas[i_ementa..i_vistos].to_vec();
    ementa.push(linhas[i_vistos][..corte].to_string());
    ementa[0] = EMENTA.replace(&ementa[0], "").into_owned();
    let ementa = junto(&ementa);
    if ementa.is_empty() {
        bail!("a ementa está vazia");
    }
    let i_credito = linhas[i_vistos + 1..i_sessao]
        .iter()
        .position(|l| CREDITO.is_match(l))
        .map_or(i_sessao, |k| i_vistos + 1 + k);
    let mut decisao = linhas[i_vistos..i_credito].to_vec();
    decisao[0] = decisao[0][corte..].to_string();
    let sessao = linhas
        .get(i_sessao..)
        .and_then(|ls| data(&junto(&ls[..ls.len().min(2)])));
    Ok(Folha {
        chave: Chave {
            orgao,
            numero,
            letra,
            ano,
        },
        processos,
        campos: campos
            .iter()
            .map(|(r, v)| (r.clone(), mascarar(v)))
            .collect(),
        numero_escrito,
        ementa: mascarar(&ementa),
        decisao: mascarar(&sem_participantes(&junto(&decisao))),
        credito: linhas[i_credito..i_sessao].to_vec(),
        sessao,
    })
}

/// (número, letra, ano, o que vem depois) da linha "ACÓRDÃO Nº …".
fn numero_da_folha(
    l: &str,
    ano_do_arquivo: Option<u32>,
) -> Option<(u32, Option<char>, u32, String)> {
    if let Some(ano) = ano_do_arquivo
        && let Some(c) = NUMERO_SEM_ANO.captures(l)
    {
        return Some((c[1].parse().ok()?, None, ano, c[2].to_string()));
    }
    let c = NUMERO.captures(l)?;
    let ano: u32 = c[3].parse().ok()?;
    Some((
        c[1].replace('.', "").parse().ok()?,
        c.get(2).and_then(|m| m.as_str().chars().next()),
        if ano < 100 { 2000 + ano } else { ano },
        c[4].to_string(),
    ))
}

/// Os números de processo de uma linha: de 8 dígitos (o E-PAT tem menos) em diante, com ponto, hífen ou espaço no meio.
fn processos(valor: &str) -> Vec<String> {
    static NUMERO: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\d[\d.\-]*\d").unwrap());
    NUMERO
        .find_iter(valor)
        .map(|m| m.as_str().replace(['.', '-'], ""))
        .filter(|d| d.len() >= 8)
        .collect()
}

/// A decisão sem a frase de quem participou do julgamento. A do voto vencido, que em umas 20 folhas vem com ela, fica.
fn sem_participantes(decisao: &str) -> String {
    static PARTICIPARAM: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"(?i)\s*Participa(?:ra|re)m\s+d[oe]\s").unwrap());
    let Some(m) = PARTICIPARAM.find(decisao) else {
        return decisao.to_string();
    };
    let vencido: String = decisao[m.start()..]
        .split_inclusive(". ")
        .filter(|f| f.contains("vencid") || f.contains("ivergente"))
        .collect();
    clean(&format!("{} {vencido}", &decisao[..m.start()]))
}

/// "TATE, Sala de Sessões, 18 de novembro de 2020." → (2020, 11, 18), também sem um dos "de" ("10 fevereiro de 2020") ou com
/// uma letra a mais ("04b de maio"), e "18/11/2020". A data que não existe é `None`.
pub(crate) fn data(s: &str) -> Option<(u32, u32, u32)> {
    const MESES: [&str; 12] = [
        "JANEIRO",
        "FEVEREIRO",
        "MARCO",
        "ABRIL",
        "MAIO",
        "JUNHO",
        "JULHO",
        "AGOSTO",
        "SETEMBRO",
        "OUTUBRO",
        "NOVEMBRO",
        "DEZEMBRO",
    ];
    static EXTENSO: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(&format!(
            r"(\d{{1,2}})\D{{0,6}}?({})\s*(?:DE\s*)?(20\d{{2}})(?:\D|$)",
            MESES.join("|")
        ))
        .unwrap()
    });
    static NUMEROS: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"\b(\d{1,2})[/.](\d{1,2})[/.](20\d{2})(?:\D|$)").unwrap());
    let (dia, mes, ano) = if let Some(c) = NUMEROS.captures(s) {
        (c[1].parse().ok()?, c[2].parse().ok()?, c[3].parse().ok()?)
    } else {
        let s = sem_acento(s);
        let c = EXTENSO.captures(&s)?;
        let mes = MESES.iter().position(|m| *m == &c[2])? as u32 + 1;
        (c[1].parse().ok()?, mes, c[3].parse().ok()?)
    };
    ((1..=31).contains(&dia) && (1..=12).contains(&mes)).then_some((ano, mes, dia))
}

/// Maiúsculas sem acento, para comparar.
fn sem_acento(s: &str) -> String {
    s.chars()
        .flat_map(char::to_uppercase)
        .map(|c| match c {
            'Á' | 'À' | 'Â' | 'Ã' | 'Ä' => 'A',
            'É' | 'È' | 'Ê' => 'E',
            'Í' | 'Ì' | 'Î' => 'I',
            'Ó' | 'Ò' | 'Ô' | 'Õ' => 'O',
            'Ú' | 'Ù' | 'Û' | 'Ü' => 'U',
            'Ç' => 'C',
            c => c,
        })
        .collect()
}

/// As linhas num parágrafo só. O hífen no fim da linha é da palavra ("mantendo-" / "se", "ICMS-" / "ST"), e fica.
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
    clean(&out)
}

fn trecho(s: &str) -> String {
    s.chars().take(80).collect()
}

/// O texto sem o e-mail e o telefone (D-TATERO-12).
pub(crate) fn mascarar(texto: &str) -> String {
    static EMAIL: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"[\w.+-]+@[\w-]+(?:\.[\w-]+)+").unwrap());
    static TELEFONE: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"\(\d{2}\)\s?\d{4,5}[\s-]?\d{4}\b").unwrap());
    let texto = EMAIL.replace_all(texto, "[e-mail omitido]");
    TELEFONE
        .replace_all(&texto, "[telefone omitido]")
        .into_owned()
}

// ───────────────────────────── as partes ─────────────────────────────

/// O papel de quem está na linha de uma parte, sem o nome (D-TATERO-12): "o contribuinte", "o responsável solidário" ou "a
/// Fazenda Pública Estadual e o contribuinte". A linha que só traz a Fazenda ou um órgão ("1ª INSTÂNCIA/TATE/SEFIN") fica.
fn papel(rotulo: &str, valor: &str) -> String {
    // Com os erros de digitação das folhas: "FAZENDA OPUBLICA", "FAZ.PUBLICA", "2ª INSTACIA", "INSTANCIATATE".
    static FAZENDA: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(
            r"\bFAZ\w*\.? ?(?:O?P?U?BLIC?\w*|PUB\w*|P\b)\.?(?: (?:DO )?\d?ES?T\w*)?(?: DE RONDONIA)?|\bF\.? ?P\.? ?E\b",
        )
        .unwrap()
    });
    static ORGAO: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"(?:\b\d\D{0,3})?(?:\bINST\b|INS?TAN?C?IA(?: DE JULGAMENTO)?|CAM[AE]RA(?: PLENA| DE JULGAMENTO)?|TATE\b|\bSEFI[NM]\b|\bRO\b)").unwrap()
    });
    let v = sem_acento(valor);
    let resto = FAZENDA.replace_all(&v, " ");
    let resto = ORGAO.replace_all(&resto, " ");
    if !resto
        .split(|c: char| !c.is_alphanumeric())
        .any(|p| p.contains(char::is_alphabetic) && !["A", "E", "O", "DO", "DA", "DE"].contains(&p))
    {
        return valor.to_string();
    }
    let rotulo = sem_acento(rotulo);
    let parte = if rotulo.contains("SOLID") || rotulo.contains("RESPONSAVE") {
        "o responsável solidário"
    } else {
        "o contribuinte"
    };
    if FAZENDA.is_match(&v) {
        format!("a Fazenda Pública Estadual e {parte}")
    } else {
        parte.to_string()
    }
}

/// O relatório e o voto com o papel no lugar do nome nos cabeçalhos que eles repetem (o do próprio caso e os dos acórdãos
/// transcritos), e o que estava escrito nas linhas das partes, de onde sai o nome das pessoas.
fn sem_partes(voto: &[String]) -> (Vec<String>, Vec<String>) {
    // Sobre a linha em maiúsculas sem acento: a letra trocada do PDF ("RECORRIDÁ :") também casa.
    static PARTE: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"^\W*(?:SUJEITO PASSIVO|RECORRENTES?|RECORRID[OA]?S?|INTERESSAD[OA]S?|AUTUAD[OA]S?|RESPONSAVE(?:L|IS)(?:\s+SOLIDARI[OA]S?)?|SOLIDARI[OA]S?|PARTES)(?:\s+RECORRENTE)?\s*:").unwrap()
    });
    // O que acompanha o nome no cabeçalho e sai com ele.
    static DA_PARTE: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"^\W*(?:INSCRICAO ESTADUAL|CAD|I\.?E|CNPJ|CPF|ENDERECO|ADVOGAD[OA]S?|PATRON[OA]S?)\b[^:]{0,20}:").unwrap()
    });
    let mut linhas: Vec<String> = Vec::new();
    let mut partes: Vec<String> = Vec::new();
    let mut i = 0;
    while i < voto.len() {
        let l = &voto[i];
        i += 1;
        let Some((rotulo, valor)) = l.split_once(':').filter(|_| PARTE.is_match(&sem_acento(l)))
        else {
            linhas.push(l.clone());
            continue;
        };
        let mut valor = valor.trim().to_string();
        // O nome continua nas linhas em maiúsculas sem rótulo.
        while let Some(l) = voto.get(i)
            && !l.is_empty()
            && !l.contains(':')
            && !l.contains(char::is_lowercase)
        {
            valor.push(' ');
            valor.push_str(l);
            i += 1;
        }
        while voto
            .get(i)
            .is_some_and(|l| DA_PARTE.is_match(&sem_acento(l)))
        {
            i += 1;
        }
        let escrito = papel(rotulo, &valor);
        linhas.push(format!("{rotulo}: {escrito}"));
        if escrito != valor {
            partes.push(valor);
        }
    }
    (linhas, partes)
}

/// As pessoas que o kit não vê nos textos do TATE: o responsável solidário sem o "Sr." antes do nome ("a responsabilidade
/// solidária de Fulano de Tal", "apenas para: Fulano de Tal e Beltrano de Tal"), a firma individual ("a pessoa jurídica
/// Fulano de Tal-ME"), o empresário, o gerente, o "SR" sem o ponto e o nome depois do CPF ("CPF 111.222.333-44 de Fulano
/// de Tal").
fn solidarios(texto: &str) -> Vec<Regex> {
    static APRESENTA: LazyLock<Regex> = LazyLock::new(|| {
        let trata = r"(?:(?i:sr|sra|srª|srs|senhor|senhora|senhores)\b[.ªº:]*\s+)?";
        let nome = r"\p{Lu}(?:\.|[\p{L}']*)(?:\s+(?:(?i:d[aeo]s?)\s+)?\p{Lu}(?:\.|[\p{L}']*))+";
        Regex::new(&format!(
            r"(?:\b[Ss]olid[áa]ri[oa]s?(?:\s+\p{{Ll}}+){{0,3}}?|\bpessoa jurídica|\b[Rr]esponsabilização d[aeo]|\b(?i:empresári[oa]|gerente)|\bSRA?|\bCPF [\d./\s–-]{{11,}} de)\s*:?\s+{trata}({nome}(?:(?:,|\s+e)\s+{trata}{nome})*)"
        ))
        .unwrap()
    });
    // O kit julga cada nome como o de quem vem depois de "Sr.": a empresa fica.
    let apresentadas: String = APRESENTA
        .captures_iter(texto)
        .map(|c| format!("Sr. {}.\n", &c[1]))
        .collect();
    pessoas_do_texto(&apresentadas)
}

/// O texto sem os nomes nem a placa do veículo (a regra do kit), também a que vem sem a palavra "placa" ("o veículo ABC1D23",
/// "placas ABC 1D23 e DEF 4G56") e o nome sem o sobrenome ("o sujeito passivo (Sr. Fulano)").
fn sem_pessoais(texto: &str, nomes: &[Regex]) -> String {
    static PLACA: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(
            r"((?:[Vv]e[íi]culos?|VE[ÍI]CULOS?|\[PLACA OMITIDA\](?:,|\s+e))\s+)[A-Z]{3}[\s-]?\d[A-Z\d]\d{2}\b",
        )
        .unwrap()
    });
    // Com o terceiro grupo, é o nome inteiro de quem tem cargo público, que o kit deixou.
    static SO_O_PRIMEIRO: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"\b(Sra?\.\s+)(\p{Lu}\p{Ll}+)((?:\s+d[aeo]s?)?\s+\p{Lu})?").unwrap()
    });
    let t = sem_dados_pessoais(texto, nomes);
    let t = PLACA.replace_all(&t, "${1}[PLACA OMITIDA]");
    SO_O_PRIMEIRO
        .replace_all(&t, |c: &regex::Captures| {
            let cargo = [
                "Presidente",
                "Relator",
                "Julgador",
                "Ministro",
                "Fiscal",
                "Auditor",
                "Procurador",
                "Conselheiro",
            ]
            .contains(&&c[2]);
            if cargo || c.get(3).is_some() {
                c[0].to_string()
            } else {
                format!("{}{NOME_OMITIDO}", &c[1])
            }
        })
        .into_owned()
}

// ───────────────────────────── o PDF de um caso ─────────────────────────────

struct PdfLido {
    folha: Folha,
    voto: Vec<String>,
    paginas_sem_texto: usize,
}

/// Lê o PDF de um caso: o relatório e o voto e, no fim, a folha. Vale a última: o começo dela é o último "ACÓRDÃO Nº …"
/// antes do último "Vistos, relatados", porque o voto às vezes transcreve outros acórdãos.
fn ler_pdf(texto: &str) -> Result<PdfLido> {
    let (linhas, paginas_sem_texto) = linhas_do_pdf(texto);
    let vistos = linhas
        .iter()
        .rposition(|l| VISTOS.is_match(l))
        .context("sem o \"Vistos, relatados…\"")?;
    let numero = linhas[..vistos]
        .iter()
        .rposition(|l| {
            numero_da_folha(l, None).is_some_and(|(_, _, _, resto)| Orgao::ler(&resto).is_some())
        })
        .context("sem o número do acórdão")?;
    let processo =
        |l: &String| PROCESSO.is_match(l) || CAMPO.captures(l).is_some_and(|c| &c[1] == "PAT");
    let inicio = linhas[..numero]
        .iter()
        .rposition(processo)
        .filter(|i| numero - i <= 25)
        .context("sem o cabeçalho da folha")?;
    let da_folha: Vec<String> = linhas[inicio..]
        .iter()
        .filter(|l| !l.is_empty())
        .cloned()
        .collect();
    // Em alguns a folha vem na frente, e o voto depois dela, com outro cabeçalho.
    let depois = linhas[vistos..]
        .iter()
        .position(processo)
        .map_or(&linhas[linhas.len()..], |k| &linhas[vistos + k..]);
    Ok(PdfLido {
        folha: ler_folha(&da_folha, None)?,
        voto: sem_assinatura(&linhas[..inicio])
            .iter()
            .chain(sem_assinatura(depois))
            .map(|l| mascarar(l))
            .collect(),
        paginas_sem_texto,
    })
}

/// O timbre, os rodapés e as assinaturas digitais, em qualquer lugar da página.
static RUIDO: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(concat!(
            r"^(?:GOVERNO\s*DO\s*ESTADO\s*DE\s*ROND[ÔO]NIA.*|SECRETARIA\s*DE\s*ESTADO\s*D[EA]\s*FINAN[ÇC]AS.*",
            r"|TRIBUNAL\s*ADMINISTRATIVO\s*DE\s*TRIBUTOS\s*ESTADUAIS(?:\s*[-–/]\s*TATE)?(?:\s*Ass\..*)?",
            r"|UNIDADE\s*DE\s*JULGAMENTO\s*DE\s*SEGUNDA\s*INST.*|\d\s*ª\s*C[ÂA]MARA\s*DE\s*JULGAMENTO\s*DE\s*SEGUNDA.*",
            r"|P[áa]gina \d+ de \d+|\d{1,3}|_+",
            r"|Este documento foi assinado digitalmente.*|A autenticidade pode ser conferida.*|(?:.*\s)?Assinado de forma\b.*|.*Dados: \d{4}\.\d\d\.\d\d.*",
            r"|.*[\p{L} ]:\d{11}\b.*|.*[+-]0\d'00')$",
        ))
        .unwrap()
});

/// As linhas do PDF, sem o timbre e os rodapés das páginas, sem as assinaturas eletrônicas e sem o "Termo de assinatura do
/// acórdão" (que traz o número e a data de outro sistema), e o número de páginas sem texto.
fn linhas_do_pdf(texto: &str) -> (Vec<String>, usize) {
    static TERMO: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"TERMO\s*DE\s*ASSINATURA\s*DO\s*AC[ÓO]RD[ÃA]O").unwrap());
    let mut out: Vec<String> = Vec::new();
    let mut sem_texto = 0;
    // O texto termina com um "\f"; o que vem depois do último não é uma página.
    let texto = juntar_partidos(texto);
    for pagina in texto.trim_end_matches('\u{c}').split('\u{c}') {
        if TERMO.is_match(pagina) {
            continue;
        }
        let linhas: Vec<String> = pagina
            .lines()
            // O marcador de lista da fonte Symbol.
            .map(|l| clean(&l.replace('\u{f0b7}', "•")))
            .filter(|l| !RUIDO.is_match(l))
            .collect();
        if linhas.iter().all(|l| l.is_empty()) {
            sem_texto += 1;
        }
        for l in linhas {
            if !l.is_empty() || out.last().is_some_and(|u| !u.is_empty()) {
                out.push(l);
            }
        }
    }
    (out, sem_texto)
}

/// O relatório e o voto sem a assinatura: até o último "É como voto" ou a data, quando depois só há a assinatura.
fn sem_assinatura(linhas: &[String]) -> &[String] {
    static FIM: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"(?i)^(?:[ÉE]\s+(?:como|o|assim)\b.{0,25}\bvoto\b|TATE\b.{0,40}\d{4}\b|.{0,40}Velho\W.{0,15}\d{1,2}\s*(?:/\s*\d\d\s*/|\W?\s*de\s*\p{L}+\s*de)\s*\d{4})").unwrap()
    });
    let fim = linhas
        .iter()
        .rposition(|l| FIM.is_match(l))
        .filter(|i| junto(&linhas[i + 1..]).chars().count() <= MAX_ASSINATURA)
        .map_or(linhas.len(), |i| i + 1);
    let fim = linhas[..fim]
        .iter()
        .rposition(|l| !l.is_empty())
        .map_or(0, |i| i + 1);
    &linhas[..fim]
}

// ───────────────────────────── o resultado ─────────────────────────────

/// O que a 2ª instância deixou de pé (D-TATERO-7).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Resultado {
    Procedente,
    EmParte,
    Improcedente,
    Nulo,
}

impl Resultado {
    fn por_extenso(self) -> &'static str {
        match self {
            Resultado::Procedente => "cobrança mantida (auto de infração procedente)",
            Resultado::EmParte => {
                "cobrança mantida em parte (auto de infração parcialmente procedente)"
            }
            Resultado::Improcedente => "cobrança cancelada (auto de infração improcedente)",
            Resultado::Nulo => "auto de infração anulado",
        }
    }
}

/// O resultado na decisão ou na ementa: o segundo termo da reforma ("de procedente para IMPROCEDENTE") ou o termo mantido
/// ("mantendo a decisão … de PROCEDENTE"). `None` quando o texto não traz nenhuma das formas.
fn resultado(texto: &str) -> Option<Resultado> {
    const DITO: &str = r"(IMPROCEDEN\w*|(?:PA[RL]CIAL\w*|EM PARTE)[ -]*(?:PELA |A )?PROCED\w*|PROCED\w*[ -]*(?:A )?(?:EM PARTE|PA[RL]CIAL\w*)|PA[RL]CIAL\b|NUL[OA]S?\b|NULIDADE|PROCEDEN\w*)";
    static FORMAS: LazyLock<[(Regex, usize); 4]> = LazyLock::new(|| {
        let r = |s: String| Regex::new(&s).unwrap();
        [
            (
                r(format!(
                    r"(?:REFORM|ALTER|MODIFIC|MUDA)\w*(?:-SE)?\b.{{0,160}}?\bDE {DITO}.{{0,60}}?\b(?:PARA|PELA)\b(?: (?:A|O|DE|SUA|JULGAR|TORNAR|DECLARAR))* ?{DITO}"
                )),
                2,
            ),
            (
                r(format!(
                    r"\bDE {DITO} (?:D[OA]S? (?:AUTO|ACAO)[A-Z ]{{0,30}} )?PARA (?:A |O )?{DITO}"
                )),
                2,
            ),
            (
                r(format!(
                    r"(?:REFORM|ALTER|MODIFIC)\w*(?:-SE)?\b.{{0,120}}?QUE JULGO?U\w* {DITO}.{{0,60}}?\bPARA\b(?: (?:A|O|DE|SUA|JULGAR|TORNAR|DECLARAR))* ?{DITO}"
                )),
                2,
            ),
            (
                r(format!(
                    r"(?:MANT|CONFIRM|RATIFIC)\w*(?:-SE)?\b(.{{0,170}}?){DITO}(?: PARA (?:A |O )?{DITO})?"
                )),
                2,
            ),
        ]
    });
    static DE_OUTRA_COISA: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"^\W*(?:D?[AO] )?(?:DECISAO|ACORDAO|JULGAMENTO|IMPUGNACAO|DEFESA|RECURSO)\b")
            .unwrap()
    });
    static DE_PRELIMINAR: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"AFAST|REJEI|ACOLHE|PRELIMINAR|ARGU|SUPERA|\bNAO\b").unwrap());
    let limpo = clean(&sem_acento(texto).replace(['"', '“', '”', '\'', '*'], " "));
    for (i, (forma, grupo)) in FORMAS.iter().enumerate() {
        let Some(c) = forma.captures(&limpo) else {
            continue;
        };
        // "confirmar a decisão … que julgou nulo para PARCIAL PROCEDENTE": o que ficou é o segundo.
        let dito = c.get(3).unwrap_or_else(|| c.get(*grupo).unwrap());
        // "a NULIDADE da decisão de Primeira Instância", "IMPROCEDENTE a impugnação": o termo não é o do auto.
        if DE_OUTRA_COISA.is_match(&limpo[dito.end()..]) {
            return None;
        }
        let dito = dito.as_str();
        if i == 3 {
            let antes = limpo[..c.get(0).unwrap().start()].trim_end();
            // "mantendo … reformando …": não se sabe o que ficou. "O acórdão que manteve a decisão de procedência" e "o
            // pagamento da parte procedente" não são o que a decisão deixou de pé.
            if c[1].contains("REFORM")
                || c[1].ends_with("PARTE ")
                || ["QUE", "QUE HAVIA", "QUE TINHA"].iter().any(|q| antes.ends_with(q))
                // "mantendo a decisão que afastou a preliminar de nulidade e julgou …"
                || dito.starts_with("NUL") && DE_PRELIMINAR.is_match(&c[1])
            {
                return None;
            }
        }
        return Some(if dito.starts_with("IMPROC") {
            Resultado::Improcedente
        } else if dito.contains("CIAL") || dito.contains("EM PARTE") {
            Resultado::EmParte
        } else if dito.starts_with("NUL") {
            Resultado::Nulo
        } else {
            Resultado::Procedente
        });
    }
    None
}

/// O resultado na ementa: o da última frase que o traz, porque as de antes falam de outras coisas ("Mantida a autuação …
/// afastada a preliminar de nulidade").
fn resultado_da_ementa(ementa: &str) -> Option<Resultado> {
    ementa
        .rsplit(". ")
        .find_map(resultado)
        .or_else(|| resultado(ementa))
}

/// O resultado da decisão ou, sem ele, o da ementa. Erro quando os dois divergem ou faltam: o resumo manda ler a decisão.
fn resultado_final(f: &Folha) -> Result<Resultado, &'static str> {
    match (resultado(&f.decisao), resultado_da_ementa(&f.ementa)) {
        (Some(d), Some(e)) if d != e => Err("a decisão e a ementa divergem"),
        (Some(r), _) | (None, Some(r)) => Ok(r),
        (None, None) => Err("nem a decisão nem a ementa o dizem"),
    }
}

// ───────────────────────────── os títulos ─────────────────────────────

/// Um documento por acórdão: a folha copiada (mesmo processo, mesmo número) entra uma vez, a primeira. Devolve também
/// quantas eram cópia.
fn sem_copias(julgados: Vec<Julgado<'_>>) -> (Vec<Julgado<'_>>, usize) {
    let n = julgados.len();
    let mut vistos = HashSet::new();
    let out: Vec<Julgado> = julgados
        .into_iter()
        .filter(|j| vistos.insert((j.folha.chave, j.folha.pat())))
        .collect();
    let copias = n - out.len();
    (out, copias)
}

/// O processo dono de cada título que já está na árvore, da linha "PROCESSO" do corpo.
fn donos(dir: &Path) -> Result<HashMap<String, String>> {
    let mut out = HashMap::new();
    for entrada in std::fs::read_dir(dir)? {
        let caminho = entrada?.path();
        if caminho.extension().is_none_or(|e| e != "md") {
            continue;
        }
        let (h, _, corpo) = mddoc::parse_doc(&std::fs::read_to_string(&caminho)?)
            .with_context(|| format!("{} ilegível", caminho.display()))?;
        let pat = corpo
            .lines()
            .find_map(|l| l.strip_prefix("PROCESSO: "))
            .and_then(|v| processos(v).into_iter().next());
        if let Some(p) = pat {
            out.insert(h.titulo, escrever_pat(&p));
        }
    }
    Ok(out)
}

/// O título de cada acórdão (D-TATERO-4): o primeiro caso de cada número, pela data da sessão, fica sem o processo, e os
/// outros o levam. O número que já tem dono na árvore continua dele, mesmo que entre um caso mais antigo.
fn titulos(julgados: &[Julgado], mut donos: HashMap<String, String>) -> Vec<String> {
    let mut ordem: Vec<usize> = (0..julgados.len()).collect();
    ordem.sort_by_key(|&i| {
        let j = &julgados[i];
        let mes = j.caso.map(|c| (c.mes.0, c.mes.1, 32));
        (
            j.folha.sessao.or(mes).unwrap_or((j.folha.chave.ano, 13, 0)),
            j.folha.pat(),
        )
    });
    let mut out = vec![String::new(); julgados.len()];
    for i in ordem {
        let f = &julgados[i].folha;
        let titulo = f.chave.titulo();
        let pat = f.pat();
        let dono = donos.entry(titulo.clone()).or_insert_with(|| pat.clone());
        out[i] = if *dono == pat {
            titulo
        } else {
            format!("{titulo} (PAT {pat})")
        };
    }
    out
}

// ───────────────────────────── o documento ─────────────────────────────

/// O documento de um acórdão (D-TATERO-8), sem os nomes das partes e das pessoas (D-TATERO-12).
fn documento(j: &Julgado, titulo: &str) -> Doc {
    let f = &j.folha;
    let (voto, partes_do_voto) = sem_partes(&j.voto);
    let mut corpo: Vec<String> = f
        .campos
        .iter()
        .map(|(r, v)| match e_parte(r) {
            true => format!("{r}: {}", papel(r, v)),
            false => format!("{r}: {v}"),
        })
        .collect();
    corpo.push(f.numero_escrito.clone());
    corpo.push(String::new());
    if j.paginas_sem_texto > 0 {
        corpo.push(format!(
            "(Páginas do PDF sem texto, em branco ou em imagem: {}.)\n",
            j.paginas_sem_texto
        ));
    }
    if !voto.is_empty() {
        corpo.extend(voto);
        corpo.push(String::new());
    }
    corpo.push(format!("EMENTA: {}", f.ementa));
    corpo.push(String::new());
    corpo.push(f.decisao.clone());
    corpo.extend(f.credito.iter().cloned());
    corpo.push(match f.sessao {
        Some((a, m, d)) => format!("Sessão de {d:02}/{m:02}/{a}."),
        None => "A folha não traz a data da sessão.".to_string(),
    });
    // De novo, sobre o texto inteiro: o telefone partido no fim da linha.
    let corpo = mascarar(&corpo.join("\n"));
    // O cabeçalho que só traz a Fazenda ou um órgão não tem nome a procurar.
    let partes = f
        .campos
        .iter()
        .filter(|(r, v)| e_parte(r) && papel(r, v) != *v)
        .map(|(_, v)| v);
    let mut nomes = pessoas(partes.chain(&partes_do_voto).map(String::as_str));
    // Quem o voto apresenta sai também da ementa e da decisão.
    nomes.extend(pessoas_do_texto(&corpo));
    nomes.extend(solidarios(&corpo));
    let limpo = |t: &str| sem_pessoais(t, &nomes);
    let ementa = limpo(&f.ementa);
    let mut resumo = [primeira_linha(f), ementa.clone(), limpo(&f.decisao)].join("\n\n");
    let mut corpo = limpo(&corpo);
    let mut h = mddoc::cabecalho_jurisprudencia(titulo, &manchete(&ementa), &j.link);
    Marcas::default().fechar(&mut [&mut h.ementa, &mut resumo, &mut corpo]);
    (h, Some(resumo), corpo)
}

/// "Resultado: cobrança cancelada (auto de infração improcedente). Recurso voluntário julgado pela 1ª Câmara do TATE em
/// 03/02/2020. Votação: unânime. CRÉDITO TRIBUTÁRIO ORIGINAL PROCEDENTE: R$ 8.817,20."
fn primeira_linha(f: &Folha) -> String {
    let mut partes = vec![match resultado_final(f) {
        Ok(r) => format!("Resultado: {}.", r.por_extenso()),
        Err(motivo) => format!("Resultado: {motivo}; vale o que a decisão diz, abaixo."),
    }];
    let (recurso, julgado) = recurso(f);
    partes.push(format!(
        "{recurso} {julgado} pela {} do TATE{}.",
        f.chave.orgao.nome(),
        f.sessao
            .map_or(String::new(), |(a, m, d)| format!(" em {d:02}/{m:02}/{a}"))
    ));
    if let Some(v) = votacao(f) {
        partes.push(format!("Votação: {v}."));
    }
    let valores = valores(&f.credito);
    if !valores.is_empty() {
        partes.push(format!("{valores}."));
    }
    partes.join(" ")
}

/// O tipo do recurso e o particípio que concorda com ele: o da linha "RECURSO", salvo quando a decisão e o fim da ementa
/// dizem os dois outro ("RECURSO : VOLUNTÁRIO" num recurso de ofício, em 36 folhas); sem ele na linha, o da decisão.
fn recurso(f: &Folha) -> (&'static str, &'static str) {
    static RETIFICACAO: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"\bRETI?FICA|\bRET\b").unwrap());
    // "DE OF. E VOL."
    static OFICIO: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"OFIC|\bDE OF\b").unwrap());
    let tipo = |s: &str| {
        let s = sem_acento(s);
        let (voluntario, oficio) = (s.contains("VOL"), OFICIO.is_match(&s));
        if RETIFICACAO.is_match(&s) {
            Some(("Retificação de julgado", "decidida"))
        } else if s.contains("REVISIONAL") {
            Some(("Recurso revisional", "julgado"))
        } else if s.contains("ESPECIAL") || s.starts_with("ESP") {
            Some(("Recurso especial", "julgado"))
        } else if s.contains("REPRESENTA") {
            Some(("Representação", "julgada"))
        } else if voluntario && oficio {
            Some(("Recursos voluntário e de ofício", "julgados"))
        } else if voluntario {
            Some(("Recurso voluntário", "julgado"))
        } else if oficio {
            Some(("Recurso de ofício", "julgado"))
        } else {
            None
        }
    };
    let da_decisao = tipo(f.decisao.split_once("conhecer").map_or("", |(_, d)| d));
    // "Recurso de Ofício desprovido."
    let da_ementa: Vec<&str> = f
        .ementa
        .split(". ")
        .filter(|s| sem_acento(s).contains("PROVID"))
        .collect();
    da_decisao
        .filter(|d| tipo(&da_ementa.join(" ")) == Some(*d))
        .or_else(|| tipo(f.campo("RECURSO")))
        .or(da_decisao)
        .unwrap_or(("Recurso", "julgado"))
}

/// A votação que a decisão e o fim da ementa dizem; `None` quando divergem ("à unanimidade" numa, "por desempate" na outra)
/// ou quando a decisão "à unanimidade" nomeia um voto vencido.
fn votacao(f: &Folha) -> Option<&'static str> {
    let dita = |t: &str| {
        let t = sem_acento(t);
        if t.contains("DESEMPATE") || t.contains("VOTO DE QUALIDADE") {
            Some("por desempate")
        } else if t.contains("MAIORIA") {
            Some("por maioria")
        } else if t.contains("UNANIM") {
            Some("unânime")
        } else {
            None
        }
    };
    static DISSENTE: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"\bVENCID[OA]|VOTO DIVERGENTE D[OA] JULGADOR").unwrap());
    let dissente = DISSENTE.is_match(&sem_acento(&f.decisao));
    match (dita(&f.decisao), f.ementa.rsplit(". ").find_map(dita)) {
        (Some(d), Some(e)) if d != e => None,
        (d, e) => d.or(e).filter(|v| !(dissente && *v == "unânime")),
    }
}

/// As linhas dos valores numa frase, sem o aviso de que o crédito será atualizado.
fn valores(credito: &[String]) -> String {
    let linhas: Vec<&str> = credito
        .iter()
        .filter(|l| {
            !["ATUALIZ", "CORRIGID"]
                .iter()
                .any(|m| sem_acento(l).contains(m))
        })
        .map(|l| l.trim_end_matches(['.', ';', ':', ' ']))
        .filter(|l| !l.is_empty())
        .collect();
    if !linhas.iter().any(|l| l.contains("R$")) {
        return String::new();
    }
    match linhas.split_first() {
        Some((titulo, resto)) if !resto.is_empty() => format!("{titulo}: {}", resto.join("; ")),
        _ => linhas.join("; "),
    }
}

/// A manchete da ementa: o começo em maiúsculas, até o texto corrido, sem o travessão e o artigo ("– Os") que ficam no fim.
/// Quando é só o tributo ("ICMS –"), leva a 1ª frase corrida junto.
fn manchete(ementa: &str) -> String {
    static CORRIDO: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\p{Ll}{2,}").unwrap());
    static SOBRA: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"[\s–—.:;-]+(?:\p{L}{1,3}\s+)*$").unwrap());
    let Some(corrido) = CORRIDO.find(ementa) else {
        return ementa.to_string();
    };
    // A palavra em que o texto corrido começa ("Restou").
    let ini = ementa[..corrido.start()]
        .rfind(char::is_whitespace)
        .map_or(0, |i| i + 1);
    let m = SOBRA.replace(&ementa[..ini], "").into_owned();
    if m.chars().count() >= 12 {
        return m;
    }
    let fim = ementa[ini..]
        .find(". ")
        .map_or(ementa.len(), |i| ini + i + 1);
    ementa[..fim].to_string()
}

/// O acórdão de 2024 em diante cujo PDF é uma imagem (D-TATERO-9): o que a lista diz.
fn documento_escaneado(c: &Caso) -> Doc {
    let orgao = if c.plena { " Câmara Plena" } else { "" };
    let sessao = mes_ano(c.mes);
    let titulo = format!(
        "Acórdão TATE/RO{orgao} – PAT nº {} (sessão de {sessao})",
        escrever_pat(&c.pat)
    );
    let aviso = "O inteiro teor está só no PDF, que é uma imagem: o número do acórdão, o resultado e os votos não estão aqui.";
    let ementa = sem_pessoais(&mascarar(&c.ementa), &[]);
    let mut resumo = format!("{ementa}\n\n{aviso}");
    let mut corpo = format!(
        "PROCESSO: {}\nSESSÃO: {sessao}\n\nEMENTA (da lista do TATE): {ementa}\n\n{aviso}",
        escrever_pat(&c.pat)
    );
    let mut h = mddoc::cabecalho_jurisprudencia(&titulo, &ementa, c.link());
    Marcas::default().fechar(&mut [&mut h.ementa, &mut resumo, &mut corpo]);
    (h, Some(resumo), corpo)
}

// ───────────────────────────── súmulas e enunciados ─────────────────────────────

/// Uma súmula ou um enunciado (D-TATERO-10), do título à assinatura.
fn ler_sumula(texto: &str, url: &str) -> Result<Doc> {
    static SUMULA: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"(?i)^S[ÚU]MULA\s*(?:N\s*[º°]\s*)?0*(\d{1,3})(?:/(\d{4}))?\s*(?:[–-]\s*TATE/SEFIN)?\s*:?$").unwrap()
    });
    static ENUNCIADO: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"(?i)^ENUNCIADO\s*0*(\d{1,3})\b[\s.–-]*(.*)$").unwrap());
    static FIM: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"(?i)^(?:Porto Velho\b.{0,25}\d{1,2}|Documento assinado)").unwrap()
    });
    static FECHO: LazyLock<Regex> = LazyLock::new(|| Regex::new(r#"["”]\.?$"#).unwrap());
    static ATO: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^Ato Público nº").unwrap());
    static SUSPENSA: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"SUSPENSA\b.*").unwrap());
    static PARTIDA: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(\p{Ll})-(\p{Ll})").unwrap());
    static EM_COLUNAS: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"(?m)^\s*S[ÚU]MULA \d+ {3,}\S").unwrap());
    // A página do Diário em 3 colunas (a Súmula 1): vale a primeira, que tem menos de 50 letras de largura e parte as
    // palavras no fim da linha.
    let em_colunas = EM_COLUNAS.is_match(texto);
    let linhas: Vec<String> = juntar_partidos(texto)
        .replace('\u{c}', "\n")
        .lines()
        .map(|l| match em_colunas {
            true => clean(&l.chars().take(50).collect::<String>()),
            false => clean(l),
        })
        .filter(|l| !l.is_empty() && !RUIDO.is_match(l))
        .collect();
    let ate_a_assinatura = |i: usize| {
        let n = linhas[i..].iter().position(|l| FIM.is_match(l));
        &linhas[i..n.map_or(linhas.len(), |n| i + n)]
    };
    let doc = |titulo: String, ementa: String, mut resumo: String, mut corpo: String| {
        let mut h = mddoc::cabecalho_jurisprudencia(&titulo, &ementa, url);
        Marcas::default().fechar(&mut [&mut h.ementa, &mut resumo, &mut corpo]);
        (h, Some(resumo), corpo)
    };

    // O último título: antes dele vem "torna público … a edição da / Súmula 03:".
    if let Some(i) = linhas.iter().rposition(|l| SUMULA.is_match(l)) {
        let c = SUMULA.captures(&linhas[i]).expect("casou acima");
        let ano = c
            .get(2)
            .map_or(String::new(), |a| format!("/{}", a.as_str()));
        let titulo = format!("Súmula TATE/RO nº {}{ano}", &c[1]);
        // O texto vem entre aspas, e nas de 2021 em diante a assinatura não traz a data: acaba na linha que as fecha.
        let entre_aspas = &ate_a_assinatura(i)[1..];
        let n = entre_aspas.iter().position(|l| FECHO.is_match(l));
        let mut texto = junto(&entre_aspas[..n.map_or(entre_aspas.len(), |n| n + 1)]);
        if em_colunas {
            texto = PARTIDA.replace_all(&texto, "$1$2").into_owned();
        }
        let texto = texto.trim_matches(|c: char| "“”\" .".contains(c));
        if texto.is_empty() {
            bail!("{titulo} sem texto");
        }
        // A 5/2021 traz o aviso da suspensão e o ato que a suspendeu.
        return Ok(match linhas.iter().find_map(|l| SUSPENSA.find(l)) {
            Some(s) => {
                let ato = linhas.iter().rposition(|l| ATO.is_match(l)).unwrap_or(i);
                let ementa = format!("{texto}. ({})", s.as_str());
                let corpo = format!("{titulo}\n\n{ementa}\n\n{}", junto(ate_a_assinatura(ato)));
                doc(titulo, ementa.clone(), ementa, corpo)
            }
            None => {
                let ementa = format!("{texto}.");
                let corpo = format!("{titulo}\n\n{ementa}");
                doc(titulo, ementa.clone(), ementa, corpo)
            }
        });
    }

    let i = linhas
        .iter()
        .position(|l| ENUNCIADO.is_match(l))
        .context("sem o título da súmula ou do enunciado")?;
    let c = ENUNCIADO.captures(&linhas[i]).expect("casou acima");
    let titulo = format!("Enunciado TATE/RO nº {}", &c[1]);
    // O assunto continua até o ponto final ou a linha em que o texto começa ("Para uniformizar o entendimento…").
    let resto = &ate_a_assinatura(i)[1..];
    let mut assunto = c[2].to_string();
    let mut n = 0;
    for l in resto {
        let fechado = assunto.matches('(').count() == assunto.matches(')').count();
        if fechado && assunto.ends_with('.') || l.starts_with("Para ") {
            break;
        }
        assunto = junto(&[assunto, l.clone()]);
        n += 1;
    }
    if resto[n..].is_empty() {
        bail!("{titulo} sem texto");
    }
    let assunto = assunto.trim_end_matches([' ', '–', '-']).to_string();
    let corpo = format!("{titulo}\n\n{assunto}\n\n{}", resto[n..].join("\n"));
    Ok(doc(titulo, assunto, junto(&resto[n..]), corpo))
}

#[cfg(test)]
mod tests {
    use super::*;

    // Texto real do arquivo anual de 2020 (o `kit::docx`) e do PDF de um caso (`pdftotext -layout`), cortado, com as
    // partes, os julgadores, os processos, os números, os valores e os documentos trocados por fictícios.
    const EMENTAS: &str = include_str!("../tests/fixtures/ro-tate-ementas.txt");
    const CASO: &str = include_str!("../tests/fixtures/ro-tate-caso.txt");

    fn folha(n: usize) -> Folha {
        ler_folha(&folhas(EMENTAS)[n].1, Some(2020)).unwrap()
    }

    fn caso(pat: &str, mes: (u32, u32), link: Option<&str>) -> Caso {
        Caso {
            pat: pat.to_string(),
            plena: false,
            mes,
            ementa: "ICMS – DEIXAR DE RECOLHER O IMPOSTO".to_string(),
            link: link.map(str::to_string),
        }
    }

    fn julgado(folha: Folha) -> Julgado<'static> {
        Julgado {
            folha,
            voto: Vec::new(),
            paginas_sem_texto: 0,
            link: "https://tate/2020-EMENTAS.docx".to_string(),
            caso: None,
        }
    }

    // ───────────── as listas ─────────────

    fn post(titulo: &str, data: &str, categorias: &[u32], linhas: &[&str]) -> Post {
        Post {
            date: data.to_string(),
            title: Rendido {
                rendered: titulo.to_string(),
            },
            categories: categorias.to_vec(),
            content: Rendido {
                rendered: format!("<table><tr><td>PAT</td></tr>{}</table>", linhas.concat()),
            },
        }
    }

    fn categorias() -> Vec<Categoria> {
        [
            (1, "Sem categoria"),
            (19, "1ª Instância 2024"),
            (18, "2ª Instância 2024"),
            (20, "Câmara Plena 2024"),
        ]
        .map(|(id, n)| Categoria {
            id,
            name: n.to_string(),
        })
        .into()
    }

    #[test]
    fn a_lista_traz_a_2a_instancia_e_a_plena_e_deixa_a_1a_e_as_pautas_fora() {
        let linha = |pat: &str| {
            format!(
                "<tr><td><strong>PAT N°:</strong> {pat}<br>ICMS &#8211; TESE</td><td><a href=\"https://tate/{pat}.pdf\">\
                 {pat}</a></td></tr>"
            )
        };
        let (a, b, c, d, e) = (
            linha("20212799000001"),
            linha("20212799000002"),
            linha("20212799000003"),
            linha("20212799000004"),
            linha("20212799000005"),
        );
        let casos = listar(
            vec![
                post("Decisões 05.2024", "2024-08-01", &[18], &[&a]),
                post("Decisões 05.2024", "2024-08-01", &[19], &[&b]),
                post("Decisões 06.2024", "2024-08-01", &[20], &[&c]),
                post("Pautas 05.2024", "2024-08-01", &[18], &[&d]),
                post("Decisão 12/2021", "2022-03-01", &[1], &[&e]),
            ],
            &categorias(),
        );
        let v: Vec<_> = casos
            .iter()
            .map(|c| (c.pat.as_str(), c.plena, c.mes))
            .collect();
        assert_eq!(
            v,
            [
                ("20212799000001", false, (2024, 5)),
                ("20212799000003", true, (2024, 6)),
                ("20212799000005", false, (2021, 12)),
            ]
        );
        assert_eq!(casos[0].ementa, "ICMS – TESE");
        assert_eq!(casos[0].chave_do_cache(), "caso-20212799000001-2a-2024-05");
        assert_eq!(
            casos[1].chave_do_cache(),
            "caso-20212799000003-plena-2024-06"
        );
    }

    #[test]
    fn o_caso_com_dois_pdfs_fica_com_o_do_post_mais_novo_e_o_de_outro_mes_e_outro() {
        let com = |url: &str| {
            format!(
                "<tr><td>PAT N°: 20212799000001<br>ICMS</td><td><a href='{url}'>20212799000001</a></td></tr>"
            )
        };
        let sem = "<tr><td>PAT N°: 20212799000001<br>ICMS</td><td>20212799000001</td></tr>";
        let casos = listar(
            vec![
                post(
                    "Decisões 05.2024",
                    "2024-08-01",
                    &[18],
                    &[&com("https://t/20212799000001.pdf")],
                ),
                post(
                    "Decisões 05.2024",
                    "2026-11-19",
                    &[18],
                    &[&com("https://t/20212799000001-MASCARADO.pdf")],
                ),
                post("Decisões 05.2024", "2026-12-01", &[18], &[sem]),
                post(
                    "Decisões 07.2024",
                    "2024-10-01",
                    &[18],
                    &[&com("https://t/20212799000001-2.pdf")],
                ),
            ],
            &categorias(),
        );
        let v: Vec<_> = casos.iter().map(|c| (c.mes, c.link())).collect();
        assert_eq!(
            v,
            [
                ((2024, 5), "https://t/20212799000001-MASCARADO.pdf"),
                ((2024, 7), "https://t/20212799000001-2.pdf"),
            ]
        );
    }

    #[test]
    fn o_processo_da_lista_e_o_do_arquivo_o_do_link_ou_o_da_celula() {
        let l = |url: &str, texto: &str| Some((url.to_string(), texto.to_string()));
        let pat =
            |link: Option<(String, String)>, celula: &str| pat_da_lista(link.as_ref(), celula);
        // O escrito na linha não é o do arquivo.
        assert_eq!(
            pat(
                l("https://t/2024/20212799000001-ok.pdf", "20212799000009"),
                "PAT N°: 20212799000009"
            )
            .unwrap(),
            "20212799000001"
        );
        assert_eq!(
            pat(
                l("https://t/2025/01-000001-5-falta.pdf", "01-000001-5"),
                "PAT N°: 01-000001-5"
            )
            .unwrap(),
            "010000015"
        );
        assert_eq!(
            pat(None, "PAT Nº: 2021.2799.0000-01 ICMS").unwrap(),
            "20212799000001"
        );
        assert_eq!(pat(None, "PROCESSO"), None);
        assert_eq!(escrever_pat("010000015"), "01-000001-5");
    }

    #[test]
    fn a_ementa_da_lista_perde_o_processo_e_o_hifen_de_controle() {
        assert_eq!(
            ementa_da_lista("PAT Nº: 20212799000001\nICMS/MULTA – TESE –\nCONCLUSÃO"),
            "ICMS/MULTA – TESE – CONCLUSÃO"
        );
        assert_eq!(
            ementa_da_lista("PAT N°: 01-000001-5 EMENTA: ICMS-DIFAL\u{2}ILEGITIMIDADE"),
            "ICMS-DIFAL-ILEGITIMIDADE"
        );
    }

    fn paginas(ementas: &[&str], sumulas: usize) -> Vec<Pagina> {
        let pagina = |slug: &str, urls: Vec<String>| Pagina {
            slug: slug.to_string(),
            content: Rendido {
                rendered: urls
                    .iter()
                    .map(|u| format!("<a href=\"{u}\">abrir</a><a href=\"{u}\">baixar</a>"))
                    .collect(),
            },
        };
        vec![
            pagina(
                "consultar-ementas",
                ementas
                    .iter()
                    .map(|n| format!("https://t/2024/{n}"))
                    .collect(),
            ),
            pagina(
                "sumulas-do-tate-ro",
                (0..sumulas)
                    .map(|n| format!("https://t/s{n}.pdf"))
                    .collect(),
            ),
            pagina(
                "enunciados-tate-ro",
                (0..10).map(|n| format!("https://t/e{n}.pdf")).collect(),
            ),
        ]
    }

    #[test]
    fn os_arquivos_anuais_e_as_sumulas_saem_das_paginas_e_a_falta_de_um_para() {
        let todos = [
            "2019-EMENTAS.docx",
            "2020-EMENTAS.docx",
            "2021-EMENTAS.docx",
            "EMENTAS-2022.pdf",
            "2023-EMENTAS-6.pdf",
        ];
        let v = arquivos_anuais(&paginas(&todos, 7)).unwrap();
        // O ano é o do nome do arquivo, não o da pasta do WordPress.
        assert_eq!(v[2], (2022, "https://t/2024/EMENTAS-2022.pdf".to_string()));
        assert_eq!(v.len(), 4);
        let e = arquivos_anuais(&paginas(&todos[..4], 7)).unwrap_err();
        assert!(e.to_string().contains("2023"), "{e}");
        assert_eq!(links_das_sumulas(&paginas(&todos, 7)).unwrap().len(), 17);
        assert!(links_das_sumulas(&paginas(&todos, 6)).is_err());
    }

    // ───────────── a folha ─────────────

    #[test]
    fn a_folha_comum() {
        let f = folha(0);
        assert_eq!(f.chave.titulo(), "Acórdão TATE/RO 1ª Câmara nº 4/2020");
        assert_eq!(f.processos, ["20182799000001"]);
        assert_eq!(f.campo("RECORRENTE"), "COMERCIAL EXEMPLO S/A.");
        assert_eq!(f.sessao, Some((2020, 2, 3)));
        assert!(f.ementa.starts_with("ICMS – DEIXAR DE EFETUAR") && f.ementa.ends_with("Unânime."));
        // Sem quem participou do julgamento, os valores e as assinaturas.
        assert!(f.decisao.starts_with("Vistos, relatados"));
        assert!(
            f.decisao
                .ends_with("faz parte integrante da presente decisão.")
        );
        assert_eq!(f.credito[1], "FATOR GERADOR EM 05/12/2018: R$ 1.234,56");
        assert_eq!(f.credito.len(), 3);
        // O PDF que perde os espaços: os valores não ficam colados na decisão.
        let sem_espaco = EMENTAS.replacen(
            "CRÉDITO TRIBUTÁRIO ORIGINAL",
            "CRÉDITOTRIBUTÁRIOORIGINAL",
            1,
        );
        let g = ler_folha(&folhas(&sem_espaco)[0].1, Some(2020)).unwrap();
        assert_eq!((g.decisao, g.credito.len()), (f.decisao, 3));
    }

    #[test]
    fn da_frase_dos_participantes_so_fica_o_voto_vencido() {
        let d = "ACORDAM em negar provimento. Participaram do julgamento os Julgadores: Fulano de Tal e Sicrano Modelo. \
                 Afastado o Sr. Beltrano. ";
        assert_eq!(sem_participantes(d), "ACORDAM em negar provimento.");
        assert_eq!(
            sem_participantes(&format!(
                "{d}Voto divergente de Sicrano pela improcedência, vencido."
            )),
            "ACORDAM em negar provimento. Voto divergente de Sicrano pela improcedência, vencido."
        );
    }

    #[test]
    fn a_folha_em_tabela_sem_a_camara_no_numero_usa_a_do_relatorio() {
        let f = folha(3);
        assert_eq!(f.chave.titulo(), "Acórdão TATE/RO 2ª Câmara nº 4/2020");
        assert_eq!(f.processos, ["20162999000004"]);
        assert_eq!(f.numero_escrito, "ACÓRDÃO: Nº. 004/20/ª CÂMARA/TATE/SEFIN.");
        assert_eq!(f.credito, ["VALOR DA AUTUAÇÃO ORIGINAL", "R$ 2.000,00"]);
    }

    #[test]
    fn a_folha_retirada_de_pauta_fica_fora_e_a_anterior_nao_vai_com_ela() {
        // A retirada traz os rótulos do cabeçalho todos numa célula.
        let casos = [
            caso("20182799000001", (2020, 2), Some("https://t/a.pdf")),
            caso("20162999000004", (2020, 3), Some("https://t/b.pdf")),
        ];
        let mut r = Rodada::default();
        let e = r.anual(2020, "https://t/2020.docx", EMENTAS, &casos);
        // 4 folhas são menos que as de um arquivo inteiro.
        assert!(e.unwrap_err().to_string().contains("veio cortado"));
        let v: Vec<_> = r
            .julgados
            .iter()
            .map(|j| (j.folha.chave.numero, j.caso.map(|c| c.link())))
            .collect();
        assert_eq!(
            v,
            [
                (4, Some("https://t/a.pdf")),
                (28, None),
                // A folha diz "05 de março de 2019": vale o ano do arquivo, e o caso é achado por ele.
                (4, Some("https://t/b.pdf")),
                (4, None),
            ]
        );
        assert_eq!(r.julgados[2].folha.sessao, Some((2020, 3, 5)));
        assert!(r.fora.is_empty());
        assert_eq!(r.julgados[0].link, "https://t/2020.docx");
    }

    #[test]
    fn as_outras_marcas_da_folha_que_nao_foi_julgada() {
        for l in [
            "RETIRADO DE PAUTA – DILIGÊNCIA",
            "PROCESSO RETIRADO DE PAUTA",
            "JULGAMENTO SUSPENSO",
            "ACÓRDÃO Nº XXX/20/1ª CÂMARA/TATE/SEFIN",
        ] {
            assert!(RETIRADA.is_match(l), "{l}");
        }
        assert!(!RETIRADA.is_match("ACÓRDÃO Nº 010/20/1ª CÂMARA/TATE/SEFIN"));
        assert!(!RETIRADA.is_match("A mercadoria retirada do estabelecimento"));
    }

    #[test]
    fn a_folha_do_pdf_anual_leva_a_pagina_no_link() {
        let mut r = Rodada::default();
        let texto = format!("\u{c}\u{c}{EMENTAS}");
        r.anual(2020, "https://t/2022.pdf", &texto, &[])
            .unwrap_err();
        assert_eq!(r.julgados[0].link, "https://t/2022.pdf#page=3");
    }

    #[test]
    fn as_formas_do_numero() {
        let n = |l: &str| {
            numero_da_folha(l, Some(2020))
                .map(|(n, letra, ano, resto)| (n, letra, ano, Orgao::ler(&resto)))
        };
        let (p, s, cp) = (
            Some(Orgao::Primeira),
            Some(Orgao::Segunda),
            Some(Orgao::Plena),
        );
        assert_eq!(
            n("ACÓRDÃO Nº 246/20/1ª CÂMARA/TATE/SEFIN"),
            Some((246, None, 2020, p))
        );
        assert_eq!(
            n("ACÓRDÃO: Nº. 0304/2021/2ª CAMARA/TATE/SEFIN."),
            Some((304, None, 2021, s))
        );
        assert_eq!(
            n("ACÓRDÃO Nº 185/2022/1.ª CÂMARA/TATE/SEFIN"),
            Some((185, None, 2022, p))
        );
        assert_eq!(
            n("ACORDÃO Nº 181/21//2ª CAMARA/TATE/SEFIN"),
            Some((181, None, 2021, s))
        );
        assert_eq!(
            n("ACÓRDÃO Nº 224A/21/2ª CÂMARA/TATE/SEFIN"),
            Some((224, Some('A'), 2021, s))
        );
        assert_eq!(
            n("ACÓRDÃO Nº 053-A/2023/2ª CÂMARA/TATE/SEFIN"),
            Some((53, Some('A'), 2023, s))
        );
        // Sem o ano: o do arquivo, e nunca "2ª" como o ano.
        assert_eq!(
            n("ACÓRDÃO Nº 161/2ª CÂMARA/TATE/SEFIN"),
            Some((161, None, 2020, s))
        );
        assert_eq!(numero_da_folha("ACÓRDÃO Nº 161/2ª CÂMARA", None), None);
        // Quatro da Plena de 2020 dizem "1ª CÂMARA PLENA".
        assert_eq!(
            n("ACÓRDÃO Nº 041/20/1ª CÂMARA PLENA/TATE/SEFIN"),
            Some((41, None, 2020, cp))
        );
        assert_eq!(n("ACÓRDÃO"), None);
        let com_letra = Chave {
            orgao: Orgao::Segunda,
            numero: 224,
            letra: Some('A'),
            ano: 2021,
        };
        assert_eq!(
            com_letra.titulo(),
            "Acórdão TATE/RO 2ª Câmara nº 224-A/2021"
        );
    }

    #[test]
    fn a_folha_que_julga_mais_de_um_processo() {
        assert_eq!(
            processos("Nº 20222799000001, 20222799000002 - E-PAT: 017.096"),
            ["20222799000001", "20222799000002"]
        );
        assert_eq!(processos("Nº 01-000001-5 - FÍSICO"), ["010000015"]);
    }

    #[test]
    fn a_folha_sem_uma_das_marcas_e_erro() {
        let sem = |marca: &str| {
            let linhas: Vec<String> = folhas(EMENTAS)[0]
                .1
                .iter()
                .filter(|l| !l.contains(marca))
                .cloned()
                .collect();
            format!("{:#}", ler_folha(&linhas, Some(2020)).unwrap_err())
        };
        assert!(sem("EMENTA").contains("sem a EMENTA"));
        assert!(sem("Vistos").contains("Vistos"));
        assert!(sem("ACÓRDÃO Nº").contains("sem o número do acórdão"));
        assert!(sem("PROCESSO").contains("sem o número do processo"));
    }

    #[test]
    fn as_datas() {
        assert_eq!(
            data("TATE, Sala de Sessões, 18 de novembro de 2020."),
            Some((2020, 11, 18))
        );
        assert_eq!(
            data("Sala de Sessões, 1º de Março de 2021"),
            Some((2021, 3, 1))
        );
        assert_eq!(
            data("TATE, Sala de Sessões, 08/11/2023"),
            Some((2023, 11, 8))
        );
        // Sem um dos "de" ou com uma letra a mais.
        for (escrito, d) in [
            ("Sala de Sessões, 10 fevereiro de 2020.", (2020, 2, 10)),
            ("Sala de Sessões, 24 de junho 2020.", (2020, 6, 24)),
            ("Sala de Sessões, 04b de maio de 2022.", (2022, 5, 4)),
        ] {
            assert_eq!(data(escrito), Some(d), "{escrito}");
        }
        assert_eq!(data("Sala de Sessões, 45 de maio de 2023"), None);
        assert_eq!(data("Sala de Sessões,"), None);
    }

    #[test]
    fn o_hifen_do_fim_da_linha_e_da_palavra() {
        let ls = ["ICMS-", "ST, mantendo-", "se a decisão –", "Unânime"].map(str::to_string);
        assert_eq!(junto(&ls), "ICMS-ST, mantendo-se a decisão – Unânime");
    }

    #[test]
    fn o_e_mail_e_o_telefone_somem() {
        assert_eq!(
            mascarar("contato@exemplo.test.br, tel. (69) 90000-0000, (69)9000 0000"),
            "[e-mail omitido], tel. [telefone omitido], [telefone omitido]"
        );
    }

    // ───────────── as partes ─────────────

    #[test]
    fn a_linha_da_parte_diz_o_papel() {
        for (rotulo, valor, escrito) in [
            ("RECORRENTE", "COMERCIAL EXEMPLO S/A.", "o contribuinte"),
            ("RECORRENTE", "F. T. M. S/A", "o contribuinte"),
            ("RECORRIDA", "FULANO DE TAL", "o contribuinte"),
            (
                "RESPONSÁVEL SOLIDÁRIO",
                "FULANO DE TAL",
                "o responsável solidário",
            ),
            (
                "RESPONSÁVEIS",
                "FULANO DE TAL E BELTRANO DE TAL",
                "o responsável solidário",
            ),
            (
                "INTERESSADOS",
                "FAZENDA PÚBLICA ESTADUAL E COMERCIAL EXEMPLO LTDA",
                "a Fazenda Pública Estadual e o contribuinte",
            ),
            // Só a Fazenda ou um órgão: fica como está.
            (
                "RECORRIDA",
                "FAZENDA PÚBLICA ESTADUAL",
                "FAZENDA PÚBLICA ESTADUAL",
            ),
            (
                "RECORRIDA",
                "2ª INSTÂNCIA/TATE/SEFIN",
                "2ª INSTÂNCIA/TATE/SEFIN",
            ),
            (
                "RECORRIDA",
                "FAZ PUB EST E 2ª INST",
                "FAZ PUB EST E 2ª INST",
            ),
            // Também com erro de digitação.
            (
                "RECORRIDA",
                "FAZENDA OPÚBLICA ESTADUAL",
                "FAZENDA OPÚBLICA ESTADUAL",
            ),
            (
                "RECORRENTE",
                "2ª INSTACIATATE/SEFIN",
                "2ª INSTACIATATE/SEFIN",
            ),
            (
                "INTERESSADOS",
                "COMERCIAL EXEMPLO LTDA/FAZ.PÚBLICA EST.",
                "a Fazenda Pública Estadual e o contribuinte",
            ),
            ("RECORRENTE", "FAZENDA PARAÍSO LTDA", "o contribuinte"),
        ] {
            assert_eq!(papel(rotulo, valor), escrito, "{valor}");
        }
    }

    #[test]
    fn o_cabecalho_repetido_no_voto_perde_o_nome_e_o_que_vem_com_ele() {
        let ls = |s: &str| s.lines().map(str::to_string).collect::<Vec<_>>();
        let voto = "PROCESSO: 20222999000011\n\
                    SUJEITO PASSIVO: COMERCIAL EXEMPLO DE\n\
                    MATERIAIS LTDA\n\
                    INSCRIÇÃO ESTADUAL: 0000\n\
                    ADVOGADO: Beltrano Modelo\n\
                    RECORRIDÁ : FULANO EXEMPLO MODELO\n\
                    RESPONSÁVEIS : BELTRANO AMOSTRA\n\
                    INTERESSADA: FAZENDA PÚBLICA ESTADUAL\n\
                    JULGADOR: Sicrano de Tal\n\
                    O sujeito passivo recorreu.";
        let (linhas, partes) = sem_partes(&ls(voto));
        assert_eq!(
            linhas,
            ls("PROCESSO: 20222999000011\n\
                SUJEITO PASSIVO: o contribuinte\n\
                RECORRIDÁ : o contribuinte\n\
                RESPONSÁVEIS : o responsável solidário\n\
                INTERESSADA: FAZENDA PÚBLICA ESTADUAL\n\
                JULGADOR: Sicrano de Tal\n\
                O sujeito passivo recorreu.")
        );
        // De onde saem os nomes: só as linhas que mudaram.
        assert_eq!(
            partes,
            [
                "COMERCIAL EXEMPLO DE MATERIAIS LTDA",
                "FULANO EXEMPLO MODELO",
                "BELTRANO AMOSTRA"
            ]
        );
    }

    #[test]
    fn o_solidario_sem_o_tratamento_e_a_placa_sem_a_palavra_somem() {
        for (texto, limpo) in [
            (
                "a responsabilidade solidária de Fulano Exemplo Modelo pelo crédito",
                "a responsabilidade solidária de [NOME OMITIDO] pelo crédito",
            ),
            (
                "Solidários apenas para: Fulano Exemplo Modelo e Beltrano Exemplo Amostra.",
                "Solidários apenas para: [NOME OMITIDO] e [NOME OMITIDO].",
            ),
            (
                "conduzia o veículo ABC1D23, placas ABC 1D23 e DEF 4G56",
                "conduzia o veículo [PLACA OMITIDA], placas [PLACA OMITIDA] e [PLACA OMITIDA]",
            ),
            (
                "a responsabilização de Fulano Exemplo, o empresário Beltrano Exemplo, a gerente Sicrana Exemplo e o SR FULANO MODELO",
                "a responsabilização de [NOME OMITIDO], o empresário [NOME OMITIDO], a gerente [NOME OMITIDO] e o SR [NOME OMITIDO]",
            ),
            (
                "a identidade e o CPF 111.222.333-44 de Fulano Exemplo Modelo.",
                "a identidade e o CPF 111.222.333-44 de [NOME OMITIDO].",
            ),
            (
                "pelo Sr. Fiscal, pelo Sr. Auditor, pelo Sr. Procurador e pelo Sr. Conselheiro",
                "pelo Sr. Fiscal, pelo Sr. Auditor, pelo Sr. Procurador e pelo Sr. Conselheiro",
            ),
            // Só o primeiro nome; o de quem tem cargo público e o cargo ficam.
            (
                "o sujeito passivo (Sr. Fulano), o Sr. Beltrano. O julgador singular, Sr. Sicrano de Tal, e o Sr. Presidente.",
                "o sujeito passivo (Sr. [NOME OMITIDO]), o Sr. [NOME OMITIDO]. O julgador singular, Sr. Sicrano de Tal, e o Sr. Presidente.",
            ),
            // A empresa e o número que não é placa ficam.
            (
                "a responsabilidade solidária de Comercial Exemplo Ltda no RIC 2018",
                "a responsabilidade solidária de Comercial Exemplo Ltda no RIC 2018",
            ),
        ] {
            assert_eq!(sem_pessoais(texto, &solidarios(texto)), limpo);
        }
    }

    // ───────────── o PDF de um caso ─────────────

    #[test]
    fn o_marcador_de_lista_do_pdf_vira_o_ponto() {
        let (linhas, _) = linhas_do_pdf("\u{f0b7}   a remessa;\n\u{f0b7} a devolução.");
        assert_eq!(linhas, ["• a remessa;", "• a devolução."]);
    }

    #[test]
    fn do_pdf_vale_a_ultima_folha_e_nao_o_termo_nem_o_acordao_transcrito() {
        let p = ler_pdf(CASO).unwrap();
        assert_eq!(
            p.folha.chave.titulo(),
            "Acórdão TATE/RO 2ª Câmara nº 901/2024"
        );
        assert_eq!(p.folha.processos, ["20222999000011"]);
        assert_eq!(p.folha.campo("RECORRIDA"), "COMERCIAL EXEMPLO LTDA");
        assert_eq!(p.folha.sessao, Some((2024, 4, 16)));
        assert_eq!(resultado_final(&p.folha), Ok(Resultado::Improcedente));
        let voto = p.voto.join("\n");
        assert!(voto.starts_with("PROCESSO : 20222999000011 EPAT 99001"));
        assert!(voto.contains("ACÓRDÃO Nº 902/22/1ª CÂMARA/TATE/SEFIN"));
        assert!(
            voto.ends_with("Porto Velho, 16 de abril de 2024."),
            "{voto}"
        );
        for sobra in ["GOVERNO", "Página", "Assinado", "11144477735", "977/2024"] {
            assert!(!voto.contains(sobra), "sobrou {sobra}");
        }
        assert_eq!(p.paginas_sem_texto, 0);
    }

    #[test]
    fn as_formas_da_assinatura_digital_sao_ruido() {
        for l in [
            "FULANO DE TAL Assinado de forma digital por FULANO DE TAL",
            "Assinado de forma",
        ] {
            assert!(RUIDO.is_match(l), "{l}");
        }
        assert!(!RUIDO.is_match("O contrato foi assinado de forma regular."));
    }

    /// A linha só com o número da página sai; os dois últimos algarismos, sozinhos na linha, não.
    #[test]
    fn os_dois_ultimos_do_cpf_nao_sao_o_numero_da_pagina() {
        let texto = CASO.replacen("É como voto.", "É como voto. CPF 529.982.247-\n25\n 7\n", 1);
        let voto = ler_pdf(&texto).unwrap().voto.join("\n");
        assert!(voto.contains("É como voto. CPF 529.982.247-25"), "{voto}");
        let sumula = "Súmula 09:\n\"O CPF 529.982.247-\n25\n paga.\"\n Fulano de Tal\n";
        let (h, ..) = ler_sumula(sumula, "u").unwrap();
        assert_eq!(h.ementa, "O CPF [CPF 1] paga.");
    }

    #[test]
    fn as_paginas_sem_texto_sao_contadas() {
        let com_imagem = CASO.replacen(
            '\u{c}',
            "\u{c}      GOVERNO DO ESTADO DE RONDÔNIA\n\u{c}",
            1,
        );
        assert_eq!(ler_pdf(&com_imagem).unwrap().paginas_sem_texto, 1);
    }

    #[test]
    fn o_voto_que_vem_depois_da_folha() {
        let inicio = CASO.find("      GOVERNO DO ESTADO DE RONDÔNIA").unwrap();
        let (voto, folha) = CASO.split_at(inicio);
        let termo = CASO
            .trim_end_matches(['\u{c}', '\n'])
            .rsplit('\u{c}')
            .next()
            .unwrap();
        let folha = &folha[..folha.find('\u{c}').unwrap()];
        // Sem o acórdão transcrito, que aqui seria a última folha.
        let voto = voto.replace("Vistos, relatados e discutidos", "Discutidos");
        let p = ler_pdf(&format!("{folha}\u{c}{voto}\u{c}{termo}")).unwrap();
        assert_eq!(p.folha.chave.numero, 901);
        let v = p.voto.join("\n");
        assert!(
            v.contains("PROCESSO : 20222999000011 EPAT") && v.contains("É como voto."),
            "{v}"
        );
        assert!(!v.contains("977/2024"), "o Termo de assinatura entrou");
    }

    #[test]
    fn a_assinatura_sai_e_o_texto_longo_depois_da_data_fica() {
        let ls = |v: &[&str]| v.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        let v = ls(&["Voto.", "É como voto.", "", "FULANO DE TAL", "Julgador"]);
        assert_eq!(sem_assinatura(&v), &v[..2]);
        let v = ls(&["Voto.", "forma Velho, 25 de setembro de 2024.", "FULANO"]);
        assert_eq!(sem_assinatura(&v), &v[..2]);
        let longo = "texto ".repeat(200);
        let v = ls(&["TATE, 10 de março de 2024", &longo]);
        assert_eq!(sem_assinatura(&v), &v[..]);
    }

    // ───────────── o resultado ─────────────

    #[test]
    fn o_resultado_e_o_que_a_decisao_deixou_de_pe() {
        use Resultado::*;
        for (texto, r) in [
            // De 2020 a 2026, uma de cada forma.
            (
                "negar-lhe provimento, mantendo-se a decisão de Primeira Instância de PROCEDENTE do auto",
                Procedente,
            ),
            (
                "negar-lhe provimento, mantendo a decisão de Primeira Instância que julgou improcedente o auto",
                Improcedente,
            ),
            (
                "mantendo a decisão que julgou PALCIAL PROCEDENTE o auto de infração",
                EmParte,
            ),
            (
                "manter a decisão de Primeira Instância que julgou NULO o auto de infração",
                Nulo,
            ),
            (
                "reformando-se a decisão de Primeira Instância de procedente para IMPROCEDENTE o auto",
                Improcedente,
            ),
            (
                "dar-lhe provimento parcial, reformando a decisão singular de procedente para parcial procedente",
                EmParte,
            ),
            (
                "reformando a decisão de “improcedente” para “PROCEDENTE” o auto de infração",
                Procedente,
            ),
            (
                "confirmar a decisão de Segunda Instância que julgou nulo para PARCIAL PROCEDENTE o auto",
                EmParte,
            ),
        ] {
            assert_eq!(resultado(texto), Some(r), "{texto}");
        }
        assert_eq!(
            resultado("conhecer do recurso e negar-lhe provimento"),
            None
        );
        // Não se sabe o que ficou, ou o termo não é o do auto de infração.
        for texto in [
            "mantendo a multa e reformando o que foi julgado procedente",
            "reformar a decisão de procedente para declarar a NULIDADE da decisão de Primeira Instância",
            "manter a decisão que julgou improcedente a impugnação",
            "mantendo a decisão que afastou a preliminar de nulidade e julgou procedente o auto",
            "anular o acórdão que manteve a decisão de procedência do auto",
            "mantido o lançamento, extinto pelo pagamento da parte procedente",
        ] {
            assert_eq!(resultado(texto), None, "{texto}");
        }
    }

    #[test]
    fn o_resultado_da_ementa_e_o_da_ultima_frase() {
        let e = "Mantida a exigência, afastada a preliminar de nulidade. Reformada a decisão de procedente para \
                 improcedente. Recurso provido.";
        assert_eq!(resultado_da_ementa(e), Some(Resultado::Improcedente));
    }

    #[test]
    fn sem_o_resultado_na_decisao_vale_o_da_ementa_e_na_divergencia_nenhum() {
        let mut f = folha(0);
        assert_eq!(resultado_final(&f), Ok(Resultado::Procedente));
        f.decisao = "Vistos, … ACORDAM em negar-lhe provimento.".to_string();
        assert_eq!(resultado_final(&f), Ok(Resultado::Procedente));
        f.decisao = "Vistos, … mantendo a decisão que julgou NULO o auto de infração.".to_string();
        assert!(resultado_final(&f).unwrap_err().contains("divergem"));
        assert!(
            primeira_linha(&f).starts_with(
                "Resultado: a decisão e a ementa divergem; vale o que a decisão diz, abaixo. Recurso voluntário"
            )
        );
    }

    #[test]
    fn a_primeira_linha_do_resumo() {
        assert_eq!(
            primeira_linha(&folha(0)),
            "Resultado: cobrança mantida (auto de infração procedente). Recurso voluntário julgado pela 1ª Câmara do TATE \
             em 03/02/2020. Votação: unânime. CRÉDITO TRIBUTÁRIO ORIGINAL PROCEDENTE: FATOR GERADOR EM 05/12/2018: R$ \
             1.234,56."
        );
        // "Desprovido" no recurso de ofício é cobrança cancelada.
        assert_eq!(
            primeira_linha(&folha(1)),
            "Resultado: cobrança cancelada (auto de infração improcedente). Recurso de ofício julgado pela 1ª Câmara do \
             TATE em 12/02/2020. Votação: unânime."
        );
        assert_eq!(
            primeira_linha(&folha(3)),
            "Resultado: cobrança cancelada (auto de infração improcedente). Retificação de julgado decidida pela 2ª Câmara \
             do TATE em 05/03/2019. Votação: por maioria. VALOR DA AUTUAÇÃO ORIGINAL: R$ 2.000,00."
        );
    }

    #[test]
    fn os_tipos_de_recurso() {
        let mut f = folha(0);
        let ementa = std::mem::take(&mut f.ementa);
        for (escrito, tipo) in [
            (
                "VOLUNTÁRIO E DE OFÍCIO Nº 1/20",
                "Recursos voluntário e de ofício",
            ),
            ("DE OF. E VOL. Nº 1/20", "Recursos voluntário e de ofício"),
            ("REVISIONAL Nº 1/20", "Recurso revisional"),
            ("ESPECIAL Nº 1/20", "Recurso especial"),
            ("REPRESENTAÇÃO Nº 1/20", "Representação"),
            // Só o número: vale o da decisão ("conhecer do Recurso Voluntário").
            ("Nº 1/20", "Recurso voluntário"),
        ] {
            f.campos[1].1 = escrito.to_string();
            assert_eq!(recurso(&f).0, tipo, "{escrito}");
        }
        // A linha está errada quando a decisão e o fim da ementa dizem, os dois, outro recurso.
        f.campos[1].1 = "DE OFÍCIO Nº 1/20".to_string();
        assert_eq!(recurso(&f).0, "Recurso de ofício");
        f.ementa = ementa;
        assert_eq!(recurso(&f).0, "Recurso voluntário");
    }

    #[test]
    fn a_votacao_some_quando_a_decisao_e_a_ementa_divergem() {
        let mut f = folha(0);
        assert_eq!(votacao(&f), Some("unânime"));
        f.ementa = "ICMS – EXEMPLO. Recurso desprovido. Decisão por maioria.".to_string();
        assert_eq!(votacao(&f), None);
        assert!(!primeira_linha(&f).contains("Votação"));
        // Só um dos dois a diz.
        f.decisao = "ACORDAM em negar provimento.".to_string();
        assert_eq!(votacao(&f), Some("por maioria"));
        // "À unanimidade" com um voto vencido.
        f.ementa = "ICMS – EXEMPLO. Decisão unânime.".to_string();
        assert_eq!(votacao(&f), Some("unânime"));
        for dissenso in [
            "Vencido o julgador Fulano.",
            "Voto divergente do Julgador Fulano.",
        ] {
            f.decisao = format!("ACORDAM à unanimidade em negar provimento. {dissenso}");
            assert_eq!(votacao(&f), None, "{dissenso}");
        }
    }

    // ───────────── os títulos ─────────────

    #[test]
    fn o_numero_repetido_leva_o_processo_menos_no_primeiro_pela_data() {
        // A 0 e a 4 são a 4/2020 da 1ª Câmara, de fevereiro e de março; a 3 é a da 2ª Câmara. O processo da de março é o
        // mais antigo: a ordem é a da sessão.
        let mut v = [4, 3, 0].map(|i| julgado(folha(i)));
        v[0].folha.processos[0] = "20172799000005".to_string();
        assert_eq!(
            titulos(&v, HashMap::new()),
            [
                "Acórdão TATE/RO 1ª Câmara nº 4/2020 (PAT 20172799000005)",
                "Acórdão TATE/RO 2ª Câmara nº 4/2020",
                "Acórdão TATE/RO 1ª Câmara nº 4/2020",
            ]
        );
        // O que já está na árvore continua com o título, mesmo sendo o segundo pela data.
        let titulo = "Acórdão TATE/RO 1ª Câmara nº 4/2020".to_string();
        let donos = HashMap::from([(titulo.clone(), "20172799000005".to_string())]);
        let t = titulos(&v, donos);
        assert_eq!(t[0], titulo);
        assert_eq!(
            t[2],
            "Acórdão TATE/RO 1ª Câmara nº 4/2020 (PAT 20182799000001)"
        );
    }

    #[test]
    fn a_folha_copiada_entra_uma_vez() {
        let (v, copias) = sem_copias([0, 4, 0].map(|i| julgado(folha(i))).into());
        assert_eq!((v.len(), copias), (2, 1));
    }

    #[test]
    fn a_segunda_rodada_acha_os_donos_na_arvore_e_nao_grava_nada() {
        let dir = std::env::temp_dir().join(format!("ro-tate-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let rodada = |quais: &[usize]| {
            let v: Vec<Julgado> = quais.iter().map(|&i| julgado(folha(i))).collect();
            let t = titulos(&v, donos(&dir).unwrap());
            let docs: Vec<Doc> = v.iter().zip(&t).map(|(j, t)| documento(j, t)).collect();
            mddoc::escrever_lote_se_ausente_com_resumo(&dir, &docs).unwrap()
        };
        assert_eq!(rodada(&[4]), (1, 0));
        // O de fevereiro entra depois: leva o processo, e o de março fica como está.
        assert_eq!(rodada(&[0, 4]), (1, 1));
        assert_eq!(rodada(&[0, 4]), (0, 2));
        assert!(
            dir.join("acordao-tate-ro-1a-camara-no-4-2020-pat-20182799000001.md")
                .exists()
        );
        std::fs::remove_dir_all(&dir).unwrap();
    }

    // ───────────── o documento ─────────────

    #[test]
    fn o_documento_de_um_pdf() {
        let p = ler_pdf(CASO).unwrap();
        let mut j = julgado(p.folha);
        j.voto = p.voto;
        j.paginas_sem_texto = 2;
        let (h, resumo, corpo) = documento(&j, "Acórdão TATE/RO 2ª Câmara nº 901/2024");
        assert_eq!(
            h.ementa,
            "ICMS/MULTA – DIFERENÇA DE ALÍQUOTAS – EMENDA CONSTITUCIONAL 87/15 – CONVÊNIO ICMS 93/2015 – VENDA A \
             CONSUMIDOR FINAL - INOCORRÊNCIA"
        );
        let resumo = resumo.unwrap();
        assert!(resumo.starts_with("Resultado: cobrança cancelada"));
        assert!(resumo.contains("\n\nICMS/MULTA –") && resumo.contains("\n\nVistos, relatados"));
        let ordem = [
            "PROCESSO: 20222999000011",
            "ACÓRDÃO Nº 901/2024/2ª CÂMARA/TATE/SEFIN",
            "(Páginas do PDF sem texto, em branco ou em imagem: 2.)",
            "É o relatório.",
            "É como voto.",
            "EMENTA: ICMS/MULTA",
            "Vistos, relatados e discutidos estes autos, ACORDAM os membros do EGRÉGIO",
            "Sessão de 16/04/2024.",
        ]
        .map(|s| corpo.find(s).unwrap_or_else(|| panic!("falta {s}")));
        assert!(ordem.is_sorted(), "{ordem:?}");
    }

    #[test]
    fn a_manchete_o_resumo_e_o_corpo_tem_uma_conta_so() {
        let com_cnpj = CASO.replace("CONVÊNIO ICMS 93/2015", "CNPJ 11.444.777/0001-61");
        let p = ler_pdf(&com_cnpj).unwrap();
        let mut j = julgado(p.folha);
        j.voto = p.voto;
        let (h, resumo, corpo) = documento(&j, "Acórdão TATE/RO 2ª Câmara nº 901/2024");
        for campo in [&h.ementa, &resumo.unwrap(), &corpo] {
            assert!(campo.contains("– CNPJ [CNPJ 1] – VENDA A"), "{campo}");
        }
        // O voto vem antes da ementa no corpo, mas depois da manchete.
        assert!(
            corpo.contains("O sócio (CPF [CPF 1]) e a filial (CNPJ [CNPJ 2]) pagaram"),
            "{corpo}"
        );
        assert!(corpo.starts_with("PROCESSO: 20222999000011"));
    }

    #[test]
    fn o_documento_nao_traz_o_nome_da_parte_nem_o_de_pessoa() {
        let mut f = folha(0);
        let parte = f
            .campos
            .iter()
            .position(|(r, _)| r == "RECORRENTE")
            .unwrap();
        f.campos[parte].1 = "FULANO EXEMPLO MODELO".to_string();
        f.ementa = "ICMS – AUTUAÇÃO DE FULANO EXEMPLO MODELO – VENDA DE SICRANO EXEMPLO TESTE – OCORRÊNCIA. Unânime.".to_string();
        f.decisao = "Vistos, … o recurso de Fulano Exemplo Modelo.".to_string();
        let mut j = julgado(f);
        j.voto = [
            "INTERESSADO: BELTRANO EXEMPLO AMOSTRA",
            "O autuado, Fulano Exemplo Modelo, dirigia o caminhão de placa ABC1D23 do Sr. Sicrano Exemplo Teste.",
            "Beltrano Exemplo Amostra vendeu para a Comercial Exemplo Ltda.",
            "O sócio tem o CPF 111.444.777-",
            "35 e paga. O telefone é (69)",
            "90000-0000. A guia traz o CPF 529.982.247-",
            "25 de Sicrana Exemplo Teste.",
        ]
        .map(str::to_string)
        .into();
        let (h, resumo, corpo) = documento(&j, "Acórdão TATE/RO 1ª Câmara nº 4/2020");
        assert_eq!(
            h.ementa,
            "ICMS – AUTUAÇÃO DE [NOME OMITIDO] – VENDA DE [NOME OMITIDO] – OCORRÊNCIA"
        );
        for texto in [&resumo.unwrap(), &corpo] {
            assert!(texto.contains("o recurso de [NOME OMITIDO]."), "{texto}");
            let m = texto.to_uppercase();
            for nome in ["MODELO", "AMOSTRA", "TESTE", "1D23"] {
                assert!(!m.contains(nome), "{nome}: {texto}");
            }
        }
        for trecho in [
            "RECORRENTE: o contribuinte\n",
            "INTERESSADO: o contribuinte\n",
            "O autuado, [NOME OMITIDO], dirigia o caminhão de placa [PLACA OMITIDA] do Sr. [NOME OMITIDO].",
            "[NOME OMITIDO] vendeu para a Comercial Exemplo Ltda.",
            "O sócio tem o CPF [CPF 1] e paga. O telefone é [telefone omitido]. A guia traz o CPF [CPF 2] de [NOME OMITIDO].",
        ] {
            assert!(corpo.contains(trecho), "falta {trecho}: {corpo}");
        }
    }

    #[test]
    fn a_manchete_vai_ate_o_texto_corrido() {
        assert_eq!(
            manchete("ICMS/MULTA – VENDA A CONSUMIDOR – OCORRÊNCIA – Os autos provam."),
            "ICMS/MULTA – VENDA A CONSUMIDOR – OCORRÊNCIA"
        );
        assert_eq!(
            manchete("ICMS – Restou provado o pagamento. Recurso provido."),
            "ICMS – Restou provado o pagamento."
        );
        assert_eq!(
            manchete("ICMS – TUDO EM CAIXA ALTA"),
            "ICMS – TUDO EM CAIXA ALTA"
        );
    }

    #[test]
    fn o_escaneado_entra_com_a_ementa_da_lista_e_o_aviso() {
        let mut c = caso("20192999000001", (2025, 9), Some("https://t/x.pdf"));
        let (h, resumo, corpo) = documento_escaneado(&c);
        assert_eq!(
            h.titulo,
            "Acórdão TATE/RO – PAT nº 20192999000001 (sessão de 09/2025)"
        );
        assert_eq!(
            (h.ementa.as_str(), h.link.as_str()),
            (c.ementa.as_str(), "https://t/x.pdf")
        );
        assert!(resumo.unwrap().contains("que é uma imagem"));
        assert!(
            corpo.contains("EMENTA (da lista do TATE): ICMS") && corpo.contains("não estão aqui")
        );
        c.ementa = "ICMS – VENDA AO CPF 529.982.247-25".to_string();
        let (h, resumo, corpo) = documento_escaneado(&c);
        for campo in [&h.ementa, &resumo.unwrap(), &corpo] {
            assert!(campo.contains("ICMS – VENDA AO CPF [CPF 1]"), "{campo}");
        }
        c.plena = true;
        assert!(
            documento_escaneado(&c)
                .0
                .titulo
                .starts_with("Acórdão TATE/RO Câmara Plena – PAT nº")
        );
    }

    // ───────────── a rodada ─────────────

    #[test]
    fn os_pdfs_de_2024_em_diante() {
        let casos = [
            caso("20222999000011", (2024, 4), Some("https://t/a.pdf")),
            caso("20192999000001", (2025, 9), Some("https://t/imagem.pdf")),
            caso("20222999000012", (2024, 5), Some("https://t/404.pdf")),
            caso("20222999000013", (2026, 4), None),
            caso("20222999000014", (2024, 6), Some("https://t/a.pdf")),
        ];
        let refs: Vec<&Caso> = casos.iter().collect();
        let mut r = Rodada::default();
        r.recentes(&refs, |c| {
            Ok(match c.link() {
                "https://t/a.pdf" => Some(CASO.to_string()),
                "https://t/imagem.pdf" => Some(format!("{IMAGEM} 3 página(s)")),
                _ => None,
            })
        })
        .unwrap();
        assert_eq!(r.julgados.len(), 2);
        assert_eq!(r.escaneados, [&casos[1]]);
        assert_eq!(r.fora.len(), 2);
        assert_eq!(r.fora[0].0, "PAT 20222999000012 (05/2024)");
        assert!(r.fora[0].1.starts_with("link quebrado (404)"));
        assert_eq!(r.fora[1].0, "PAT 20222999000013 (04/2026)");
        assert!(r.fora[1].1.contains("não traz o PDF"));
        // O último trouxe a folha de outro processo.
        assert_eq!(r.avisos.len(), 1);
        assert!(r.avisos[0].contains("20222999000014") && r.avisos[0].contains("20222999000011"));
    }

    #[test]
    fn cinco_falhas_seguidas_param_e_as_isoladas_ficam_para_depois() {
        let casos: Vec<Caso> = (0..12)
            .map(|i| {
                caso(
                    &format!("202229990000{i:02}"),
                    (2024, 4),
                    Some("https://t/a.pdf"),
                )
            })
            .collect();
        let refs: Vec<&Caso> = casos.iter().collect();
        let rodar = |quais: &[usize]| {
            let mut r = Rodada::default();
            let fim = r.recentes(&refs, |c| {
                if quais.contains(&c.pat[12..].parse().unwrap()) {
                    bail!("HTTP 503")
                }
                Ok(Some(CASO.to_string()))
            });
            (fim.is_err(), r.falhas.len(), r.julgados.len())
        };
        assert_eq!(rodar(&[0, 1, 2, 3, 5, 6, 7, 8]), (false, 8, 4));
        assert_eq!(rodar(&[1, 2, 3, 4, 5]), (true, 5, 1));
    }

    #[test]
    fn muitos_pdfs_sem_as_marcas_param() {
        let casos: Vec<Caso> = (0..100)
            .map(|i| {
                caso(
                    &format!("202229990000{i:02}"),
                    (2024, 4),
                    Some("https://t/a.pdf"),
                )
            })
            .collect();
        let refs: Vec<&Caso> = casos.iter().collect();
        let rodar = |ruins: usize| {
            let mut r = Rodada::default();
            r.recentes(&refs, |c| {
                let n: usize = c.pat[12..].parse().unwrap();
                Ok(Some(
                    if n < ruins { "outro texto" } else { CASO }.to_string(),
                ))
            })
        };
        assert!(rodar(2).is_ok());
        assert!(
            rodar(3)
                .unwrap_err()
                .to_string()
                .contains("o formato mudou")
        );
    }

    #[test]
    fn os_votos_vem_so_das_camaras_de_2023() {
        let com_plena = |mut c: Caso| {
            c.plena = true;
            c
        };
        let casos = [
            caso("20222999000011", (2023, 4), Some("https://t/voto.pdf")),
            caso("20222999000012", (2022, 4), Some("https://t/2022.pdf")),
            com_plena(caso(
                "20222999000013",
                (2023, 4),
                Some("https://t/plena.pdf"),
            )),
            caso("20222999000014", (2023, 4), Some("https://t/voto.pdf")),
            caso("20222999000015", (2023, 4), Some("https://t/falha.pdf")),
            caso("20222999000016", (2023, 4), Some("https://t/404.pdf")),
        ];
        let folha = ler_pdf(CASO).unwrap().folha;
        let mut r = Rodada {
            julgados: casos
                .iter()
                .map(|c| Julgado {
                    caso: Some(c),
                    ..julgado(folha.clone())
                })
                .collect(),
            ..Default::default()
        };
        // O PDF deste é o de outro acórdão.
        r.julgados[3].folha.chave.numero = 902;
        r.votos(|c| match c.link() {
            "https://t/voto.pdf" => Ok(Some(CASO.to_string())),
            "https://t/404.pdf" => Ok(None),
            "https://t/falha.pdf" => bail!("HTTP 503"),
            outro => panic!("pediu {outro}"),
        })
        .unwrap();
        let v: Vec<_> = r
            .julgados
            .iter()
            .map(|j| (j.link.as_str(), !j.voto.is_empty()))
            .collect();
        let anual = "https://tate/2020-EMENTAS.docx";
        assert_eq!(
            v,
            [
                ("https://t/voto.pdf", true),
                ("https://t/2022.pdf", false),
                ("https://t/plena.pdf", false),
                (anual, false),
                (anual, false),
            ]
        );
        assert_eq!((r.falhas.len(), r.avisos.len()), (1, 1));
    }

    #[test]
    fn o_caso_da_folha_e_o_do_mes_mais_perto_e_do_mesmo_orgao() {
        let mut plena = caso("20182799000001", (2022, 5), Some("plena"));
        plena.plena = true;
        let casos = [
            caso("20182799000001", (2022, 8), Some("longe")),
            plena,
            caso("20182799000001", (2022, 5), Some("camara")),
            caso("20182799000001", (2022, 6), Some("vizinho")),
        ];
        let pats = ["20182799000001".to_string()];
        let achar = |orgao, mes| {
            caso_da_folha(&casos, &pats, orgao, (2022, mes, 10)).map(|c| c.link().to_string())
        };
        assert_eq!(achar(Orgao::Primeira, 5).unwrap(), "camara");
        assert_eq!(achar(Orgao::Plena, 5).unwrap(), "plena");
        assert_eq!(achar(Orgao::Primeira, 7).unwrap(), "longe");
        assert_eq!(achar(Orgao::Primeira, 1), None);
    }

    // ───────────── o Word e as súmulas ─────────────

    #[test]
    fn o_word_com_a_numeracao_none_e_lido() {
        let mut zip = zip::ZipWriter::new(Cursor::new(Vec::new()));
        let w = "xmlns:w=\"http://schemas.openxmlformats.org/wordprocessingml/2006/main\"";
        for (nome, xml) in [
            (
                "word/document.xml",
                format!(
                    "<w:document {w}><w:body><w:p><w:pPr><w:numPr><w:ilvl w:val=\"0\"/><w:numId w:val=\"1\"/></w:numPr>\
                     </w:pPr><w:r><w:t>PROCESSO : Nº 1</w:t></w:r></w:p></w:body></w:document>"
                ),
            ),
            (
                "word/numbering.xml",
                format!(
                    "<w:numbering {w}><w:abstractNum w:abstractNumId=\"0\"><w:lvl w:ilvl=\"0\"><w:start w:val=\"1\"/>\
                     <w:numFmt w:val=\"none\"/><w:suff w:val=\"nothing\"/><w:lvlText w:val=\"%1\"/></w:lvl></w:abstractNum>\
                     <w:num w:numId=\"1\"><w:abstractNumId w:val=\"0\"/></w:num></w:numbering>"
                ),
            ),
        ] {
            zip.start_file(nome, zip::write::SimpleFileOptions::default())
                .unwrap();
            zip.write_all(xml.as_bytes()).unwrap();
        }
        let arquivo = zip.finish().unwrap().into_inner();
        assert_eq!(texto_do_anual(&arquivo).unwrap().trim(), "PROCESSO : Nº 1");
        // Sem o ajuste, o kit recusa o arquivo.
        assert!(docx::texto(&arquivo).is_err());
        assert!(texto_do_anual(b"<html>").is_err());
    }

    #[test]
    fn a_sumula_na_pagina_do_diario_em_colunas() {
        let t = "   SÚMULA 01                                               e do Desenvolvimento Social\n\n\
                 \x20  É indevida a autuação com base na omissão                       TERMO DE APROVAÇÃO\n\
                 ou incorreção de dado em documento fiscal emiti-                     E HOMOLOGAÇÃO\n\
                 do por não contribuinte de Rondônia.\n\n\
                 \x20      Porto Velho, 28 de setembro de 2016.           Comboni\n         Fulana de Tal\n";
        let (h, resumo, _) = ler_sumula(t, "u").unwrap();
        assert_eq!(h.titulo, "Súmula TATE/RO nº 1");
        let texto = "É indevida a autuação com base na omissão ou incorreção de dado em documento fiscal emitido por não \
                     contribuinte de Rondônia.";
        assert_eq!((h.ementa.as_str(), resumo.as_deref()), (texto, Some(texto)));
    }

    #[test]
    fn a_sumula_suspensa_leva_o_aviso_e_o_ato_e_perde_a_assinatura() {
        let t = "Ato Público nº 25/2021/SEFIN-TATE\n Assunto: Súmula nº 05/2021. SUSPENSA DE 01/05 A 31/12/2023\n\
                 Neste ato, tornamos pública a nova súmula.\n Súmula nº 05/2021:\n\
                 \"O deslocamento de mercadorias entre estabelecimentos do mesmo titular não\n\
                 configura fato gerador da incidência do ICMS.\"\n Fulano de Tal\n Presidente do TATE\n\u{c}\
                 Ato Público nº 9/2023/SEFIN-TATE\n Decide-se: suspender os efeitos da Súmula 05/2021.\n\
                 Porto Velho, 25 de abril de 2023.\n Fulano de Tal\n";
        let (h, _, corpo) = ler_sumula(t, "u").unwrap();
        assert_eq!(h.titulo, "Súmula TATE/RO nº 5/2021");
        assert_eq!(
            h.ementa,
            "O deslocamento de mercadorias entre estabelecimentos do mesmo titular não configura fato gerador da \
             incidência do ICMS. (SUSPENSA DE 01/05 A 31/12/2023)"
        );
        assert!(
            corpo.ends_with("Decide-se: suspender os efeitos da Súmula 05/2021."),
            "{corpo}"
        );
    }

    #[test]
    fn o_cpf_e_o_cnpj_saem_da_sumula() {
        let t = "Súmula 09:\n\"A empresa de CNPJ 11.222.333/0001-81 e o CPF 529.982.247-25 pagam.\"\n Fulano de Tal\n";
        let (h, resumo, corpo) = ler_sumula(t, "u").unwrap();
        for campo in [h.ementa, resumo.unwrap(), corpo] {
            assert!(
                campo.contains("A empresa de CNPJ [CNPJ 1] e o CPF [CPF 1] pagam."),
                "{campo}"
            );
        }
    }

    #[test]
    fn o_enunciado() {
        let t = "ENUNCIADOS TATE-SEFIN-RO\n\n ENUNCIADO 004 – Empresa Incentivada, saída de\n produto primário (ou\n\
                 semi-elaborado).\nÉ dispensado o pagamento antecipado do imposto.\nSalvo exceção.\n\n\
                 Porto Velho, 25 de novembro de 2022\n FULANO DE TAL\n";
        let (h, resumo, corpo) = ler_sumula(t, "u").unwrap();
        assert_eq!(h.titulo, "Enunciado TATE/RO nº 4");
        assert_eq!(
            h.ementa,
            "Empresa Incentivada, saída de produto primário (ou semi-elaborado)."
        );
        assert_eq!(
            resumo.unwrap(),
            "É dispensado o pagamento antecipado do imposto. Salvo exceção."
        );
        assert!(!corpo.contains("FULANO"));
        assert!(ler_sumula("Outro documento", "u").is_err());
    }
}
