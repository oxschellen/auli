//! acordaos — os acórdãos das Câmaras de Julgamento Fiscal (CJF) do CONSEF, o Conselho de Fazenda Estadual da Bahia, a
//! segunda instância administrativa da BA (o par do TARF do RS e do DF, do TAT de SC e do MS, do CCRF do PR, do TIT de
//! SP, do CCMG de MG, do TATE de PE, do CCMT de MT e do CERF do ES). Estudo e decisões D-CONSEF-1..12:
//! `docs/ESTUDO-BA-Acordaos.md`.
//!
//! FONTE (D-CONSEF-2) — a listagem `/CONSEF/index.txt` do `mbusca.sefaz.ba.gov.br`, um CSV do PowerShell com o caminho
//! e a data de gravação de todos os arquivos do CONSEF, refeito todo dia; vai à rede em toda rodada. O PDF de cada
//! acórdão é pedido uma vez: o cache guarda o texto (`pdftotext -layout`), não o PDF. A pesquisa do site, que é de um
//! terceiro (`searchbar.org`), não é usada.
//!
//! RECORTE (D-CONSEF-1, D-CONSEF-6) — os acórdãos das Câmaras de número de 2020 em diante, com todos os tipos de
//! recurso. Entram os PDFs das pastas de Câmara e, das pastas de Junta, os que têm no nome o código de uma Câmara (11 ou
//! 12): 15 acórdãos de 2020 só estão na pasta das Juntas. As Juntas (1ª instância) ficam de fora.
//!
//! IDENTIDADE (D-CONSEF-3, D-CONSEF-4, D-CONSEF-5) — (número, câmara, ano, letra) do título dentro do PDF ("ACÓRDÃO CJF
//! Nº 0120-11/23-VD"), porque o nome do arquivo erra o ano e varia na forma. O título é `Acórdão CJF nº 0120-11/23`. A
//! letra ("0037-11/24-A") é outro documento: quase sempre a retificação, e o resumo diz que é quando o próprio acórdão
//! diz ("RETIFICAÇÃO DE ACÓRDÃO"); o 0216-11/26-A é outro processo com o mesmo número. Ver [`unicos`].
//!
//! DOCUMENTO (D-CONSEF-7, D-CONSEF-8) — `ementa` = a manchete em maiúsculas da ementa; `## resumo` = o resultado, o
//! recurso, a câmara, o julgamento, a votação e a publicação, a ementa e a resolução, sem LLM; `## corpo` = o cabeçalho,
//! a ementa, o relatório, os votos e a resolução, sem o timbre e o rodapé das páginas e sem as assinaturas. O resultado
//! é o que a resolução diz do lançamento ("julgar PROCEDENTE EM PARTE o Auto de Infração"), nunca o "provido", que fala
//! do recurso. O `link` é o PDF (D-CONSEF-11).
//!
//! PARTES (D-CONSEF-9, revista em 26/12/2026) — a linha da parte e a resolução ("lavrado contra …") dizem o papel dela ("o
//! contribuinte", "a Fazenda Pública Estadual"), pessoa ou empresa. No resto do texto o nome de pessoa vira "[NOME
//! OMITIDO]"; a placa, o CPF, o RG, o e-mail e o telefone também saem. Ficam as empresas, quem julga, quem autua e fala
//! pelo Estado, e os autores citados. Ver [`sem_nomes`].
//!
//! GUARDAS — param a rodada sem gravar nada: a listagem sem o cabeçalho, com menos de [`MIN_ARQUIVOS`] PDFs de Câmara ou
//! sem os de um ano; [`MAX_FALHAS_SEGUIDAS`] PDFs seguidos que não baixam; mais de [`MAX_FORA`] em 100 sem as marcas do
//! acórdão. O PDF que não se lê fica de fora, com o motivo na saída, e o que não baixou volta na rodada seguinte.

use std::collections::{BTreeMap, HashSet};
use std::path::Path;
use std::sync::LazyLock;
use std::thread::sleep;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use anyhow::{Context, Result, anyhow, bail};
use regex::Regex;

use auli_contract::mddoc::{self, DocHeader};
use auli_scraper_kit::pessoais::{NOME_OMITIDO, pessoas, pessoas_do_texto, sem_dados_pessoais};
use auli_scraper_kit::{build_agent, cache, clean, pdf};

use crate::faqs::bytes;
use crate::scrape::slugify;

const HOST: &str = "https://mbusca.sefaz.ba.gov.br";
const LISTAGEM: &str = "https://mbusca.sefaz.ba.gov.br/CONSEF/index.txt";
const DOCS_DIR: &str = "../data/ba/docs/acordaos";
const CACHE: &str = "acordaos";
/// Antes de cada pedido (D-FROTA-ROBOTS).
const CORTESIA: Duration = Duration::from_secs(1);
/// O corte de ano (D-CONSEF-1), no ano do número do acórdão.
const ANO_MINIMO: u32 = 2020;
/// Guarda contra listagem truncada: 5.420 PDFs em 24/12/2026.
const MIN_ARQUIVOS: usize = 5_000;
/// A listagem cujo PDF mais novo é mais velho que isto parou de ser refeita, ou a pasta do ano mudou de nome.
const MAX_DIAS_PARADA: u64 = 60;
const MAX_FALHAS_SEGUIDAS: usize = 5;
/// Mais PDFs sem as marcas do acórdão que isto, em 100: o formato mudou.
const MAX_FORA: usize = 2;
/// Depois da data da sessão só vêm as assinaturas (até ~500 caracteres); mais que isto é texto, e fica no corpo.
const MAX_ASSINATURAS: usize = 1_000;

type Doc = (DocHeader, Option<String>, String);

pub fn run(data_dir: &str, use_cache: bool) -> Result<()> {
    let agente = (!use_cache).then(|| build_agent(crate::UA, Some(Duration::from_secs(120))));
    let hoje = dias_desde_1970();
    let arquivos = selecionar(&listagem(agente.as_ref(), data_dir)?)?;
    conferir(&arquivos, ano_de(hoje))?;
    println!(
        "📇 Listagem do CONSEF: {} PDFs das Câmaras de {ANO_MINIMO} em diante.",
        arquivos.len()
    );
    if let Some(ultimo) = arquivos.iter().map(|a| a.dia).max()
        && hoje.saturating_sub(ultimo) > MAX_DIAS_PARADA
    {
        println!(
            "⚠️  o PDF mais novo das Câmaras tem {} dias: a listagem parou, ou a pasta do ano mudou de nome?",
            hoje - ultimo
        );
    }

    let Leitura {
        lidos,
        antigos,
        avisos,
        fora,
        falhas,
    } = ler_todos(&arquivos, |url| {
        texto_do_pdf(agente.as_ref(), data_dir, url)
    })?;
    mostrar("⤫ ", &antigos);
    mostrar("⤫ ", &fora);

    let total = lidos.len();
    let faltam: HashSet<(u32, u32, u32)> = arquivos
        .iter()
        .filter(|a| falhas.iter().any(|(caminho, _)| *caminho == a.caminho))
        .filter_map(Arquivo::chave_do_nome)
        .collect();
    let (unicos, repetidos) = unicos(lidos, &faltam);
    for a in avisos.iter().chain(&repetidos) {
        println!("⚠️  {a}");
    }
    let docs: Vec<Doc> = unicos.iter().map(documento).collect();
    println!(
        "📚 {total} PDFs lidos → {} acórdãos ({} de antes de {ANO_MINIMO}, {} fora por não ter as marcas do acórdão).",
        docs.len(),
        antigos.len(),
        fora.len()
    );

    let dir = Path::new(DOCS_DIR);
    std::fs::create_dir_all(dir).with_context(|| format!("criar {DOCS_DIR}"))?;
    let (criados, pulados) = mddoc::escrever_lote_se_ausente_com_resumo(dir, &docs)?;
    println!(
        "✅ árvore {}: {criados} novo(s), {pulados} já existente(s) (pulados). Rode `scripts/build-packs.sh ba \
         acordaos` para indexar.",
        dir.display()
    );
    if !falhas.is_empty() {
        mostrar("❌", &falhas);
        bail!(
            "{} PDF(s) não baixaram; a próxima rodada tenta só eles",
            falhas.len()
        );
    }
    Ok(())
}

/// O que a rodada leu; `antigos`, `fora` e `falhas` são (caminho, motivo).
#[derive(Debug, Default)]
struct Leitura<'a> {
    lidos: Vec<Lido<'a>>,
    avisos: Vec<String>,
    /// Os de número anterior a [`ANO_MINIMO`].
    antigos: Vec<(String, String)>,
    fora: Vec<(String, String)>,
    falhas: Vec<(String, String)>,
}

/// Lê os PDFs; `texto` baixa um (ou o tira do cache). Para com [`MAX_FALHAS_SEGUIDAS`] sem baixar em sequência ou com mais
/// de [`MAX_FORA`] em 100 sem as marcas do acórdão.
fn ler_todos(arquivos: &[Arquivo], texto: impl Fn(&str) -> Result<String>) -> Result<Leitura<'_>> {
    let mut l = Leitura::default();
    let mut seguidas = 0usize;
    for a in arquivos {
        let texto = match texto(&a.url()) {
            Ok(t) => t,
            Err(e) => {
                l.falhas.push((a.caminho.clone(), format!("{e:#}")));
                seguidas += 1;
                if seguidas == MAX_FALHAS_SEGUIDAS {
                    mostrar("❌", &l.falhas);
                    bail!(
                        "{MAX_FALHAS_SEGUIDAS} PDFs falharam em sequência: nada foi gravado. O texto dos que já vieram \
                         está no cache, e a próxima rodada continua dele"
                    );
                }
                continue;
            }
        };
        seguidas = 0;
        let lido = ler(&texto).map(|mut ac| {
            l.avisos.extend(corrigir_titulo(a, &mut ac));
            ac
        });
        match lido {
            Ok(ac) if ac.chave.ano < ANO_MINIMO => {
                l.antigos.push((a.caminho.clone(), ac.chave.titulo()));
            }
            Ok(ac) => l.lidos.push(Lido { arquivo: a, ac }),
            Err(e) => l.fora.push((a.caminho.clone(), format!("{e:#}"))),
        }
    }
    if l.fora.len() * 100 > arquivos.len() * MAX_FORA {
        mostrar("⤫ ", &l.fora);
        bail!(
            "{} de {} PDFs sem as marcas do acórdão: o formato mudou? Nada foi gravado",
            l.fora.len(),
            arquivos.len()
        );
    }
    Ok(l)
}

fn mostrar(marca: &str, itens: &[(String, String)]) {
    for (caminho, motivo) in itens {
        eprintln!("{marca} {caminho}: {motivo}");
    }
}

fn dias_desde_1970() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_secs() / 86_400)
}

/// O dia de uma data, contado de 01/01/1970 (o algoritmo `days_from_civil`, de Howard Hinnant).
fn dia_de(ano: i64, mes: i64, dia: i64) -> u64 {
    let a = if mes <= 2 { ano - 1 } else { ano };
    let era = a.div_euclid(400);
    let yoe = a - era * 400;
    let doy = (153 * (if mes > 2 { mes - 3 } else { mes + 9 }) + 2) / 5 + dia - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    (era * 146_097 + doe - 719_468).max(0) as u64
}

/// O ano do dia `dias` contado de 01/01/1970.
fn ano_de(dias: u64) -> u32 {
    let mut ano = 1970;
    while dia_de(ano + 1, 1, 1) <= dias {
        ano += 1;
    }
    ano as u32
}

// ───────────────────────────── rede ─────────────────────────────

/// A listagem, sempre da rede (e gravada no cache) ou, no `--usecache`, do cache.
fn listagem(agente: Option<&ureq::Agent>, data_dir: &str) -> Result<String> {
    let Some(agente) = agente else {
        return cache::read(data_dir, CACHE, LISTAGEM)
            .ok_or_else(|| anyhow!("cache miss para {LISTAGEM} (modo --usecache, sem rede)"));
    };
    let texto = String::from_utf8(bytes(agente, LISTAGEM)?.0)
        .context("a listagem do CONSEF não está em UTF-8")?;
    cache::write(data_dir, CACHE, LISTAGEM, &texto);
    Ok(texto)
}

/// O texto de um PDF: do cache, se já veio; senão da rede, e o cache guarda só o texto.
fn texto_do_pdf(agente: Option<&ureq::Agent>, data_dir: &str, url: &str) -> Result<String> {
    if let Some(t) = cache::read(data_dir, CACHE, url) {
        return Ok(t);
    }
    let Some(agente) = agente else {
        bail!("cache miss (modo --usecache, sem rede)");
    };
    sleep(CORTESIA);
    let texto = pdf::extrair(&bytes(agente, url)?.0)?.texto;
    cache::write(data_dir, CACHE, url, &texto);
    Ok(texto)
}

// ───────────────────────────── a listagem ─────────────────────────────

/// Um PDF da listagem.
#[derive(Debug, Clone, PartialEq)]
struct Arquivo {
    /// `/CONSEF/2023 acórdãos câmaras/A-0120-11.23-VD.pdf`.
    caminho: String,
    /// `AAAAMMDDhhmmss` da gravação, para ordenar.
    gravado: String,
    /// O dia da gravação, contado de 01/01/1970.
    dia: u64,
    ano_da_pasta: u32,
    pasta_de_camara: bool,
}

impl Arquivo {
    fn nome(&self) -> &str {
        self.caminho.rsplit('/').next().unwrap_or_default()
    }

    /// O endereço do PDF: o caminho com percent-encoding.
    fn url(&self) -> String {
        let mut url = String::from(HOST);
        for b in self.caminho.bytes() {
            if b.is_ascii_alphanumeric() || b"/-_.~".contains(&b) {
                url.push(b as char);
            } else {
                url.push_str(&format!("%{b:02X}"));
            }
        }
        url
    }

    /// (número, câmara, ano) do nome do arquivo, quando ele os tem ("A-0120-11.23-VD.pdf", "A-0081-11 21-VD.pdf").
    fn chave_do_nome(&self) -> Option<(u32, u32, u32)> {
        static NOME: LazyLock<Regex> = LazyLock::new(|| {
            Regex::new(r"(?i)^A\s*-\s*(\d{3,5})\D{1,3}(\d{2})\D{1,3}(\d{2})(?:\D|$)").unwrap()
        });
        let c = NOME.captures(self.nome())?;
        Some((
            c[1].parse().ok()?,
            c[2].parse().ok()?,
            2000 + c[3].parse::<u32>().ok()?,
        ))
    }
}

/// Os PDFs das Câmaras de [`ANO_MINIMO`] em diante: os das pastas de Câmara, e os de qualquer pasta de ano com o código
/// de uma Câmara no nome.
fn selecionar(listagem: &str) -> Result<Vec<Arquivo>> {
    static LINHA: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r#"^"([^"]+)","(\d{2})/(\d{2})/(\d{4}) (\d{2}):(\d{2}):(\d{2})"$"#).unwrap()
    });
    static PASTA: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^(\d{4})\b").unwrap());
    static CAMARA: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)c[âa]mara").unwrap());
    let mut linhas = listagem
        .trim_start_matches('\u{feff}')
        .lines()
        .skip_while(|l| l.starts_with("#TYPE"));
    if linhas.next() != Some(r#""FullName","LastWriteTime""#) {
        bail!("a listagem do CONSEF não tem o cabeçalho \"FullName\",\"LastWriteTime\"");
    }
    let mut out = Vec::new();
    for l in linhas.filter(|l| !l.is_empty()) {
        let c = LINHA
            .captures(l)
            .ok_or_else(|| anyhow!("linha da listagem fora do formato: {}", trecho(l)))?;
        let caminho = c[1].to_string();
        let pasta = caminho.rsplit('/').nth(1).unwrap_or_default();
        let Some(ano) = PASTA
            .captures(pasta)
            .and_then(|p| p[1].parse::<u32>().ok())
            .filter(|a| *a >= ANO_MINIMO)
        else {
            continue;
        };
        if !caminho.to_lowercase().ends_with(".pdf") {
            continue;
        }
        let a = Arquivo {
            pasta_de_camara: CAMARA.is_match(pasta),
            gravado: format!("{}{}{}{}{}{}", &c[4], &c[3], &c[2], &c[5], &c[6], &c[7]),
            dia: dia_de(c[4].parse()?, c[3].parse()?, c[2].parse()?),
            ano_da_pasta: ano,
            caminho,
        };
        if a.pasta_de_camara
            || a.chave_do_nome()
                .is_some_and(|(_, c, _)| camara(c).is_some())
        {
            out.push(a);
        }
    }
    Ok(out)
}

/// A listagem inteira tem [`MIN_ARQUIVOS`] PDFs e uma pasta de Câmara de cada ano, de [`ANO_MINIMO`] ao ano passado (a do
/// ano corrente pode ainda não existir em janeiro).
fn conferir(arquivos: &[Arquivo], corrente: u32) -> Result<()> {
    if arquivos.len() < MIN_ARQUIVOS {
        bail!(
            "a listagem do CONSEF traz {} PDFs das Câmaras (< {MIN_ARQUIVOS}): veio truncada?",
            arquivos.len()
        );
    }
    if let Some(ano) = (ANO_MINIMO..corrente).find(|ano| {
        !arquivos
            .iter()
            .any(|a| a.pasta_de_camara && a.ano_da_pasta == *ano)
    }) {
        bail!("a listagem do CONSEF não traz a pasta das Câmaras de {ano}");
    }
    Ok(())
}

// ───────────────────────────── o PDF ─────────────────────────────

/// (ano, câmara, número, letra) de um acórdão; a câmara é o código do número (11 = a 1ª, 12 = a 2ª).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
struct Chave {
    ano: u32,
    camara: u32,
    numero: u32,
    letra: Option<char>,
}

impl Chave {
    /// "0120-11/23", "0037-11/24-A".
    fn numero_como_publicado(&self) -> String {
        let letra = self.letra.map_or(String::new(), |l| format!("-{l}"));
        format!(
            "{:04}-{}/{:02}{letra}",
            self.numero,
            self.camara,
            self.ano % 100
        )
    }

    fn titulo(&self) -> String {
        format!("Acórdão CJF nº {}", self.numero_como_publicado())
    }
}

fn camara(codigo: u32) -> Option<&'static str> {
    match codigo {
        11 => Some("1ª Câmara de Julgamento Fiscal"),
        12 => Some("2ª Câmara de Julgamento Fiscal"),
        _ => None,
    }
}

/// O que se lê de um PDF.
#[derive(Clone, Debug, PartialEq)]
struct Acordao {
    chave: Chave,
    /// (número, câmara, ano) do rodapé das páginas, para conferir o título.
    rodape: Option<(u32, u32, u32)>,
    /// Os campos do cabeçalho, na ordem ("PROCESSO", "A. I. Nº …").
    campos: Vec<(String, String)>,
    /// O parágrafo que diz que o acórdão é uma retificação, entre o cabeçalho e o título.
    retificacao: String,
    /// "1ª CÂMARA DE JULGAMENTO FISCAL" e o título, como estão no PDF.
    titulo: Vec<String>,
    ementa: String,
    /// Do RELATÓRIO à data da sessão.
    texto: Vec<String>,
    resolucao: String,
    sessao: Option<String>,
}

/// "ACÓRDÃO CJF Nº 0120-11/23-VD", às vezes "ACORDÃO", "ACÓRDAÕ", "Nº.".
static TITULO: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"(?i)^AC[ÓO]RD\p{L}{2}\s+CJF\s*N?\s*[º°˚o.]*\s*(\d{3,5})\s*[-–]\s*(\d{2})\s*/\s*(\d{2})(.*)$",
    )
    .unwrap()
});
static ORGAO: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)^\d\s*[ªa]?\s*C[ÂA]MARA\s*D?E?\s*JULGAMENTO").unwrap());
static RETIFICACAO: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^RETIFICA[ÇC]").unwrap());
/// O rótulo de um campo do cabeçalho, com os erros de digitação do CONSEF ("RECUROS", "RECORRRENTE", "RECURSOS1") e sem a
/// primeira letra ("ECORRENTE").
static CAMPO: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^((?:[PRO]|EC)\p{Lu}{4,12}\d?)\s*[-–:]\s*(.*)$").unwrap());
/// O primeiro campo com um erro de digitação que o [`CAMPO`] não aceita: "tPROCESSO - …", "CRPROCESSO - …", "PROCESSO
/// A. I. Nº …".
static PROCESSO: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^.{0,2}(PROCESSO)\b\s*[-–:]?\s*(.*)$").unwrap());
/// A linha perdida acima do cabeçalho: só um sinal ("="), ou a publicação de outro acórdão colada no meio da palavra
/// PROCESSO ("P PUBLICAÇÃO - INTERNET 17/03/2022" / "ROCESSO - …", no 0001-11/22).
static PERDIDA: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^(?:[^\p{L}\d]+|P PUBLICAÇÃO\s.*)$").unwrap());
/// A ementa, também com o rótulo sem uma das letras ("EMETA", "EENTA", "MENTA") ou trocado ("ACÓRDÃO: ICMS. …", no
/// 0057-11/20).
static EMENTA: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)^(?:(?:E?MENTA|EMETA|EENTA)\s*[:.]?|ACÓRDÃO:)\s*").unwrap());
static RELATORIO: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^RELAT[ÓO]RIO\s*[.:]?$").unwrap());
static RESOLUCAO: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^RESOLU[ÇC][ÃA]O\s*[.:]?$").unwrap());
static SESSAO: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)^sala\s+(?:virtual\s+)?d[ae]s?\s+sess").unwrap());
/// O CPF com pontos, mesmo partido no fim da linha depois do hífen, e que não seja o fim de um número maior com pontos
/// ("AIRO 000.046.028.202.051.100-10/2021").
static CPF: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(^|\D\.|[^\d.])\d{3}\.\d{3}\.\d{3}\s?-\s*\d{2}\b").unwrap());

/// O CPF sem pontuação, que vem na razão social da firma individual ("FULANO DE TAL 12345678909"): os 11 dígitos com os
/// dígitos verificadores certos.
fn e_cpf(digitos: &str) -> bool {
    let d: Vec<u32> = digitos.chars().filter_map(|c| c.to_digit(10)).collect();
    let verificador = |n: usize| {
        let soma: u32 = (0..n).map(|i| d[i] * (n + 1 - i) as u32).sum();
        soma * 10 % 11 % 10
    };
    d.len() == 11
        && d.iter().any(|x| *x != d[0])
        && verificador(9) == d[9]
        && verificador(10) == d[10]
}

/// O texto sem CPF nenhum (D-CONSEF-9). Com outro separador ("123456789-09", "123.456.789/09", "123.456.789 09"), o número
/// só é um CPF com os dígitos verificadores certos.
fn sem_cpf(texto: &str) -> String {
    static NUMERO: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\d+").unwrap());
    static OUTRO_SEPARADOR: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(
            r"(^|\D\.|[^\d.])(\d{3}\.\d{3}\.\d{3}(?:\s*[-–/]\s*|[. ])\d{2}|\d{9}\s*[-–/]\s*\d{2})",
        )
        .unwrap()
    });
    // Depois do rótulo, também o que perdeu um dígito ("CPF 12.345.678-90", "CPF 1234567890").
    static COM_ROTULO: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"\b(CPF[\s:nº°.]*)(?:\d[\d.]{7,10}-\d{2}|\d{10})\b").unwrap());
    let texto = CPF.replace_all(texto, "$1[CPF omitido]");
    let texto = COM_ROTULO.replace_all(&texto, "$1[CPF omitido]");
    let texto = OUTRO_SEPARADOR.replace_all(&texto, |c: &regex::Captures| {
        let depois = texto[c.get(0).unwrap().end()..].chars().next();
        if e_cpf(&c[2]) && !depois.is_some_and(|d| d.is_ascii_digit()) {
            format!("{}[CPF omitido]", &c[1])
        } else {
            c[0].to_string()
        }
    });
    NUMERO
        .replace_all(&texto, |c: &regex::Captures| {
            if e_cpf(&c[0]) {
                "[CPF omitido]".to_string()
            } else {
                c[0].to_string()
            }
        })
        .into_owned()
}

/// O texto sem os comentários de revisão que o Word deixou na margem direita ("Comentado [VC1]: …"). As linhas seguintes do
/// comentário começam na mesma coluna que ele, sozinhas ou ao lado do texto.
fn sem_comentarios(texto: &str) -> String {
    static COMENTARIO: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"(?:^|\s{2,})Comentado \[\w+\]:").unwrap());
    let mut margem: Option<usize> = None;
    let mut out: Vec<&str> = Vec::new();
    for l in texto.lines() {
        let corte = if let Some(m) = COMENTARIO.find(l) {
            let ini = m.start() + m.as_str().find("Comentado").unwrap();
            margem = Some(l[..ini].chars().count());
            Some(ini)
        } else {
            margem.and_then(|col| {
                let (ini, _) = l.char_indices().nth(col)?;
                let na_margem = !l[ini..].starts_with(' ') && l[..ini].ends_with("  ");
                na_margem.then_some(ini)
            })
        };
        match corte {
            // A linha que só tinha o comentário não existe no acórdão.
            Some(ini) if l[..ini].trim().is_empty() => {}
            Some(ini) => out.push(&l[..ini]),
            None => {
                margem = None;
                out.push(l);
            }
        }
    }
    out.join("\n")
}

/// As linhas do PDF sem o timbre do alto, também o digitado errado ("CONSELHO DE FZENDA ESTADUAL (CONSEF)"), e o rodapé
/// de cada página ("ACÓRDÃO CJF Nº 0120-11/23-VD   4"), sem os comentários de revisão que o Word deixou na margem de
/// alguns ("Comentado [VC1]: …"), com os espaços colapsados e os CPFs mascarados. Um parágrafo pode continuar na página
/// seguinte.
fn linhas(texto: &str) -> Vec<String> {
    static TIMBRE: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(
            r"^(?:GOVERNO DO ESTADO(?: DA BAHIA)?|ESTADO DA BAH?IA(?:\d{4}-\d\d/\d\d.{0,5})?|SECR\p{Lu}+ D ?A ?FAZE\p{Lu}DA(?: ESTADUAL)?|CONSELHO DE FAZENDA.{0,3}ESTADUAL.*|CON\p{Lu}*LHO D.{0,25}\(CONSEF\))$",
        )
        .unwrap()
    });
    static RODAPE: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"(?i)^AC[ÓO]RD\p{L}{2}\s+CJF\s.{0,25}/\s*\d{2}.{0,12}$").unwrap()
    });
    let texto = sem_cpf(&sem_comentarios(texto));
    let mut out = Vec::new();
    for pagina in texto.split('\u{c}') {
        let mut ls: Vec<String> = pagina.lines().map(clean).collect();
        // Um rodapé só: a linha do texto que cita outro acórdão ("Acórdão CJF n.º 0301-11/16:") tem a mesma forma.
        let sem_vazias = |ls: &mut Vec<String>| {
            while ls.last().is_some_and(|l| l.is_empty()) {
                ls.pop();
            }
        };
        sem_vazias(&mut ls);
        if ls.last().is_some_and(|l| RODAPE.is_match(l)) {
            ls.pop();
            sem_vazias(&mut ls);
        }
        let ini = ls
            .iter()
            .position(|l| !l.is_empty() && !TIMBRE.is_match(l))
            .unwrap_or(ls.len());
        out.extend(ls.drain(ini..));
    }
    out
}

/// Lê o texto de um PDF. Erro, com o motivo, se falta o título, a ementa, o relatório ou a resolução: há PDFs cortados
/// (o 0025-11/23 tem só a 1ª página) e pedaços soltos (o "A-0226-11.20-VD 14.09.pdf").
fn ler(texto_do_pdf: &str) -> Result<Acordao> {
    if texto_do_pdf.trim().is_empty() {
        bail!("PDF sem texto");
    }
    let ls = linhas(texto_do_pdf);
    let (i_titulo, chave) = ls
        .iter()
        .enumerate()
        .find_map(|(i, l)| TITULO.captures(l).map(|c| (i, c)))
        .map(|(i, c)| chave(&c).map(|k| (i, k)))
        .ok_or_else(|| anyhow!("sem o título \"ACÓRDÃO CJF Nº …\""))??;

    // O cabeçalho: os campos, o parágrafo da retificação e o nome da câmara.
    let mut campos: Vec<(String, String)> = Vec::new();
    let mut retificacao: Vec<&str> = Vec::new();
    let mut titulo: Vec<String> = Vec::new();
    for l in ls[..i_titulo].iter().filter(|l| !l.is_empty()) {
        if ORGAO.is_match(l) {
            titulo.push(l.clone());
        } else if !retificacao.is_empty() || RETIFICACAO.is_match(l) {
            retificacao.push(l);
        } else if let Some(c) = CAMPO
            .captures(l)
            .or_else(|| PROCESSO.captures(l).filter(|_| campos.is_empty()))
        {
            campos.push((c[1].to_string(), c[2].trim().to_string()));
        } else if let Some((_, v)) = campos.last_mut() {
            // O valor que continua na linha seguinte.
            v.push(' ');
            v.push_str(l);
        } else if !PERDIDA.is_match(l) {
            bail!("linha antes do cabeçalho: \"{}\"", trecho(l));
        }
    }
    titulo.push(ls[i_titulo].clone());

    let depois = &ls[i_titulo + 1..];
    let i_relatorio = depois
        .iter()
        .position(|l| RELATORIO.is_match(l))
        .ok_or_else(|| anyhow!("sem o RELATÓRIO"))?;
    let ementa = junto(&depois[..i_relatorio]);
    if !EMENTA.is_match(&ementa) {
        bail!("depois do título vem \"{}\", não a ementa", trecho(&ementa));
    }
    let ementa = EMENTA.replace(&ementa, "").into_owned();
    if ementa.is_empty() {
        bail!("a ementa está vazia");
    }

    // A resolução é a última: o relatório transcreve acórdãos anteriores, com as resoluções deles.
    let texto = &depois[i_relatorio..];
    let i_resolucao = texto
        .iter()
        .rposition(|l| RESOLUCAO.is_match(l))
        .ok_or_else(|| anyhow!("sem a RESOLUÇÃO: PDF cortado?"))?;
    let i_sessao = texto[i_resolucao..]
        .iter()
        .position(|l| SESSAO.is_match(l))
        .map(|k| i_resolucao + k);
    let resolucao = junto(&texto[i_resolucao + 1..i_sessao.unwrap_or(texto.len())]);
    if resolucao.is_empty() {
        bail!("a resolução está vazia");
    }
    let sessao = i_sessao.and_then(|k| data(&junto(&texto[k..texto.len().min(k + 2)])));
    let fim = i_sessao
        .filter(|k| junto(&texto[k + 1..]).chars().count() <= MAX_ASSINATURAS)
        .map_or(texto.len(), |k| k + 1);
    Ok(Acordao {
        chave,
        rodape: chave_do_rodape(texto_do_pdf),
        campos,
        retificacao: retificacao.join(" "),
        titulo,
        ementa,
        texto: sem_linhas_vazias_repetidas(&texto[..fim]),
        resolucao,
        sessao,
    })
}

/// A chave do título. A letra vem depois do ano, com ou sem o "VD" ("-VD-A", "A-VD", "-A- VD").
fn chave(c: &regex::Captures) -> Result<Chave> {
    let k = Chave {
        numero: c[1].parse()?,
        camara: c[2].parse()?,
        ano: 2000 + c[3].parse::<u32>()?,
        letra: c[4]
            .to_uppercase()
            .replace("VD", "")
            .chars()
            .find(char::is_ascii_uppercase),
    };
    if camara(k.camara).is_none() {
        bail!("câmara desconhecida no título: {}", k.camara);
    }
    Ok(k)
}

/// O número que mais se repete no rodapé das páginas. Também tem erro de digitação (7 em 330 PDFs): sozinho não
/// decide nada.
fn chave_do_rodape(texto: &str) -> Option<(u32, u32, u32)> {
    let mut vezes: BTreeMap<(u32, u32, u32), usize> = BTreeMap::new();
    for pagina in texto.split('\u{c}') {
        let ultima = pagina.lines().map(clean).rfind(|l| !l.is_empty());
        if let Some(k) = ultima
            .as_deref()
            .and_then(|l| TITULO.captures(l))
            .and_then(|c| chave(&c).ok())
        {
            *vezes.entry((k.numero, k.camara, k.ano)).or_default() += 1;
        }
    }
    vezes.into_iter().max_by_key(|(_, n)| *n).map(|(k, _)| k)
}

/// As linhas num parágrafo só. A palavra composta partida no hífen ("RPAF-" / "BA/99") volta a ser uma.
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

fn sem_linhas_vazias_repetidas(ls: &[String]) -> Vec<String> {
    let mut out: Vec<String> = Vec::with_capacity(ls.len());
    for l in ls {
        if !l.is_empty() || out.last().is_some_and(|u| !u.is_empty()) {
            out.push(l.clone());
        }
    }
    out
}

/// "Sala Virtual das Sessões do CONSEF, 28 de abril de 2023." → "28/04/2023"; "INTERNET: 04.11.2020" → "04/11/2020".
/// A data que não existe ("16/08/21023") é `None`.
fn data(s: &str) -> Option<String> {
    static EXTENSO: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"(?i)\b(\d{1,2})\s*[º°ªo]?\s+(?:de\s+)?(\p{L}+)\s+(?:de\s+)?(\d{4})\b").unwrap()
    });
    static NUMEROS: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"\b(\d{1,2})[º°]?[/.](\d{1,2})[/.](\d{4}|\d{2})\b").unwrap());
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
    let (dia, mes, ano) = if let Some(c) = NUMEROS.captures(s) {
        let ano = if c[3].len() == 2 {
            format!("20{}", &c[3])
        } else {
            c[3].to_string()
        };
        (c[1].parse().ok()?, c[2].parse().ok()?, ano)
    } else {
        let c = EXTENSO.captures(s)?;
        let mes = MESES.iter().position(|m| *m == c[2].to_lowercase())? + 1;
        (c[1].parse().ok()?, mes, c[3].to_string())
    };
    ((1..=31u32).contains(&dia) && (1..=12).contains(&mes))
        .then(|| format!("{dia:02}/{mes:02}/{ano}"))
}

fn trecho(s: &str) -> String {
    s.chars().take(80).collect()
}

// ───────────────────────────── um documento por acórdão ─────────────────────────────

/// Um acórdão lido e o arquivo de onde veio.
#[derive(Debug)]
struct Lido<'a> {
    arquivo: &'a Arquivo,
    ac: Acordao,
}

impl Acordao {
    fn campo(&self, prefixo: &str) -> &str {
        self.campos
            .iter()
            .find(|(r, _)| r.starts_with(prefixo))
            .map_or("", |(_, v)| v)
    }
}

/// O título digitado errado: quando o nome do arquivo e o rodapé das páginas dizem o mesmo número e o título diz outro
/// ("0940-11/24" no 0094-11/24), fica o deles. Devolve o aviso.
fn corrigir_titulo(arquivo: &Arquivo, ac: &mut Acordao) -> Option<String> {
    let nome = arquivo.chave_do_nome()?;
    let do_titulo = (ac.chave.numero, ac.chave.camara, ac.chave.ano);
    if ac.rodape != Some(nome) || nome == do_titulo {
        return None;
    }
    let (numero, camara, ano) = nome;
    let certa = Chave {
        numero,
        camara,
        ano,
        letra: ac.chave.letra,
    };
    let aviso = format!(
        "{}: o título diz {}, e o nome do arquivo e o rodapé dizem {}; fica o deles",
        arquivo.caminho,
        ac.chave.numero_como_publicado(),
        certa.numero_como_publicado()
    );
    ac.chave = certa;
    Some(aviso)
}

/// Um acórdão por identidade (D-CONSEF-5). Dois PDFs com o mesmo título:
/// - com o mesmo texto, são cópias, mesmo com nomes diferentes (o "A-0261-11.25-VD.pdf" é o 0262-11/25, publicado duas
///   vezes);
/// - com textos diferentes, um deles com outro número no nome do arquivo, que ninguém mais tem: é outro acórdão com o
///   título digitado errado, e fica com o número do nome;
/// - senão, fica o gravado por último (a republicação), e, na mesma data, o da pasta das Câmaras.
///
/// `faltam` são os números, pelo nome, dos PDFs que não baixaram: o acórdão com nome de outro número e o título de um
/// deles espera a próxima rodada, porque o `.md` gravado agora com o número do outro não seria corrigido depois.
///
/// Os avisos dizem o que foi decidido.
fn unicos<'a>(
    mut lidos: Vec<Lido<'a>>,
    faltam: &HashSet<(u32, u32, u32)>,
) -> (Vec<Lido<'a>>, Vec<String>) {
    let mut avisos = Vec::new();
    let mut trocas: Vec<(usize, Option<Chave>)> = Vec::new();
    for (i, l) in lidos.iter().enumerate() {
        let do_titulo = (l.ac.chave.numero, l.ac.chave.camara, l.ac.chave.ano);
        let Some((numero, camara, ano)) = l.arquivo.chave_do_nome() else {
            continue;
        };
        // O nome bate, ou só erra o ano, que não é o da pasta ("A-0145-11.11-VD.pdf" na de 2022).
        if (numero, camara, ano) == do_titulo
            || (numero, camara) == (do_titulo.0, do_titulo.1) && ano != l.arquivo.ano_da_pasta
        {
            continue;
        }
        let do_nome = Chave {
            numero,
            camara,
            ano,
            letra: l.ac.chave.letra,
        };
        let de_outro = lidos
            .iter()
            .any(|o| o.ac.chave == l.ac.chave && o.ac.texto != l.ac.texto);
        let copia = lidos
            .iter()
            .any(|o| o.ac == l.ac && o.arquivo.chave_do_nome() == Some(do_titulo));
        let livre = !lidos.iter().any(|o| o.ac.chave == do_nome);
        let fica = if copia {
            trocas.push((i, None));
            "o PDF com esse número no nome, de que este é uma cópia".to_string()
        } else if de_outro && livre {
            trocas.push((i, Some(do_nome)));
            format!(
                "com o número do nome, {}, porque o do título é de outro acórdão (se o .md do {} já estava na árvore, \
                 confira o link dele: se for o deste PDF, apague o .md e rode de novo)",
                do_nome.numero_como_publicado(),
                l.ac.chave.numero_como_publicado()
            )
        } else if faltam.contains(&do_titulo) {
            trocas.push((i, None));
            "para a próxima rodada, porque o PDF com esse número no nome não baixou".to_string()
        } else {
            "o do título".to_string()
        };
        avisos.push(format!(
            "{}: o título diz {}; fica {fica}",
            l.arquivo.caminho,
            l.ac.chave.numero_como_publicado(),
        ));
    }
    for (i, chave) in trocas.into_iter().rev() {
        match chave {
            Some(c) => lidos[i].ac.chave = c,
            None => {
                lidos.remove(i);
            }
        }
    }
    lidos.sort_by(|a, b| {
        (a.ac.chave, &b.arquivo.gravado, b.arquivo.pasta_de_camara).cmp(&(
            b.ac.chave,
            &a.arquivo.gravado,
            a.arquivo.pasta_de_camara,
        ))
    });
    let mut out: Vec<Lido> = Vec::new();
    for l in lidos {
        match out.last() {
            Some(u) if u.ac.chave == l.ac.chave => {
                if u.ac != l.ac {
                    avisos.push(format!(
                        "{} tem dois textos: vale {}, gravado por último, e não {} (o .md que já está na árvore não muda)",
                        u.ac.chave.titulo(),
                        u.arquivo.caminho,
                        l.arquivo.caminho
                    ));
                }
            }
            _ => out.push(l),
        }
    }
    (out, avisos)
}

// ───────────────────────────── os nomes ─────────────────────────────

/// O acórdão sem o nome das partes e o das outras pessoas (D-CONSEF-9): a linha da parte e a resolução dizem o papel
/// dela; no resto, o nome de pessoa, a placa, o RG, o e-mail e o telefone saem. O nome de empresa fica.
fn sem_nomes(ac: &Acordao) -> Acordao {
    let mut ac = ac.clone();
    let mut partes: Vec<String> = Vec::new();
    for (_, valor) in ac.campos.iter_mut().filter(|(r, v)| e_parte(r, v)) {
        let papel = papel(valor).to_string();
        partes.push(NOME_DA_FAZENDA.replace_all(valor, "").into_owned());
        *valor = papel;
    }
    let partes: Vec<&str> = partes.iter().flat_map(|p| nome_da_firma(p)).collect();
    let texto = protegido(&ac.texto.join("\n"));
    let mut nomes = pessoas(partes.iter().copied());
    nomes.extend(pessoas_do_texto(&com_sr(&texto, &partes)));
    // O resto do nome que o kit parte no apóstrofo ("Sicrano Sant´Exemplo de Tal").
    static CAUDA: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"\[NOME OMITIDO\]\s?['’´][\p{L}-]+(?:\s+(?:d[aeo]s?\s+)?\p{Lu}[\p{L}'’´-]+)*")
            .unwrap()
    });
    // Os nomes que seguem o primeiro, e que o kit não vê: "Fulano de Tal e Beltrano Exemplo", "Fulano de Tal, OAB/BA 12.345,
    // Beltrana Exemplo e Dra. Sicrana de Tal". Depois da vírgula também vem o endereço: só com um prenome comum.
    static E_OUTRO: LazyLock<Regex> = LazyLock::new(|| {
        const DO_PRIMEIRO: &str = r"(?:[\s,–(-]*OAB[/\s-]*\p{Lu}{2}\s*(?:n[º°.o]*\s*)?[\d.]+\)?|\s*\((?:fls?\.\s*\d+|\p{Lu}\p{Ll}+|\[CPF omitido\])\))";
        Regex::new(&format!(r"\[NOME OMITIDO\]({DO_PRIMEIRO}?(?:\s+e|(,|\s+&))\s+(?:de\s+)?(?:Dr[.ª]*\s+)?)(\p{{Lu}}\p{{L}}+)(?:\s+(?:d[aeo]s?\s+)?\p{{Lu}}(?:\p{{L}}+|\.))+")).unwrap()
    });
    // O nome inteiro antes do pedaço dele.
    nomes.sort_by_key(|n| std::cmp::Reverse(n.as_str().len()));
    let limpo = |s: &str| {
        let s = protegido(&sem_contato(s));
        let s = sem_dados_pessoais(&s, &nomes);
        let s = CAUDA.replace_all(&s, NOME_OMITIDO);
        let mut s = s.into_owned();
        let mut outros = String::new();
        // Um de cada vez: o segundo é o primeiro do terceiro.
        for _ in 0..3 {
            let seguinte = E_OUTRO.replace_all(&s, |c: &regex::Captures| {
                if c[0].contains(" Cia") || (c.get(2).is_some() && !e_prenome(&c[3])) {
                    c[0].to_string()
                } else {
                    outros += &c[0][NOME_OMITIDO.len() + c[1].len()..];
                    outros.push(';');
                    format!("{NOME_OMITIDO}{}{NOME_OMITIDO}", &c[1])
                }
            });
            s = seguinte.into_owned();
        }
        // E onde o texto os repete sozinhos.
        for n in pessoas([outros.as_str()]) {
            s = n.replace_all(&s, NOME_OMITIDO).into_owned();
        }
        s.replace(PROTECAO, "")
    };
    let i_resolucao = ac.texto.iter().rposition(|l| RESOLUCAO.is_match(l));
    let (antes, resolucao) = ac.texto.split_at(i_resolucao.unwrap_or(ac.texto.len()));
    ac.texto = [antes.join("\n"), lavrado_contra(&resolucao.join("\n"))]
        .iter()
        .flat_map(|t| limpo(t).split('\n').map(str::to_string).collect::<Vec<_>>())
        .collect();
    ac.resolucao = limpo(&lavrado_contra(&ac.resolucao));
    ac.retificacao = limpo(&ac.retificacao);
    ac.ementa = limpo(&ac.ementa);
    ac
}

/// O campo do cabeçalho é o de uma parte: o rótulo é "RECORRENTE", "RECORRIDO" ou um erro de digitação deles, ou o valor não
/// é o do processo nem o do recurso ("PROCESSO - FICTÍCIA LTDA."). O rótulo de uma parte também vem com o valor dos outros
/// ("RECORRENTE - A. I. Nº …"), e o do recurso, com a Fazenda.
fn e_parte(rotulo: &str, valor: &str) -> bool {
    static DE_OUTRO: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"(?i)\d{4}[-/.]\d|\bPGE\b|^RECU").unwrap());
    !rotulo.starts_with('O')
        && !rotulo.starts_with("PU")
        && !DE_OUTRO.is_match(valor)
        && !(rotulo.starts_with("RECU") && papel(valor) == FAZENDA)
}

const FAZENDA: &str = "a Fazenda Pública Estadual";

/// O nome da Fazenda, com as abreviaturas e os erros de digitação do CONSEF ("FAZ. PÚB. ESTADUAL", "FZENDA PÚBLICA ESTDAUAL",
/// "FAZENDA P´PUBLICA ETSADUAL", "FAZENDA ESTADUAL").
static NOME_DA_FAZENDA: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"\bF\p{Lu}+\.?\s+(?:P\S*B\S*\s+(?:E\p{Lu}*T\p{Lu}+|STADUAL|DO\s+ESTADO\s+DA\s+BAHIA)|ESTADUAL)\b\.?")
        .unwrap()
});

/// O papel de quem está na linha, sem o nome: a Fazenda, o contribuinte ou os dois.
fn papel(valor: &str) -> &'static str {
    let resto = NOME_DA_FAZENDA.replace_all(valor, "");
    let ha_outro = resto
        .split(|c: char| !c.is_alphanumeric())
        .any(|p| p.chars().count() > 1);
    match (resto != valor, ha_outro) {
        (true, false) => FAZENDA,
        (true, true) => "a Fazenda Pública Estadual e o contribuinte",
        (false, _) => "o contribuinte",
    }
}

/// O que na linha da parte pode ser nome de pessoa. A firma de uma pessoa leva o ramo ou a forma depois do nome dela ("FULANO
/// DE TAL COLCHÕES", "FULANO DE TAL EIRELI", "FULANO DE TAL & CIA. LTDA."); a de dois sobrenomes é empresa ("TAL EXEMPLO &
/// CIA. LTDA."), e a "LTDA" e a "S/A" também, que o kit partiria no "E" e no travessão ("FICTÍCIA PAPEL E EXEMPLOS S/A").
fn nome_da_firma(parte: &str) -> impl Iterator<Item = &str> {
    static EMPRESA: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"\b(?:LTDA|LIMITADA|SOLUÇÕES|CONDOMÍNIO|IRMÃOS|ATACADÃO|GASTRONOMIA|ALUMÍNIO|UTILIDADES|PISCINAS|DELICATESSEN|INSTRUMENTAL|PREÇO|NATURAL|GLOBAL|SAÚDE|HOSPITALAR|BRASIL|BAIANÃO)\b|\bS\s?[./]\s?A\b").unwrap()
    });
    static RAMO: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"\s*(?:&|\bE)\s+CIA\b|\s+(?:COM[ÉE]RCIO|COMERCIAL|SUPERMERCADOS?|PNEUS|COLCHÕES|INFORMÁTICA)\b|(\s+(?:EIREL+I|ME|EPP)\b)")
            .unwrap()
    });
    parte.split(['(', ')', '[', ']']).filter_map(|p| {
        let Some(c) = RAMO.captures(p) else {
            return (!EMPRESA.is_match(p)).then_some(p);
        };
        let nome = &p[..c.get(0).unwrap().start()];
        let palavras = nome
            .split(|c: char| !c.is_alphanumeric())
            .filter(|p| !["", "e", "E", "DE", "DA", "DO", "DAS", "DOS"].contains(p))
            .count();
        (!EMPRESA.is_match(nome) && (palavras > 2 || c.get(1).is_some())).then_some(nome)
    })
}

/// O texto em que o kit procura os nomes, com um "Sr." onde o CONSEF apresenta alguém de um jeito que ele não conhece: o "Dr."
/// de quem fala pela parte ("Registrada a presença, na sessão de videoconferência, do Dr. Fulano de Tal"), que sozinho quase
/// sempre é o procurador do Estado ou o autor citado; o papel ("aos cuidados de Fulano", "a preposta da empresa, Fulana", "o
/// espólio de Beltrano"); a linha do processo judicial transcrito ("ADV.(A/S) : FULANO DE TAL"); e o nome antes do CPF.
fn com_sr(texto: &str, partes: &[&str]) -> String {
    static PAPEL: LazyLock<Regex> = LazyLock::new(|| {
        const DA_PARTE: &str = r"\s+d[ao]\s+(?:empresa|autuad[oa]|recorrente|contribuinte)";
        const PESSOA: &str = r"causídic[oa]|empresários?|funcionári[oa]s?|vendedor[ae]s?|estagiári[oa]|pacientes?|clientes?|consumidor[a]?|(?:[Ee]ngenheir[oa]|Eng\.[ºª]?)(?:\s+(?:[Qq]uímic[oa]|[Mm]ecânic[oa]|[Cc]ivil))?|os\s+médicos|(?:C(?:liente|LIENTE)|[Ii]mpugnante)\s*:|responsável\s+técnico|donatári[oa]s?|beneficiári[oa]s?|herdeir[oa]s?|filh[oa]s?|irmãos?|irmãs?|mãe|pai|viúv[oa]|presença\s+d[ao]\s+[Pp]rocurador[a]?|[Pp]atron[oa]|transportador[a]?\s+autônom[oa]|(?:administrador|recorrente,)\s+de\s+nome|[Mm]otorista\s+da\s+empresa\s[^,.;]{0,90},|sócio\s+remanescente|[Ss]óci[oa]\s+“|acionistas\s+fundadores|Cordialmente|Atenciosamente|Att\.";
        const DE: &str = r"(?:cuidados|espólio|falecimento|óbito|sucessão|usufruto|doaç(?:ão|ões)|ESPÓLIO|Espólio)\s+(?:d[aeo]|D[AEO])|deixados\s+por|partilha\s+de\s+bens\s+entre";
        const DO_JUDICIARIO: &str = r"(?:ADVS?\.?|(?:RECTE|RECDO|AGTE|AGDO|REQTE|INTDO|EMBTE|EMBDO)\.?|RECORRENTE|RECORRID[OA]|AGRAVANTE|AGRAVAD[OA]|APELANTE|APELAD[OA]|IMPETRANTE|(?i:advogad[oa]s?))\s*(?:\(\s*[AaSs](?:\s*/\s*[AaSs])?\s*\))?\s*";
        const ASSINA: &str = r"(?:(?:assinad|subscrit|recebid|recepcionad|administrad)[oa]s?|(?:\p{Lu}+|\d+),\s+representad[oa])\s+por";
        Regex::new(&format!(
            r"(?m)((?-u:\b)(?:{PESSOA}|[Pp]repost[oa]s?(?:{DA_PARTE}|\s+jurídicos)?|(?:[Pp]rocurador[a]?|[Aa]dvogad[oa]){DA_PARTE}|{DE}|{ASSINA}|A/C|{DO_JUDICIARIO}:|A(?:dv|DV)[Ss]?\.\s)[\s,:()—]*|(?:^|(?:\d|ESTADUAL)\s+){DO_JUDICIARIO}[–-]\s*|-\s\p{{Lu}}{{2}}\d{{6}}\s+)(\p{{Lu}})"
        ))
        .unwrap()
    });
    static NAO_E_PESSOA: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"(?i)&|^(?:d[aeo]\s+)?(?:regime|sentença|fita|ementa|os\s+mesmos|exemplo|irmãos|colégio|colegio|\p{L}+\s+de\s+\p{L}+ção|ausência|edifício|necessidade|cancelamento|me\s)|\b(?:ltda|s/a|hot[ée]is|ferro|distri\p{L}*|industriais|cód|ident)\b").unwrap()
    });
    // O que o kit tomaria por um cargo público: "no exercício das nossas funções fiscalizadoras, Sr. Fulano de Tal condutor da
    // carreta", "o Sócio Diretor Fulano de Tal", "seus procuradores Fulano de Tal (OAB/BA 12.345)", "o
    // procurador Dr. Fulano de Tal, inscrito na OAB".
    static NAO_E_CARGO: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"\bfiscalizadoras\b|\b(Sócio)\s+Diretor\b|\b(seu)s(\s+procurador)es\b|\bprocurador\s+Dr\.(\s+[^,.;]+,\s+inscrit[oa]\s+na\s+OAB)").unwrap()
    });
    // O número do ato concessório e o do código do item às vezes têm os dígitos de um CPF; e o "ME" não vem depois de um nome.
    static NAO_E_CPF: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"(?i)\b(?:concessório|item)\s+\[CPF omitido\]|\b(?:individual|porte|ltda|eirel+i|as)\b[\s.–-]*(?:mei?|epp)\b|\bme\s+un\b|\bsarl\s+qualif").unwrap()
    });
    static ANTES_DO_CPF: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"(\p{Lu}\p{L}+)(?:\s+(?:\(?\[CPF omitido\]|\(\S+@[\w-]+\.com\S*|(?:[–-]\s*)?(?:ME|EPP|MEI)\b|Responsável\s+pela\s+organização|Qualif\p{L}*|Advogad[oa]\s+OAB|\(Advogad[oa]\))|,\s+inscrit[oa]\s+na\s+Ordem|,?\s+(?:Contador[a]?,\s+)?CRC\b)").unwrap()
    });
    static DR: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"\b(?:D[Rr][Aa]?[Ss]?|Bel)[.ªº]*(\s+\p{Lu})").unwrap());
    static FRASE: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"(?:\p{L}{4}|[\d)”\]])\.\s").unwrap());
    static DA_PARTE: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"(?i)\bpresen[çct]|videoconfer|participa|comparec|sustenta[çc]|advogad|patron|caus[íi]dic|intima[çd]|publica[çc]|em nome d|habilitad|representante|na pessoa d|cuidados|\bA/C\b|\bCEP\b|\bOAB\b|interpost|m[ée]dico|assistid").unwrap()
    });
    static DO_ESTADO: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"(?i)\bPGE\b|PRO[FV]IS|procurador|parecer|opinativo|julgador|conselh|auditor|relator|autuante|c[âa]mara|lavra d|despacho|minist|promotor|diretor|ju[ií]z|\bvara\b|professor|tributarista|delegad|\b(?:rua|av\.|avenida)\s*$").unwrap()
    });
    static REPRESENTA: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"^[^.;]{0,60}(?:\bPGE\b|PROFIS|[Pp]rocurador)").unwrap());
    let texto = DR.replace_all(texto, |c: &regex::Captures| {
        let antes = &texto[..c.get(0).unwrap().start()];
        let frase = &antes[antes.char_indices().rev().nth(160).map_or(0, |(i, _)| i)..];
        let frase = FRASE
            .find_iter(frase)
            .last()
            .map_or(frase, |m| &frase[m.end()..]);
        let depois = &texto[c.get(0).unwrap().end()..];
        let perto = frase.char_indices().rev().nth(62).map_or(0, |(i, _)| i);
        if DA_PARTE.is_match(frase)
            && !REPRESENTA.is_match(depois)
            && !DO_ESTADO.is_match(&frase[perto..])
        {
            format!("Sr.{}", &c[1])
        } else {
            c[0].to_string()
        }
    });
    let texto = PAPEL.replace_all(&texto, |c: &regex::Captures| {
        let trecho = &texto[c.get(2).unwrap().start()..];
        let trecho = trecho.split([',', '.', ';', ':', '(', ')', '\n']).next();
        if NAO_E_PESSOA.is_match(trecho.unwrap_or_default()) {
            c[0].to_string()
        } else {
            format!("{}Sr. {}", &c[1], &c[2])
        }
    });
    let texto = com_sr_nos_nomes(&texto, partes);
    let texto = NAO_E_CARGO.replace_all(&texto, "$1$2$3$4");
    let texto = NAO_E_CPF.replace_all(&texto, "");
    ANTES_DO_CPF.replace_all(&texto, "$1 CPF").into_owned()
}

/// O texto com um "Sr." antes do nome que ninguém apresenta: o de quem leva dois dos nomes de uma parte (ela própria, com um erro
/// de digitação, ou um parente) e, onde também vem o nome de empresa, o que começa por um prenome comum ("a empresa Fulano de
/// Tal", "a doação a Fulana de Tal", "Fulano de Tal, CNPJ nº").
fn com_sr_nos_nomes(texto: &str, partes: &[&str]) -> String {
    static NOME: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"\b\p{Lu}\p{L}+(?:\s+(?:(?i:d[aeo]s?)\s+)?\p{Lu}(?:\p{L}+|\b\.?))+").unwrap()
    });
    static ANTES: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r#"(?i)\b(?:empresas?|contribuintes?|destinat[áa]ri[oa]s?|fornecedor(?:es)?|adquirentes?|remetentes?|(?:raz[ãa]o|denomina[çc][ãa]o)\s+social(?:\s+de)?|sujeito\s+passivo|autuad[oa]|associados|para:|motoristas[^.;]{0,50}\ssão|(?:emitid|destinad|recepcionad|identificad)[oa]s?\s+(?:por|a)|(?:nomes?|assinatura|sobrinh[oa])\s+de|(?:doa[çdr]|partilha|invent[áa]rio|cess[ãa]o)[^.;:]{0,60}\s(?:a|de|para|com))[\s,:(“"‘–-]*$"#).unwrap()
    });
    static DEPOIS: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"^[\s,(–-]{1,4}(?:CNPJ|\d{2,3}\.\d{3}\.\d{3}/|I\.?\s?E\b|(?i:inscri[çc][ãa]o\s+estadual)|seu\s+procurador|administradora?\s+da)").unwrap()
    });
    static NAO_E_PESSOA: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"^(?i:lu[íi]s\s+eduardo|paulo\s+afonso)\b|(?i:\s(?:supermercados|eletromecânica)\b)|\sSA$").unwrap()
    });
    let palavras = |nome: &str| -> HashSet<String> {
        let nome = slugify(nome);
        let palavras = nome
            .split('-')
            .filter(|p| p.len() > 2 && *p != "dos" && *p != "das");
        palavras.map(str::to_string).collect()
    };
    let das_partes = pessoas(partes.iter().copied());
    let familias: Vec<HashSet<String>> = partes
        .iter()
        .filter(|p| p.split(' ').any(e_prenome) && das_partes.iter().any(|n| n.is_match(p)))
        .map(|p| palavras(p))
        .collect();
    NOME.replace_all(texto, |c: &regex::Captures| {
        let m = c.get(0).unwrap();
        let nome = m.as_str();
        // "Razão Social FULANO DE TAL": a palavra que o apresenta também está em maiúsculas.
        let prenome = nome
            .split_whitespace()
            .find(|p| e_prenome(p))
            .map(|p| p.as_ptr() as usize - nome.as_ptr() as usize);
        let citado = prenome.is_some_and(|i| {
            let antes = &texto[..m.start() + i];
            let antes = &antes[antes.char_indices().rev().nth(90).map_or(0, |(i, _)| i)..];
            !NAO_E_PESSOA.is_match(&nome[i..])
                && (ANTES.is_match(antes) || (i == 0 && DEPOIS.is_match(&texto[m.end()..])))
        });
        let da_familia = || {
            let nomes = palavras(nome);
            familias.iter().any(|f| f.intersection(&nomes).count() > 1)
                && !das_partes.iter().any(|n| n.is_match(nome))
        };
        let inicio = match prenome {
            Some(i) if citado => i,
            _ if da_familia() => 0,
            _ => return nome.to_string(),
        };
        format!("{}Sr. {}", &nome[..inicio], &nome[inicio..])
    })
    .into_owned()
}

/// Os prenomes mais comuns, sem o que também é nome de cidade, de santo ou de marca.
fn e_prenome(palavra: &str) -> bool {
    const PRENOMES: &str = "\
        adao ademir adenilson adilson adriana adriano ailton airton alan alba alberto alessandra alessandro alex \
        alexandra alexandre alice aline alisson amanda ana anderson andre andrea andreia andressa angela antonia \
        antonio aparecida aparecido arthur artur augusto beatriz benedito bianca breno bruna bruno caio camila \
        carla carlos carmen carolina caroline catia cecilia celia celso cesar claudia claudio claudionor \
        claudirene cleber cleiton clemilson cleuza cristiane cristiano cristina dalva daniel daniela danielle \
        danilo davi david debora denise diego diogo douglas dulce edilene edilson edna edson edu eduarda eduardo \
        edvaldo elaine eliana eliane elias elisangela elza emerson enzo eric erica erico ernesto eugenio eva \
        evandro everton ezequiel fabiana fabiano fabio fabricio fausto felipe felix fernanda fernando flavia \
        flavio floriano francisca francisco gabriel gabriela genildo genivaldo geraldo germano gerson gilberto \
        gilda gildasio gildo gilmar gilson gilvan gisele givaldo goncalo guilherme gustavo haroldo heitor helena \
        helio heloisa henrique hernandes hernane hilton hugo humberto iara igor inacio irene irineu isabel \
        isabela isac isaias isis ismael italo ivan ivana ivo ivone izabel izidoro jaco jadson jailson jailton \
        jaime jair jairo janaina janete janio jaqueline jean jeferson jeronimo jessica joab joana joao joaquim \
        jocelino joedson joel joelson jonas jorge jose joseane josefa josemar josenildo josue joyce juarez \
        jucelino judite julia juliana juliano julio jurandir justino karina kelly kleber laercio larissa lazaro \
        leandro leonardo leopoldo leticia levi lidia lindomar livia lorena lourival luan luana lucas lucelia \
        lucia luciana luciane luciano luciene lucio ludmila luis luiz luzia magno maicon manoel marcelo marcia \
        marcio marco marcondes marcos margarete maria mariana marilene marilia marina marinalva marinice mario \
        marisa maristela marivaldo mariza marlene marli marluce marta mateus matheus maura mauricio mauro \
        michele michelle miguel milton miriam mirian moises monica murilo nadia nadja nair nara natalia natanael \
        nei neide nelson neusa newton ney nicolas nilson nilton nivaldo nivia noemia odair olga orlando osmar \
        osvaldo otavio otoniel ozeias pablo patricia paula paulo pedro pericles priscila quiteria rafael rafaela \
        raimunda raimundo ramon raquel raul rayssa regina reginaldo reinaldo rejane renan renata renato rene \
        renilda ricardo rita rivaldo roberta roberto robson rodrigo rogerio romeu romildo ronaldo roni rosana \
        rosane rosangela rose roseli rosely rosemary rosilene rosimeire ruan rubem rubens rute ruth sabrina \
        samara samuel sandra sandro sara saulo sebastiao selma sergio sheila shirley sidnei sidney silas silvana \
        silvia silvio simone solange solon sonia stela sueli suely suzana talita tamires tania tarcisio tatiana \
        tatiane telma teresa tereza terezinha thais thereza thiago tiago tomas ubiratan ulisses urbano vagner \
        valdeci valdeir valdemar valdete valdir valdirene valdivino valeria valmir valquiria valter vanderlei \
        vanessa vania vera veronica vicente victor vilma vilmar vinicius virginia vitor vivian viviane wagner \
        waldemar waldete waldir walter wanda wanderley washington wellington wesley william willian wilma wilson \
        yara yasmin yolanda zacarias zelia zenaide zenilda zilda zilma zuleica zulmira";
    let palavra = slugify(palavra);
    PRENOMES.split(' ').any(|p| p == palavra)
}

/// O sinal que se põe no meio do que fica e que o kit tomaria por nome de pessoa. É um caractere invisível, que não separa
/// palavras: a expressão do kit não o atravessa.
const PROTECAO: char = '\u{200d}';

/// O texto com o [`PROTECAO`] entre as palavras do nome da empresa ("FICTÍCIA DE TAL LTDA.") e depois da palavra que
/// apresenta o que não é nome de pessoa ("em nome da Razoabilidade e Proporcionalidade", "Livraria do Advogado: Porto
/// Alegre"), quem fala pelo Estado ("o auditor estranho ao feito, Sr. Fulano de Tal"; em "o proprietário e autuante, Srs.
/// Fulano de Tal e …", o primeiro é a parte) ou o autor citado. E antes do que o kit leva com o nome: o "R$" ("espólio de Fulano
/// de Tal e R$ 100,00"), o rótulo seguinte do cabeçalho transcrito ("AUTUADO - FULANO DE TAL AUTUANTE - …") e as letras das
/// colunas na linha de baixo ("A B C D").
fn protegido(texto: &str) -> String {
    // O "e" minúsculo antes das maiúsculas separa duas partes: "Fulana de Tal e FICTÍCIA LTDA.".
    static EMPRESA: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"\p{Lu}[\p{L}\d.]*(?:[\s&]+(?:(?:(?:d[aeo]s?|em|para)\s+)?\p{Lu}[\p{L}\d.]*|e\s+\p{Lu}\p{Ll}[\p{L}\d.]*)){0,8}[\s,–-]+(?i:ltda|s/a|s\.\s?a)\b").unwrap()
    });
    static FICA: LazyLock<Regex> = LazyLock::new(|| {
        const DO_ESTADO: &str = r"(?:presença\s+(?:na\s+sessão\s+de\s+\p{L}+\s+)?d[ao]\s+autuante\s+(?:d[ao]\s+\p{L}+\s+)?que\s[^,.;]{0,60},|SECRETARIA\s+DA\s+FAZENDA[^.;]{0,60}representada\s+pelo|[Cc]onselheiros\s+da\s+sessão|[Rr]elator\s+do\s+PAF|(?:[Aa]utuante|[Aa]uditora?(?:\s+[Ff]iscal)?)(?:\s+(?:autuante|estranh[oa]\s+ao\s+feito))?(?:\s+(?:d[ao]|na)\s+(?:\p{Ll}+|PAF)(?:\s+(?:autuad|recorrente|de\s+julgamento)[ao]?)?)?|diligente|fiscal\s+estranh[oa]\s+ao\s+feito|(?:[Dd]iretor|supervisor)\s+d[ao]\s+\p{Lu}{3,5}|PGE[^;]{0,70}\bs(?:eu|ua)\s+[Pp]rocurador[a]?|[Jj]urista)";
        Regex::new(&format!(
            r"\b((?:em\s+nome\s+da|votos?\s+condutor|Livraria\s+do\s+Advogado:|[Cc]ooperativa\s+de\s+[Pp]rodutores|[Pp]roduto\s+Condutor|N\s+SRA|Poder\s+Judiciário\s+dos\s+advogados)\s+)(\(?(?:Razoabilidade|Vencido|Porto|R[Uu][Rr]|Dental|APARECIDA|\p{{Lu}}\p{{Ll}}+\s+\p{{Lu}}\p{{Ll}}+\s+e\s))|\b({DO_ESTADO}\s*[,–-]?\s*\(?(?:[ao]\s+)?(?:Srs?\.|Sra\.|[Ss]enhora?|Dr\.?ª?)\s+)(\p{{Lu}})|\b(Sra?\.\s)(\p{{Lu}}[^,.;]+,\s+[Cc]adastro\s+n)|\b(A)(\s+B\s+C\s+D\b)|(\p{{Lu}}\s+)((?:AGRAVAD|APELAD)[OA]\s*:|AUTUANTES?\s*[:–-])|\b(CIC|(?:Avenida|Av\.|Rua)\s+Engenheir)(\s\d{{3}}\s|o\s)"
        ))
        .unwrap()
    });
    let texto = EMPRESA.replace_all(texto, |c: &regex::Captures| {
        // "FULANO DE TAL & CIA. LTDA." é a firma de uma pessoa: ver [`nome_da_firma`].
        let mut palavras = c[0].split(|x: char| !x.is_alphabetic());
        if palavras.any(|p| p.eq_ignore_ascii_case("cia")) {
            return c[0].to_string();
        }
        let mut nome = String::new();
        for x in c[0].chars() {
            if x.is_whitespace() {
                nome.push(PROTECAO);
            }
            nome.push(x);
        }
        nome
    });
    let texto = FICA.replace_all(&texto, |c: &regex::Captures| {
        if texto[..c.get(0).unwrap().start()].ends_with("proprietário e ") {
            return c[0].to_string();
        }
        let v: Vec<&str> = c.iter().skip(1).flatten().map(|m| m.as_str()).collect();
        format!("{}{PROTECAO}{}", v[0], v[1])
    });
    texto.replace("R$", &format!("{PROTECAO}R$"))
}

/// A resolução com o papel da parte no lugar do nome: "lavrado contra FICTÍCIA LTDA., devendo ser intimado" → "lavrado
/// contra o contribuinte, devendo ser intimado". O nome vem em maiúsculas, e acaba na primeira palavra em minúsculas ou no
/// "VOTO VENCEDOR" que segue.
fn lavrado_contra(resolucao: &str) -> String {
    static LAVRADO: LazyLock<Regex> = LazyLock::new(|| {
        const PALAVRA: &str = r"(?:\([^()]*\)[^\p{Ll}\s]*|\[[^\[\]]*\][^\p{Ll}\s]*|[^\p{Ll}\s]+)";
        Regex::new(&format!(
            r"\b(lavrad[oa])\s+(?:o\s+)?(?:(?:contra|em\s+face\s+de)\b\.?\s+)*(?:[oaà]\s+)?(?:contribuinte\s+|empresa\s+|estabelecimento\s+da\s+)?((?:(?:(?:e|d[aeo]s?)\s+)?{PALAVRA}(?:\s+|$))+)"
        ))
        .unwrap()
    });
    // O que segue o nome: "VOTO VENCEDOR", "VOTOS VENCEDORES", e a frase que começa por "O".
    static DEPOIS: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"\s+(?:VO\p{Lu}+\s+VENCE|VOTOS?\s|OS?\s+$|O\s+PAF\s)").unwrap()
    });
    LAVRADO
        .replace_all(resolucao, |c: &regex::Captures| {
            let trecho = &c[2];
            let nome = DEPOIS.find(trecho).map_or(trecho, |m| &trecho[..m.start()]);
            let nome = nome.trim_end();
            let resto = &trecho[nome.len()..];
            // O ponto fica quando acaba a frase, e não quando é o de "LTDA." no meio dela.
            let acaba = !resto.trim().is_empty()
                || !resolucao[c.get(0).unwrap().end()..].starts_with(char::is_lowercase);
            let ponto = match nome.chars().last() {
                Some(',') => ",",
                Some('.') if acaba => ".",
                _ => "",
            };
            format!("{} contra o contribuinte{ponto}{resto}", &c[1])
        })
        .into_owned()
}

/// O texto sem o e-mail (o do Estado fica), sem o telefone, sem o RG que o kit não conhece e sem as placas da lista ("placas
/// ABC-1234, DEF-5678 e GHI-9012"), de que o kit tira a primeira.
fn sem_contato(texto: &str) -> String {
    static EMAIL: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"[\w.+-]+\s?@\s?\.?[\w-]+(?:\.[\w-]+|\.\scom\b)+|\w+\.\w+@[\w-]+").unwrap()
    });
    // "(71) 1234-5678", "Tel. (071) 1234 - 5678 e 1234-5679", "Telefone: 71-91234-5678".
    static TELEFONE: LazyLock<Regex> = LazyLock::new(|| {
        const NUMERO: &str =
            r"(?:9[.\s]?)?\d{4}\s?[-–.\s]?\s?\d{4}\b(?:/\d{4}\b|(?:,|\s+e)\s+\d{4,5}-\d{4}\b)*";
        Regex::new(&format!(
            r"(?i)(\b(?:tel(?:efones?)?|fone)\b[\s.:]*)(?:(?:\+\s?55\s)?\d{{2}}[\s–-]*)?{NUMERO}|\(0?\d{{2}}\)\s?{NUMERO}|(“\p{{L}}+:\s)9\d{{3}}-\d{{4}}\b"
        ))
        .unwrap()
    });
    static LISTA_DE_PLACAS: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"(?i)\bplacas?\b(?:\bno\.|[^.;]){0,200}").unwrap());
    static PLACA: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"\b([A-Z]{3})[-\s]?\d[A-Z\d]\d{2}\b").unwrap());
    // "portador do RG sob o nº 1234567".
    static RG: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"\b(RG\s+sob\s+o\s+n[º°o.]*\s*)\d[\d.]{4,}\d(?:-\d{1,2}\b)?").unwrap()
    });
    let t = EMAIL.replace_all(texto, |c: &regex::Captures| {
        if c[0].to_lowercase().ends_with(".gov.br") {
            c[0].to_string()
        } else {
            "[E-MAIL OMITIDO]".to_string()
        }
    });
    let t = TELEFONE.replace_all(&t, "$1$2[TELEFONE OMITIDO]");
    let t = RG.replace_all(&t, "$1[RG omitido]");
    LISTA_DE_PLACAS
        .replace_all(&t, |c: &regex::Captures| {
            // "as placas de isopor (NCM 3921.1100)".
            let placa = |p: &regex::Captures| match &p[1] {
                "NCM" => p[0].to_string(),
                _ => "[PLACA OMITIDA]".to_string(),
            };
            PLACA.replace_all(&c[0], placa).into_owned()
        })
        .into_owned()
}

/// O documento de um acórdão (D-CONSEF-8).
fn documento(l: &Lido) -> Doc {
    let ac = &sem_nomes(&l.ac);
    let resumo = [primeira_linha(ac), ac.ementa.clone(), ac.resolucao.clone()].join("\n\n");
    let mut corpo: Vec<String> = ac.campos.iter().map(|(r, v)| format!("{r}: {v}")).collect();
    if !ac.retificacao.is_empty() {
        corpo.push(ac.retificacao.clone());
    }
    corpo.extend(ac.titulo.iter().cloned());
    corpo.push(format!("EMENTA: {}", ac.ementa));
    corpo.push(String::new());
    corpo.extend(ac.texto.iter().cloned());
    (
        mddoc::cabecalho_jurisprudencia(
            &ac.chave.titulo(),
            &manchete(&ac.ementa),
            &l.arquivo.url(),
        ),
        Some(resumo),
        corpo.join("\n"),
    )
}

/// "Resultado: cobrança mantida em parte (auto de infração procedente em parte). Recurso Voluntário contra o Acórdão 3ª
/// JJF nº 0213-03/18, julgado pela 1ª Câmara de Julgamento Fiscal em 07/10/2020. Votação: por unanimidade. Publicação:
/// 15/12/2021."
fn primeira_linha(ac: &Acordao) -> String {
    let mut partes = Vec::new();
    if !ac.retificacao.is_empty() {
        let original = Chave {
            letra: None,
            ..ac.chave
        };
        partes.push(format!(
            "Retificação do Acórdão CJF nº {}.",
            original.numero_como_publicado()
        ));
    }
    partes.push(match resultado(&ac.resolucao, &ac.ementa) {
        Some(r) => format!("Resultado: {r}."),
        None => format!("Decisão: {}.", decisao(&ac.resolucao)),
    });
    let mut julgado = recurso(ac.campo("RECU"));
    if julgado.is_empty() {
        julgado = "Processo".to_string();
    }
    julgado.push_str(&format!(
        ", {} pela {}",
        if julgado.contains(" e ") {
            "julgados"
        } else if julgado.starts_with("Representação") {
            "julgada"
        } else {
            "julgado"
        },
        camara(ac.chave.camara).unwrap_or_default()
    ));
    if let Some(d) = &ac.sessao {
        julgado.push_str(&format!(" em {d}"));
    }
    partes.push(format!("{julgado}."));
    let votos = votacao(&ac.resolucao);
    if !votos.is_empty() {
        partes.push(format!("Votação: {votos}."));
    }
    if let Some(d) = data(ac.campo("PUBLIC")) {
        partes.push(format!("Publicação: {d}."));
    }
    partes.join(" ")
}

/// O que a resolução diz do lançamento (D-CONSEF-7): o último "julgou"/"julgar" sobre o auto de infração ou a notificação
/// fiscal, que é o da Câmara. `None` quando ela não o diz (anula a decisão da Junta, dá o recurso por prejudicado, ou só
/// "modifica a Decisão recorrida que julgou …" e a ementa também não o diz).
fn resultado(resolucao: &str, ementa: &str) -> Option<String> {
    static LANCAMENTO: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(
            r"(?i)\b(PROCEDENTES?\s+EM\s+PARTE|PARCIALMENTE\s+PROCEDENTES?|IMPROCEDENTES?|PROCEDENTES?|NUL[OA]S?|NULIDADE)[\s,]*(?:d?[oa]s?\s+)?(Autos?\s+de\s+Infra[çc]|Notifica[çc])",
        )
        .unwrap()
    });
    // O dito pode ser o da Junta ou, com o "que julgou" no lugar de "e julgar" (0045-11/24), o da Câmara.
    static QUE_JULGOU: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(
            r"(?i)\b(?:modific|reform|alter)\w+\s[^.;]{0,30}?Decis[ãa]o[^.;]{0,20}?\bque\s+julg\w+\s*$",
        )
        .unwrap()
    });
    static NA_EMENTA: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(
            r"(?i)\b(Auto\s+de\s+Infra[çc]\p{L}+|Notifica[çc]\p{L}+\s+Fiscal)\s+(PROCEDENTE\s+EM\s+PARTE|PARCIALMENTE\s+PROCEDENTE|IMPROCEDENTE|PROCEDENTE|NUL[OA])\b",
        )
        .unwrap()
    });
    let c = LANCAMENTO.captures_iter(resolucao).last()?;
    let (dito, peca) = if QUE_JULGOU.is_match(&resolucao[..c.get(0).unwrap().start()]) {
        let c = NA_EMENTA.captures_iter(ementa).last()?;
        (c[2].to_uppercase(), c[1].to_lowercase())
    } else {
        (c[1].to_uppercase(), c[2].to_lowercase())
    };
    let (cobranca, lancamento) = if dito.contains("PARTE") || dito.contains("PARCIAL") {
        ("mantida em parte", "procedente em parte")
    } else if dito.starts_with("IMPROCEDENTE") {
        ("cancelada", "improcedente")
    } else if dito.starts_with("PROCEDENTE") {
        ("mantida", "procedente")
    } else {
        ("anulada", "nulo")
    };
    let peca = if peca.starts_with("notifica") {
        "notificação fiscal"
    } else {
        "auto de infração"
    };
    let lancamento = if peca.starts_with("notificação") && lancamento == "nulo" {
        "nula"
    } else {
        lancamento
    };
    Some(format!("cobrança {cobranca} ({peca} {lancamento})"))
}

/// As palavras da resolução, sem o começo de praxe e até o fim da 1ª frase ou o "lavrado contra".
fn decisao(resolucao: &str) -> String {
    static PRAXE: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"(?i)^ACORDAM\s+os\s+membros\s+d.{0,90}?Fazenda\s+Estadual\s*,?\s*").unwrap()
    });
    let d = PRAXE.replace(resolucao, "");
    let fim = [", lavrad", " lavrad", ". "]
        .iter()
        .filter_map(|m| d.find(m))
        .min()
        .unwrap_or(d.len());
    d[..fim].trim_end_matches(['.', ',', ' ']).to_string()
}

/// "RECURSOS DE OFÍCIO e VOLUNTÁRIO – Acórdão 4ª JJF nº 0236-04/14" → "Recursos de Ofício e Voluntário contra o Acórdão 4ª
/// JJF nº 0236-04/14".
fn recurso(valor: &str) -> String {
    static PARTES: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"(?i)^(.*?)\s*[-–]\s*(Ac[óo]rd[ãa]o\b.*)$").unwrap());
    let (tipo, recorrido) = match PARTES.captures(valor) {
        Some(c) => (c[1].to_string(), c[2].trim_end_matches('.').to_string()),
        None => (valor.trim_end_matches('.').to_string(), String::new()),
    };
    let tipo = tipo
        .split_whitespace()
        .map(|p| match p.to_lowercase().as_str() {
            m @ ("de" | "da" | "do" | "e") => m.to_string(),
            _ if p.contains("PGE") || p.contains("PROFIS") => p.to_string(),
            m => {
                let mut cs = m.chars();
                cs.next().map_or(String::new(), |i| {
                    i.to_uppercase().collect::<String>() + cs.as_str()
                })
            }
        })
        .collect::<Vec<_>>()
        .join(" ");
    match (tipo.is_empty(), recorrido.is_empty()) {
        (false, false) => format!("{tipo} contra o {recorrido}"),
        _ => tipo,
    }
}

/// "por unanimidade", "por maioria", "não unânime" e, com duas votações (uma por recurso), as duas, na ordem; com "voto de
/// qualidade do presidente" quando houve.
fn votacao(resolucao: &str) -> String {
    static VOTO: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"(?i)\b(unanimidade|maioria|n[ãa]o\s+un[âa]nime)\b").unwrap());
    static QUALIDADE: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"(?i)voto\s+de\s+(?:qualidade|desempate)").unwrap());
    let mut votos: Vec<&str> = Vec::new();
    for c in VOTO.captures_iter(resolucao) {
        let v = match c[1].to_lowercase().as_str() {
            "unanimidade" => "por unanimidade",
            "maioria" => "por maioria",
            _ => "não unânime",
        };
        if !votos.contains(&v) {
            votos.push(v);
        }
    }
    let mut v = votos.join(" e ");
    if QUALIDADE.is_match(resolucao) {
        v.push_str(if v.is_empty() {
            "com voto de qualidade do presidente"
        } else {
            ", com voto de qualidade do presidente"
        });
    }
    v
}

/// A manchete da ementa: as frases em maiúsculas do começo, com os itens ("1.", "a)"), até a 1ª em texto corrido. Quando é
/// só o tributo ("ICMS."), leva a 1ª frase corrida junto.
fn manchete(ementa: &str) -> String {
    static CORRIDO: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\p{Ll}{2,}").unwrap());
    // O item sem tema vem depois do fim de uma frase; o "03." de "INFRAÇÃO 03." é do tema.
    static ITEM: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"([.;:])(?:\s*\b\w{1,2}[.)])+$").unwrap());
    let frases: Vec<&str> = ementa.split_inclusive(". ").map(str::trim).collect();
    let n = frases.iter().take_while(|f| !CORRIDO.is_match(f)).count();
    let m = frases[..n].join(" ");
    let m = ITEM.replace(&m, "$1").into_owned();
    if m.chars().count() < 12 {
        return frases[..frases.len().min(n + 1)].join(" ");
    }
    m
}

#[cfg(test)]
mod tests {
    use super::*;

    // Texto real dos PDFs (`pdftotext -layout`), sem o miolo do relatório e do voto, com os nomes das partes, dos
    // conselheiros, dos procuradores e do motorista, os números dos autos e o CPF trocados por fictícios.
    const COMUM: &str = include_str!("../tests/fixtures/ba-consef-0120-11-23.txt");
    const RETIFICACAO_A: &str = include_str!("../tests/fixtures/ba-consef-0037-11-24-a.txt");
    const DOIS_RECURSOS: &str = include_str!("../tests/fixtures/ba-consef-0266-11-21.txt");
    const RECONSIDERACAO: &str = include_str!("../tests/fixtures/ba-consef-0160-11-22.txt");
    const PREJUDICADO: &str = include_str!("../tests/fixtures/ba-consef-0123-11-21.txt");
    const COM_CPF: &str = include_str!("../tests/fixtures/ba-consef-0231-12-26.txt");
    // 18 linhas da listagem, de 2020 a 2024: Câmaras, Juntas e os arquivos da raiz.
    const LISTAGEM_CURTA: &str = include_str!("../tests/fixtures/ba-consef-listagem.txt");

    fn arquivo(caminho: &str) -> Arquivo {
        let pasta = caminho.rsplit('/').nth(1).unwrap();
        Arquivo {
            caminho: caminho.to_string(),
            gravado: "20230518120116".to_string(),
            dia: 0,
            ano_da_pasta: pasta[..4].parse().unwrap(),
            pasta_de_camara: pasta.contains("câmaras"),
        }
    }

    /// (cabeçalho, resumo, corpo) do documento de um PDF.
    fn doc(caminho: &str, texto: &str) -> (DocHeader, String, String) {
        let a = arquivo(caminho);
        let ac = ler(texto).unwrap();
        let (h, r, c) = documento(&Lido { arquivo: &a, ac });
        (h, r.unwrap(), c)
    }

    fn primeira(texto: &str) -> String {
        primeira_linha(&ler(texto).unwrap())
    }

    // ───────────── a listagem ─────────────

    #[test]
    fn a_listagem_traz_as_camaras_e_o_codigo_de_camara_na_pasta_das_juntas() {
        let v = selecionar(LISTAGEM_CURTA).unwrap();
        let nomes: Vec<&str> = v.iter().map(Arquivo::nome).collect();
        assert_eq!(
            nomes,
            [
                "A-0226-11.20-VD 14.09.pdf",
                "A-0226-11.20-VD.pdf",
                "A-0073-12.20-VD.pdf",
                "A-0081-11 21-VD.pdf",
                "A-0145-11.11-VD.pdf",
                "A-0219-11.22- A- VD.pdf",
                "A-0219-11.22-VD.pdf",
                "A-0120-11.23-VD.pdf",
                "A-0037-11.24-VD-A.pdf",
                "A-0037-11.24-VD.pdf",
            ]
        );
        assert!(!v[2].pasta_de_camara);
        assert_eq!((v[8].ano_da_pasta, v[8].pasta_de_camara), (2024, true));
        assert_eq!(v[8].gravado, "20240730164919");
        assert_eq!(v[8].dia, dia_de(2024, 7, 30));
    }

    #[test]
    fn a_listagem_fora_do_formato_e_erro() {
        assert!(selecionar("<html>Not Found</html>").is_err());
        assert!(selecionar("").is_err());
        let torta = LISTAGEM_CURTA.replace("\"18/05/2023 12:01:16\"", "\"5/18/2023 12:01:16 PM\"");
        let e = selecionar(&torta).unwrap_err().to_string();
        assert!(
            e.contains("fora do formato") && e.contains("A-0120-11.23"),
            "{e}"
        );
    }

    #[test]
    fn a_pasta_anterior_ao_corte_e_o_arquivo_que_nao_e_pdf_ficam_fora() {
        let l = "\"FullName\",\"LastWriteTime\"\r\n\
                 \"/CONSEF/2019 acórdãos câmaras/A-0400-11.19.pdf\",\"16/05/2022 19:00:29\"\r\n\
                 \"/CONSEF/2020 acórdãos câmaras/Thumbs.db\",\"16/05/2022 19:00:29\"\r\n\
                 \"/CONSEF/2026 acórdãos câmaras/A-0001-11.26-VD.PDF\",\"16/05/2026 19:00:29\"\r\n";
        let v = selecionar(l).unwrap();
        assert_eq!(v.len(), 1);
        assert_eq!(v[0].nome(), "A-0001-11.26-VD.PDF");
    }

    #[test]
    fn a_listagem_truncada_ou_sem_um_ano_para() {
        let de = |anos: &[u32], n: usize| -> Vec<Arquivo> {
            anos.iter()
                .cycle()
                .take(n)
                .map(|a| arquivo(&format!("/CONSEF/{a} acórdãos câmaras/A-0001-11.20.pdf")))
                .collect()
        };
        let todos = [2020, 2021, 2022, 2023, 2024, 2025];
        assert!(conferir(&de(&todos, MIN_ARQUIVOS), 2026).is_ok());
        assert!(conferir(&de(&todos, MIN_ARQUIVOS - 1), 2026).is_err());
        let sem = conferir(&de(&[2020, 2021, 2023, 2024, 2025], MIN_ARQUIVOS), 2026);
        assert!(sem.unwrap_err().to_string().contains("2022"));
        // A pasta das Juntas não vale pela das Câmaras.
        let mut v = de(&[2020, 2021, 2022, 2023, 2024], MIN_ARQUIVOS);
        v.push(arquivo("/CONSEF/2025 - acórdãos juntas/A-0001-11.25.pdf"));
        assert!(conferir(&v, 2026).is_err());
    }

    #[test]
    fn o_endereco_do_pdf_tem_o_caminho_codificado() {
        assert_eq!(
            arquivo("/CONSEF/2024 - acórdãos câmaras/A-0219-11.22- A- VD.pdf").url(),
            "https://mbusca.sefaz.ba.gov.br/CONSEF/2024%20-%20ac%C3%B3rd%C3%A3os%20c%C3%A2maras/A-0219-11.22-%20A-%20VD.pdf"
        );
    }

    #[test]
    fn a_chave_do_nome_do_arquivo() {
        let k = |n: &str| arquivo(&format!("/CONSEF/2021 acórdãos câmaras/{n}")).chave_do_nome();
        assert_eq!(k("A-0120-11.23-VD.pdf"), Some((120, 11, 2023)));
        assert_eq!(k("A-0081-11 21-VD.pdf"), Some((81, 11, 2021)));
        assert_eq!(k("A-0001-11 .20.pdf"), Some((1, 11, 2020)));
        assert_eq!(k("A-0239-12-26-VD.pdf"), Some((239, 12, 2026)));
        assert_eq!(k("A-0081-11.21A-VD.pdf"), Some((81, 11, 2021)));
        assert_eq!(k("ata da sessão.pdf"), None);
    }

    #[test]
    fn o_dia_contado_de_1970() {
        assert_eq!(dia_de(1970, 1, 1), 0);
        assert_eq!(dia_de(2024, 2, 29), 19_782);
        assert_eq!(dia_de(2024, 3, 1), 19_783);
        assert_eq!(ano_de(dia_de(2026, 12, 31)), 2026);
        assert_eq!(ano_de(dia_de(2027, 1, 1)), 2027);
    }

    // ───────────── a rodada ─────────────

    #[test]
    fn cinco_falhas_seguidas_param_e_as_isoladas_nao() {
        let v: Vec<Arquivo> = (0..12)
            .map(|i| arquivo(&format!("/CONSEF/2023 acórdãos câmaras/A-{i:04}-11.23.pdf")))
            .collect();
        let falha = |quais: &'static [usize]| {
            move |url: &str| {
                let i: usize = url.split("A-").nth(1).unwrap()[..4].parse().unwrap();
                if quais.contains(&i) {
                    bail!("HTTP 503")
                }
                Ok(COMUM.to_string())
            }
        };
        let l = ler_todos(&v, falha(&[1, 2, 3, 4, 6, 7, 8, 9])).unwrap();
        assert_eq!((l.lidos.len(), l.falhas.len()), (4, 8));
        assert!(l.falhas[0].1.contains("503"));
        let e = ler_todos(&v, falha(&[3, 4, 5, 6, 7])).unwrap_err();
        assert!(e.to_string().contains("em sequência"), "{e}");
    }

    #[test]
    fn mais_de_dois_por_cento_sem_as_marcas_para() {
        let v: Vec<Arquivo> = (0..100)
            .map(|i| arquivo(&format!("/CONSEF/2023 acórdãos câmaras/A-{i:04}-11.23.pdf")))
            .collect();
        let ruins = |n: usize| {
            move |url: &str| {
                let i: usize = url.split("A-").nth(1).unwrap()[..4].parse().unwrap();
                Ok(if i < n { "pauta" } else { COMUM }.to_string())
            }
        };
        let l = ler_todos(&v, ruins(2)).unwrap();
        assert_eq!((l.lidos.len(), l.fora.len()), (98, 2));
        assert!(l.fora[0].1.contains("sem o título"));
        let e = ler_todos(&v, ruins(3)).unwrap_err();
        assert!(e.to_string().contains("o formato mudou"), "{e}");
    }

    #[test]
    fn o_acordao_de_numero_anterior_ao_corte_e_contado_e_nao_entra() {
        let v = [arquivo("/CONSEF/2020 acórdãos câmaras/A-0120-11.19.pdf")];
        let l = ler_todos(&v, |_| Ok(COMUM.replace("0120-11/23", "0120-11/19"))).unwrap();
        assert_eq!((l.lidos.len(), l.antigos.len(), l.fora.len()), (0, 1, 0));
        assert!(l.antigos[0].0.contains("A-0120-11.19") && l.antigos[0].1.contains("0120-11/19"));
    }

    // ───────────── o PDF e o documento ─────────────

    #[test]
    fn o_acordao_comum() {
        let (h, resumo, corpo) = doc("/CONSEF/2023 acórdãos câmaras/A-0120-11.23-VD.pdf", COMUM);
        assert_eq!(h.titulo, "Acórdão CJF nº 0120-11/23");
        assert_eq!(
            h.ementa,
            "ICMS. CRÉDITO FISCAL. UTILIZAÇÃO INDEVIDA. a) CONVÊNIO ICMS 17/2013. INFRAÇÃO 01; b) OPERAÇÕES DE \
             TRANSPOSIÇÃO DE ESTOQUE. INFRAÇÃO 02; c) IMPOSTO SOBRE MEIOS DE REDE. INFRAÇÃO 03."
        );
        assert!(h.link.ends_with("/A-0120-11.23-VD.pdf"));
        assert_eq!(h.trilha, "");

        let ps: Vec<&str> = resumo.split("\n\n").collect();
        assert_eq!(ps.len(), 3);
        // "RECUROS" no cabeçalho é erro de digitação do CONSEF.
        assert_eq!(
            ps[0],
            "Resultado: cobrança mantida (auto de infração procedente). Recurso Voluntário contra o Acórdão 6ª JJF nº \
             0286-06/22-VD, julgado pela 1ª Câmara de Julgamento Fiscal em 28/04/2023. Votação: por unanimidade. \
             Publicação: 15/05/2023."
        );
        assert!(ps[1].starts_with("ICMS. CRÉDITO FISCAL.") && ps[1].ends_with("Decisão unânime."));
        assert!(ps[2].starts_with("ACORDAM os membros da 1ª Câmara"));
        assert!(ps[2].ends_with("e dos acréscimos legais."));

        assert!(corpo.starts_with(
            "PROCESSO: A. I. Nº 100001.0001/22-1\nRECORRENTE: o contribuinte\nRECORRIDA: a Fazenda Pública Estadual\nRECUROS: RECURSO VOLUNTÁRIO – Acórdão 6ª JJF nº 0286-06/22-VD\nORIGEM: DAT METRO / IFEP \
             SERVIÇOS\nPUBLICAÇÃO: INTERNET 15/05/2023\n1ª CÂMARA DE JULGAMENTO FISCAL\nACÓRDÃO CJF Nº 0120-11/23-VD\n\
             EMENTA: ICMS. CRÉDITO FISCAL."
        ));
        assert!(corpo.contains("\n\nRELATÓRIO\nCuidam os presentes autos"));
        // Sem o rodapé das páginas e sem as assinaturas.
        assert_eq!(corpo.matches("ACÓRDÃO CJF Nº").count(), 1);
        assert!(corpo.ends_with("Sala Virtual das Sessões do CONSEF, 28 de abril de 2023."));
    }

    #[test]
    fn a_retificacao_e_outro_documento_e_o_resumo_diz_de_qual() {
        let (h, resumo, corpo) = doc(
            "/CONSEF/2024 - acórdãos câmaras/A-0037-11.24-VD-A.pdf",
            RETIFICACAO_A,
        );
        assert_eq!(h.titulo, "Acórdão CJF nº 0037-11/24-A");
        assert!(
            resumo.starts_with(
                "Retificação do Acórdão CJF nº 0037-11/24. Resultado: cobrança mantida em parte (auto de infração \
                 procedente em parte). Representação da PGE/PROFIS contra o Acórdão 2ª CJF nº 0215-12/16, julgada pela \
                 1ª Câmara de Julgamento Fiscal em 13/07/2024."
            ),
            "{resumo}"
        );
        assert!(corpo.contains(
            "RETIFICAÇÃO DA RESOLUÇÃO Retificação do Acórdão nº 0037-11/24-VD, de 19 de fevereiro de 2024"
        ));
        // O parágrafo da retificação não entra no valor do último campo.
        assert!(corpo.contains("PUBLICAÇÃO: INTERNET 11.06.2024\nRETIFICAÇÃO"));
        // "RPAF-" no fim da linha e "BA/1999" na seguinte.
        assert!(resumo.contains("do RPAF-BA/1999, fundamenta"));
    }

    #[test]
    fn a_letra_sem_o_paragrafo_da_retificacao_nao_e_chamada_de_retificacao() {
        // O 0216-11/26-A é outro processo com o mesmo número.
        let t = COMUM.replace("0120-11/23-VD", "0216-11/26-A- VD");
        let ac = ler(&t).unwrap();
        assert_eq!(ac.chave.titulo(), "Acórdão CJF nº 0216-11/26-A");
        assert!(primeira_linha(&ac).starts_with("Resultado: "));
    }

    #[test]
    fn os_dois_recursos_os_votos_depois_da_resolucao_e_a_ementa_de_duas_paginas() {
        let (h, resumo, corpo) = doc(
            "/CONSEF/2021 acórdãos câmaras/A-0266-11.21-VD.pdf",
            DOIS_RECURSOS,
        );
        assert_eq!(h.titulo, "Acórdão CJF nº 0266-11/21");
        assert!(
            resumo.starts_with(
                "Resultado: cobrança mantida em parte (auto de infração procedente em parte). Recursos de Ofício e \
                 Voluntário contra o Acórdão 4ª JJF 0236-04/14, julgados pela 1ª Câmara de Julgamento Fiscal em \
                 13/09/2021. Votação: por unanimidade e por maioria, com voto de qualidade do presidente. Publicação: \
                 02/12/2021."
            ),
            "{resumo}"
        );
        // O timbre da 2ª página não entra na ementa, nem o rodapé da 1ª.
        assert!(
            resumo.contains("com a fiscalização estadual e SAÍDAS DE MERCADORIAS SEM OS DEVIDOS")
        );
        assert!(!corpo.contains("SECRETARIA DA FAZENDA"));
        // O valor do cabeçalho em duas linhas.
        assert!(corpo.contains("RECORRENTES: a Fazenda Pública Estadual e o contribuinte\n"));
        // Quem votou em quê vem depois da resolução e antes da data; as assinaturas, depois.
        assert!(corpo.contains(
            "VOTO DIVERGENTE (Infrações 6 e 7 – Recurso Voluntário) – Conselheiros(as): Ana"
        ));
        assert!(corpo.ends_with("Sala Virtual das Sessões do CONSEF, 13 de setembro de 2021."));
    }

    #[test]
    fn a_resolucao_e_a_ultima_e_nao_a_transcrita_no_relatorio() {
        let ac = ler(RECONSIDERACAO).unwrap();
        assert_eq!(RECONSIDERACAO.matches("RESOLUÇÃO").count(), 2);
        assert!(
            ac.resolucao
                .starts_with("ACORDAM os membros da 1ª Câmara de Julgamento Fiscal"),
            "{}",
            ac.resolucao
        );
        // O título vale, e não o rodapé, que diz 0160-12/22.
        assert_eq!(ac.chave.titulo(), "Acórdão CJF nº 0160-11/22");
        assert!(primeira_linha(&ac).contains(
            "Pedido de Reconsideração contra o Acórdão 1ª CJF nº 0275-11/21-VD, julgado pela 1ª Câmara"
        ));
    }

    #[test]
    fn sem_o_resultado_do_auto_a_linha_traz_as_palavras_da_resolucao() {
        assert!(primeira(PREJUDICADO).starts_with(
            "Decisão: por unanimidade, considerar PREJUDICADO o Recurso Voluntário interposto, para manter inalterado o \
             lançamento de ofício promovido por meio do Auto de Infração nº 100005.0005/18-5. Recurso Voluntário contra"
        ));
    }

    #[test]
    fn o_cpf_e_mascarado() {
        assert!(COM_CPF.contains("123.456.789-09"));
        let (_, resumo, corpo) = doc("/CONSEF/2026 acórdãos câmaras/A-0231-12.26-VD.pdf", COM_CPF);
        assert!(corpo.contains("CPF nº [CPF omitido]"));
        assert!(!corpo.contains("123.456.789") && !resumo.contains("123.456.789"));
        // O CNPJ e os números de nota não são CPF.
        let t = COM_CPF.replace(
            "123.456.789-09",
            "11.222.333/0001-81-65-005-000.000.004-100.000.004-7",
        );
        assert!(!linhas(&t).join("\n").contains("[CPF omitido]"));
    }

    #[test]
    fn as_outras_formas_do_cpf() {
        for (s, esperado) in [
            (
                "CPF nº123.456.789-09, residente",
                "CPF nº[CPF omitido], residente",
            ),
            (
                "CPF nº 123.456.789-\n   09, residente",
                "CPF nº [CPF omitido], residente",
            ),
            ("Sr. Fulano.123.456.789 - 09", "Sr. Fulano.[CPF omitido]"),
            // Com pontos e hífen é CPF mesmo com um dígito digitado errado.
            ("CPF nº 123.456.789-00,", "CPF nº [CPF omitido],"),
            ("CPF nº 123.456.789-\n   00,", "CPF nº [CPF omitido],"),
            // A razão social da firma individual.
            (
                "“FULANO DE TAL 12345678909 (CNPJ",
                "“FULANO DE TAL [CPF omitido] (CNPJ",
            ),
            // Não são CPF: o fim de um número de processo, os 11 dígitos sem os verificadores certos, a chave longa.
            (
                "AIRO 000.046.028.202.051.100-10/2021",
                "AIRO 000.046.028.202.051.100-10/2021",
            ),
            (
                "processos 12345678900, 12345678917 e 11111111111",
                "processos 12345678900, 12345678917 e 11111111111",
            ),
            ("chave 2912345678909", "chave 2912345678909"),
            // Os separadores trocados, que só valem com os verificadores certos.
            ("CPF 123456789-09,", "CPF [CPF omitido],"),
            ("CPF 123.456.789/09,", "CPF [CPF omitido],"),
            ("CPF 123.456.789.09,", "CPF [CPF omitido],"),
            ("CPF 123.456.789 09,", "CPF [CPF omitido],"),
            ("CPF 123.456.789–09,", "CPF [CPF omitido],"),
            ("CPF 123.456.789-09e outro", "CPF [CPF omitido]e outro"),
            ("CPF 123.456.789\n   -09,", "CPF [CPF omitido],"),
            (
                "notas 123456789-00 e 123456789/17",
                "notas 123456789-00 e 123456789/17",
            ),
            // Depois do rótulo, com um dígito a menos; o CNPJ no lugar do CPF fica.
            ("CPF 12.345.678-90.", "CPF [CPF omitido]."),
            ("CPF: 1234567890, que", "CPF: [CPF omitido], que"),
            ("CPF: 11.222.333/0001-81", "CPF: 11.222.333/0001-81"),
            ("o item 12.345.678-90", "o item 12.345.678-90"),
            ("chave 123456789-0912", "chave 123456789-0912"),
            ("CNPJ 11.222.333/0001-81", "CNPJ 11.222.333/0001-81"),
            ("IE 123456789.09", "IE 123456789.09"),
            ("processo 6.123.456.789/09", "processo 6.123.456.789/09"),
        ] {
            assert_eq!(sem_cpf(s), esperado);
        }
    }

    #[test]
    fn o_comentario_do_word_na_margem_sai() {
        let t = COMUM
            .replace(
                "S/A., devendo ser",
                "S/A., devendo ser              Comentado [VC2]: Nome da empresa diverge.",
            )
            .replace(
                "OPERADORA EXEMPLO S/A.\n",
                "OPERADORA EXEMPLO S/A.          Comentado [VC1]: Verificar.\n",
            );
        assert_eq!(t.matches("Comentado").count(), 2);
        assert_eq!(ler(&t).unwrap(), ler(COMUM).unwrap());
    }

    #[test]
    fn o_comentario_do_word_que_continua_nas_linhas_seguintes_sai_inteiro() {
        // O 0005-11/21 tem a 2ª linha do comentário sozinha; aqui ela vem também ao lado do texto.
        let ls = linhas(
            "Março e Julho de 2016.     Comentado [VC1]: Use iniciais minúsculas para\n\
             \u{20}                          os nomes dos\n\
             Recurso e julgar o Auto    meses.\n\
             A tributação pelo ICMS é definida.\n\
             Item da tabela             100,00",
        );
        assert_eq!(
            ls,
            [
                "Março e Julho de 2016.",
                "Recurso e julgar o Auto",
                "A tributação pelo ICMS é definida.",
                "Item da tabela 100,00"
            ]
        );
    }

    #[test]
    fn a_virada_de_pagina_nao_deixa_linha_vazia_no_meio_da_frase() {
        let ls = linhas(
            "Uma frase que\n\n\nACÓRDÃO CJF Nº 0120-11/23-VD   1\n\n\u{c}ESTADO DA BAHIA\n\ncontinua.\n\nOutra.",
        );
        assert_eq!(ls, ["Uma frase que", "continua.", "", "Outra."]);
    }

    #[test]
    fn a_citacao_de_outro_acordao_no_fim_da_pagina_nao_e_rodape() {
        let ls = linhas(
            "no julgado:\nAcórdão CJF n.º 0301-11/16:\n\n\nACÓRDÃO CJF Nº 0120-11/23-VD    7\n\n\u{c}ESTADO DA \
             BAHIA\n\n“EMENTA: ICMS.”",
        );
        assert_eq!(
            ls,
            [
                "no julgado:",
                "Acórdão CJF n.º 0301-11/16:",
                "“EMENTA: ICMS.”"
            ]
        );
    }

    #[test]
    fn o_pdf_sem_as_marcas_do_acordao_e_erro_com_o_motivo() {
        let erro = |t: &str| ler(t).unwrap_err().to_string();
        assert!(erro(" \n\u{c}\n").contains("PDF sem texto"));
        // A minuta sem número (o "A-0124-11.23-VD.pdf") e o pedaço solto.
        let minuta = COMUM.replace("ACÓRDÃO CJF Nº 0120-11/23-VD", "ACÓRDÃO CJF Nº");
        assert!(erro(&minuta).contains("sem o título"));
        let cortado = &COMUM[..COMUM.find("RESOLUÇÃO").unwrap()];
        assert!(erro(cortado).contains("sem a RESOLUÇÃO"));
        assert!(erro(&COMUM.replace("RELATÓRIO", "")).contains("sem o RELATÓRIO"));
        assert!(erro(&COMUM.replace("EMENTA:", "ASSUNTO:")).contains("não a ementa"));
        assert!(erro(&COMUM.replace("0120-11/23", "0120-01/23")).contains("câmara desconhecida"));
        assert!(erro(&format!("Sumário\n{COMUM}")).contains("linha antes do cabeçalho"));
    }

    #[test]
    fn as_formas_do_titulo() {
        let t = |s: &str| {
            let c = TITULO.captures(s)?;
            chave(&c).ok().map(|k| k.numero_como_publicado())
        };
        for (s, esperado) in [
            ("ACÓRDÃO CJF Nº 0120-11/23-VD", "0120-11/23"),
            ("ACÓRDÃO CJF Nº 0001-11/20", "0001-11/20"),
            ("ACORDÃO CJF N° 0342-11/20-VD", "0342-11/20"),
            ("ACÓRDAÕ CJF Nº 0110-11/20-VD", "0110-11/20"),
            ("ACÓRDÃO CJF Nº 0037-11/24-VD-A", "0037-11/24-A"),
            ("ACÓRDÃO CJF Nº 0081-11/21A-VD", "0081-11/21-A"),
            ("ACÓRDÃO CJF Nº 0289-11/22- A- VD", "0289-11/22-A"),
            ("ACÓRDÃO CJF Nº 0015-12/20-A", "0015-12/20-A"),
        ] {
            assert_eq!(t(s).as_deref(), Some(esperado), "{s}");
        }
        assert_eq!(t("ACÓRDÃO CJF Nº"), None);
        assert_eq!(t("Acórdão JJF nº 0002-05/17"), None);
    }

    #[test]
    fn os_erros_de_digitacao_dos_rotulos() {
        for rotulo in ["RECURSO", "RECUROS", "RECURSOS1"] {
            let t = COMUM.replace("RECUROS   ", &format!("{rotulo}   "));
            assert!(
                primeira(&t).contains("Recurso Voluntário contra o Acórdão 6ª JJF"),
                "{rotulo}"
            );
        }
        let ac = ler(&COMUM.replace("RECORRENTE  ", "RECORRRENTE ")).unwrap();
        assert_eq!(ac.campo("PROC"), "A. I. Nº 100001.0001/22-1");
        assert_eq!(ac.campos.len(), 6);
    }

    #[test]
    fn a_linha_errada_acima_do_cabecalho() {
        // O timbre se repete no alto das três páginas: errado, também não pode ficar no corpo.
        let certo = ler(DOIS_RECURSOS).unwrap();
        for (de, para) in [
            ("ESTADO DA BAHIA\n", "ESTADO DA BAIA\n"),
            ("ESTADO DA BAHIA\n", "ESTADO DA BAHIA0999-11/20-VD\n"),
            ("SECRETARIA DA FAZENDA\n", "SECRTARIA DA FAZENDA\n"),
            ("SECRETARIA DA FAZENDA\n", "SECREATARIA DA FAZEBDA\n"),
            (
                "SECRETARIA DA FAZENDA\n",
                "SECRETARIA DA FAZENDA ESTADUAL\n",
            ),
            ("DE FAZENDA ESTADUAL (", "DE FZENDA ESTADUAL ("),
            ("DE FAZENDA ESTADUAL (", "D EFAZENDA ESTADUAL ("),
            ("DE FAZENDA ESTADUAL (", "DE FAZENDA PÚBLICA ("),
            (
                "CONSELHO DE FAZENDA ESTADUAL (",
                "CONSLHO DA FAZENDA ESTADUA (",
            ),
        ] {
            assert_eq!(DOIS_RECURSOS.matches(de).count(), 3, "{de}");
            let ac = ler(&DOIS_RECURSOS.replace(de, para));
            assert_eq!(ac.unwrap(), certo, "{para}");
        }

        let certo = ler(COMUM).unwrap();
        for sinal in ["=", "\u{f020}"] {
            assert_eq!(ler(&format!("{sinal}\n{COMUM}")).unwrap(), certo);
        }
        for processo in ["tPROCESSO -", "CRPROCESSO -", "\\PROCESSO -", "PROCESSO "] {
            let t = COMUM.replacen("PROCESSO           -", processo, 1);
            assert_eq!(ler(&t).unwrap(), certo, "{processo}");
        }
        // A publicação de outro acórdão no meio do "PROCESSO": a data que vale é a do cabeçalho.
        let ac = ler(&format!(
            "P PUBLICAÇÃO - INTERNET 01/02/2023\n{}",
            &COMUM[1..]
        ))
        .unwrap();
        assert_eq!(
            ac.campos[0],
            ("ROCESSO".into(), "A. I. Nº 100001.0001/22-1".into())
        );
        assert_eq!(ac.campos[1..], certo.campos[1..]);
        assert_eq!(ac.campo("PUBLIC"), "INTERNET 15/05/2023");
    }

    #[test]
    fn o_rotulo_errado_da_ementa() {
        let certo = ler(COMUM).unwrap();
        for rotulo in ["EMETA:", "EENTA:", "MENTA:", "ACÓRDÃO:"] {
            let ac = ler(&COMUM.replacen("EMENTA:", rotulo, 1));
            assert_eq!(ac.unwrap(), certo, "{rotulo}");
        }
    }

    #[test]
    fn o_texto_longo_depois_da_data_fica_no_corpo() {
        let voto = "Discordo do relator quanto à infração 2. ".repeat(40);
        let t = COMUM.replace("MÁRIO EXEMPLO LIMA - REPR. DA PGE/PROFIS", &voto);
        let ac = ler(&t).unwrap();
        assert!(ac.texto.join("\n").contains("Discordo do relator"));
        assert_eq!(ac.sessao.as_deref(), Some("28/04/2023"));
    }

    // ───────────── o resultado ─────────────

    #[test]
    fn o_resultado_e_o_do_lancamento_e_nunca_o_do_recurso() {
        for (resolucao, esperado) in [
            (
                "NÃO PROVER o Recurso de Ofício e manter a Decisão recorrida que julgou IMPROCEDENTE o Auto de Infração nº 1",
                Some("cobrança cancelada (auto de infração improcedente)"),
            ),
            (
                "PROVER o Recurso de Ofício, modificar a Decisão recorrida e julgar PROCEDENTE o Auto de Infração nº 1",
                Some("cobrança mantida (auto de infração procedente)"),
            ),
            (
                "modificar a Decisão recorrida que julgou IMPROCEDENTE o Auto de Infração para julgar PROCEDENTE EM PARTE o \
                 Auto de Infração nº 1",
                Some("cobrança mantida em parte (auto de infração procedente em parte)"),
            ),
            (
                "julgar PARCIALMENTE PROCEDENTE a Notificação Fiscal nº 1",
                Some("cobrança mantida em parte (notificação fiscal procedente em parte)"),
            ),
            (
                "manter a Decisão recorrida que julgou NULA a Notificação Fiscal nº 1",
                Some("cobrança anulada (notificação fiscal nula)"),
            ),
            (
                "NÃO PROVER o Recurso Voluntário e, reconhecer, DE OFÍCIO, a NULIDADE do Auto de Infração nº 1",
                Some("cobrança anulada (auto de infração nulo)"),
            ),
            // A resolução só diz que modifica a decisão "que julgou": o dito pode ser o da Junta ou o da Câmara.
            (
                "PROVER o Recurso Voluntário apresentado para modificar a Decisão recorrida, que julgou PROCEDENTE o Auto de \
                 Infração nº 1",
                None,
            ),
            (
                "PROVER PARCIALMENTE o Recurso Voluntário para reformar em parte a Decisão recorrida que julgou PROCEDENTE \
                 EM PARTE o Auto de Infração nº 1",
                None,
            ),
            // A nulidade é a da decisão da Junta, e não a da cobrança.
            (
                "PROVER o Recurso Voluntário e julgar NULA a Decisão recorrida, devolvendo os autos à Junta",
                None,
            ),
            (
                "ACOLHER a Representação proposta para ANULAR todos os atos após intimação do Auto de Infração nº 1",
                None,
            ),
            (
                "considerar PREJUDICADO o Recurso Voluntário referente ao Auto de Infração nº 1",
                None,
            ),
        ] {
            assert_eq!(resultado(resolucao, "").as_deref(), esperado, "{resolucao}");
        }
    }

    #[test]
    fn a_resolucao_que_so_modifica_a_decisao_que_julgou_deixa_o_resultado_para_a_ementa() {
        // No 0045-11/24 a Junta julgou PROCEDENTE, e o "que julgou PROCEDENTE EM PARTE" já é o da Câmara.
        let resolucao = "PROVER o Recurso Voluntário apresentado para modificar a Decisão recorrida, que julgou PROCEDENTE \
                         o Auto de Infração nº 1";
        for (ementa, esperado) in [
            (
                "Modificada a Decisão recorrida. Recurso PROVIDO. Auto de Infração Procedente em Parte. Decisão unânime.",
                Some("cobrança mantida em parte (auto de infração procedente em parte)"),
            ),
            (
                "Recurso PROVIDO. Notificação Fiscal IMPROCEDENTE.",
                Some("cobrança cancelada (notificação fiscal improcedente)"),
            ),
            ("Modificada a Decisão recorrida. Recurso PROVIDO.", None),
        ] {
            assert_eq!(
                resultado(resolucao, ementa).as_deref(),
                esperado,
                "{ementa}"
            );
        }
        // A resolução que diz o resultado não consulta a ementa.
        assert_eq!(
            resultado(
                "manter a Decisão recorrida que julgou PROCEDENTE o Auto de Infração nº 1",
                "Auto de Infração NULO."
            )
            .as_deref(),
            Some("cobrança mantida (auto de infração procedente)")
        );
    }

    #[test]
    fn a_votacao() {
        for (resolucao, esperado) in [
            ("por unanimidade, NÃO PROVER", "por unanimidade"),
            ("em decisão não unânime, NÃO PROVER", "não unânime"),
            (
                "por maioria, com voto de qualidade do presidente, PROVER",
                "por maioria, com voto de qualidade do presidente",
            ),
            (
                "com o voto de desempate do presidente, PROVER",
                "com voto de qualidade do presidente",
            ),
            ("NÃO PROVER", ""),
        ] {
            assert_eq!(votacao(resolucao), esperado, "{resolucao}");
        }
    }

    #[test]
    fn as_datas() {
        for (s, esperado) in [
            (
                "Sala Virtual das Sessões do CONSEF, 28 de abril de 2023.",
                Some("28/04/2023"),
            ),
            (
                "Sala Virtual das Sessões do CONSEF, 15 agosto de 2025.",
                Some("15/08/2025"),
            ),
            (
                "Sala das Sessões do CONSEF, 1º de março de 2020.",
                Some("01/03/2020"),
            ),
            ("INTERNET: 04.11.2020", Some("04/11/2020")),
            ("INTERNET: 1º/12/2021", Some("01/12/2021")),
            ("INTERNET 17/03/22", Some("17/03/2022")),
            ("INTERNET 16/08/21023", None),
            ("INTERNET 31/13/2022", None),
            ("INTERNET", None),
        ] {
            assert_eq!(data(s).as_deref(), esperado, "{s}");
        }
    }

    #[test]
    fn a_manchete() {
        for (ementa, esperado) in [
            (
                "ICMS. NULIDADE DO LANÇAMENTO. a) MULTA. A Junta decidiu bem.",
                "ICMS. NULIDADE DO LANÇAMENTO. a) MULTA.",
            ),
            // O item sem o tema dele não fica pendurado.
            (
                "ICMS. CRÉDITO INDEVIDO. 1. USO E CONSUMO. 2. Infração mantida.",
                "ICMS. CRÉDITO INDEVIDO. 1. USO E CONSUMO.",
            ),
            // Só o tributo não diz o assunto.
            (
                "ICMS. Falta de recolhimento do imposto. Infração mantida.",
                "ICMS. Falta de recolhimento do imposto.",
            ),
            (
                "Representação acolhida. Auto nulo.",
                "Representação acolhida.",
            ),
            // A frase corrida que começa por uma abreviatura.
            (
                "ICMS. ISENÇÃO DO IMPOSTO. O art. 264 do Decreto assegura.",
                "ICMS. ISENÇÃO DO IMPOSTO.",
            ),
        ] {
            assert_eq!(manchete(ementa), esperado);
        }
    }

    // ───────────── dois PDFs com o mesmo título ─────────────

    fn lido<'a>(a: &'a Arquivo, texto: &str) -> Lido<'a> {
        Lido {
            arquivo: a,
            ac: ler(texto).unwrap(),
        }
    }

    #[test]
    fn o_mesmo_acordao_em_dois_arquivos_vira_um_e_o_texto_diferente_mais_novo_vence() {
        let a = arquivo("/CONSEF/2023 acórdãos câmaras/A-0120-11.23-VD.pdf");
        let mut b = arquivo("/CONSEF/2023 acórdãos câmaras/A-0120-11.23-VD 14.09.pdf");
        let (v, avisos) = unicos(vec![lido(&a, COMUM), lido(&b, COMUM)], &HashSet::new());
        assert_eq!((v.len(), avisos.len()), (1, 0));

        b.gravado = "20230914000000".to_string();
        let corrigido = COMUM.replace("R$704.242,57, acrescido", "R$700.000,00, acrescido");
        for ordem in [false, true] {
            let mut ls = vec![lido(&a, COMUM), lido(&b, &corrigido)];
            if ordem {
                ls.reverse();
            }
            let (v, avisos) = unicos(ls, &HashSet::new());
            assert_eq!(v.len(), 1);
            assert!(v[0].ac.resolucao.contains("R$700.000,00"));
            assert_eq!(avisos.len(), 1);
            assert!(avisos[0].contains("dois textos"), "{avisos:?}");
        }
    }

    #[test]
    fn na_mesma_data_fica_o_da_pasta_das_camaras() {
        let a = arquivo("/CONSEF/2023 acórdãos juntas/A-0120-11.23-VD.pdf");
        let b = arquivo("/CONSEF/2023 acórdãos câmaras/A-0120-11.23-VD.pdf");
        for ls in [
            vec![lido(&a, COMUM), lido(&b, COMUM)],
            vec![lido(&b, COMUM), lido(&a, COMUM)],
        ] {
            let (v, _) = unicos(ls, &HashSet::new());
            assert_eq!(v.len(), 1);
            assert!(v[0].arquivo.pasta_de_camara);
        }
    }

    #[test]
    fn o_original_e_a_retificacao_ficam_os_dois() {
        let a = arquivo("/CONSEF/2024 - acórdãos câmaras/A-0037-11.24-VD.pdf");
        let b = arquivo("/CONSEF/2024 - acórdãos câmaras/A-0037-11.24-VD-A.pdf");
        let original = RETIFICACAO_A.replace("0037-11/24-VD-A", "0037-11/24-VD");
        let (v, avisos) = unicos(
            vec![lido(&b, RETIFICACAO_A), lido(&a, &original)],
            &HashSet::new(),
        );
        let titulos: Vec<String> = v.iter().map(|l| l.ac.chave.titulo()).collect();
        assert_eq!(
            titulos,
            ["Acórdão CJF nº 0037-11/24", "Acórdão CJF nº 0037-11/24-A"]
        );
        assert!(avisos.is_empty(), "{avisos:?}");
    }

    #[test]
    fn o_titulo_de_outro_acordao_da_lugar_ao_numero_do_nome() {
        let a = arquivo("/CONSEF/2023 acórdãos câmaras/A-0120-11.23-VD.pdf");
        let b = arquivo("/CONSEF/2023 acórdãos câmaras/A-0121-11.23-VD.pdf");
        let outro = COMUM.replace("Cuidam os presentes autos", "Trata-se de outro caso");
        let (v, avisos) = unicos(vec![lido(&a, COMUM), lido(&b, &outro)], &HashSet::new());
        let titulos: Vec<String> = v.iter().map(|l| l.ac.chave.titulo()).collect();
        assert_eq!(
            titulos,
            ["Acórdão CJF nº 0120-11/23", "Acórdão CJF nº 0121-11/23"]
        );
        assert!(v[1].ac.texto.join(" ").contains("outro caso"));
        assert!(
            avisos.len() == 1 && avisos[0].contains("é de outro acórdão"),
            "{avisos:?}"
        );
        // O .md do 0120 pode ter sido gravado com este texto, numa rodada em que o verdadeiro ainda não existia.
        assert!(
            avisos[0].contains("se o .md do 0120-11/23 já estava na árvore"),
            "{avisos:?}"
        );
        let mut copia = b.clone();
        copia.gravado = "20991231000000".to_string();
        // A cópia com o nome errado continua cópia quando o acórdão também foi republicado com outro texto.
        // E, gravada por último, não toma o lugar da republicação.
        let mut r = arquivo("/CONSEF/2023 acórdãos câmaras/A-0120-11.23-VD 2.pdf");
        r.gravado = "20990101000000".to_string();
        let (v, _) = unicos(
            vec![lido(&a, COMUM), lido(&r, &outro), lido(&copia, COMUM)],
            &HashSet::new(),
        );
        assert_eq!((v.len(), v[0].arquivo), (1, &r));
        // O mesmo texto com o nome errado é cópia, e não outro acórdão, e fica o PDF com o nome certo.
        let (v, avisos) = unicos(vec![lido(&a, COMUM), lido(&copia, COMUM)], &HashSet::new());
        assert_eq!((v.len(), v[0].arquivo), (1, &a));
        assert!(
            avisos.len() == 1 && avisos[0].contains("este é uma cópia"),
            "{avisos:?}"
        );
        // O número do nome já é de outro PDF: não se inventa um terceiro.
        let c = arquivo("/CONSEF/2023 acórdãos câmaras/A-0121-11.23-VD 2.pdf");
        let dono = COMUM.replace("0120-11/23", "0121-11/23");
        let (v, _) = unicos(
            vec![lido(&a, COMUM), lido(&b, &outro), lido(&c, &dono)],
            &HashSet::new(),
        );
        assert_eq!(v.len(), 2);
        assert_eq!(v[1].arquivo, &c);
    }

    #[test]
    fn o_titulo_com_o_ano_errado_nao_toma_o_lugar_do_acordao_daquele_ano() {
        // Os dois com o título e o rodapé 0120-11/23; o segundo é o de 2024.
        let a = arquivo("/CONSEF/2023 acórdãos câmaras/A-0120-11.23-VD.pdf");
        let mut b = arquivo("/CONSEF/2024 - acórdãos câmaras/A-0120-11.24-VD.pdf");
        b.gravado = "20240518120116".to_string();
        let outro = COMUM.replace("Cuidam os presentes autos", "Trata-se de outro caso");
        let (v, avisos) = unicos(vec![lido(&a, COMUM), lido(&b, &outro)], &HashSet::new());
        let titulos: Vec<String> = v.iter().map(|l| l.ac.chave.titulo()).collect();
        assert_eq!(
            titulos,
            ["Acórdão CJF nº 0120-11/23", "Acórdão CJF nº 0120-11/24"]
        );
        assert_eq!(avisos.len(), 1);
        // Sozinho, fica com o do título, mas com aviso.
        let (v, avisos) = unicos(vec![lido(&b, &outro)], &HashSet::new());
        assert_eq!((v.len(), avisos.len()), (1, 1));
    }

    #[test]
    fn o_titulo_de_um_pdf_que_nao_baixou_espera_a_proxima_rodada() {
        let b = arquivo("/CONSEF/2023 acórdãos câmaras/A-0121-11.23-VD.pdf");
        let c = arquivo("/CONSEF/2023 acórdãos câmaras/A-0122-11.23-VD.pdf");
        let d = arquivo("/CONSEF/2023 acórdãos câmaras/A-0123-11.23-VD.pdf");
        let certo = COMUM.replace("0120-11/23", "0122-11/23");
        let (v, avisos) = unicos(
            vec![lido(&b, COMUM), lido(&d, COMUM), lido(&c, &certo)],
            &HashSet::from([(120, 11, 2023)]),
        );
        assert_eq!(v.len(), 1);
        assert_eq!(v[0].ac.chave.titulo(), "Acórdão CJF nº 0122-11/23");
        assert!(
            avisos.len() == 2 && avisos[0].contains("próxima rodada"),
            "{avisos:?}"
        );
        // O PDF de outro número que não baixou não segura ninguém.
        let (v, _) = unicos(vec![lido(&b, COMUM)], &HashSet::from([(999, 11, 2023)]));
        assert_eq!(v.len(), 1);
    }

    #[test]
    fn o_rodape_e_o_nome_do_arquivo_juntos_corrigem_o_titulo() {
        // O 0094-11/24 saiu com o título "0940-11/24" e o rodapé certo.
        let titulo_errado = COMUM.replacen("0120-11/23-VD", "1200-12/19-VD", 1);
        let certo = arquivo("/CONSEF/2023 acórdãos câmaras/A-0120-11.23-VD.pdf");
        let v = [certo.clone()];
        let l = ler_todos(&v, |_| Ok(titulo_errado.clone())).unwrap();
        assert!(l.antigos.is_empty());
        assert_eq!(l.lidos[0].ac.chave.titulo(), "Acórdão CJF nº 0120-11/23");
        assert!(
            l.avisos.len() == 1 && l.avisos[0].contains("fica o deles"),
            "{:?}",
            l.avisos
        );

        // Só o nome, ou só o rodapé, não corrige.
        let mut ac = ler(&titulo_errado).unwrap();
        let outro = arquivo("/CONSEF/2023 acórdãos câmaras/A-0121-11.23-VD.pdf");
        assert_eq!(corrigir_titulo(&outro, &mut ac), None);
        assert_eq!(ac.chave.titulo(), "Acórdão CJF nº 1200-12/19");
        let mut ac = ler(RECONSIDERACAO).unwrap();
        assert_eq!(ac.rodape, Some((160, 12, 2022)));
        let nome = arquivo("/CONSEF/2022 acórdãos câmaras/A-0160-11.22-VD.pdf");
        assert_eq!(corrigir_titulo(&nome, &mut ac), None);
        assert_eq!(ac.chave.titulo(), "Acórdão CJF nº 0160-11/22");

        // A letra do título fica.
        let mut ac = ler(&RETIFICACAO_A.replacen("0037-11/24-VD-A", "0307-11/24-VD-A", 1)).unwrap();
        let nome = arquivo("/CONSEF/2024 - acórdãos câmaras/A-0037-11.24-VD-A.pdf");
        assert!(corrigir_titulo(&nome, &mut ac).is_some());
        assert_eq!(ac.chave.titulo(), "Acórdão CJF nº 0037-11/24-A");
    }

    #[test]
    fn o_titulo_vale_quando_so_o_nome_do_arquivo_diverge() {
        // O "A-0145-11.11-VD.pdf" na pasta de 2022: o ano do nome é outro, e o título está certo.
        let a = arquivo("/CONSEF/2023 acórdãos câmaras/A-0120-11.11-VD.pdf");
        let (v, avisos) = unicos(vec![lido(&a, COMUM)], &HashSet::new());
        assert_eq!(v[0].ac.chave.titulo(), "Acórdão CJF nº 0120-11/23");
        assert!(avisos.is_empty(), "{avisos:?}");
        // Outro número no nome, sem outro acórdão com o número do título: fica o do título, com aviso.
        let a = arquivo("/CONSEF/2023 acórdãos câmaras/A-0999-11.23-VD.pdf");
        let (v, avisos) = unicos(vec![lido(&a, COMUM)], &HashSet::new());
        assert_eq!(v[0].ac.chave.titulo(), "Acórdão CJF nº 0120-11/23");
        assert!(
            avisos.len() == 1 && avisos[0].contains("fica o do título"),
            "{avisos:?}"
        );
    }

    // ───────────── os nomes (todos fictícios) ─────────────

    /// As linhas do cabeçalho do documento, com `linhas` no lugar da do recorrente.
    fn cabecalho(linhas: &str) -> Vec<String> {
        let t = COMUM.replace("RECORRENTE         - OPERADORA EXEMPLO S/A.", linhas);
        assert_ne!(t, COMUM);
        let (_, _, corpo) = doc("/CONSEF/2023 acórdãos câmaras/A-0120-11.23-VD.pdf", &t);
        let fim = corpo.find("\nORIGEM").unwrap();
        corpo[..fim].split('\n').map(str::to_string).collect()
    }

    /// O `texto` de um acórdão em que o recorrente é `parte`, sem os nomes.
    fn sem(parte: &str, texto: &str) -> String {
        let mut ac = ler(COMUM).unwrap();
        ac.campos = vec![("RECORRENTE".to_string(), parte.to_string())];
        ac.texto = vec![texto.to_string(), "RESOLUÇÃO".to_string()];
        let limpo = sem_nomes(&ac).texto.join("\n");
        limpo.strip_suffix("\nRESOLUÇÃO").unwrap().to_string()
    }

    #[test]
    fn a_linha_da_parte_diz_o_papel() {
        const O_CONTRIBUINTE: &str = "o contribuinte";
        const OS_DOIS: &str = "a Fazenda Pública Estadual e o contribuinte";
        for (linha, papel) in [
            ("FICTÍCIA COMÉRCIO DE EXEMPLOS LTDA.", O_CONTRIBUINTE),
            ("FULANO DE TAL EXEMPLO", O_CONTRIBUINTE),
            ("FULANO DE TAL EXEMPLO EIRELI – ME", O_CONTRIBUINTE),
            ("FICTÍCIA S/A. (EXEMPLO DO NORTE)", O_CONTRIBUINTE),
            (
                "FICTÍCIA COMÉRCIO DE\n                     EXEMPLOS LTDA.",
                O_CONTRIBUINTE,
            ),
            ("FAZENDA PÚBLICA ESTADUAL", FAZENDA),
            ("A FAZENDA PÚBLICA ESTADUAL", FAZENDA),
            ("FAZ. PÚB. ESTADUAL", FAZENDA),
            ("FZENDA PÚBLICA ESTDAUAL", FAZENDA),
            ("FAZENDA P´PUBLICA ETSADUAL", FAZENDA),
            ("FAZENDA P-ÚBLICA EDSTADUAL", FAZENDA),
            ("FAZENDA PÍBLICA STADUAL", FAZENDA),
            ("FAZENDA PÚBLICA DO ESTADO DA BAHIA.", FAZENDA),
            ("FAZENDA ESTADUAL", FAZENDA),
            ("FAZENDA PÚB.LICA ESTADUAL e FICTÍCIA LTDA.", OS_DOIS),
            ("FICTÍCIA PUBLICIDADE LTDA.", O_CONTRIBUINTE),
            ("FAZENDA EXEMPLO S/A.", O_CONTRIBUINTE),
            ("FAZENDA PÚBLICA ESTADUAL e FICTÍCIA LTDA.", OS_DOIS),
            ("FULANO DE TAL e FAZENDA PÚBLICA ESTADUAL", OS_DOIS),
        ] {
            // Com o rótulo certo e com os erros de digitação do CONSEF.
            for rotulo in ["RECORRENTE", "RECORRRENTE", "RECORRIDOS", "ECORRENTE"] {
                let c = cabecalho(&format!("{rotulo}         - {linha}"));
                assert_eq!(c[1], format!("{rotulo}: {papel}"), "{linha}");
                assert_eq!(c.len(), 4, "{c:?}");
            }
        }
    }

    #[test]
    fn o_valor_de_um_campo_na_linha_de_outro() {
        // A parte no lugar do processo, e o processo no da parte.
        let ac = |linhas: &str| cabecalho(linhas)[1..].to_vec();
        assert_eq!(
            ac("PROCESSO - FULANO DE TAL LTDA.")[0],
            "PROCESSO: o contribuinte"
        );
        assert_eq!(
            ac("RECORRENTE - A. I. Nº 100001.0001/22-1")[0],
            "RECORRENTE: A. I. Nº 100001.0001/22-1"
        );
        assert_eq!(ac("RECORRENTE - PGE/PROFIS")[0], "RECORRENTE: PGE/PROFIS");
        // O recurso da Fazenda não é uma parte.
        assert_eq!(
            ac("RECURSO - FAZENDA PÚBLICA ESTADUAL")[0],
            "RECURSO: FAZENDA PÚBLICA ESTADUAL"
        );
        assert_eq!(
            ac("RECURSO - RECURSO VOLUNTÁRIO")[0],
            "RECURSO: RECURSO VOLUNTÁRIO"
        );
        // O processo, a origem e a publicação ficam.
        let c = cabecalho("RECORRENTE - FULANO DE TAL");
        assert_eq!(c[0], "PROCESSO: A. I. Nº 100001.0001/22-1");
        assert_eq!(c[2], "RECORRIDA: a Fazenda Pública Estadual");
        assert!(c[3].ends_with("RECURSO VOLUNTÁRIO – Acórdão 6ª JJF nº 0286-06/22-VD"));
    }

    #[test]
    fn a_resolucao_diz_o_papel_no_lugar_do_nome() {
        for (antes, depois) in [
            (
                "nº 1, lavrado contra FICTÍCIA DE EXEMPLOS LTDA., devendo ser intimado",
                "nº 1, lavrado contra o contribuinte, devendo ser intimado",
            ),
            (
                "nº 1, lavrado contra FULANO DE TAL.",
                "nº 1, lavrado contra o contribuinte.",
            ),
            (
                "nº 1, lavrado contra a empresa FICTÍCIA LTDA. no valor de R$ 1,00",
                "nº 1, lavrado contra o contribuinte no valor de R$ 1,00",
            ),
            (
                "nº 1, lavrado contra FULANO DE TAL (FICTÍCIA) – ME, devendo",
                "nº 1, lavrado contra o contribuinte, devendo",
            ),
            (
                "nº 1, lavrado contra FICTÍCIA LTDA. (Exemplo do Norte), devendo",
                "nº 1, lavrado contra o contribuinte, devendo",
            ),
            (
                "notificação nº 1, lavrada contra FULANO DE TAL & CIA. LTDA., devendo",
                "notificação nº 1, lavrada contra o contribuinte, devendo",
            ),
            (
                "nº 1, lavrado contra FICTÍCIA S/A.\nVOTO VENCEDOR – Conselheiros: Beltrano Exemplo",
                "nº 1, lavrado contra o contribuinte.\nVOTO VENCEDOR – Conselheiros: Beltrano Exemplo",
            ),
            (
                "nº 1, lavrado contra o contribuinte em 01/02/2023",
                "nº 1, lavrado contra o contribuinte em 01/02/2023",
            ),
        ] {
            assert_eq!(lavrado_contra(antes), depois);
        }
        // No corpo e no resumo, e só na resolução: o relatório pode falar de outro auto.
        let t = COMUM.replace(
            "Assim, não merece",
            "Houve outro auto, lavrado contra FICTÍCIA DO NORTE LTDA., igual a este. Assim, não merece",
        );
        let (_, resumo, corpo) = doc("/CONSEF/2023 acórdãos câmaras/A-0120-11.23-VD.pdf", &t);
        assert!(resumo.contains("nº 100001.0001/22-1, lavrado contra o contribuinte, devendo ser"));
        assert!(corpo.contains("nº 100001.0001/22-1, lavrado contra o contribuinte, devendo ser"));
        assert!(corpo.contains("lavrado contra FICTÍCIA DO NORTE LTDA., igual"));
        assert!(!corpo.contains("OPERADORA EXEMPLO") && !resumo.contains("OPERADORA EXEMPLO"));
    }

    #[test]
    fn a_omissao_nao_muda_o_resultado_nem_o_titulo() {
        for t in [
            COMUM,
            RETIFICACAO_A,
            DOIS_RECURSOS,
            RECONSIDERACAO,
            PREJUDICADO,
            COM_CPF,
        ] {
            let ac = ler(t).unwrap();
            assert_eq!(primeira_linha(&sem_nomes(&ac)), primeira_linha(&ac));
            assert_eq!(sem_nomes(&ac).chave, ac.chave);
        }
    }

    #[test]
    fn o_nome_da_parte_sai_do_texto_quando_e_de_pessoa() {
        let t = "A autuada FULANO DE TAL EXEMPLO recorre. O Fulano Tal Exemplo pede.";
        let limpo = "A autuada [NOME OMITIDO] recorre. O [NOME OMITIDO] pede.";
        for parte in [
            "FULANO DE TAL EXEMPLO",
            "FULANO DE TAL EXEMPLO EIRELI – ME",
            "FULANO DE TAL EXEMPLO COLCHÕES",
            "FULANO DE TAL EXEMPLO & CIA. LTDA.",
            "FICTÍCIA COMÉRCIO LTDA. (FULANO DE TAL EXEMPLO)",
        ] {
            assert_eq!(sem(parte, t), limpo, "{parte}");
        }
        // A empresa fica no texto, e com ela o nome que leva.
        for parte in ["FULANO DE TAL EXEMPLO LTDA.", "FULANO DE TAL EXEMPLO S/A."] {
            assert_eq!(sem(parte, t), t, "{parte}");
        }
        let t = "A Fictícia Papel, a FULANO DE TAL PISCINAS e a PISCINAS DE TAL recorrem.";
        for parte in [
            "FULANO DE TAL PISCINAS",
            "PISCINAS DE TAL EIRELI",
            "FICTÍCIA PAPEL E EXEMPLOS S/A",
            "FICTÍCIA PAPEL – DISTRIBUIDORA DE EXEMPLOS LTDA – ME",
        ] {
            assert_eq!(sem(parte, t), t, "{parte}");
        }
        // Ao lado da Fazenda, que não conta como palavra do nome.
        let t = "A Fictícia Exemplo e Beltrano Exemplo Lima recorrem.";
        for (parte, limpo) in [
            ("FICTÍCIA EXEMPLO INFORMÁTICA LTDA.", t),
            ("FICTÍCIA E EXEMPLO INFORMÁTICA LTDA.", t),
            (
                "BELTRANO EXEMPLO LIMA",
                "A Fictícia Exemplo e [NOME OMITIDO] recorrem.",
            ),
        ] {
            let antes = format!("FAZENDA PÚBLICA ESTADUAL e {parte}");
            let depois = format!("{parte} e FAZENDA PÚBLICA ESTADUAL");
            assert_eq!(sem(&antes, t), limpo);
            assert_eq!(sem(&depois, t), limpo);
        }
        let t = "A FICTÍCIA DISTR DE MEDIC E EXEMPLO MEDICO HOSPITALAR EIRELI recorre.";
        assert_eq!(
            sem(
                "FICTÍCIA DISTR DE MEDIC E EXEMPLO MEDICO HOSPITALAR EIRELI",
                t
            ),
            t
        );
        let t = "A TAL EXEMPLO & CIA. LTDA. recorre.";
        assert_eq!(sem("TAL EXEMPLO & CIA. LTDA.", t), t);
        assert_eq!(
            sem(
                "FULANO DE TAL EXEMPLO COMÉRCIO LTDA.",
                "A FULANO DE TAL EXEMPLO COMÉRCIO LTDA. é de Fulano de Tal Exemplo."
            ),
            "A FULANO DE TAL EXEMPLO COMÉRCIO LTDA. é de [NOME OMITIDO]."
        );
        // A firma leva o nome do dono, e o sócio citado com ele também sai.
        for (antes, depois) in [
            (
                "A FULANO DE TAL EXEMPLO & CIA. LTDA. recorre",
                "A [NOME OMITIDO] & CIA. LTDA. recorre",
            ),
            (
                "A Fulano de Tal Exemplo e Cia Ltda recorre",
                "A [NOME OMITIDO] e Cia Ltda recorre",
            ),
            (
                "vendeu Fulano de Tal Exemplo e Beltrana Lima a",
                "vendeu [NOME OMITIDO] e [NOME OMITIDO] a",
            ),
        ] {
            assert_eq!(sem("FULANO DE TAL EXEMPLO & CIA. LTDA.", antes), depois);
        }
        // O nome mais comprido primeiro, para não sobrar o fim dele.
        assert_eq!(
            sem(
                "FULANO DE TAL",
                "o sócio Fulano de Tal Exemplo Lima assinou"
            ),
            "o sócio [NOME OMITIDO] assinou"
        );
    }

    #[test]
    fn o_nome_de_quem_o_texto_apresenta_sai() {
        for (antes, depois) in [
            // O "Dr." de quem fala pela parte.
            (
                "Registrada a presença, na sessão de videoconferência, do Dr. Fulano de Tal, que falou.",
                "Registrada a presença, na sessão de videoconferência, do Dr. [NOME OMITIDO], que falou.",
            ),
            (
                "aos cuidados de Fulano de Tal, na Rua Exemplo",
                "aos cuidados de [NOME OMITIDO], na Rua Exemplo",
            ),
            (
                "ouvida a preposta da empresa, Fulana de Tal, que",
                "ouvida a preposta da empresa, [NOME OMITIDO], que",
            ),
            (
                "o laudo do engenheiro químico Fulano de Tal diz",
                "o laudo do engenheiro químico [NOME OMITIDO] diz",
            ),
            (
                "os bens do espólio de Beltrano Exemplo e R$ 100,00 de custas",
                "os bens do espólio de [NOME OMITIDO] e R$ 100,00 de custas",
            ),
            (
                "ADV.(A/S) : FULANO DE TAL\nRELATOR : MIN. CICRANO EXEMPLO",
                "ADV.(A/S) : [NOME OMITIDO]\nRELATOR : MIN. CICRANO EXEMPLO",
            ),
            (
                "a venda a Fulano de Tal [CPF omitido] foi",
                "a venda a [NOME OMITIDO] [CPF omitido] foi",
            ),
            (
                "a venda a Fulano de Tal – ME foi",
                "a venda a [NOME OMITIDO] – ME foi",
            ),
            (
                "a venda ao cliente Fulano de Tal foi",
                "a venda ao cliente [NOME OMITIDO] foi",
            ),
            (
                "2. CLIENTE: FULANO DE TAL: aquisição de R$ 1,00",
                "2. CLIENTE: [NOME OMITIDO]: aquisição de R$ 1,00",
            ),
            (
                "em carta assinada por Fulano de Tal, em 2020",
                "em carta assinada por [NOME OMITIDO], em 2020",
            ),
            (
                "vendidas à FICTÍCIA LTDA ME, representada por Fulana de Tal, e à outra",
                "vendidas à FICTÍCIA LTDA ME, representada por [NOME OMITIDO], e à outra",
            ),
            (
                "ADVOGADOS : FULANO DE TAL - BA012345 BELTRANO EXEMPLO LIMA - SP123456 E OUTROS",
                "ADVOGADOS : [NOME OMITIDO] - BA012345 [NOME OMITIDO] - SP123456 E OUTROS",
            ),
            // O segundo nome, e o que o apóstrofo parte.
            (
                "assinado pelos sócios Fulano de Tal e Beltrana do Exemplo, em 2020",
                "assinado pelos sócios [NOME OMITIDO] e [NOME OMITIDO], em 2020",
            ),
            (
                "Beltrana do Exemplo e Maria Exemplo Lima saíram, e eram os sócios Fulano de Tal (fl. 20), Maria Exemplo Lima (fl. 22) e Beltrana do Exemplo",
                "[NOME OMITIDO] e [NOME OMITIDO] saíram, e eram os sócios [NOME OMITIDO] (fl. 20), [NOME OMITIDO] (fl. 22) e [NOME OMITIDO]",
            ),
            (
                "os advogados Fulano de Tal, OAB/BA 12.345 e Beltrana de S. Exemplo, em nome de Fulano de Tal e de Cicrano Lima",
                "os advogados [NOME OMITIDO], OAB/BA 12.345 e [NOME OMITIDO], em nome de [NOME OMITIDO] e de [NOME OMITIDO]",
            ),
            (
                "o sócio Fulano Sant´Exemplo de Tal assinou",
                "o sócio [NOME OMITIDO] assinou",
            ),
            (
                "os sócios Fulano de Tal (fl. 20), Maria Exemplo Lima (fl. 22) e Beltrana do Exemplo (fl. 25)",
                "os sócios [NOME OMITIDO] (fl. 20), [NOME OMITIDO] (fl. 22) e [NOME OMITIDO] (fl. 25)",
            ),
            (
                "os médicos Fulano de Tal (Radiologista) e Beltrano Exemplo (Urologista)",
                "os médicos [NOME OMITIDO] (Radiologista) e [NOME OMITIDO] (Urologista)",
            ),
            (
                "do Sr. Fulano de Tal ([CPF omitido]), Maria Exemplo Lima ([CPF omitido]) e Beltrano Exemplo, foi",
                "do Sr. [NOME OMITIDO] ([CPF omitido]), [NOME OMITIDO] ([CPF omitido]) e [NOME OMITIDO], foi",
            ),
            (
                "a sustentação oral do Sr. Fulano de Tal - OAB/BA nº 12.345, José Exemplo, Maria do Exemplo e Beltrana Lima.",
                "a sustentação oral do Sr. [NOME OMITIDO] - OAB/BA nº 12.345, [NOME OMITIDO], [NOME OMITIDO] e [NOME OMITIDO].",
            ),
            (
                "o contribuinte MARIA E. DE TAL & JOSÉ D. DO EXEMPLO recorre",
                "o contribuinte [NOME OMITIDO] & [NOME OMITIDO] recorre",
            ),
            // Depois do nome também vêm o endereço e a empresa, que ficam.
            (
                "do Sr. Fulano de Tal, Bairro Exemplo, e de outros",
                "do Sr. [NOME OMITIDO], Bairro Exemplo, e de outros",
            ),
            (
                "do Sr. Fulano de Tal & Advogados Associados",
                "do Sr. [NOME OMITIDO] & Advogados Associados",
            ),
            (
                "os sócios Fulano de Tal, OAB/BA 12.345 e FICTÍCIA MINERAÇÃO LTDA. assinaram",
                "os sócios [NOME OMITIDO], OAB/BA 12.345 e FICTÍCIA MINERAÇÃO LTDA. assinaram",
            ),
            (
                "os sócios Fulano de Tal, Maria Exemplo Lima e FICTÍCIA MINERAÇÃO LTDA. assinaram",
                "os sócios [NOME OMITIDO], [NOME OMITIDO] e FICTÍCIA MINERAÇÃO LTDA. assinaram",
            ),
            (
                "pelo motorista da empresa transportadora FICTÍCIA CARGAS LTDA, Fulano de Tal. A",
                "pelo motorista da empresa transportadora FICTÍCIA CARGAS LTDA, [NOME OMITIDO]. A",
            ),
            // O sobrenome na linha de baixo, antes de outro rótulo, e o cabeçalho da tabela.
            (
                "Advogado (s): FULANO EXEMPLO\nDE TAL AGRAVADO: FICTÍCIA S/A",
                "Advogado (s): [NOME OMITIDO] AGRAVADO: FICTÍCIA S/A",
            ),
            (
                "AUTUADO - JOSÉ DE TAL\nAUTUANTE - BELTRANO EXEMPLO",
                "AUTUADO - [NOME OMITIDO]\nAUTUANTE - BELTRANO EXEMPLO",
            ),
            (
                "encaminhado por Fulano de Tal (fulano@exemplo.com), com cópia",
                "encaminhado por [NOME OMITIDO] ([E-MAIL OMITIDO]), com cópia",
            ),
            (
                "RECORRENTE: FULANO DE TAL\nA B C D=(A+B)xD",
                "RECORRENTE: [NOME OMITIDO]\nA B C D=(A+B)xD",
            ),
        ] {
            assert_eq!(sem("FICTÍCIA LTDA.", antes), depois);
        }
        // Cada jeito de apresentar alguém.
        for antes in [
            "em nome do Patrono @, brasileiro",
            "levadas pelo transportador autônomo @, contratado",
            "um ex-administrador de nome @, que recebeu",
            "em nome do sócio remanescente, @, com base",
            "na pessoa da sócia “@”, em 2020",
            "como acionistas fundadores @ e outros",
            "Era o que havia. Cordialmente, @.",
            "Era o que havia. Atenciosamente, @, gerente",
            "Grata desde já, Att. @.",
            "assistida pelos prepostos jurídicos @, que",
            "o nome da advogada do contribuinte @”, que",
            "com partilha de bens entre @ e outros",
            "acesso à Patrona do Autuado Adv. @.",
            "o contador (doc. 1) (cliente) @, que",
            "a seus filhos — @ — no valor",
            "a venda ao cliente (@) foi",
            "as empresas são administradas por @, tendo",
            "dos casos de @ ([CPF omitido]), foi",
            "Nome: @ Responsável pela organização contábil",
            "Nome Empresarial: @ Qualificação: 05-Administrador",
            "Salvador, em 2025 @ Advogado OAB/BA nº 12.345",
            "a gerente e @ (Advogada). Na ocasião",
            "o procurador da recorrente, de nome @. Às fls. 1",
            "feita através do procurador Dr. @, inscrito na OAB/SP",
            "o endereço de @, inscrito na Ordem dos Advogados",
            "o responsável contábil da autuada, @, CRC-BA 12.345",
            "o perito para a perícia: “@, Contador, CRC BA-012345",
            "estabelecida na rua, A/C Drª. @, em",
            "o número de inscrição na OAB do Dr. @, cuja",
            "o Recurso Voluntário interposto pela Dra. @, foi",
            "no exercício das nossas funções fiscalizadoras, Sr. @ condutor da carreta",
            "entregues ao Sócio Diretor @, que",
            "destinadas aos seus procuradores @ (OAB/BA 12.345), sejam",
            "Presentes o proprietário e autuante, Srs. @, que falaram",
        ] {
            let depois = antes.replace('@', NOME_OMITIDO);
            for nome in ["Fulano de Tal Exemplo", "FULANA DO EXEMPLO"] {
                let parte = if antes.contains("proprietário") {
                    nome
                } else {
                    "FICTÍCIA LTDA."
                };
                assert_eq!(sem(parte, &antes.replace('@', nome)), depois);
            }
        }
        // O telefone não sai junto com o nome.
        assert_eq!(
            sem(
                "FICTÍCIA LTDA.",
                "Att. Fulana de Tal Contabilidade Fone 7112345678"
            ),
            "Att. [NOME OMITIDO] [TELEFONE OMITIDO]"
        );
    }

    #[test]
    fn o_prenome_comum_onde_tambem_vem_o_nome_da_empresa() {
        for antes in [
            "emitidas pela empresa @, em 2020",
            "vendido para o contribuinte @, em 2020",
            "tem como destinatária “@”, em 2020",
            "adquiridas do fornecedor @, em 2020",
            "constam os adquirentes @, em 2020",
            "em nome do então remetente @, em 2020",
            "REMETENTE: @, em 2020",
            "com a razão social de @, em 2020",
            "Denominação Social: @, em 2020",
            "SUJEITO PASSIVO - @, em 2020",
            "outro auto. AUTUADO - @, em 2020",
            "pagamentos aos associados (@), em 2020",
            "enviada em 1º de janeiro Para: @, em 2020",
            "os motoristas do interrogado são @, em 2020",
            "nota emitida por @, em 2020",
            "mercadoria destinada a @, em 2020",
            "recepcionado por “@”, em 2020",
            "identificado por @, em 2020",
            "canhotos com o nome de @, em 2020",
            "a assinatura de @, em 2020",
            "é sobrinho de @, em 2020",
            "a doação de três imóveis a @, em 2020",
            "reservado na partilha de divórcio com @, em 2020",
            "o inventário “causa mortis” de @, em 2020",
            "a cessão de suas cotas para @, em 2020",
            "listados às fls. 1: @, CNPJ 01.234.567/0001-89",
            "RESTAURANTE EXEMPLO 01.234.567/0001-89 @ 101.234.567/0001-89",
            "listados às fls. 1: @ (IE 012345678)",
            "listados às fls. 1: @, inscrição estadual 012345678",
            "cientificado por @, seu procurador",
            "enviada à @, administradora da sociedade",
        ] {
            let depois = antes.replace('@', NOME_OMITIDO);
            for nome in ["Maria de Tal Exemplo", "JOSÉ DO EXEMPLO"] {
                assert_eq!(sem("FICTÍCIA LTDA.", &antes.replace('@', nome)), depois);
            }
            // Sem o prenome comum pode ser uma empresa, e fica.
            let t = antes.replace('@', "Fictícia de Tal");
            assert_eq!(sem("FICTÍCIA LTDA.", &t), t);
        }
        // A palavra que apresenta também está em maiúsculas.
        assert_eq!(
            sem("FICTÍCIA LTDA.", "RAZÃO SOCIAL MARIA DE TAL, RUA EXEMPLO"),
            "RAZÃO SOCIAL [NOME OMITIDO], RUA EXEMPLO"
        );
        for t in [
            "Maria de Tal ensina que o fato gerador",
            "listados às fls. 1: Livraria Maria Exemplo, CNPJ 01.234.567/0001-89",
            "a empresa José Exemplo SA, em 2020",
            "a empresa José Exemplo LTDA., em 2020",
            "a empresa José Supermercados, em 2020",
            "o destinatário José Eletromecânica, em 2020",
            "destinadas a Luís Eduardo Exemplo, em 2020",
            "destinadas a Paulo Afonso Bahia, em 2020",
        ] {
            assert_eq!(sem("FICTÍCIA LTDA.", t), t);
        }
    }

    #[test]
    fn quem_leva_dois_nomes_da_parte_e_ela_ou_um_parente() {
        for (antes, depois) in [
            (
                "a irmã Joana Exemplo Fictício e a Fulana de Exemplo Fictício",
                "a irmã [NOME OMITIDO] e a [NOME OMITIDO]",
            ),
            (
                "a defesa de MARAI EXEMPLO FICTÍCIO.",
                "a defesa de [NOME OMITIDO].",
            ),
            // O nome certo o kit já acha, sem o que vem colado a ele.
            (
                "SITUAÇÃO CADASTRAL MATRIZ MARIA DE EXEMPLO FICTÍCIO, ativa",
                "SITUAÇÃO CADASTRAL MATRIZ [NOME OMITIDO], ativa",
            ),
        ] {
            assert_eq!(sem("MARIA DE EXEMPLO FICTÍCIO", antes), depois);
        }
        for (parte, t) in [
            // Um nome só em comum, sem contar o "de".
            ("MARIA DE EXEMPLO FICTÍCIO", "a cidade de Exemplo de Norte"),
            (
                "MARIA DOS EXEMPLOS FICTÍCIOS",
                "a cidade de Vila dos Exemplos",
            ),
            ("MARIA DAS FICTÍCIAS LIMA", "a cidade de Vila das Fictícias"),
            // A parte pode ser uma empresa: a que não tem um prenome e a que tem o da cidade.
            (
                "FICTÍCIA EXEMPLO DE TAL",
                "a empresa Fictícia Exemplo Norte e a Fictícia Exemplo Sul",
            ),
            (
                "COOPERATIVA DE PRODUTORES DE LUÍS EXEMPLO",
                "a cidade de Luís Exemplo do Norte",
            ),
        ] {
            assert_eq!(sem(parte, t), t);
        }
    }

    #[test]
    fn quem_julga_quem_fala_pelo_estado_o_autor_e_a_empresa_ficam() {
        for t in [
            "o parecer da PGE/PROFIS, da lavra do Dr. Fulano de Tal, opina",
            "Feita a intimação, veio o opinativo do Dr. Fulano de Tal, que",
            "Registrada a presença do Dr. Fulano de Tal, representando a PGE/PROFIS",
            "na sessão, a PGE/PROFIS, por seu Procurador, Dr. Fulano de Tal, opinou",
            "a diligência do auditor fiscal estranho ao feito, Sr. Fulano de Tal, apurou",
            "designou o auditor fiscal estranho ao feito a Sra. Fulana de Tal para",
            "a diligência feita por fiscal estranho ao feito, Sr. Fulano de Tal",
            "A doutrina, representada por Fulano de Tal, ensina",
            "a Sra. Fulana de Tal Exemplo, auditora fiscal, com a autuante, a Sra. Fulana de Tal Exemplo",
            "o setor dos Processos Exemplo Fiscais (exemplo@sefaz.ba.gov.br), que",
            "Registrada a presença do autuante que acompanhou o julgamento, Sr. Fulano de Tal.",
            "a presença na sessão de julgamento da autuante do Autuado que falou, Sra. Fulana de Tal",
            "Presente o autuante do PAF, Sr. Fulano de Tal. VOTO",
            "conforme a informação fiscal (fl. 2), Sra. Fulana de Tal, Cadastro nº 123456789, e",
            "SECRETARIA DA FAZENDA DO ESTADO DA BAHIA, neste ato representada pelo Sr. Fulano de Tal, Diretor de",
            "Participaram os conselheiros da sessão (Srs. Fulano de Tal e Beltrano Exemplo).",
            "como ensina o jurista Sr. Fulano de Tal",
            "como ensina o Dr. Fulano de Tal, em seu Curso",
            "com sede na Avenida Engenheiro Fulano de Tal, 100",
            "o cliente Fulano de Tal Comércio LTDA. pagou",
            "o Ato Concessório [CPF omitido] e o CIC 201 (Código do Icms)",
            "vendeu ao cliente Fictícia Hotéis e a outros",
            "em nome da Razoabilidade e Proporcionalidade",
            "Porto Alegre, Livraria do Advogado: Porto Alegre, 2010",
            "o destinatário Fulano Exemplo e Cia Ltda recebeu",
            "RAZÕES PARA A REFORMA DO ACÓRDÃO RECORRIDO: DA NECESSIDADE DE CANCELAMENTO OU DE REDUÇÃO DA MULTA.",
            "recebida por Edifício Exemplo de Tal, em 2020",
            "vendeu ao cliente Fictícia Distri Exemplo e a outros",
            "de outra unidade? Respostas As ME e ou EPP optantes",
            "'3307100' CREME EXEMPLO FOR ME UN Tributado",
            "Nome Empresarial: FICTÍCIA HOLDINGS SARL Qualificação: 37-Sócio",
        ] {
            assert_eq!(sem("FICTÍCIA LTDA.", t), t);
        }
    }

    #[test]
    fn a_placa_o_rg_o_email_e_o_telefone_saem() {
        for (antes, depois) in [
            (
                "o caminhão de placa ABC-1234 seguiu",
                "o caminhão de placa [PLACA OMITIDA] seguiu",
            ),
            (
                "os veículos de placas ABC-1234, DEF5G67 e GHI8901 seguiram",
                "os veículos de placas [PLACA OMITIDA], [PLACA OMITIDA] e [PLACA OMITIDA] seguiram",
            ),
            (
                "escreva a fulano.detal@exemplo.com.br, tel. (71) 91234-5678",
                "escreva a [E-MAIL OMITIDO], tel. [TELEFONE OMITIDO]",
            ),
            (
                "Tel. (071) 1234 - 5678 e 1234-5679, telefone 71-3115-0000, Fone 7191234567, telefone + 55 71 3115-0000, (71) 91234567/4568",
                "Tel. [TELEFONE OMITIDO], telefone [TELEFONE OMITIDO], Fone [TELEFONE OMITIDO], telefone [TELEFONE OMITIDO], [TELEFONE OMITIDO]",
            ),
            (
                "a placa do veículo (ABC 1234), a placa policial de no.DEF-5G67/RJ e as placas (NCM 3921.1100)",
                "a placa do veículo ([PLACA OMITIDA]), a placa policial de no.[PLACA OMITIDA]/RJ e as placas (NCM 3921.1100)",
            ),
            (
                "Fulano, portador do RG sob o nº 01.234.567-89 SSP-BA, e o ARE-RG nº 123.456",
                "Fulano, portador do RG sob o nº [RG omitido] SSP-BA, e o ARE-RG nº 123.456",
            ),
            (
                "(fulano@.exemplo.com.br), fulano@exemplo. com.br, FULANO.TAL@EXEMPLO- e fulano@exemplo.com. Depois",
                "([E-MAIL OMITIDO]), [E-MAIL OMITIDO], [E-MAIL OMITIDO] e [E-MAIL OMITIDO]. Depois",
            ),
            (
                "“Fulano: 9123-4567”, e o lote “Lote: 12345678”",
                "“Fulano: [TELEFONE OMITIDO]”, e o lote “Lote: 12345678”",
            ),
            // O endereço do Estado e o número que não é telefone ficam.
            (
                "pelo consef@sefaz.ba.gov.br, no processo 2020.1234-5678 (71) do",
                "pelo consef@sefaz.ba.gov.br, no processo 2020.1234-5678 (71) do",
            ),
            (
                "o produto ABC-1234 e as notas DEF5678",
                "o produto ABC-1234 e as notas DEF5678",
            ),
        ] {
            assert_eq!(sem("FICTÍCIA LTDA.", antes), depois);
        }
    }
}
