//! acervo — o "Acervo Contencioso" da SEFAZ-RR, a fonte das resoluções do CRF (`acordaos.rs`) e das soluções de consulta
//! da DPAF (`consultas.rs`): a listagem das pastas, o texto de cada PDF e a limpeza que os dois têm em comum.
//! Estudo: `docs/ESTUDO-RR-Consultas-Acordaos.md` (D-CRFRR-2, D-CRFRR-3, D-RRCON-2, D-RRCON-3).
//!
//! A página da pasta e uma por ano vão à rede em toda rodada, sem paginação. Cada PDF é pedido uma vez: o cache guarda o
//! texto (`pdftotext -layout`), não o PDF, e guarda também que um PDF não tem texto, para não o baixar de novo.

use std::collections::BTreeSet;
use std::sync::LazyLock;
use std::thread::sleep;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use anyhow::{Context, Result, anyhow, bail};
use auli_scraper_kit::pessoais::{pessoas, pessoas_do_texto, sem_cpf};
use auli_scraper_kit::{build_agent, cache, clean, decode_entities, pdf};
use regex::Regex;

const HOST: &str = "https://www.sefaz.rr.gov.br";
const ACERVO: &str = "https://www.sefaz.rr.gov.br/downloads/acervo-contencioso";
/// O corte de ano das duas coleções (D-CRFRR-1, D-RRCON-1).
pub const ANO_MINIMO: u32 = 2020;
/// Antes de cada pedido (D-FROTA-ROBOTS).
const CORTESIA: Duration = Duration::from_secs(1);
const TENTATIVAS: u32 = 3;
/// A espera antes da 2ª tentativa; dobra na 3ª.
const ESPERA: Duration = Duration::from_secs(5);
/// O maior PDF da listagem de 25/12/2026 tem 5,9 MB.
const LIMITE: u64 = 60 * 1024 * 1024;
const MAX_FALHAS_SEGUIDAS: usize = 5;
/// Menos caracteres por página que isto é imagem (D-CRFRR-3); os PDFs com texto medidos têm 347 ou mais.
const MIN_POR_PAGINA: usize = 200;
/// O que o cache guarda no lugar de um texto vazio, que ele não guarda.
const SEM_TEXTO: &str = "[PDF sem texto]";

/// Um PDF da listagem.
#[derive(Debug, Clone, PartialEq)]
pub struct Arquivo {
    /// O nome como a página o mostra ("16.22 FULANO LTDA - 221010….pdf").
    pub nome: String,
    /// O ano da pasta; `None` no arquivo solto na raiz da coleção.
    pub pasta: Option<u32>,
    pub url: String,
    /// O arquivo de 0 byte na origem.
    pub vazio: bool,
}

impl Arquivo {
    /// "2024/054_2024 FULANO LTDA.pdf", para as mensagens.
    pub fn rotulo(&self) -> String {
        match self.pasta {
            Some(ano) => format!("{ano}/{}", self.nome),
            None => self.nome.clone(),
        }
    }

    /// A página da pasta onde o PDF está, que não traz o nome da parte (D-CRFRR-9).
    pub fn pagina_da_pasta(&self, colecao: &str) -> String {
        match self.pasta {
            Some(ano) => format!("{ACERVO}?dir={colecao}%2F{ano}"),
            None => format!("{ACERVO}?dir={colecao}"),
        }
    }

    /// A chave do cache: o caminho decodificado do PDF. A URL não serve: codificada, passa dos 255 bytes de um nome de
    /// arquivo em 12 das 1.589.
    fn chave_do_cache(&self) -> String {
        decodificar(self.url.split_once("?file=").map_or("", |(_, c)| c))
    }
}

/// O que um PDF deu.
#[derive(Debug, PartialEq)]
pub enum Obtido {
    Texto(String),
    /// O PDF veio, mas não dá texto: em imagem, vazio ou corrompido na origem.
    Fora(String),
}

/// Uma coleção do acervo.
pub struct Colecao<'a> {
    pub data_dir: &'a str,
    /// O namespace do cache: "acordaos" ou "consultas".
    pub cache: &'static str,
    /// O nome da pasta na raiz do acervo, codificado como na página.
    pub pasta: &'static str,
    agente: Option<ureq::Agent>,
}

impl<'a> Colecao<'a> {
    pub fn nova(
        data_dir: &'a str,
        use_cache: bool,
        cache: &'static str,
        pasta: &'static str,
    ) -> Self {
        Colecao {
            data_dir,
            cache,
            pasta,
            agente: (!use_cache)
                .then(|| build_agent(crate::rr::USER_AGENT, Some(Duration::from_secs(120)))),
        }
    }

    /// Os PDFs soltos na raiz da coleção e os das pastas de [`ANO_MINIMO`] em diante. Erro se falta a pasta de um ano, ou
    /// se vierem menos de `minimo`.
    pub fn listar(&self, minimo: usize) -> Result<Vec<Arquivo>> {
        let raiz = self.pagina(&format!("{ACERVO}?dir={}", self.pasta))?;
        let anos = anos(&raiz, self.pasta);
        // A pasta do ano corrente pode ainda não existir em janeiro.
        if let Some(falta) = (ANO_MINIMO..ano_corrente()).find(|a| !anos.contains(a)) {
            bail!("a página do acervo não traz a pasta de {falta}");
        }
        let mut out = arquivos(&raiz, None);
        for ano in anos.into_iter().filter(|a| *a >= ANO_MINIMO) {
            let html = self.pagina(&format!("{ACERVO}?dir={}%2F{ano}", self.pasta))?;
            let do_ano = arquivos(&html, Some(ano));
            // A do ano novo pode estar vazia; ou os arquivos foram para subpastas, que ninguém lê aqui.
            if do_ano.is_empty() {
                println!("⚠️  a pasta de {ano} não traz nenhum arquivo");
            }
            out.extend(do_ano);
        }
        if out.len() < minimo {
            bail!(
                "a listagem do acervo traz {} arquivos (< {minimo}): veio truncada?",
                out.len()
            );
        }
        Ok(out)
    }

    /// Uma página de pasta, sempre da rede (e gravada no cache) ou, no `--usecache`, do cache.
    fn pagina(&self, url: &str) -> Result<String> {
        let Some(agente) = &self.agente else {
            return cache::read(self.data_dir, self.cache, url)
                .ok_or_else(|| anyhow!("cache miss para {url} (modo --usecache, sem rede)"));
        };
        let html = String::from_utf8(baixar(agente, url)?)
            .with_context(|| format!("{url}: a página não está em UTF-8"))?;
        // A página de erro e a de manutenção também podem vir com 200.
        if !html.contains("downloads-breadcrumbs") {
            bail!("{url}: a resposta não é uma página do acervo");
        }
        cache::write(self.data_dir, self.cache, url, &html);
        Ok(html)
    }

    /// O texto de um PDF: do cache, se já veio; senão da rede.
    fn obter(&self, a: &Arquivo) -> Result<Obtido> {
        if a.vazio {
            return Ok(Obtido::Fora("arquivo de 0 byte na origem".to_string()));
        }
        let chave = a.chave_do_cache();
        if let Some(t) = cache::read(self.data_dir, self.cache, &chave) {
            return Ok(com_texto(t));
        }
        let Some(agente) = &self.agente else {
            bail!("cache miss (modo --usecache, sem rede)");
        };
        let bytes = baixar(agente, &a.url)?;
        if !bytes.starts_with(b"%PDF") {
            bail!("a resposta não é um PDF");
        }
        Ok(match pdf::extrair(&bytes) {
            Ok(p) => {
                let guardado = if p.texto.trim().is_empty() {
                    SEM_TEXTO
                } else {
                    &p.texto
                };
                cache::write(self.data_dir, self.cache, &chave, guardado);
                com_texto(p.texto)
            }
            Err(e) => nao_lido(e)?,
        })
    }

    /// Lê cada PDF, na ordem: devolve o que cada um deu e os que não baixaram, com o motivo. Para com
    /// [`MAX_FALHAS_SEGUIDAS`] sem baixar em sequência.
    pub fn ler_todos<'b>(&self, arquivos: &'b [Arquivo]) -> Result<Leitura<'b>> {
        ler_todos(arquivos, |a| self.obter(a))
    }
}

/// O PDF que o poppler não leu. O corrompido na origem (a 4/2023) fica de fora, sem ir para o cache: se o órgão o trocar, a
/// rodada seguinte o lê. Se o poppler nem rodou, é falha da máquina: como a da rede, 5 seguidas param a rodada.
fn nao_lido(e: anyhow::Error) -> Result<Obtido> {
    if e.root_cause().is::<std::io::Error>() {
        return Err(e);
    }
    Ok(Obtido::Fora(format!("o PDF não foi lido: {e:#}")))
}

/// O que cada PDF deu, e os (arquivo, motivo) que não baixaram.
pub type Leitura<'a> = (Vec<(&'a Arquivo, Obtido)>, Vec<(String, String)>);

fn ler_todos(
    arquivos: &[Arquivo],
    obter: impl Fn(&Arquivo) -> Result<Obtido>,
) -> Result<Leitura<'_>> {
    let mut lidos = Vec::new();
    let mut falhas: Vec<(String, String)> = Vec::new();
    let mut seguidas = 0;
    for (i, a) in arquivos.iter().enumerate() {
        match obter(a) {
            Ok(o) => {
                seguidas = 0;
                lidos.push((a, o));
            }
            Err(e) => {
                falhas.push((a.rotulo(), format!("{e:#}")));
                seguidas += 1;
                if seguidas == MAX_FALHAS_SEGUIDAS {
                    mostrar("❌", &falhas);
                    bail!(
                        "{MAX_FALHAS_SEGUIDAS} PDFs falharam em sequência: nada foi gravado. O texto dos que já vieram \
                         está no cache, e a próxima rodada continua dele"
                    );
                }
            }
        }
        if (i + 1) % 100 == 0 {
            println!("  … {}/{}", i + 1, arquivos.len());
        }
    }
    Ok((lidos, falhas))
}

/// O texto que serve, ou o motivo de não servir (D-CRFRR-3, D-RRCON-3).
fn com_texto(texto: String) -> Obtido {
    let paginas = texto.matches('\u{c}').count().max(1);
    let caracteres = texto.chars().filter(|c| !c.is_whitespace()).count();
    if texto == SEM_TEXTO || caracteres < MIN_POR_PAGINA * paginas {
        return Obtido::Fora("PDF em imagem, sem texto".to_string());
    }
    Obtido::Texto(texto)
}

/// Os bytes de um GET: 1 s antes de cada pedido, um por vez, 3 tentativas.
fn baixar(agente: &ureq::Agent, url: &str) -> Result<Vec<u8>> {
    let mut espera = ESPERA;
    let mut ultimo = anyhow!("sem tentativa");
    for tentativa in 1..=TENTATIVAS {
        sleep(CORTESIA);
        match agente
            .get(url)
            .call()
            .and_then(|mut r| r.body_mut().with_config().limit(LIMITE).read_to_vec())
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
    Err(anyhow!("{TENTATIVAS} tentativas falharam: {ultimo}"))
}

pub fn mostrar(marca: &str, itens: &[(String, String)]) {
    for (rotulo, motivo) in itens {
        eprintln!("{marca} {rotulo}: {motivo}");
    }
}

/// O ano de hoje, pelo relógio do sistema (o dia exato da virada não importa aqui).
fn ano_corrente() -> u32 {
    let dias = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_secs() / 86_400);
    1970 + (dias as f64 / 365.2425) as u32
}

// ───────────────────────────── a listagem ─────────────────────────────

/// Os anos das subpastas de `pasta`.
fn anos(html: &str, pasta: &str) -> BTreeSet<u32> {
    static ANO: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r#"\?dir=([^"&#]+)%2F(\d{4})["&#]"#).unwrap());
    ANO.captures_iter(html)
        .filter(|c| &c[1] == pasta)
        .filter_map(|c| c[2].parse().ok())
        .collect()
}

/// Os arquivos de uma página de pasta.
fn arquivos(html: &str, pasta: Option<u32>) -> Vec<Arquivo> {
    static ITEM: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(
            r#"(?s)href="(/downloads/acervo-contencioso\?file=[^"]+)".*?<strong>(.*?)</strong>\s*<small>(.*?)</small>"#,
        )
        .unwrap()
    });
    ITEM.captures_iter(html)
        .map(|c| Arquivo {
            nome: clean(&decode_entities(&c[2])),
            pasta,
            url: format!("{HOST}{}", decode_entities(&c[1])),
            vazio: clean(&c[3]) == "0 B",
        })
        .collect()
}

/// O percent-encoding desfeito ("%C3%87" → "Ç").
fn decodificar(s: &str) -> String {
    let b = s.as_bytes();
    let mut out = Vec::with_capacity(b.len());
    let mut i = 0;
    while i < b.len() {
        let hex = (b[i] == b'%')
            .then(|| s.get(i + 1..i + 3))
            .flatten()
            .and_then(|h| u8::from_str_radix(h, 16).ok());
        out.push(hex.unwrap_or(b[i]));
        i += if hex.is_some() { 3 } else { 1 };
    }
    String::from_utf8_lossy(&out).into_owned()
}

// ───────────────────────────── o texto ─────────────────────────────

/// As linhas do PDF com os espaços colapsados e sem o que se repete no alto e no pé das páginas: a data e o título da
/// impressão do SEI, o endereço dele, o "4 of 5", o "SEI … / pg. 3", o timbre e o "PROCESSO: … FLS.02" das resoluções. A linha vazia separa
/// os parágrafos.
pub fn linhas(texto: &str) -> Vec<String> {
    static IMPRESSAO: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(
            r"^\d{2}/\d{2}/\d{2,4}, \d{1,2}:\d{1,2}(\s|$)|sei\.rr\.gov\.br/sei/|^\d+ of \d+(\s|$)|^PROCESSO.*(?i:FLS)\s*\.?\s*\d|^Processo (?:N\S+ )?[\d./-]+ Fls\. \d+$|\bSEI [\d./-]+ / pg\. \d+$",
        )
        .unwrap()
    });
    let mut out = Vec::new();
    // Os marcadores de lista das fontes Symbol e Wingdings.
    let texto = texto
        .replace('\u{c}', "\n")
        .replace(['\u{f0b7}', '\u{f0a7}'], "•");
    for l in texto.lines().map(clean) {
        if IMPRESSAO.is_match(&l) || e_timbre(&l) {
            continue;
        }
        out.push(l);
    }
    out
}

/// O timbre, que o texto do scanner separa em pedaços ("SE CR ETA R IA DE ESTAD O DA FAZENDA"): vale a linha só com as
/// letras.
fn e_timbre(l: &str) -> bool {
    const TIMBRE: [&str; 9] = [
        "SECRETARIADEESTADODAFAZENDA",
        "CONTENCIOSOADMINISTRATIVOFISCAL",
        "CONSELHODERECURSOSFISCAIS",
        "CAMARADEJULGAMENTO",
        "DIVISAODEPROCEDIMENTOSADMINISTRATIVOSFISCAIS",
        "GOVERNODOESTADODERORAIMA",
        "AMAZONIAPATRIMONIODOSBRASILEIROS",
        "SOLUCAODECONSULTA",
        "DIGITEAQUIAEMENTA",
    ];
    TIMBRE.contains(&letras(l).as_str())
}

/// Só as letras, em maiúsculas e sem acento.
pub fn letras(l: &str) -> String {
    sem_acento(l)
        .chars()
        .filter(char::is_ascii_alphabetic)
        .collect()
}

/// Em maiúsculas e sem acento, com o resto como está.
pub fn sem_acento(s: &str) -> String {
    s.to_uppercase()
        .chars()
        .map(|c| match c {
            'Á' | 'À' | 'Â' | 'Ã' => 'A',
            'É' | 'Ê' | 'È' => 'E',
            'Í' | 'Ì' => 'I',
            'Ó' | 'Ô' | 'Õ' | 'Ò' => 'O',
            'Ú' | 'Ü' => 'U',
            'Ç' => 'C',
            c => c,
        })
        .collect()
}

/// As linhas num parágrafo só. O que se parte no hífen ("DEVENDO-" / "SE", "4.335-" / "E/2001") volta a ser um; a fonte não
/// parte palavras em sílabas.
pub fn junto(ls: &[String]) -> String {
    let mut out = String::new();
    for l in ls.iter().filter(|l| !l.is_empty()) {
        let partida = out
            .strip_suffix('-')
            .is_some_and(|o| o.ends_with(char::is_alphanumeric));
        if !out.is_empty() && !partida {
            out.push(' ');
        }
        out.push_str(l);
    }
    out
}

pub fn sem_linhas_vazias_repetidas(ls: &[String]) -> Vec<String> {
    let mut out: Vec<String> = Vec::with_capacity(ls.len());
    for l in ls {
        if !l.is_empty() || out.last().is_some_and(|u| !u.is_empty()) {
            out.push(l.clone());
        }
    }
    out
}

pub fn trecho(s: &str) -> String {
    s.chars().take(80).collect()
}

/// As pessoas entre as partes, a procurar no texto. A fonte escreve o mesmo nome de dois jeitos ("LUIZ" e "LUIS", "SOUZA"
/// e "SOUSA"): o de quatro palavras ou mais é procurado também sem a primeira e sem a última. O nome que se vê que é de
/// empresa ou entidade sai antes, porque o kit parte no "e" o da "FICTÍCIA PANELAS E TALHERES LTDA", e a 1ª metade
/// passaria por pessoa.
pub fn pessoas_das_partes(nomes: &[String]) -> Vec<Regex> {
    static EMPRESA: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(
            r"(?i)^.*\b(?:ltda?|eireli|s\s?[/.]\s?a)\b|\b(?:empresa|associa[çc][ãa]o|assessoria|diocese)\b.*",
        )
        .unwrap()
    });
    let mut todos: Vec<String> = Vec::new();
    for nome in nomes.iter().map(|n| EMPRESA.replace_all(n, "")) {
        todos.push(nome.to_string());
        let palavras: Vec<&str> = nome.split_whitespace().collect();
        let longas = palavras
            .iter()
            .filter(|p| p.chars().count() > 2 && **p != "DOS" && **p != "DAS");
        for (de, para) in [("SOUZA", "SOUSA"), ("SOUSA", "SOUZA")] {
            if nome.contains(de) {
                todos.push(nome.replace(de, para));
            }
        }
        if longas.count() >= 4 && !pessoas([nome.as_ref()]).is_empty() {
            todos.push(palavras[1..].join(" "));
            todos.push(palavras[..palavras.len() - 1].join(" "));
        }
    }
    pessoas(todos.iter().map(String::as_str))
}

/// Um nome próprio de duas palavras ou mais, como o texto o escreve.
const NOME: &str = r"((?:\p{Lu}\.|\p{Lu}[\p{L}'’]*)(?:\s+(?:(?:d[aeo]s?|D[AEO]S?|e|E)\s+)?(?:\p{Lu}\.|\p{Lu}[\p{L}'’]*))+)";

/// A parte como o texto a diz ("pelo contribuinte FULANO", "em que é requerente: FULANO"), às vezes com um erro de letra que
/// o cabeçalho não tem. Só serve quando a parte é uma pessoa: o kit toma por pessoa a empresa sem palavra de empresa.
pub fn pessoas_no_papel_da_parte(texto: &str) -> Vec<Regex> {
    static PARTE: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(&format!(
            r"\b(?:requerente|recorrente|recorrid[oa]|autuad[oa]|interessad[oa]|contribuinte)\s*[:,]?\s+{NOME}"
        ))
        .unwrap()
    });
    // O nome em maiúsculas se cola ao que vem depois: "requerente: FULANO DE TAL RESOLVEM os membros".
    static DEPOIS: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"\s(?:RESOLVE|DECIDE|ACORDA|CPF|CNPJ|CGF|INSCRI|ENDERE)").unwrap()
    });
    pessoas(
        PARTE
            .captures_iter(texto)
            .map(|c| c.get(1).unwrap().as_str())
            .filter_map(|nome| DEPOIS.splitn(nome, 2).next()),
    )
}

/// As pessoas que o texto apresenta: as que o kit acha, e as das formas daqui que ele não alcança ("representado por FULANO
/// com CPF nº", "Cópia da CNH de Fulano", "sua procuradora, a Sra. Fulana", "A advogada notificada, Fulana").
pub fn pessoas_apresentadas(texto: &str) -> Vec<Regex> {
    static FORMAS: LazyLock<Vec<Regex>> = LazyLock::new(|| {
        [
            format!(r"\brepresentad[oa]s?\s+por\s+{NOME}"),
            format!(r"{NOME}\s+com\s+CPF\b"),
            format!(
                r"\b(?:CNH|RG|[Ii]dentidade|(?:[Cc]asamento|[ÓóOo]bito|[Nn]ascimento))\s+d[eoa]s?\s+{NOME}"
            ),
            format!(
                r"\b(?:sua|seu)\s+(?:bastante\s+)?procurador[a]?\s*,?\s*(?:[oa]\s+)?(?:(?:Sr|Dr)a?\.?\s+)?{NOME}"
            ),
            format!(r"\b[Aa]dvogad[oa]\s+\p{{Ll}}+,\s+{NOME}"),
        ]
        .iter()
        .map(|re| Regex::new(re).unwrap())
        .collect()
    });
    // "Cópia de RG com CPF", "CNH do Sócio Majoritário".
    static NAO_E_NOME: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"(?i)\b(?:c[óo]pias?|RG|CPF|carteira|s[óo]cio)\b").unwrap());
    let nomes: Vec<&str> = FORMAS
        .iter()
        .flat_map(|re| re.captures_iter(texto))
        .map(|c| c.get(1).unwrap().as_str())
        .filter(|nome| !NAO_E_NOME.is_match(nome))
        .collect();
    let mut out = pessoas(nomes);
    out.extend(pessoas_do_texto(texto));
    out
}

/// O texto sem os números de pessoa (D-CRFRR-8, D-RRCON-7): o CPF, a placa e o RENAVAM do veículo, a agência e a conta
/// bancária, o e-mail e o telefone. Vale para o texto inteiro, porque o número pode estar partido no fim da linha.
pub fn sem_dados_de_pessoa(texto: &str) -> String {
    static REGRAS: LazyLock<Vec<(Regex, &str)>> = LazyLock::new(|| {
        [
            // O `sem_cpf` do kit confere os dígitos do que não tem a pontuação toda, e o scanner os troca: depois da
            // palavra CPF, sai o número como estiver ("CPF nº 111.222333-44").
            (
                r"(?i)(\bCPF\b[^\d\n]{0,25})\d{3}[.,\s]?\d{3}[.,\s]?\d{3}\s?[-–/.]?\s?\d{2}\b",
                "$1[CPF omitido]",
            ),
            (
                r"(?i)\b(placas?)\b[\s:–-]*(?:n\s*[º°.]+\s*)?[a-z]{3}[\s-]?\d[a-z\d]\d{2}\b(?:/[a-z]{2}\b)?(?:\s*(?:,|e)\s*[a-z]{3}[\s-]?\d[a-z\d]\d{2}\b(?:/[a-z]{2}\b)?)*",
                "$1 [PLACA OMITIDA]",
            ),
            // "o reboque ABC1D23", "a carreta ABC-1234": nas resoluções, a forma da placa não é de mais nada.
            (
                r"\b[A-Z]{3}(?:(?:\s?[-–]\s?)?\d[A-Z\d]|\s\d[A-Z])\d{2}\b",
                "[PLACA OMITIDA]",
            ),
            (
                r"(?i)\b(renava[mn]|chassi)\b(\W*(?:n\s*[º°.]+\W*)?)(?:\d{8,11}|[a-z\d]{17})\b",
                "$1$2[número omitido]",
            ),
            (
                r"(?i)\b(ag[êe]ncia|conta(?:[\s-]corrente|[\s-]poupan[çc]a)?)(\s*:?\s*(?:n\s*[º°.]+\s*)?)\d[\d.]*(?:\s?-\s?[\dx]\b)?",
                "$1$2[número omitido]",
            ),
            (r"[\w.+-]+@[\w-]+(?:\.[\w-]+)+", "[e-mail omitido]"),
            (r"\(\d{2}\)\s*\d{4,5}[\s-]?\d{4}\b", "[telefone omitido]"),
            (
                r"(?i)\b(telefone|celular)(\s*:?\s*)(?:\d{2}[\s-]*)?\d{4,5}[\s-]?\d{4}\b",
                "$1$2[telefone omitido]",
            ),
        ]
        .into_iter()
        .map(|(re, troca)| (Regex::new(re).unwrap(), troca))
        .collect()
    });
    REGRAS.iter().fold(sem_cpf(texto), |t, (re, troca)| {
        re.replace_all(&t, *troca).into_owned()
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;
    use std::path::PathBuf;

    // A página real da pasta, com duas pastas e dois arquivos, e os nomes das partes trocados por fictícios.
    const RAIZ: &str = include_str!("../tests/fixtures/rr-acervo-raiz.html");
    const PASTA: &str = "RESOLU%C3%87%C3%95ES%202%C2%AA%20INST%C3%82NCIA";

    fn um(n: usize) -> Arquivo {
        Arquivo {
            nome: format!("{n}.pdf"),
            pasta: Some(2024),
            url: format!("{ACERVO}?file=X%2F2024%2F{n}.pdf"),
            vazio: false,
        }
    }

    /// Uma pasta de dados só deste teste, com as páginas do acervo no cache.
    fn dados(teste: &str, paginas: &[(String, String)]) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("auli-rr-{teste}-{}", std::process::id()));
        for (url, html) in paginas {
            cache::write(dir.to_str().unwrap(), "acordaos", url, html);
        }
        dir
    }

    /// A raiz com as pastas dos `anos`, e a página de cada um com um arquivo.
    fn paginas(anos: impl Iterator<Item = u32>) -> Vec<(String, String)> {
        let mut raiz = String::new();
        let mut out = Vec::new();
        for ano in anos {
            raiz.push_str(&format!("<a href=\"?dir={PASTA}%2F{ano}#acervo\">"));
            out.push((format!("{ACERVO}?dir={PASTA}%2F{ano}"), RAIZ.to_string()));
        }
        out.push((format!("{ACERVO}?dir={PASTA}"), raiz));
        out
    }

    #[test]
    fn a_pagina_da_pasta() {
        // A pasta de outra coleção (as atas) não conta.
        assert_eq!(anos(RAIZ, PASTA), BTreeSet::from([2019, 2020]));
        let a = arquivos(RAIZ, Some(2022));
        assert_eq!(a.len(), 2);
        assert_eq!(
            a[0].nome,
            "16.22 ALFA E BETA LTDA - 22101000001202100 - Relator.pdf"
        );
        assert_eq!(
            a[0].url,
            "https://www.sefaz.rr.gov.br/downloads/acervo-contencioso?file=RESOLU%C3%87%C3%95ES%202%C2%AA%20INST%C3%82NCIA%2F16.22%20ALFA%20E%20BETA%20LTDA%20-%2022101000001202100%20-%20Relator.pdf"
        );
        assert_eq!(a[0].pasta, Some(2022));
        assert_eq!((a[0].vazio, a[1].vazio), (false, true));
        assert_eq!(a[1].nome, "R.327.19 GAMA & DELTA.pdf");
        assert_eq!(
            a[1].chave_do_cache(),
            "RESOLUÇÕES 2ª INSTÂNCIA/R.327.19 GAMA & DELTA.pdf"
        );
    }

    #[test]
    fn a_listagem_que_falta_ou_vem_curta_para_a_rodada() {
        let hoje = ano_corrente();
        let listar = |teste: &str, anos: Vec<u32>, minimo| {
            let dir = dados(teste, &paginas(anos.into_iter()));
            let r = Colecao::nova(dir.to_str().unwrap(), true, "acordaos", PASTA).listar(minimo);
            std::fs::remove_dir_all(dir).unwrap();
            r
        };
        // As de 2019 ficam de fora; a do ano corrente pode ainda não existir.
        let anos_ate_ontem = hoje - ANO_MINIMO;
        let completa = listar("completa", (2019..hoje).collect(), 2).unwrap();
        assert_eq!(completa.len() as u32, 2 * anos_ate_ontem);
        let sem_2021 = (2020..=hoje).filter(|a| *a != 2021).collect();
        let e = listar("falta", sem_2021, 2).unwrap_err().to_string();
        assert!(e.contains("a pasta de 2021"), "{e}");
        let e = listar("curta", (2020..=hoje).collect(), 1000)
            .unwrap_err()
            .to_string();
        assert!(e.contains("truncada"), "{e}");
    }

    #[test]
    fn sem_rede_o_que_falta_no_cache_e_erro() {
        let dir = dados("sem-rede", &[]);
        let c = Colecao::nova(dir.to_str().unwrap(), true, "acordaos", PASTA);
        assert!(c.listar(0).unwrap_err().to_string().contains("cache miss"));
        assert!(
            c.obter(&um(1))
                .unwrap_err()
                .to_string()
                .contains("cache miss")
        );
        let vazio = Arquivo {
            vazio: true,
            ..um(1)
        };
        assert!(matches!(c.obter(&vazio), Ok(Obtido::Fora(m)) if m.contains("0 byte")));
    }

    #[test]
    fn o_pdf_em_imagem_fica_de_fora() {
        let fora = |t: &str| matches!(com_texto(t.to_string()), Obtido::Fora(_));
        assert!(fora(SEM_TEXTO));
        // Só o carimbo de cada página: 3 páginas, e texto que daria para uma.
        let carimbos = format!("{0}\u{c}{0}\u{c}{0}\u{c}", "x".repeat(150));
        assert!(fora(&carimbos));
        assert!(!fora(&format!("{0}\u{c}{0}\u{c}{0}\u{c}", "x".repeat(200))));
    }

    /// O PDF corrompido fica de fora; o poppler que não está instalado é falha, e 5 seguidas param a rodada.
    #[test]
    fn o_pdf_que_o_poppler_nao_leu() {
        let corrompido = anyhow!("pdftotext falhou: May not be a PDF file");
        assert!(matches!(nao_lido(corrompido), Ok(Obtido::Fora(m)) if m.contains("não foi lido")));
        let ausente = std::io::Error::from(std::io::ErrorKind::NotFound);
        assert!(nao_lido(anyhow::Error::new(ausente).context("pdftotext não rodou")).is_err());
    }

    /// As formas daqui de apresentar uma pessoa, que o kit não alcança.
    #[test]
    fn as_pessoas_que_o_texto_apresenta() {
        for texto in [
            "neste ato representada por FULANO DE AMOSTRA, apresentou",
            "ALFA LTDA e FULANO DE AMOSTRA com CPF nº",
            "Cópia da CNH de Fulano de Amostra. Em ato subsequente",
            "Certidão de Casamento de BELTRANO EXEMPLO e FULANO DE AMOSTRA (fls.17)",
            "por meio de sua procuradora, a\nSra. Fulano de Amostra, dirige",
            "A advogada notificada, Fulano de Amostra, não respondeu",
        ] {
            let nomes = pessoas_apresentadas(texto);
            assert!(
                nomes.iter().any(|n| n.is_match("FULANO DE AMOSTRA")),
                "{texto}"
            );
        }
        assert!(
            pessoas_apresentadas("Cópia do RG do Representante Legal; CNH do Procurador")
                .is_empty()
        );
        for texto in [
            "Cópia de RG com CPF",
            "a CNH do Sócio Majoritário da empresa",
        ] {
            assert!(pessoas_apresentadas(texto).is_empty(), "{texto}");
        }
        // "SOUZA" no cabeçalho e "SOUSA" no texto; e a empresa não vira pessoa sem o "LTDA".
        let nomes = pessoas_das_partes(&["MARIA EXEMPLO MODELO DE SOUZA".to_string()]);
        let no_texto = "Maria Exemplo Modelo de Sousa";
        assert!(
            nomes
                .iter()
                .any(|n| { n.find(no_texto).is_some_and(|m| m.as_str() == no_texto) })
        );
        assert!(
            pessoas_das_partes(&["CASA DAS TINTAS EXEMPLO MODELO LTDA".to_string()]).is_empty()
        );
        let nomes = pessoas_das_partes(&["LUIZ EXEMPLO MODELO VAZ".to_string()]);
        assert!(nomes.iter().any(|n| n.is_match("Luis Exemplo Modelo Vaz")));
        // O "E" não parte o nome da empresa; quem vem depois dela é parte também.
        for empresa in [
            "FICTÍCIA PANELAS E TALHERES LTDA",
            "EMPRESA FICTÍCIA DE BOTÕES E LINHAS",
        ] {
            assert!(pessoas_das_partes(&[empresa.to_string()]).is_empty());
        }
        let nomes = pessoas_das_partes(&["ALFA LTDA E FULANO DE AMOSTRA".to_string()]);
        assert!(nomes.iter().any(|n| n.is_match("Fulano de Amostra")));
        // O nome com o erro de letra do texto, sem o que se cola a ele.
        for texto in [
            "em que é requerente: FULANA\nDE AMOSTRA\nRESOLVEM os membros",
            "pelo contribuinte FULANA DE AMOSTRA, CNPJ",
        ] {
            let nomes = pessoas_no_papel_da_parte(texto);
            assert!(nomes[0].find(texto).unwrap().as_str().ends_with("AMOSTRA"));
        }
    }

    #[test]
    fn cinco_falhas_seguidas_param_a_rodada() {
        let todos: Vec<Arquivo> = (0..12).map(um).collect();
        let vez = Cell::new(0);
        // Quatro falhas, um acerto, e de novo: nunca cinco em sequência.
        let r = ler_todos(&todos, |_| {
            vez.set(vez.get() + 1);
            if vez.get() % 5 == 0 {
                Ok(Obtido::Texto(String::new()))
            } else {
                bail!("fora do ar")
            }
        });
        let (lidos, falhas) = r.unwrap();
        assert_eq!((lidos.len(), falhas.len()), (2, 10));
        assert_eq!(
            falhas[0],
            ("2024/0.pdf".to_string(), "fora do ar".to_string())
        );

        vez.set(0);
        let r = ler_todos(&todos, |_| {
            vez.set(vez.get() + 1);
            bail!("fora do ar")
        });
        assert!(r.is_err());
        assert_eq!(vez.get(), 5);
    }

    #[test]
    fn o_que_se_repete_nas_paginas_sai() {
        let t = "25/04/25, 10:01    SEI/GRR - 1 - Resolução\n  SE CR ETA R IA DE ESTAD O DA FAZENDA\n\
                 PROCESSO: 22101.000001/2020.00     Fls.04\nPROCESSO: 22101.000001/2020.00\n\
                 Processo N°. 1/2020    Fls. 02\nResolução 1/2026 (20000000) SEI 22101.000001/2020.00 / pg. 3\nProcesso 1/2020 com o auto às Fls. 02 e 03.\n\
                 https://sei.rr.gov.br/sei/controlador.php?x=1\n4 of 5   20/02/2024, 08:37\n\
                 \u{f0b7} O CONSELHO DE RECURSOS FISCAIS decidiu.";
        assert_eq!(
            linhas(t),
            [
                "PROCESSO: 22101.000001/2020.00",
                "Processo 1/2020 com o auto às Fls. 02 e 03.",
                "• O CONSELHO DE RECURSOS FISCAIS decidiu."
            ]
        );
    }

    #[test]
    fn o_que_se_parte_no_hifen() {
        let l = |v: &[&str]| junto(&v.iter().map(|s| s.to_string()).collect::<Vec<_>>());
        assert_eq!(l(&["DEVENDO-", "", "SE ATENTAR"]), "DEVENDO-SE ATENTAR");
        assert_eq!(l(&["Decreto 4.335-", "E/2001"]), "Decreto 4.335-E/2001");
        assert_eq!(l(&["ICMS -", "ST"]), "ICMS - ST");
    }

    /// D-CRFRR-8 e D-RRCON-7: os números de pessoa saem; os do processo, da empresa e do órgão ficam.
    #[test]
    fn os_numeros_de_pessoa_sao_mascarados() {
        for (texto, esperado) in [
            (
                "CPF nº 000.000.000-00, sócio",
                "CPF nº [CPF omitido], sócio",
            ),
            ("CNPJ: 000.000.000-00", "CNPJ: [CPF omitido]"),
            ("CPF: 000.000000-00.", "CPF: [CPF omitido]."),
            ("CPF 00000000000 e", "CPF [CPF omitido] e"),
            ("CPF nº 000.000.000-\n00", "CPF nº [CPF omitido]"),
            (
                "veículo de placa ABC-1D23, ano",
                "veículo de placa [PLACA OMITIDA], ano",
            ),
            ("placas: AAA0000 e BBB0000", "placas [PLACA OMITIDA]"),
            (
                "(AAA0A00 e BBB 0B00), reboque CCC- 0000",
                "([PLACA OMITIDA] e [PLACA OMITIDA]), reboque [PLACA OMITIDA]",
            ),
            ("chassi 0AAAA00000A000000,", "chassi [número omitido],"),
            ("TELEFONE : 95 900000000", "TELEFONE : [telefone omitido]"),
            ("Telefone 95900000000", "Telefone [telefone omitido]"),
            ("fone (95)\n90000-0000", "fone [telefone omitido]"),
            ("RENAVAM nº 00000000000", "RENAVAM nº [número omitido]"),
            ("RENAVAN 000000000", "RENAVAN [número omitido]"),
            (
                "agência 0000-0, conta corrente: 00.000-X",
                "agência [número omitido], conta corrente: [número omitido]",
            ),
            (
                "contato@exemplo.test ou (95) 90000-0000",
                "[e-mail omitido] ou [telefone omitido]",
            ),
        ] {
            assert_eq!(sem_dados_de_pessoa(texto), esperado);
        }
        for fica in [
            "PROCESSO: 22101.000001/2020.00",
            "CNPJ 00.000.000/0001-00",
            "CGF 24.000000-0",
            "a Agência de Rendas de Boa Vista (9000000)",
            "a conta gráfica do ICMS de 2020",
            "DANFE N° 000.000.000",
            "NCM 0000, ADI 0000, o ano 2020",
        ] {
            assert_eq!(sem_dados_de_pessoa(fica), fica);
        }
    }
}
