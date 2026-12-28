//! acordaos — os acórdãos do CERF/AP, o Conselho Estadual de Recursos Fiscais do Amapá, a segunda instância administrativa
//! do AP (o par do TARF do RS e do DF, do TAT de SC e do MS, do CERF do ES, do CONSEF da BA). Estudo e decisões
//! D-CERFAP-1..12: `docs/ESTUDO-AP-Consultas-Acordaos.md`.
//!
//! FONTE (D-CERFAP-2, D-CERFAP-3) — a pasta pública "Acórdãos" do SIGDoc (`sigdoc.ap.gov.br`), que a página do CERF no
//! portal da SEFAZ aponta: "Acórdãos" → "POR ANO" → a pasta de cada ano, com um PDF por acórdão. As pastas vão à rede em
//! toda rodada (10 pedidos). Cada arquivo pede dois, uma vez: a página dele, que traz o endereço do PDF, e o PDF; o cache
//! guarda o texto. O servidor não manda o certificado intermediário, que vai embutido ([`SECTIGO_DV_R36_PEM`]).
//!
//! RECORTE (D-CERFAP-1) — as pastas de 2020 em diante. O ano é o do número: alguns foram julgados antes.
//!
//! IDENTIDADE (D-CERFAP-6, D-CERFAP-7) — (ano, número, letra) do nome do arquivo, que tem de estar no cabeçalho de um
//! acórdão da página ("ACÓRDÃO: 042/2026"). O título é `Acórdão CERF/AP nº 42/2026`. O arquivo sem o próprio acórdão (a
//! página errada do Diário, a imagem, a cópia de outro) não é gravado, e a rodada diz por quê; volta a ser pedido na
//! seguinte, porque o CERF pode trocá-lo. Se a página de outro arquivo traz o acórdão inteiro, ele entra com o link dela.
//!
//! DOCUMENTO (D-CERFAP-4, D-CERFAP-5, D-CERFAP-8, D-CERFAP-10) — quase todo PDF é a página inteira do Diário Oficial, em
//! duas colunas, com outros atos ao lado: o acórdão vai do cabeçalho com o número dele à marca de fim da publicação. O
//! relatório e o voto não são publicados. `ementa` = a manchete; `## resumo` = o resultado, o recurso, a data, a votação e
//! a ementa, sem LLM; `## corpo` = o cabeçalho, a ementa e a decisão, sem quem participou, a sala e as assinaturas. O
//! resultado é o que a decisão diz da cobrança, nunca o "provido", que fala do recurso. O `link` é a página do arquivo no
//! SIGDoc (D-CERFAP-11), que não traz nome.
//!
//! NOMES (D-CERFAP-9, a regra da D-TARFDF-9) — as partes viram o papel ("o contribuinte"), e o CAD/ICMS e o CNPJ delas saem;
//! o nome de pessoa e a placa que o texto repete viram "[NOME OMITIDO]" e "[PLACA OMITIDA]"; o CPF e o CNPJ, `[CPF 1]` e
//! `[CNPJ 1]` ([`Marcas`]); o código da doença (CID) também sai. O relator fica.
//!
//! GUARDAS — param a rodada sem gravar nada: uma pasta que não se acha; menos de [`MIN_ARQUIVOS`] arquivos;
//! [`MAX_FALHAS_SEGUIDAS`] seguidos que não vêm; mais de [`MAX_FORA`] sem o próprio acórdão.

use std::path::Path;
use std::sync::LazyLock;
use std::thread::sleep;
use std::time::Duration;

use anyhow::{Context, Result, anyhow, bail};
use regex::Regex;
use scraper::{Html, Selector};
use ureq::tls::{Certificate, RootCerts, TlsConfig};

use auli_contract::mddoc::{self, DocHeader};
use auli_scraper_kit::pessoais::{Marcas, pessoas, pessoas_do_texto, sem_dados_pessoais};
use auli_scraper_kit::{cache, clean, pdf};

/// A página do CERF no portal da SEFAZ, de onde sai o endereço da pasta "Acórdãos".
const PAGINA_DO_CERF: &str = "https://sefaz.portal.ap.gov.br/conteudo/institucional/conselho-estadual-de-recursos-fiscais-cerf";
const SIGDOC: &str = "https://sigdoc.ap.gov.br";
const DOCS_DIR: &str = "../data/ap/docs/acordaos";
const CACHE: &str = "acordaos";
/// Antes de cada pedido (D-FROTA-ROBOTS).
const CORTESIA: Duration = Duration::from_secs(1);
/// O corte de ano (D-CERFAP-1), no ano da pasta.
const ANO_MINIMO: u32 = 2020;
/// Guarda contra pasta que faltou: 208 arquivos em 25/12/2026, e a menor pasta tem 8.
const MIN_ARQUIVOS: usize = 203;
const MAX_FALHAS_SEGUIDAS: usize = 5;
/// Mais arquivos sem o próprio acórdão que isto: o formato mudou. Eram 5 em 25/12/2026.
const MAX_FORA: usize = 10;

/// **Sectigo Public Server Authentication CA DV R36**, o emissor do certificado do `sigdoc.ap.gov.br`, que o servidor não
/// manda: vai como âncora do rustls (D-CERFAP-3), como o Soluti no `ap.rs`. Baixado do endereço que o próprio certificado
/// indica; válido até 21/03/2036. É também o emissor do certificado do portal da SEFAZ (conferido em 25/12/2026).
const SECTIGO_DV_R36_PEM: &str = "-----BEGIN CERTIFICATE-----
MIIGTDCCBDSgAwIBAgIQOXpmzCdWNi4NqofKbqvjsTANBgkqhkiG9w0BAQwFADBf
MQswCQYDVQQGEwJHQjEYMBYGA1UEChMPU2VjdGlnbyBMaW1pdGVkMTYwNAYDVQQD
Ey1TZWN0aWdvIFB1YmxpYyBTZXJ2ZXIgQXV0aGVudGljYXRpb24gUm9vdCBSNDYw
HhcNMjEwMzIyMDAwMDAwWhcNMzYwMzIxMjM1OTU5WjBgMQswCQYDVQQGEwJHQjEY
MBYGA1UEChMPU2VjdGlnbyBMaW1pdGVkMTcwNQYDVQQDEy5TZWN0aWdvIFB1Ymxp
YyBTZXJ2ZXIgQXV0aGVudGljYXRpb24gQ0EgRFYgUjM2MIIBojANBgkqhkiG9w0B
AQEFAAOCAY8AMIIBigKCAYEAljZf2HIz7+SPUPQCQObZYcrxLTHYdf1ZtMRe7Yeq
RPSwygz16qJ9cAWtWNTcuICc++p8Dct7zNGxCpqmEtqifO7NvuB5dEVexXn9RFFH
12Hm+NtPRQgXIFjx6MSJcNWuVO3XGE57L1mHlcQYj+g4hny90aFh2SCZCDEVkAja
EMMfYPKuCjHuuF+bzHFb/9gV8P9+ekcHENF2nR1efGWSKwnfG5RawlkaQDpRtZTm
M64TIsv/r7cyFO4nSjs1jLdXYdz5q3a4L0NoabZfbdxVb+CUEHfB0bpulZQtH1Rv
38e/lIdP7OTTIlZh6OYL6NhxP8So0/sht/4J9mqIGxRFc0/pC8suja+wcIUna0HB
pXKfXTKpzgis+zmXDL06ASJf5E4A2/m+Hp6b84sfPAwQ766rI65mh50S0Di9E3Pn
2WcaJc+PILsBmYpgtmgWTR9eV9otfKRUBfzHUHcVgarub/XluEpRlTtZudU5xbFN
xx/DgMrXLUAPaI60fZ6wA+PTAgMBAAGjggGBMIIBfTAfBgNVHSMEGDAWgBRWc1hk
lfmSGrASKgRieaFAFYghSTAdBgNVHQ4EFgQUaMASFhgOr872h6YyV6NGUV3LBycw
DgYDVR0PAQH/BAQDAgGGMBIGA1UdEwEB/wQIMAYBAf8CAQAwHQYDVR0lBBYwFAYI
KwYBBQUHAwEGCCsGAQUFBwMCMBsGA1UdIAQUMBIwBgYEVR0gADAIBgZngQwBAgEw
VAYDVR0fBE0wSzBJoEegRYZDaHR0cDovL2NybC5zZWN0aWdvLmNvbS9TZWN0aWdv
UHVibGljU2VydmVyQXV0aGVudGljYXRpb25Sb290UjQ2LmNybDCBhAYIKwYBBQUH
AQEEeDB2ME8GCCsGAQUFBzAChkNodHRwOi8vY3J0LnNlY3RpZ28uY29tL1NlY3Rp
Z29QdWJsaWNTZXJ2ZXJBdXRoZW50aWNhdGlvblJvb3RSNDYucDdjMCMGCCsGAQUF
BzABhhdodHRwOi8vb2NzcC5zZWN0aWdvLmNvbTANBgkqhkiG9w0BAQwFAAOCAgEA
YtOC9Fy+TqECFw40IospI92kLGgoSZGPOSQXMBqmsGWZUQ7rux7cj1du6d9rD6C8
ze1B2eQjkrGkIL/OF1s7vSmgYVafsRoZd/IHUrkoQvX8FZwUsmPu7amgBfaY3g+d
q1x0jNGKb6I6Bzdl6LgMD9qxp+3i7GQOnd9J8LFSietY6Z4jUBzVoOoz8iAU84OF
h2HhAuiPw1ai0VnY38RTI+8kepGWVfGxfBWzwH9uIjeooIeaosVFvE8cmYUB4TSH
5dUyD0jHct2+8ceKEtIoFU/FfHq/mDaVnvcDCZXtIgitdMFQdMZaVehmObyhRdDD
4NQCs0gaI9AAgFj4L9QtkARzhQLNyRf87Kln+YU0lgCGr9HLg3rGO8q+Y4ppLsOd
unQZ6ZxPNGIfOApbPVf5hCe58EZwiWdHIMn9lPP6+F404y8NNugbQixBber+x536
WrZhFZLjEkhp7fFXf9r32rNPfb74X/U90Bdy4lzp3+X1ukh1BuMxA/EEhDoTOS3l
7ABvc7BYSQubQ2490OcdkIzUh3ZwDrakMVrbaTxUM2p24N6dB+ns2zptWCva6jzW
r8IWKIMxzxLPv5Kt3ePKcUdvkBU/smqujSczTzzSjIoR5QqQA6lN1ZRSnuHIWCvh
JEltkYnTAH41QJ6SAWO66GrrUESwN/cgZzL4JLEqz1Y=
-----END CERTIFICATE-----";

type Doc = (DocHeader, Option<String>, String);

pub fn run(data_dir: &str, use_cache: bool) -> Result<()> {
    let agente = (!use_cache).then(agente);
    let pagina = |url: &str| pagina(agente.as_ref(), data_dir, url);
    let (arquivos, sem_numero) = listar(pagina)?;
    for link in &sem_numero {
        println!("⚠️  arquivo sem o número do acórdão no nome, pulado: {link}");
    }
    println!(
        "📇 Pastas do CERF/AP: {} acórdãos de {ANO_MINIMO} em diante.",
        arquivos.len()
    );
    if arquivos.len() < MIN_ARQUIVOS {
        bail!(
            "as pastas do CERF/AP trazem {} arquivos (< {MIN_ARQUIVOS}): faltou alguma?",
            arquivos.len()
        );
    }

    let (lidos, fora) = ler_todos(&arquivos, |a| {
        texto_do_arquivo(agente.as_ref(), data_dir, a)
    })?;
    for (a, ac) in &lidos {
        if ac.decisao.is_empty() {
            println!(
                "⚠️  {}: o texto do PDF acaba antes da decisão; entra com o aviso ({})",
                a.chave.titulo(),
                a.link
            );
        }
    }
    let docs: Vec<Doc> = lidos.iter().map(|(a, ac)| documento(a, ac)).collect();
    let dir = Path::new(DOCS_DIR);
    std::fs::create_dir_all(dir).with_context(|| format!("criar {DOCS_DIR}"))?;
    let (criados, pulados) = mddoc::escrever_lote_se_ausente_com_resumo(dir, &docs)?;
    println!(
        "✅ árvore {}: {criados} novo(s), {pulados} já existente(s) (pulados), {} fora (a próxima rodada tenta de novo). \
         Rode `scripts/build-packs.sh ap acordaos` para indexar.",
        dir.display(),
        fora.len()
    );
    Ok(())
}

/// Os acórdãos lidos, e o título, o motivo e o link dos arquivos que ficam fora.
type Rodada = (Vec<(Arquivo, Acordao)>, Vec<String>);

/// Lê os arquivos; `texto` baixa um (ou o tira do cache). Para com [`MAX_FALHAS_SEGUIDAS`] sem vir em sequência ou com mais
/// de [`MAX_FORA`] fora.
fn ler_todos(arquivos: &[Arquivo], texto: impl Fn(&Arquivo) -> Result<String>) -> Result<Rodada> {
    let mut lidos = Vec::new();
    let mut fora = Vec::new();
    let mut textos: Vec<(&Arquivo, String)> = Vec::new();
    let mut trocados = Vec::new();
    let motivo = |a: &Arquivo, e: anyhow::Error| {
        let m = format!("{}: {e:#} ({})", a.chave.titulo(), a.link);
        eprintln!("⤫  {m}");
        m
    };
    let mut seguidas = 0usize;
    for a in arquivos {
        match texto(a) {
            Ok(t) => {
                seguidas = 0;
                match ler(&t, a.chave) {
                    Ok(ac) => lidos.push((a.clone(), ac)),
                    Err(e) => trocados.push((a, e)),
                }
                textos.push((a, t));
            }
            Err(e) => {
                seguidas += 1;
                fora.push(motivo(a, e));
            }
        }
        if seguidas == MAX_FALHAS_SEGUIDAS {
            bail!(
                "{MAX_FALHAS_SEGUIDAS} arquivos não vieram em sequência: nada foi gravado. O texto dos que já vieram está no \
                 cache, e a próxima rodada continua dele"
            );
        }
    }
    if fora.len() + trocados.len() > MAX_FORA {
        bail!(
            "{} de {} arquivos sem o próprio acórdão: o formato mudou? Nada foi gravado",
            fora.len() + trocados.len(),
            arquivos.len()
        );
    }
    // O arquivo do 23/2025 traz a página de outro, e o acórdão está inteiro no do 22/2025.
    for (a, e) in trocados {
        let achado = textos.iter().find_map(|(de, t)| {
            let ac = ler(t, a.chave).ok()?;
            ac.decisao.ends_with('.').then_some((de, ac))
        });
        match achado {
            Some((de, ac)) => {
                println!(
                    "↪  {}: {e:#}; lido no arquivo do {} ({})",
                    a.chave.titulo(),
                    de.chave.titulo(),
                    de.link
                );
                let link = de.link.clone();
                lidos.push((Arquivo { link, ..a.clone() }, ac));
            }
            None => fora.push(motivo(a, e)),
        }
    }
    Ok((lidos, fora))
}

// ───────────────────────────── rede ─────────────────────────────

fn agente() -> ureq::Agent {
    let cert = Certificate::from_pem(SECTIGO_DV_R36_PEM.as_bytes()).expect("PEM do Sectigo válido");
    ureq::Agent::config_builder()
        .user_agent(crate::ap::USER_AGENT)
        .timeout_global(Some(Duration::from_secs(120)))
        .tls_config(
            TlsConfig::builder()
                .root_certs(RootCerts::new_with_certs(&[cert]))
                .build(),
        )
        .build()
        .into()
}

/// GET em bytes, com 3 tentativas, 1 s antes de cada uma.
fn bytes(agente: &ureq::Agent, url: &str) -> Result<Vec<u8>> {
    println!("Fetching: {url}");
    let mut ultimo = anyhow!("sem tentativa");
    for tentativa in 1..=3u32 {
        sleep(CORTESIA * tentativa);
        match agente.get(url).call() {
            Ok(mut r) => match r.body_mut().read_to_vec() {
                Ok(b) => return Ok(b),
                Err(e) => ultimo = anyhow!(e),
            },
            Err(e) => ultimo = anyhow!(e),
        }
    }
    Err(ultimo)
}

/// Uma página da listagem, sempre da rede (e gravada no cache) ou, no `--usecache`, do cache.
fn pagina(agente: Option<&ureq::Agent>, data_dir: &str, url: &str) -> Result<String> {
    let Some(agente) = agente else {
        return cache::read(data_dir, CACHE, url)
            .ok_or_else(|| anyhow!("cache miss para {url} (modo --usecache, sem rede)"));
    };
    let html = String::from_utf8(bytes(agente, url).with_context(|| url.to_string())?)
        .with_context(|| format!("{url} não está em UTF-8"))?;
    cache::write(data_dir, CACHE, url, &html);
    Ok(html)
}

/// O texto do PDF de um arquivo: do cache, se já veio; senão da rede, em dois pedidos. O que está no cache sem o próprio
/// acórdão é pedido de novo: o CERF pode ter trocado o PDF.
fn texto_do_arquivo(agente: Option<&ureq::Agent>, data_dir: &str, a: &Arquivo) -> Result<String> {
    if let Some(t) = cache::read(data_dir, CACHE, &a.link)
        && (agente.is_none() || ler(&t, a.chave).is_ok())
    {
        return Ok(t);
    }
    let Some(agente) = agente else {
        bail!("cache miss (modo --usecache, sem rede)");
    };
    let html = String::from_utf8_lossy(&bytes(agente, &a.link)?).into_owned();
    let texto = texto_do_pdf(&bytes(agente, &endereco_do_pdf(&html)?)?, a.chave)?;
    cache::write(data_dir, CACHE, &a.link, &texto);
    Ok(texto)
}

/// O endereço do PDF na página do arquivo.
fn endereco_do_pdf(html: &str) -> Result<String> {
    static PDF: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"/public/arquivo/[0-9a-f-]{36}/download").unwrap());
    let caminho = PDF
        .find(html)
        .ok_or_else(|| anyhow!("a página do arquivo não tem o endereço do PDF"))?;
    Ok(format!("{SIGDOC}{}", caminho.as_str()))
}

/// O texto na ordem de leitura (D-CERFAP-4): a página do Diário Oficial, por colunas; o documento avulso, como está.
fn texto_do_pdf(pdf_: &[u8], chave: Chave) -> Result<String> {
    static DIARIO: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"(?im)di[áa]rio\s+o(?:fi|ﬁ)\s?cial|^\s*protocolo \d").unwrap()
    });
    let comum = pdf::extrair(pdf_)?.texto;
    if comum.trim().is_empty() {
        bail!("PDF sem texto (é uma imagem)");
    }
    if !DIARIO.is_match(&comum) {
        return Ok(comum);
    }
    let colunas = pdf::texto_em_duas_colunas(pdf_)?;
    if ler(&colunas, chave).is_ok() {
        return Ok(colunas);
    }
    Ok(com_uma_pagina_em_faixas(&colunas, &pdf::texto_em_faixas(pdf_)?, chave).unwrap_or(colunas))
}

/// A leitura por colunas com a página do cabeçalho lida por faixas. O 1/2024 e o 3/2024 têm o cabeçalho numa tabela, com o
/// rótulo e o valor em blocos separados; no 33/2022 essa página tem uma coluna só, e o cabeçalho vai parar antes do título.
/// As outras páginas ficam por colunas: as faixas misturariam as duas.
fn com_uma_pagina_em_faixas(colunas: &str, faixas: &str, chave: Chave) -> Option<String> {
    let colunas: Vec<&str> = colunas.split('\u{c}').collect();
    faixas.split('\u{c}').enumerate().find_map(|(i, pagina)| {
        let mut paginas = colunas.clone();
        *paginas.get_mut(i)? = pagina;
        let texto = paginas.join("\u{c}");
        ler(&texto, chave).is_ok().then_some(texto)
    })
}

// ───────────────────────────── a listagem ─────────────────────────────

/// (ano, número, letra) de um acórdão ("25-A/2023").
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Chave {
    ano: u32,
    numero: u32,
    letra: bool,
}

impl Chave {
    fn titulo(&self) -> String {
        let letra = if self.letra { "-A" } else { "" };
        format!("Acórdão CERF/AP nº {}{letra}/{}", self.numero, self.ano)
    }
}

/// Um arquivo da pasta de um ano.
#[derive(Clone, Debug, PartialEq)]
struct Arquivo {
    chave: Chave,
    /// A página do arquivo.
    link: String,
}

/// Os links de uma página para as pastas e os arquivos do SIGDoc: (texto, endereço sem o `jsessionid`).
fn links(html: &str) -> Vec<(String, String)> {
    static A: LazyLock<Selector> = LazyLock::new(|| Selector::parse("a[href]").unwrap());
    static HREF: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"/public/(verPasta|verArquivo)\.jsf(?:;[^?]*)?\?(\S+)$").unwrap()
    });
    Html::parse_document(html)
        .select(&A)
        .filter_map(|a| {
            let c = HREF.captures(a.attr("href")?)?;
            Some((
                clean(&a.text().collect::<String>()),
                format!("{SIGDOC}/public/{}.jsf?{}", &c[1], &c[2]),
            ))
        })
        .collect()
}

/// Os arquivos de todas as pastas de ano e os links dos que não têm número no nome (há uma imagem solta em 2026).
fn listar(pagina: impl Fn(&str) -> Result<String>) -> Result<(Vec<Arquivo>, Vec<String>)> {
    let pasta = |url: &str, nome: &str| -> Result<String> {
        links(&pagina(url)?)
            .into_iter()
            .find(|(texto, link)| texto == nome && link.contains("verPasta"))
            .map(|(_, link)| link)
            .ok_or_else(|| anyhow!("a pasta \"{nome}\" não está em {url}: o portal mudou?"))
    };
    let por_ano = pasta(&pasta(PAGINA_DO_CERF, "Acórdãos")?, "POR ANO")?;
    let mut arquivos: Vec<Arquivo> = Vec::new();
    let mut sem_numero = Vec::new();
    for (nome, url) in links(&pagina(&por_ano)?) {
        let Some(ano) = nome.parse::<u32>().ok().filter(|a| *a >= ANO_MINIMO) else {
            continue;
        };
        for (nome, link) in links(&pagina(&url)?) {
            if nome.is_empty() || !link.contains("verArquivo") {
                continue;
            }
            match chave_do_nome(&nome).filter(|c| c.ano == ano) {
                Some(chave) => arquivos.push(Arquivo { chave, link }),
                None => sem_numero.push(link),
            }
        }
    }
    Ok((arquivos, sem_numero))
}

/// "001-2020- …", "Ac. 002-2021 …", "ACORDÃO - 25-A - 2023 - …" e o ano partido, "ACORDÃO - 06 - 202 1 …".
fn chave_do_nome(nome: &str) -> Option<Chave> {
    static NOME: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"^\D{0,14}?(\d{1,3})(-A)?\s*[-–_. ]+\s*(2\s?0\s?\d\s?\d)\b").unwrap()
    });
    let c = NOME.captures(nome)?;
    Some(Chave {
        ano: c[3].replace(' ', "").parse().ok()?,
        numero: c[1].parse().ok()?,
        letra: c.get(2).is_some(),
    })
}

// ───────────────────────────── o texto ─────────────────────────────

/// O que se lê do acórdão.
#[derive(Debug, PartialEq)]
struct Acordao {
    /// Os campos do cabeçalho, já com o papel no lugar do nome das partes.
    cabecalho: Vec<String>,
    /// Os valores das linhas das partes, para achar no texto o nome das pessoas.
    partes: Vec<String>,
    ementa: String,
    /// "Vistos, relatados e discutidos…"; vazia no acórdão que a página corta antes dela (17/2023).
    decisao: String,
}

/// As linhas do texto, sem as vazias, sem as do Diário que caem no meio dele ("• Nº 7.867", "Terça-feira, 18 de Março de
/// 2025", o rodapé "Poder Executivo Imprensa Seção Oficial 02") e sem o timbre e o número das páginas do documento avulso.
/// Nos PDFs de 2022 o "fi" é um caractere só.
fn linhas(texto: &str) -> Vec<String> {
    static RODAPE: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"Poder\s+Executivo\s+Imprensa\s+Seção\s+Ofi ?cial\s+\d+|\n\s*\d{1,3}\s*\x0c")
            .unwrap()
    });
    static DO_DIARIO: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(
            r"(?i)^(?:di[áa]rio ofi ?cial|governo do estado do amap[áa]|secretaria de estado da fazenda|(?-i:CONSELHO ESTADUAL DE RECURSOS FISCAIS – CERF(?:/AP)?)|[•.]|(?:•\s*)?n[º°] \d\.\d{3}|(?:•\s*)?(?:segunda|ter[çc]a|quarta|quinta|sexta|s[áa]bado|domingo)(?:-feira)?,? .*\d{4}|\d+ de \d+|se[çc][ãa]o \d+.*|c[óo]digo verificador.*)$",
        )
        .unwrap()
    });
    RODAPE
        .replace_all(&texto.replace('ﬁ', "fi"), "\n")
        .split(['\n', '\u{c}'])
        .map(clean)
        .filter(|l| !l.is_empty() && !DO_DIARIO.is_match(l))
        .collect()
}

/// O acórdão que começa na linha `i`: "ACÓRDÃO: 042/2026", "ACORDÃO Nº 018/2021", "ACÓRDÃO: 025-A/2023". A linha acaba no
/// ano e o cabeçalho vem logo depois; senão é uma citação.
fn titulo_em(ls: &[String], i: usize) -> Option<Chave> {
    static TITULO: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(
            r"(?i)^AC[ÓO]RD[ÃA]O’?[\sN.:°ºª]*(\d{1,4})\s*(-\s*A)?\s*[-/]\s*(\d{4}|\d{2})[\s.:]*$",
        )
        .unwrap()
    });
    let c = TITULO.captures(&ls[i])?;
    let depois = &ls[i + 1..ls.len().min(i + 4)];
    if !depois
        .iter()
        .any(|l| CAMPO.is_match(l) || EMENTA.is_match(l))
    {
        return None;
    }
    let ano: u32 = c[3].parse().ok()?;
    Some(Chave {
        ano: if ano < 100 { 2000 + ano } else { ano },
        numero: c[1].parse().ok()?,
        letra: c.get(2).is_some(),
    })
}

/// O rótulo de um campo do cabeçalho que fica no texto.
static CAMPO: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"(?i)^(?:RECUR|PED(?:IDO)?\b|EMBARGOS? DE|AGRAVO|REEXAME|PROCESSO|A\.? ?I\b|AUTO\s*(?:DE\s+)?I|NOT(?:\.|IFICA)|LAN[ÇC]|\(?ESP(?:[ÉE]CIE)?\b|ATO DECL|PARECER|CR[ÉE]DITO|VALOR DO CR|REL(?:ATORA?)?\b|REDATOR|VOTO|CONS\.|CONSELHEIR|DECIS[ÃA]O|DATA|IN[IÍ]CIO|CONCLUS|JULGAMENTO)",
    )
    .unwrap()
});
/// O rótulo de uma parte e o valor: "RECORRENTE: …", "REC.: …", "INT.: …", "RECORRIDA/INTERESSADA …", "EMBARGANTE: …".
static PARTE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"(?i)^(?:A\s+)?((?:REC|INT|EMBARG|AGRAVA|REQUER)\p{L}*(?:\s*/\s*(?:REC|INT)\p{L}*)?)\s*[.:;]*\s*(.*)$",
    )
    .unwrap()
});
/// O que identifica a parte, e sai com ela; o "DE" solto do nome dela (22/2024); e o começo do ato vizinho que cai no meio
/// do cabeçalho do 32/2024.
static DA_PARTE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)^(?:CADI?\b|CNPJ|CPF|INSC|ENDERE|DE$|Secretaria de|<#E\.G\.B#)").unwrap()
});
static EMENTA: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)^EMENTA\s*[:.]?\s*").unwrap());
static VISTOS: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)^vistos\b").unwrap());
/// O "ACÓRDÃO" sozinho na linha, antes da decisão.
static ACORDAO: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)^A ?C ?[ÓO] ?R ?D ?[ÃA] ?O[.:]?$").unwrap());

/// Lê o acórdão `chave` da página (D-CERFAP-5). Erro, com o motivo, se ele não está nela.
fn ler(texto: &str, chave: Chave) -> Result<Acordao> {
    // A publicação de um ato acaba na marca fechada; a marca aberta de outro ato pode cair no meio deste (o 32/2024).
    static FIM: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"<#E\.G\.B#[\d#]+/>|^Protocolo \d|(?i:^presidente d[oe] cerf)").unwrap()
    });
    // Entre a data e a ementa sem rótulo: a data na linha de baixo, ou o "DE" do nome da parte que cai ali (22/2024).
    static SOBRA: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^(?:[\d/.]+|DE)$").unwrap());
    let ls = linhas(texto);
    let titulos: Vec<(usize, Chave)> = (0..ls.len())
        .filter_map(|i| titulo_em(&ls, i).map(|c| (i, c)))
        .collect();
    let Some(&(titulo, _)) = titulos.iter().find(|(_, c)| *c == chave) else {
        let outros: Vec<String> = titulos.iter().map(|(_, c)| c.titulo()).collect();
        bail!(
            "o acórdão não está no PDF, que traz: {}",
            if outros.is_empty() {
                "nenhum".to_string()
            } else {
                outros.join(", ")
            }
        );
    };
    let ls = &ls[titulo + 1..];
    let fim = (0..ls.len())
        .find(|&i| FIM.is_match(&ls[i]) || titulo_em(ls, i).is_some())
        .unwrap_or(ls.len());
    let ls = &ls[..fim];

    let decisao = ls.iter().position(|l| VISTOS.is_match(l));
    let fim_da_ementa = ls[..decisao.unwrap_or(ls.len())]
        .iter()
        .rposition(|l| ACORDAO.is_match(l));
    // O 29/2026 não tem o "Vistos".
    let decisao = decisao.or(fim_da_ementa.map(|i| i + 1)).unwrap_or(ls.len());
    let fim_da_ementa = fim_da_ementa.unwrap_or(decisao);
    // Em 11 falta o rótulo "EMENTA": ela começa depois da data do julgamento, o último campo.
    let ementa = ls[..fim_da_ementa]
        .iter()
        .position(|l| EMENTA.is_match(l))
        .or_else(|| {
            let data = ls[..fim_da_ementa]
                .iter()
                .rposition(|l| CAMPO.is_match(l) && l.to_uppercase().starts_with("DATA"))?;
            (data + 1..fim_da_ementa).find(|&i| !SOBRA.is_match(&ls[i]))
        })
        .ok_or_else(|| anyhow!("sem a ementa"))?;
    let (cabecalho, partes) = cabecalho(&ls[..ementa]);
    if cabecalho.is_empty() {
        bail!("sem o cabeçalho");
    }
    let ementa = EMENTA
        .replace(&junto(&ls[ementa..fim_da_ementa]), "")
        .into_owned();
    if ementa.is_empty() {
        bail!("a ementa está vazia");
    }
    Ok(Acordao {
        cabecalho,
        partes,
        ementa,
        decisao: so_a_decisao(&junto(&ls[decisao..])),
    })
}

/// O cabeçalho, com o papel no lugar do nome das partes e sem o que as identifica, e os valores das linhas das partes.
fn cabecalho(ls: &[String]) -> (Vec<String>, Vec<String>) {
    enum Campo {
        Fica(String),
        /// O rótulo e as linhas do valor.
        Parte(String, Vec<String>),
        Sai,
    }
    // "AI N° …/2020-RECORRENTE: …" (18/2023): sem separar, o nome da parte ficaria no campo.
    static NO_MEIO: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"^(.*[^\s/-])[\s-]*\b((?:RECORR|INTERESSAD|EMBARGA|AGRAVA)\p{L}*\s*:.*)$")
            .unwrap()
    });
    let mut campos: Vec<Campo> = Vec::new();
    let ls = ls.iter().flat_map(|l| match NO_MEIO.captures(l) {
        Some(c) if CAMPO.is_match(l) => vec![c[1].to_string(), c[2].to_string()],
        _ => vec![l.clone()],
    });
    for l in ls {
        let l = &l;
        if CAMPO.is_match(l) {
            campos.push(Campo::Fica(l.clone()));
        } else if DA_PARTE.is_match(l) {
            campos.push(Campo::Sai);
        } else if let Some(c) = PARTE.captures(l) {
            let mut valor = vec![c[2].to_string()];
            // No cabeçalho em tabela (2/2023 e 1/2024) o valor começa na linha de cima do rótulo.
            if let Some(Campo::Parte(_, anterior)) = campos.last_mut()
                && c[2].is_empty()
                && papel(&anterior[0]) == FAZENDA
            {
                valor.extend(anterior.drain(1..));
            }
            campos.push(Campo::Parte(c[1].to_uppercase(), valor));
        } else {
            // O valor que continua na linha seguinte.
            match campos.last_mut() {
                Some(Campo::Fica(v)) => {
                    v.push(' ');
                    v.push_str(l);
                }
                Some(Campo::Parte(_, v)) => v.push(l.clone()),
                Some(Campo::Sai) | None => {}
            }
        }
    }
    let mut out = Vec::new();
    let mut partes = Vec::new();
    for c in campos {
        match c {
            Campo::Fica(v) => out.push(v),
            Campo::Parte(rotulo, valor) => {
                let valor = valor.join(" ");
                out.push(format!("{rotulo}: {}", papel(&valor)));
                partes.push(valor);
            }
            Campo::Sai => {}
        }
    }
    (out, partes)
}

const FAZENDA: &str = "a Fazenda Pública Estadual";

/// Quem é a parte, sem o nome (D-CERFAP-9).
fn papel(valor: &str) -> &'static str {
    static A_FAZENDA: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"(?i)FAZENDA\s+(?:P[ÚU]BLICA(?:\s+ESTADUAL)?|ESTADUAL)").unwrap()
    });
    let resto = A_FAZENDA.replace(valor, "");
    match (resto != valor, resto.contains(char::is_alphabetic)) {
        (true, false) => FAZENDA,
        (true, true) => "a Fazenda Pública Estadual e o contribuinte",
        _ => "o contribuinte",
    }
}

/// A decisão sem quem participou, a sala, a data e as assinaturas.
fn so_a_decisao(texto: &str) -> String {
    static DEPOIS: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"(?i)\bParticip(?:aram|ou|ando)\b|\bSalas?\s+(?:de|das?)\s+sess").unwrap()
    });
    let fim = DEPOIS.find(texto).map_or(texto.len(), |m| m.start());
    texto[..fim].trim().to_string()
}

/// As linhas num parágrafo só. A palavra composta partida no hífen ("impõe-" / "se") volta a ser uma.
fn junto(ls: &[String]) -> String {
    let mut out = String::new();
    for l in ls {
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

// ───────────────────────────── um documento por acórdão ─────────────────────────────

/// O documento de um acórdão (D-CERFAP-10), sem os dados pessoais (D-CERFAP-9).
fn documento(a: &Arquivo, ac: &Acordao) -> Doc {
    static CID: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"\bCID(?:[-\s]*10)?[\s:–-]*[A-Z]\s?\d{2}(?:\.\d)?\b").unwrap()
    });
    // A firma individual que o texto nomeia por extenso, com um nome que o cabeçalho abrevia (17/2024).
    static FIRMA: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"\bempresa ([\p{Lu}. ]{5,60}?)\s*[-–]\s*(?:ME|EPP)\b").unwrap()
    });
    let texto = format!("{} {}", ac.ementa, ac.decisao);
    let firmas = FIRMA
        .captures_iter(&texto)
        .map(|c| c.get(1).unwrap().as_str());
    let mut nomes = pessoas(ac.partes.iter().map(String::as_str).chain(firmas));
    // Quem a decisão apresenta sai também da ementa.
    nomes.extend(pessoas_do_texto(&texto));
    let mut marcas = Marcas::default();
    let mut limpo = |t: &str| {
        let t = marcas.tirar(&sem_dados_pessoais(t, &nomes));
        CID.replace_all(&t, "[CID omitido]").into_owned()
    };
    let ementa = limpo(&ac.ementa);
    let decisao = limpo(&ac.decisao);
    let cabecalho: Vec<String> = ac.cabecalho.iter().map(|l| limpo(l)).collect();

    let linha = primeira_linha(&cabecalho, &ementa, &decisao);
    let mut resumo = format!("{linha}\n\n{ementa}");
    let mut corpo = vec![a.chave.titulo()];
    corpo.extend(cabecalho);
    corpo.push(format!("\nEMENTA: {ementa}\n\nACÓRDÃO"));
    corpo.push(if decisao.is_empty() {
        CORTADO.to_string()
    } else if diverge(&ementa, &decisao) {
        format!("{decisao}\n\n{DIVERGE}")
    } else {
        decisao
    });
    let mut corpo = corpo.join("\n");
    let mut h = mddoc::cabecalho_jurisprudencia(&a.chave.titulo(), &manchete(&ementa), &a.link);
    marcas.fechar(&mut [&mut h.ementa, &mut resumo, &mut corpo]);
    (h, Some(resumo), corpo)
}

const CORTADO: &str =
    "[O PDF publicado pelo CERF/AP acaba antes da decisão: o texto está incompleto.]";

/// O 18/2023 (que o CERF republicou depois) e o 23/2022.
const DIVERGE: &str = "[A ementa diz que só uma parte da cobrança ficou, e a decisão não diz o mesmo: o texto publicado não deixa claro o resultado.]";

/// A decisão dá a cobrança por inteiro mantida ou cancelada, e a ementa diz que ficou uma parte.
fn diverge(ementa: &str, decisao: &str) -> bool {
    static EM_PARTE: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"(?i)\b(?:extin[çc][ãa]o|proced[êe]ncia) parcial\b|\bimposto remanescente\b")
            .unwrap()
    });
    resultado(decisao).is_some_and(|r| r.contains("procedente)") && !r.contains("em parte"))
        && EM_PARTE.is_match(ementa)
}

/// "Resultado: cobrança cancelada (lançamento improcedente). Recurso de ofício, julgado pelo CERF/AP em 10/03/2025. Votação:
/// por unanimidade."
fn primeira_linha(cabecalho: &[String], ementa: &str, decisao: &str) -> String {
    let diverge = diverge(ementa, decisao);
    let mut partes = vec![match resultado(decisao) {
        _ if diverge => format!("Decisão: {}. {DIVERGE}", sem_praxe(decisao)),
        Some(r) => format!("Resultado: {r}."),
        None if decisao.is_empty() => CORTADO.to_string(),
        None => format!("Decisão: {}.", sem_praxe(decisao)),
    }];
    let mut julgado = recurso(cabecalho).unwrap_or("Processo").to_string();
    julgado.push_str(
        if julgado.starts_with("Recursos") || julgado.starts_with("Embargos") {
            ", julgados pelo CERF/AP"
        } else {
            ", julgado pelo CERF/AP"
        },
    );
    if let Some(d) = data_do_julgamento(cabecalho) {
        julgado.push_str(&format!(" em {d}"));
    }
    partes.push(format!("{julgado}."));
    if let Some(v) = votacao(decisao) {
        partes.push(format!("Votação: {v}."));
    }
    partes.join(" ")
}

/// As palavras da decisão, sem o "Vistos, relatados e discutidos os presentes autos, o Conselho …, ".
fn sem_praxe(decisao: &str) -> String {
    static PRAXE: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"(?i)^vistos.{0,90}?Conselho Estadual de Recursos Fiscais(?: do(?: estado do)? Amapá)?(?:\s*[-–]?\s*CERF\s*[-/]\s*AP)?\s*,?\s*")
            .unwrap()
    });
    PRAXE
        .replace(decisao, "")
        .trim_end_matches(['.', ' '])
        .to_string()
}

/// O que a decisão diz da cobrança (D-CERFAP-8). `None` quando ela não o diz: só dá ou nega provimento, reforma "a Decisão
/// que julgou …" sem dizer o novo resultado, trata de um parecer da COTRI, ou são embargos.
fn resultado(decisao: &str) -> Option<&'static str> {
    const PECA: &str = r"(?:[ao] )?(?:presente |referid[ao] )?(?:a[çc][ãa]o fiscal|autos? de infra[çc][ãa]o|a\. ?i\.|ai\b|lan[çc]amento|notifica[çc][ãa]o de lan[çc]amento|nl\b|cr[ée]dito tribut[áa]rio|cobran[çc]a)";
    const DITO: &str = r"(parcialmente procedente|improcedente|procedente|nul[oa])\b";
    static JULGOU: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(&format!(
            r"(?:julg|declar|consider|decret|torna(?:ndo|r)\b)\w* (?:que |integralmente )?(?:{PECA}.{{0,90}}?\b{DITO}|{DITO}(?: por v[íi]cio.{{0,30}}?)? {PECA})|\b(improced[êe]ncia|nulidade)(?: absoluta)? d[ao] {PECA}|\b(anul)(?:ar|ando) {PECA}"
        ))
        .unwrap()
    });
    static DO_JULGAMENTO: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"nulidade d[oa] (?:julgamento|decis[ãa]o)|julgar nula a decis[ãa]o|para novo julgamento")
            .unwrap()
    });
    static MANTEM: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"\b(?:mant(?:er|endo)|confirma(?:r|ndo))\b").unwrap());
    static PARCIAL: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"parcial provimento|provimento parcial").unwrap());
    let d = decisao.to_lowercase();
    // O que vem depois de "a Decisão que" é o da JUPAF; o resto, o do CERF.
    let (da_jupaf, do_cerf): (Vec<_>, Vec<_>) = JULGOU
        .captures_iter(&d)
        .map(|c| {
            let m = c.get(0).unwrap();
            let dito = c.iter().skip(1).flatten().next().unwrap().as_str();
            (d[..m.start()].ends_with("que "), dito)
        })
        .partition(|(antigo, _)| *antigo);
    let dito = if let Some((_, dito)) = do_cerf.last() {
        // "Dar parcial provimento … decretando a improcedência do lançamento relativamente a …" não cancela tudo.
        if PARCIAL.is_match(&d) && !dito.contains("procedente") {
            return None;
        }
        dito
    } else if DO_JULGAMENTO.is_match(&d) {
        return Some("decisão de 1ª instância anulada; o processo volta à JUPAF");
    } else if MANTEM.is_match(&d) && !d.contains("reform") {
        da_jupaf.last()?.1
    } else {
        return None;
    };
    Some(match dito {
        "parcialmente procedente" => {
            "cobrança mantida em parte (lançamento parcialmente procedente)"
        }
        "procedente" => "cobrança mantida (lançamento procedente)",
        "improcedente" | "improcedência" => "cobrança cancelada (lançamento improcedente)",
        _ => "cobrança anulada (lançamento nulo)",
    })
}

/// O tipo do recurso, do 1º campo do cabeçalho que o diz ("RECURSO DE OFÍ/VOL. Nº: 003/2021"). O 31/2022 tem uma linha para
/// cada recurso.
fn recurso(cabecalho: &[String]) -> Option<&'static str> {
    let linhas: Vec<String> = cabecalho.iter().map(|l| l.to_uppercase()).collect();
    linhas.iter().find_map(|l| {
        if l.starts_with("EMBARGO") {
            Some("Embargos de declaração")
        } else if l.starts_with("PED") && l.contains("RECONS") {
            Some("Pedido de reconsideração")
        } else if l.starts_with("AGRAVO") {
            Some("Agravo")
        } else if !l.starts_with("RECUR") {
            None
        } else if l.contains("HIER") {
            Some("Recurso hierárquico")
        } else {
            let tem = |s: &str| {
                linhas
                    .iter()
                    .any(|l| l.starts_with("RECUR") && l.contains(s))
            };
            match (tem("OF"), tem("VOL")) {
                (true, true) => Some("Recursos de ofício e voluntário"),
                (true, false) => Some("Recurso de ofício"),
                (false, true) => Some("Recurso voluntário"),
                _ => None,
            }
        }
    })
}

/// A última data dos campos do julgamento, que pode ter começado numa sessão e acabado noutra.
fn data_do_julgamento(cabecalho: &[String]) -> Option<String> {
    static DATA: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"\b(\d{1,2})[/.](\d{1,2})[/.](\d{4}|\d{2})\b").unwrap());
    static DO_JULGAMENTO: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"(?i)^(?:DATA|IN[IÍ]CIO|CONCLUS|JULGAMENTO)").unwrap());
    let campo = cabecalho
        .iter()
        .rfind(|l| DO_JULGAMENTO.is_match(l) && DATA.is_match(l))?;
    let c = DATA.captures_iter(campo).last()?;
    let ano = if c[3].len() == 2 {
        format!("20{}", &c[3])
    } else {
        c[3].to_string()
    };
    Some(format!("{:0>2}/{:0>2}/{ano}", &c[1], &c[2]))
}

fn votacao(decisao: &str) -> Option<&'static str> {
    let d = decisao.to_lowercase();
    // "uninamidade" é como três acórdãos escrevem.
    if ["unanimidade", "uninamidade", "unânime"]
        .iter()
        .any(|u| d.contains(u))
    {
        Some("por unanimidade")
    } else if d.contains("maioria") {
        Some("por maioria")
    } else {
        None
    }
}

/// A manchete da ementa: as frases em maiúsculas do começo, até a 1ª em texto corrido.
fn manchete(ementa: &str) -> String {
    static CORRIDO: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\p{Ll}{2,}").unwrap());
    static ITEM: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"([.;:])(?:\s*\b\w{1,2}[.)-])+$").unwrap());
    let frases: Vec<&str> = ementa.split_inclusive(". ").map(str::trim).collect();
    let n = frases.iter().take_while(|f| !CORRIDO.is_match(f)).count();
    let m = ITEM.replace(&frases[..n].join(" "), "$1").into_owned();
    if m.chars().count() < 12 {
        return frases[..frases.len().min(n + 1)].join(" ");
    }
    m
}

#[cfg(test)]
mod tests {
    use super::*;

    // Texto real dos PDFs, cortado, com os nomes, os números dos processos, a placa e o CPF trocados por fictícios.
    /// A página do Diário depois de lida por colunas: o fim de um acórdão, o 6/2025 inteiro e o começo do 7/2025.
    const DIARIO: &str = include_str!("../tests/fixtures/ap-cerf-diario.txt");
    /// O documento avulso, de três páginas (`pdftotext -layout`).
    const AVULSO: &str = include_str!("../tests/fixtures/ap-cerf-avulso.txt");
    /// A pasta de um ano: um arquivo com o ano partido no nome e sem ".pdf", e a imagem solta.
    const PASTA: &str = include_str!("../tests/fixtures/ap-cerf-pasta.html");

    fn chave(numero: u32, ano: u32) -> Chave {
        Chave {
            ano,
            numero,
            letra: false,
        }
    }

    fn arquivo(numero: u32, ano: u32) -> Arquivo {
        Arquivo {
            chave: chave(numero, ano),
            link: format!("{SIGDOC}/public/verArquivo.jsf?token=t&tid={numero}"),
        }
    }

    /// (cabeçalho, resumo, corpo) do documento de um texto.
    fn doc(texto: &str, numero: u32, ano: u32) -> (DocHeader, String, String) {
        let ac = ler(texto, chave(numero, ano)).unwrap();
        let (h, r, c) = documento(&arquivo(numero, ano), &ac);
        (h, r.unwrap(), c)
    }

    // ───────────── a listagem ─────────────

    #[test]
    fn a_listagem_vai_da_pagina_do_cerf_as_pastas_de_2020_em_diante() {
        let raiz = "<a href=\"http://sigdoc.ap.gov.br/public/verPasta.jsf?token=outra\">Leis</a>\
                    <a href=\"http://sigdoc.ap.gov.br/public/verPasta.jsf?token=t\">Ac&oacute;rd&atilde;os</a>";
        let pasta = |ano: u32| {
            format!(
                "<a href='/public/verPasta.jsf;jsessionid=X.y?token=t&amp;tid=a{ano}'>{ano}</a>"
            )
        };
        let listagem = |url: &str| -> Result<String> {
            Ok(match url {
                PAGINA_DO_CERF => raiz.to_string(),
                "https://sigdoc.ap.gov.br/public/verPasta.jsf?token=t" => {
                    "<a href='//public/verPasta.jsf?token=t&tid=anos'>POR ANO</a>".to_string()
                }
                "https://sigdoc.ap.gov.br/public/verPasta.jsf?token=t&tid=anos" => {
                    [2019, 2026].map(pasta).concat()
                }
                "https://sigdoc.ap.gov.br/public/verPasta.jsf?token=t&tid=a2026" => {
                    // O arquivo de outro ano caiu na pasta errada.
                    format!(
                        "{PASTA}<a href='/public/verArquivo.jsf?token=token-ficticio&tid=f04'>004-2025.pdf</a>"
                    )
                }
                outra => bail!("página não esperada: {outra}"),
            })
        };
        let (arquivos, sem_numero) = listar(listagem).unwrap();
        let link = |tid: &str| {
            format!("https://sigdoc.ap.gov.br/public/verArquivo.jsf?token=token-ficticio&tid={tid}")
        };
        let com_letra = Chave {
            letra: true,
            ..chave(25, 2026)
        };
        assert_eq!(
            arquivos,
            [
                Arquivo {
                    chave: chave(3, 2026),
                    link: link("f01")
                },
                Arquivo {
                    chave: com_letra,
                    link: link("f02")
                },
            ]
        );
        assert_eq!(sem_numero, [link("f03"), link("f04")]);
        assert_eq!(com_letra.titulo(), "Acórdão CERF/AP nº 25-A/2026");
        // Sem a pasta, a rodada para.
        let e = listar(|_| Ok(String::new())).unwrap_err().to_string();
        assert!(e.contains("\"Acórdãos\""), "{e}");
    }

    #[test]
    fn a_chave_do_nome_do_arquivo() {
        for (nome, numero, ano) in [
            ("001-2020- HOSPITALAR FICTÍCIA - 0100012013-1.pdf", 1, 2020),
            ("Ac. 002-2021 TELEFONIA FICTÍCIA.pdf", 2, 2021),
            ("ACORDÃO - 06 - 202 1 - FICTÍCIA LTDA.pdf", 6, 2021),
        ] {
            assert_eq!(chave_do_nome(nome), Some(chave(numero, ano)), "{nome}");
        }
        assert_eq!(chave_do_nome("PAUTA DE JULGAMENTO.pdf"), None);
    }

    #[test]
    fn o_endereco_do_pdf_esta_na_pagina_do_arquivo() {
        let html = "<a href=\"/public/arquivo/00000000-0000-4000-8000-000000000001/download\" target=\"_blank\">Download</a>";
        assert_eq!(
            endereco_do_pdf(html).unwrap(),
            "https://sigdoc.ap.gov.br/public/arquivo/00000000-0000-4000-8000-000000000001/download"
        );
        assert!(endereco_do_pdf("<html>Erro</html>").is_err());
    }

    #[test]
    fn o_certificado_embutido_e_valido() {
        agente();
    }

    // ───────────── a rodada ─────────────

    #[test]
    fn cinco_falhas_seguidas_param_e_as_isoladas_ficam_fora_com_o_motivo() {
        let v: Vec<Arquivo> = (1..=9).map(|n| arquivo(n, 2025)).collect();
        let rodada = |falham: &'static [u32]| {
            ler_todos(&v, move |a| {
                if falham.contains(&a.chave.numero) {
                    bail!("HTTP 500")
                }
                Ok(DIARIO.replace("006/2025", &format!("{:03}/2025", a.chave.numero)))
            })
            .map(|(lidos, fora)| (lidos.len(), fora))
        };
        let (lidos, fora) = rodada(&[1, 2, 3, 4, 6]).unwrap();
        assert_eq!((lidos, fora.len()), (4, 5));
        assert!(fora[0].starts_with("Acórdão CERF/AP nº 1/2025: HTTP 500 (https://"));
        assert!(
            rodada(&[3, 4, 5, 6, 7])
                .unwrap_err()
                .to_string()
                .contains("em sequência")
        );
    }

    #[test]
    fn mais_de_dez_sem_o_proprio_acordao_param() {
        let rodada = |n: u32| {
            let v: Vec<Arquivo> = (100..100 + n).map(|n| arquivo(n, 2025)).collect();
            ler_todos(&v, |_| Ok(DIARIO.to_string())).map(|(_, fora)| fora.len())
        };
        assert_eq!(rodada(10).unwrap(), 10);
        assert!(
            rodada(11)
                .unwrap_err()
                .to_string()
                .contains("o formato mudou")
        );
    }

    #[test]
    fn o_acordao_inteiro_na_pagina_de_outro_arquivo_entra_com_o_link_dela() {
        // O arquivo do 6 traz outra página, e o do 7 traz os dois. O 9 só está cortado, no do 8; o 10 não veio.
        let v: Vec<Arquivo> = (6..=10).map(|n| arquivo(n, 2025)).collect();
        let (lidos, fora) = ler_todos(&v, |a| match a.chave.numero {
            7 => Ok(DIARIO.to_string()),
            8 => Ok(DIARIO
                .replace("006/2025", "010/2025")
                .replace("007/2025", "009/2025")),
            10 => bail!("HTTP 500"),
            _ => Ok("PORTARIA Nº 1".to_string()),
        })
        .unwrap();
        let lidos: Vec<(u32, String)> = lidos
            .into_iter()
            .map(|(a, _)| (a.chave.numero, a.link))
            .collect();
        let do_7 = arquivo(7, 2025).link;
        assert_eq!(lidos, [(7, do_7.clone()), (6, do_7)]);
        assert_eq!(fora.len(), 3, "{fora:?}");
        assert!(fora[1].starts_with("Acórdão CERF/AP nº 8/2025: o acórdão não está no PDF"));
    }

    // ───────────── o texto ─────────────

    #[test]
    fn o_acordao_da_pagina_do_diario() {
        let (h, resumo, corpo) = doc(DIARIO, 6, 2025);
        assert_eq!(h.titulo, "Acórdão CERF/AP nº 6/2025");
        assert_eq!(
            h.ementa,
            "ICMS SUBSTITUIÇÃO TRIBUTÁRIA. AUTO DE INFRAÇÃO. ENCERRAMENTO DE FASE. APLICAÇÃO DA SÚMULA 03 - CERF/AP. \
             IMPROCEDÊNCIA."
        );
        assert_eq!((h.link, h.trilha.as_str()), (arquivo(6, 2025).link, ""));
        assert!(
            resumo.starts_with(
                "Resultado: cobrança cancelada (lançamento improcedente). Recurso de ofício, julgado pelo CERF/AP em \
                 26/02/2025. Votação: por unanimidade.\n\nICMS SUBSTITUIÇÃO TRIBUTÁRIA."
            ),
            "{resumo}"
        );
        // O vizinho, o cabeçalho do Diário no meio, a citação que parece título, quem participou e as assinaturas.
        assert_eq!(
            corpo,
            "Acórdão CERF/AP nº 6/2025\nRECURSO DE OFÍCIO: 004/2025\nPROCESSO: 0100012018-6\nA. I. Nº: 9001/2018-00\n\
             REC: a Fazenda Pública Estadual\nINT: o contribuinte\nRELATOR: PEDRO EXEMPLO NEVES\n\
             DATA DO JULGAMENTO: 26/02/2025\n\nEMENTA: ICMS SUBSTITUIÇÃO TRIBUTÁRIA. AUTO DE INFRAÇÃO. ENCERRAMENTO DE \
             FASE. APLICAÇÃO DA SÚMULA 03 - CERF/AP. IMPROCEDÊNCIA. 1. Aplicação do enunciado da súmula 03 do CERF/ AP, \
             citado no acórdão ACÓRDÃO Nº 020/2024 e no recurso de [NOME OMITIDO], CPF [CPF 1], sobre o veículo de \
             placa [PLACA OMITIDA], impõe-se a verdade material. 2. Improcedência da ação fiscal, uma vez constatado o \
             pagamento.\n\nACÓRDÃO\nVistos, relatados, e discutidos os presentes autos, o Conselho Estadual de Recursos \
             Fiscais CERF/AP, por unanimidade de votos de seus membros, conheceu do Recurso de Ofício, para, no mérito, \
             negar-lhe provimento, mantendo a Decisão de nº 934/2020 - JUPAF, que julgou improcedente a Ação Fiscal."
        );
        assert!(!resumo.contains("SICRANO") && !resumo.contains("Sicrano"));
    }

    #[test]
    fn o_documento_avulso_sem_o_timbre_e_o_numero_da_pagina() {
        let (_, resumo, corpo) = doc(AVULSO, 15, 2021);
        assert!(resumo.starts_with(
            "Resultado: cobrança anulada (lançamento nulo). Recursos de ofício e voluntário, julgados pelo CERF/AP em \
             14/03/2018. Votação: por maioria."
        ));
        assert!(
            corpo.contains("RECORRENTE/RECORRIDA: a Fazenda Pública Estadual e o contribuinte\n")
        );
        assert!(corpo.contains(
            "descabe nulidade. 2) Impõe-se a nulidade, por erro formal.\n\nACÓRDÃO\nVistos"
        ));
        assert!(corpo.ends_with("e confirmar a Decisão de nº 924/2016 – JUPAF, que julgou nula a ação fiscal por vício formal."));
        assert!(!corpo.contains("FICTÍCIA"));
    }

    #[test]
    fn o_acordao_que_nao_esta_na_pagina_nao_e_adivinhado() {
        let e = ler(DIARIO, chave(23, 2025)).unwrap_err().to_string();
        assert!(
            e.contains("Acórdão CERF/AP nº 6/2025, Acórdão CERF/AP nº 7/2025"),
            "{e}"
        );
        // O mesmo número com letra é outro acórdão.
        assert!(
            ler(
                DIARIO,
                Chave {
                    letra: true,
                    ..chave(6, 2025)
                }
            )
            .is_err()
        );
        assert!(
            ler(
                &DIARIO.replace("006/2025", "006-A/2025"),
                Chave {
                    letra: true,
                    ..chave(6, 2025)
                }
            )
            .is_ok()
        );
    }

    #[test]
    fn as_formas_do_titulo() {
        for titulo in [
            "ACÓRDÃO: Nº 042/2026",
            "ACORDÃO N°: 042/2026",
            "ACÓRDÃO’: 0042/2026",
            "ACÓRDÃO      042/2026",
            "ACÓRDÃO Nº 042/26",
        ] {
            let ls = [titulo.to_string(), "PROCESSO: 1".to_string()];
            assert_eq!(titulo_em(&ls, 0), Some(chave(42, 2026)), "{titulo}");
        }
        for citacao in [
            "ACORDÃO Nº 042/2026 - CERF",
            "ACÓRDÃO",
            "conforme o Acórdão nº 042/2026",
        ] {
            let ls = [citacao.to_string(), "PROCESSO: 1".to_string()];
            assert_eq!(titulo_em(&ls, 0), None, "{citacao}");
        }
    }

    #[test]
    fn o_acordao_cortado_na_origem_entra_com_o_aviso() {
        let (h, resumo, corpo) = doc(DIARIO, 7, 2025);
        assert_eq!(h.ementa, "ICMS/DIFERENCIAL DE ALÍQUOTA. NULIDADE.");
        assert!(resumo.starts_with(&format!(
            "{CORTADO} Recurso de ofício, julgado pelo CERF/AP em 07/03/2025.\n\n"
        )));
        assert!(
            corpo.ends_with(&format!("que não está no\n\nACÓRDÃO\n{CORTADO}")),
            "{corpo}"
        );
    }

    #[test]
    fn sem_o_rotulo_a_ementa_comeca_depois_da_data() {
        let certo = ler(DIARIO, chave(6, 2025)).unwrap();
        assert_eq!(
            ler(&DIARIO.replace("EMENTA:\n", ""), chave(6, 2025)).unwrap(),
            certo
        );
        // A data na linha de baixo do rótulo.
        let t = DIARIO.replace("EMENTA:\n", "").replace(
            "DATA DO JULGAMENTO: 26/02/2025",
            "DATA DO JULGAMENTO:\n26/02/2025",
        );
        assert_eq!(ler(&t, chave(6, 2025)).unwrap(), certo);
        // O "DE" do nome da parte que a leitura por colunas deixa cair ali.
        let t = DIARIO.replace("EMENTA:\n", "DE\n");
        assert_eq!(ler(&t, chave(6, 2025)).unwrap(), certo);
    }

    #[test]
    fn sem_o_cabecalho_a_pagina_dele_vem_por_faixas_e_as_outras_por_colunas() {
        // O 33/2022: na página de uma coluna lida como duas, o cabeçalho cai antes do título.
        let (antes, resto) = DIARIO.split_once("ACORDÃO: 006/2025\n").unwrap();
        let (cabecalho, resto) = resto.split_once("EMENTA:").unwrap();
        let (ementa, decisao) = resto.split_once("Vistos").unwrap();
        let colunas =
            format!("{antes}{cabecalho}ACORDÃO: 006/2025\nEMENTA:{ementa}\n\u{c}Vistos{decisao}");
        let e = ler(&colunas, chave(6, 2025)).unwrap_err().to_string();
        assert_eq!(e, "sem o cabeçalho");
        let faixas = format!(
            "{antes}ACORDÃO: 006/2025\n{cabecalho}EMENTA:{ementa}\n\u{c}Vistos, texto das duas colunas misturado"
        );
        let texto = com_uma_pagina_em_faixas(&colunas, &faixas, chave(6, 2025)).unwrap();
        assert_eq!(
            ler(&texto, chave(6, 2025)).unwrap(),
            ler(DIARIO, chave(6, 2025)).unwrap()
        );
        assert_eq!(
            com_uma_pagina_em_faixas(DIARIO, DIARIO, chave(23, 2025)),
            None
        );
    }

    #[test]
    fn o_ato_vizinho_depois_do_fim_da_publicacao_nao_entra() {
        // Sem o "Participaram", quem fecha a decisão é a marca, o protocolo ou a assinatura do presidente.
        let certo = ler(DIARIO, chave(6, 2025)).unwrap();
        let (antes, resto) = DIARIO
            .split_once(
                "Participaram do julgamento o Presidente do CERF/AP,\nMário Exemplo Lima; Pedro",
            )
            .unwrap();
        let (_, depois) = resto.split_once("Protocolo 10382\n").unwrap();
        for fim in [
            "<#E.G.B#10382#132#10468/>",
            "Protocolo 10382",
            "Presidente do CERF/AP",
        ] {
            let t = format!("{antes}{fim}\nPORTARIA Nº 1 DO ÓRGÃO VIZINHO\n{depois}");
            assert_eq!(ler(&t, chave(6, 2025)).unwrap(), certo, "{fim}");
        }
    }

    #[test]
    fn a_pessoa_que_a_decisao_apresenta_sai_tambem_da_ementa() {
        let ac = Acordao {
            cabecalho: vec!["PROCESSO: 1, do CPF 111.444.777-35".into()],
            partes: vec![],
            ementa: "ICMS. AUTUAÇÃO DE BELTRANA EXEMPLO DIAS, CPF 123.456.789-09.".into(),
            decisao: "Vistos, manteve a exigência do sócio Beltrana Exemplo Dias.".into(),
        };
        let (h, resumo, corpo) = documento(&arquivo(1, 2024), &ac);
        let resumo = resumo.unwrap();
        for campo in [&h.ementa, &resumo, &corpo] {
            assert!(campo.contains("DE [NOME OMITIDO], CPF [CPF 1]"), "{campo}");
        }
        // A conta é uma só, e começa na ementa.
        assert!(corpo.contains("PROCESSO: 1, do CPF [CPF 2]\n"), "{corpo}");
        let tudo = format!("{}{resumo}{corpo}", h.ementa).to_uppercase();
        assert!(
            tudo.contains("[NOME OMITIDO]") && !tudo.contains("BELTRANA"),
            "{tudo}"
        );
    }

    #[test]
    fn a_manchete_nao_corta_o_cpf_partido_na_linha() {
        let ac = Acordao {
            cabecalho: vec![],
            partes: vec![],
            ementa: "ICMS. MULTA DO CPF 529.982. 247-25 mantida.".into(),
            decisao: "Vistos, manteve a multa.".into(),
        };
        let (h, ..) = documento(&arquivo(1, 2024), &ac);
        assert_eq!(h.ementa, "ICMS. MULTA DO CPF [CPF 1] mantida.");
    }

    #[test]
    fn sem_o_vistos_a_decisao_comeca_depois_do_acordao() {
        let t = DIARIO.replace(
            "Vistos, relatados, e discutidos os presentes autos, o\n",
            "ACORDAM os membros do\n",
        );
        let ac = ler(&t, chave(6, 2025)).unwrap();
        assert!(
            ac.decisao.starts_with("ACORDAM os membros do Conselho"),
            "{}",
            ac.decisao
        );
        assert!(ac.ementa.ends_with("uma vez constatado o pagamento."));
    }

    #[test]
    fn o_rodape_do_diario_de_2022_no_meio_da_frase_sai() {
        let t = DIARIO.replace(
            "CERF/AP, por\nunanimidade",
            "CERF/AP, por\nPoder\n\nExecutivo\n\nImprensa Seção\n\nOﬁ cial\n\n02\n\nunanimidade",
        );
        assert_ne!(t, DIARIO);
        assert_eq!(
            ler(&t, chave(6, 2025)).unwrap(),
            ler(DIARIO, chave(6, 2025)).unwrap()
        );
    }

    // ───────────── o cabeçalho ─────────────

    fn cabecalho_de(ls: &[&str]) -> Vec<String> {
        cabecalho(&ls.iter().map(|l| l.to_string()).collect::<Vec<_>>()).0
    }

    #[test]
    fn as_partes_viram_o_papel_e_o_que_as_identifica_sai() {
        assert_eq!(
            cabecalho_de(&[
                "PROCESSO Nº: 010001-1",
                "INSC. ESTADUAL Nº: 03.000001-0",
                "REC.: FAZENDA PÚBLICA ESTADUAL E DISTRIBUIDORA",
                "FICTÍCIA LTDA",
                "CNPJ/MF: 11.222.333/0001-81",
                "CPF Nº 123.456.789-09",
                "A RECORRIDA: FAZENDA ESTADUAL.",
                "INT.: FICTÍCIA CONSTRUÇÕES LTDA",
                "RELATOR: PEDRO EXEMPLO",
                "NEVES",
            ]),
            [
                "PROCESSO Nº: 010001-1",
                "REC: a Fazenda Pública Estadual e o contribuinte",
                "RECORRIDA: a Fazenda Pública Estadual",
                "INT: o contribuinte",
                "RELATOR: PEDRO EXEMPLO NEVES",
            ]
        );
    }

    #[test]
    fn a_parte_na_linha_de_outro_campo_tambem_vira_o_papel() {
        // O 18/2023.
        assert_eq!(
            cabecalho_de(&[
                "AI N°9001.11.00000041/2020-RECORRENTE:",
                "FAZENDA PÚBLICA ESTADUAL",
                "PROCESSO: 1 INTERESSADA: FULANA EXEMPLO DIAS",
            ]),
            [
                "AI N°9001.11.00000041/2020",
                "RECORRENTE: a Fazenda Pública Estadual",
                "PROCESSO: 1",
                "INTERESSADA: o contribuinte",
            ]
        );
    }

    #[test]
    fn no_cabecalho_em_tabela_o_nome_vem_acima_do_rotulo() {
        assert_eq!(
            cabecalho_de(&[
                "RECORRENTE: FAZENDA PÚBLICA ESTADUAL",
                "CENTRAIS FICTÍCIAS DO",
                "INTERESSADA:",
                "NORTE S/A"
            ]),
            [
                "RECORRENTE: a Fazenda Pública Estadual",
                "INTERESSADA: o contribuinte"
            ]
        );
        assert_eq!(
            cabecalho_de(&[
                "REC.: FAZENDA PÚBLICA ESTADUAL E MEDICAMENTOS",
                "FICTÍCIOS LTDA",
                "RECORRIDA:",
                "FAZENDA",
                "PÚBLICA"
            ]),
            [
                "REC: a Fazenda Pública Estadual e o contribuinte",
                "RECORRIDA: a Fazenda Pública Estadual"
            ]
        );
    }

    #[test]
    fn o_ato_vizinho_no_meio_do_cabecalho_sai() {
        // O 32/2024: a marca aberta de outro ato não encerra o acórdão.
        let t = DIARIO.replace(
            "RELATOR: PEDRO",
            "Secretaria de Infraestrutura\n<#E.G.B#10830#49#1682>\nPORTARIA ( P ) Nº 494/2024 - SEINF\nRESOLVE:\nRELATOR: PEDRO",
        );
        assert_eq!(doc(&t, 6, 2025).2, doc(DIARIO, 6, 2025).2);
    }

    #[test]
    fn a_firma_individual_com_o_nome_por_extenso_e_o_cid_saem() {
        let ac = Acordao {
            cabecalho: vec![],
            partes: vec!["FULANA DAS G. S. EXEMPLO-ME".into()],
            ementa: "ICMS. 1 - Devido pela empresa FULANA DAS GRAÇAS S. EXEMPLO - ME, e não pela FICTÍCIA LTDA. Laudo médico \
                     - CID H54.4 e CID N18 - insuficiência."
                .into(),
            decisao: String::new(),
        };
        let (_, _, corpo) = documento(&arquivo(1, 2024), &ac);
        assert!(
            corpo.contains(
                "pela empresa [NOME OMITIDO] - ME, e não pela FICTÍCIA LTDA. Laudo médico - [CID omitido] e [CID omitido] - \
                 insuficiência."
            ),
            "{corpo}"
        );
    }

    #[test]
    fn o_tipo_do_recurso_e_a_data() {
        let r = |l: &str| recurso(&[l.to_string()]);
        for (linha, esperado) in [
            (
                "RECURSO DE OFÍ/VOL. Nº: 003/2021",
                Some("Recursos de ofício e voluntário"),
            ),
            ("RECURSO DE OFICIO: 1/2022", Some("Recurso de ofício")),
            ("RECURSO VOLUTÁRIO: Nº 010/2024", Some("Recurso voluntário")),
            (
                "RECURSO VOLUNTÁRIO HIERÁRQUICO N° 001/2020",
                Some("Recurso hierárquico"),
            ),
            (
                "EMBARGO DE DECLARAÇÃO: 001/2024",
                Some("Embargos de declaração"),
            ),
            (
                "PEDIDO DE RECONSIDERAÇÃO: 1/2023",
                Some("Pedido de reconsideração"),
            ),
            ("PEDIDO DE REGIME ESPECIAL.", None),
            ("PROCESSO: 1", None),
        ] {
            assert_eq!(r(linha), esperado, "{linha}");
        }
        let duas = [
            "RECURSO DE OFÍCIO: 005/2022".to_string(),
            "RECURSO VOLUNTÁIO: 005/2022".to_string(),
        ];
        assert_eq!(recurso(&duas), Some("Recursos de ofício e voluntário"));
        let d =
            |ls: &[&str]| data_do_julgamento(&ls.iter().map(|l| l.to_string()).collect::<Vec<_>>());
        // O julgamento em duas sessões vale pela última; o recurso não tem data.
        assert_eq!(
            d(&[
                "INICIO DO JULGAMENTO: 18/04/2023",
                "CONCLUSÃO DO",
                "JULGAMENTO: 4/8/23",
                "RECURSO: 01/02/2023"
            ])
            .as_deref(),
            Some("04/08/2023")
        );
        assert_eq!(
            d(&["DATA DO 04/04/2024", "JULGAMENTO"]).as_deref(),
            Some("04/04/2024")
        );
    }

    // ───────────── o resultado ─────────────

    #[test]
    fn o_resultado_e_o_que_a_decisao_diz_da_cobranca() {
        const CANCELADA: Option<&str> = Some("cobrança cancelada (lançamento improcedente)");
        const EM_PARTE: Option<&str> =
            Some("cobrança mantida em parte (lançamento parcialmente procedente)");
        const MANTIDA: Option<&str> = Some("cobrança mantida (lançamento procedente)");
        const ANULADA: Option<&str> = Some("cobrança anulada (lançamento nulo)");
        const JULGAMENTO: Option<&str> =
            Some("decisão de 1ª instância anulada; o processo volta à JUPAF");
        for (decisao, esperado) in [
            // (a) a decisão da JUPAF que fica.
            (
                "negar-lhe provimento, mantendo a Decisão nº 1/2019-JUPAF que julgou a ação fiscal improcedente",
                CANCELADA,
            ),
            (
                "negar-lhe provimento e manter a Decisão nº 1-JUPAF, que declarou parcialmente procedente a ação fiscal",
                EM_PARTE,
            ),
            (
                "negar-lhe provimento, mantendo integralmente a Decisão que julgou o Auto de Infração nº 109.1/2020 parcialmente procedente",
                EM_PARTE,
            ),
            (
                "negar-lhe provimento, confirmar a Decisão que julgou procedente o Auto de Infração de nº 1",
                MANTIDA,
            ),
            (
                "negar-lhe provimento, mantendo a Decisão que declarou nula a NL nº 1, por vício formal",
                ANULADA,
            ),
            // (b) o que o CERF declara, e vale mais que o "que julgou".
            (
                "dar-lhe provimento, reformando a Decisão que declarou a ação fiscal parcialmente procedente, decretar nula por vício formal a Notificação de Lançamento nº 1",
                ANULADA,
            ),
            (
                "dar-lhe provimento e reformar a Decisão nº 1, para declarar improcedente a Notificação de Lançamento n° 1",
                CANCELADA,
            ),
            (
                "dar provimento parcial e reformar a Decisão, declarando o auto de infração nº 1 parcialmente procedente",
                EM_PARTE,
            ),
            (
                "negar-lhe provimento, mantendo a Decisão para declarar procedente a cobrança realizada por meio do A.I. n° 1",
                MANTIDA,
            ),
            (
                "dar-lhe provimento, pela nulidade do Auto de Infração por vício formal",
                ANULADA,
            ),
            (
                "dar-lhe provimento e anular o Auto de Infração nº 1 e consequentemente anular também a decisão da JUPAF que declarou procedente a ação fiscal",
                ANULADA,
            ),
            // (c) o julgamento anulado: a cobrança não foi decidida.
            (
                "reconhecer de ofício a nulidade do julgamento de 1ª instância administrativa, devendo os autos retornarem àquela instância",
                JULGAMENTO,
            ),
            (
                "dar-lhe provimento, e julgar nula a Decisão da JUPAF, devendo os autos retornarem àquela instância",
                JULGAMENTO,
            ),
            // O resultado antigo, ou nenhum.
            (
                "dar-lhe provimento, contra a Decisão que julgou a ação fiscal improcedente",
                None,
            ),
            (
                "dar-lhe parcial provimento, reformando a Decisão que julgou a ação fiscal improcedente",
                None,
            ),
            (
                "dar-lhe provimento parcial, reformando a Decisão, decretando a improcedência do lançamento relativamente ao ICMS-ST, mantendo-se a exigência do restante",
                None,
            ),
            (
                "negar-lhe provimento, mantendo a Decisão nº 1/2018-JUPAF em todos os seus termos",
                None,
            ),
            (
                "negar-lhe provimento, mantendo o Parecer que julgou improcedente o pedido de regime especial",
                None,
            ),
            (
                "reconhecer a nulidade da intimação do auto de infração",
                None,
            ),
        ] {
            assert_eq!(resultado(decisao), esperado, "{decisao}");
        }
    }

    #[test]
    fn a_ementa_que_deixa_uma_parte_da_cobranca_desfaz_o_resultado_inteiro() {
        let t = DIARIO.replace(
            "2. Improcedência da ação fiscal, uma vez",
            "2. Extinção parcial do crédito, uma vez",
        );
        let (_, resumo, corpo) = doc(&t, 6, 2025);
        assert!(resumo.starts_with("Decisão: por unanimidade"), "{resumo}");
        assert!(resumo.contains(&format!(
            "que julgou improcedente a Ação Fiscal. {DIVERGE} Recurso de ofício"
        )));
        assert!(corpo.ends_with(&format!("improcedente a Ação Fiscal.\n\n{DIVERGE}")));
        let julgou = |r: &str| format!("mantendo a Decisão que julgou a ação fiscal {r}");
        for (ementa, r, esperado) in [
            ("4) EXISTÊNCIA DE IMPOSTO REMANESCENTE.", "procedente", true),
            ("Comprovada a procedência parcial", "improcedente", true),
            ("Procedência parcial.", "parcialmente procedente", false),
            ("Extinção parcial.", "nula", false),
            ("Extinção do crédito remanescente.", "improcedente", false),
        ] {
            assert_eq!(diverge(ementa, &julgou(r)), esperado, "{ementa} {r}");
        }
    }

    #[test]
    fn a_manchete_que_a_minuscula_corta_cedo_leva_a_frase_seguinte() {
        assert_eq!(
            manchete("ICMS. ISENÇÃO POR PATOLOGIA ([CID omitido] - EXEMPLO). Não há amparo."),
            "ICMS. ISENÇÃO POR PATOLOGIA ([CID omitido] - EXEMPLO)."
        );
    }

    #[test]
    fn a_votacao() {
        for (decisao, esperado) in [
            ("por unanimidade de votos", Some("por unanimidade")),
            ("por uninamidade de votos", Some("por unanimidade")),
            ("por maioria de votos", Some("por maioria")),
            ("conheceu do recurso", None),
        ] {
            assert_eq!(votacao(decisao), esperado, "{decisao}");
        }
    }

    #[test]
    fn sem_o_resultado_o_resumo_traz_as_palavras_da_decisao() {
        let t = DIARIO.replace(
            ", que julgou\nimprocedente a Ação Fiscal",
            " em todos os seus termos",
        );
        let (_, resumo, _) = doc(&t, 6, 2025);
        assert!(
            resumo.starts_with(
                "Decisão: por unanimidade de votos de seus membros, conheceu do Recurso de Ofício, para, no mérito, \
                 negar-lhe provimento, mantendo a Decisão de nº 934/2020 - JUPAF em todos os seus termos. Recurso de ofício"
            ),
            "{resumo}"
        );
    }
}
