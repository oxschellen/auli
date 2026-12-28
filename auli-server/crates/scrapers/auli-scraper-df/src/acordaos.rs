//! acordaos — os acórdãos do Tribunal Administrativo de Recursos Fiscais do Distrito Federal (TARF/DF), a segunda
//! instância administrativa do DF (o par do TARF do RS, do TAT de SC e do MS, do CCRF do PR, do TIT de SP, do CCMG de
//! MG, do TATE de PE, do CCMT de MT e do CERF do ES), e as súmulas vigentes do Tribunal. Estudo e decisões
//! D-TARFDF-1..12: `docs/ESTUDO-DF-Acordaos.md`.
//!
//! FONTE (D-TARFDF-2, D-TARFDF-10) — a consulta de acórdãos da Receita do DF: a lista
//! `TelaSaidaListaAcordaos.cfm`, uma por órgão (1ª Câmara, 2ª Câmara, Pleno) e ano, inteira numa página
//! (`NumeroResultados=1000`), e a página de cada acórdão, `TelaSaidaAcordao.cfm`. O host derruba o `ureq` (WAF por
//! impressão TLS, como nos serviços): tudo vai pelo curl do kit. As listas vão à rede em toda rodada (o ano anterior,
//! e às vezes três anos atrás, ainda recebe acórdãos). A página só é pedida para o acórdão que ainda não está na
//! árvore, e o cache guarda só o trecho do acórdão (sem o menu do site, ~4 KB em vez de ~56 KB). As súmulas vêm da
//! página de súmulas do portal do TARF, que manda o intermediário TLS errado: o `ureq` leva o certo embutido.
//!
//! RECORTE (D-TARFDF-1, D-TARFDF-6, D-TARFDF-10) — os acórdãos de número de 2020 em diante (o ano do número, não o do
//! julgamento), com todos os tipos de recurso; as súmulas vigentes, sem as canceladas e as revogadas.
//!
//! IDENTIDADE (D-TARFDF-3, D-TARFDF-4, D-TARFDF-5) — (órgão, número, ano) da URL, conferida com o título da página
//! ("ACÓRDÃO DA 1a. CÂMARA No. 173 / 2024"). O título é `Acórdão TARF/DF 1ª Câmara nº 173/2024`, e a súmula `Súmula
//! TARF/DF nº 12/2025`. A página que repete o acórdão uma vez por recurso julgado junto vira um documento, com os
//! recursos listados.
//!
//! DOCUMENTO (D-TARFDF-7, D-TARFDF-8, D-TARFDF-11) — `ementa` = a manchete em maiúsculas da ementa (ou, sem ela, a 1ª
//! frase); `## resumo` = os recursos, o órgão, as datas, quem recorreu e a votação, a ementa e a decisão, sem LLM;
//! `## corpo` = o cabeçalho, a ementa e a decisão. Saem as assinaturas e a nota "(Publicado no DODF…)" da decisão. O
//! resultado não é traduzido: "provido" fala do recurso, e o recurso pode ser de qualquer lado. O `link` é a página do
//! acórdão.
//!
//! PARTES (D-TARFDF-9) — os nomes das partes e dos advogados não são gravados: "Recorrentes" e "Recorridas" viram "o
//! contribuinte" ou "a Fazenda Pública do Distrito Federal", e a linha "Advogado" sai. Um rótulo de cabeçalho que a
//! leitura não conhece também sai (pode nomear uma parte), e a rodada avisa. O nome de uma pessoa que a ementa ou a
//! decisão repetem ("do contribuinte FULANO DE TAL") vira "[NOME OMITIDO]"; o de empresa fica no texto. A placa de um
//! veículo vira "[PLACA OMITIDA]".
//!
//! GUARDAS — a rodada lê tudo antes de gravar e junta numa lista o que não reconheceu: a lista sem a contagem, com
//! menos ou mais acórdãos do que anuncia, ou com acórdão de outro órgão ou ano; a lista vazia (salvo no ano corrente);
//! a página sem o título, com o título de outro acórdão, sem a ementa, sem a decisão, com texto depois da decisão que
//! não é assinatura, ou com cópias que diferem fora da linha "Recurso"; a súmula que não se lê, ou a mesma súmula com
//! textos diferentes. Com a lista não vazia, nada é gravado. O cache fica, e a rodada seguinte não volta à rede para a
//! página que já veio.

use std::collections::BTreeMap;
use std::collections::btree_map::Entry;
use std::path::Path;
use std::sync::LazyLock;
use std::thread::sleep;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use anyhow::{Context, Result, anyhow, bail};
use regex::Regex;
use ureq::tls::{Certificate, RootCerts, TlsConfig};

use auli_contract::mddoc::{self, DocHeader};
use auli_scraper_kit::cache;
use auli_scraper_kit::html::{Opcoes, html_para_texto};
use auli_scraper_kit::http::GetOpts;
use auli_scraper_kit::pessoais::{Marcas, pessoas, sem_dados_pessoais};

const LISTA: &str =
    "https://www.receita.fazenda.df.gov.br/aplicacoes/tarf/TelaSaidaListaAcordaos.cfm";
const ACORDAO: &str = "https://www.receita.fazenda.df.gov.br/aplicacoes/tarf/TelaSaidaAcordao.cfm";
const SUMULAS: &str = "https://tarf.economia.df.gov.br/jurisprudencia/sumulas";
const DOCS_DIR: &str = "../data/df/docs/acordaos";
const CACHE: &str = "acordaos";
/// Antes de cada pedido (D-FROTA-ROBOTS).
const CORTESIA: Duration = Duration::from_secs(1);
const TENTATIVAS: u32 = 3;
const ESPERA: Duration = Duration::from_secs(5);
/// O corte de ano dos acórdãos (D-TARFDF-1), no ano do número; as súmulas não têm corte.
const ANO_MINIMO: u32 = 2020;
const LOG: &str = "DF acórdãos";
/// Os órgãos: o código da URL (`CamaraAcordao`, `Camara`) e o nome no título.
const ORGAOS: [(&str, &str); 3] = [("1", "1ª Câmara"), ("2", "2ª Câmara"), ("P", "Pleno")];

/// O intermediário Let's Encrypt YR2 (válido até 02/09/2028), que emitiu o certificado do `tarf.economia.df.gov.br`.
/// O servidor manda o R12 no lugar dele, e nem o curl nem o rustls acham a cadeia (o navegador acha pelo AIA). Embutido
/// como âncora, como o R36 do AC. Baixado de `http://yr2.i.lencr.org/`; SHA-256
/// 23:8B:85:A0:09:9C:65:B9:70:47:7D:57:24:F1:A1:D4:75:CE:50:58:CF:FE:4E:FA:87:33:89:9B:DB:86:3C:47.
const LETS_ENCRYPT_YR2_PEM: &str = "-----BEGIN CERTIFICATE-----
MIIE2jCCAsKgAwIBAgIQTr0klH4k05SALYSlL9WzGTANBgkqhkiG9w0BAQsFADAu
MQswCQYDVQQGEwJVUzENMAsGA1UEChMESVNSRzEQMA4GA1UEAxMHUm9vdCBZUjAe
Fw0yNTA5MDMwMDAwMDBaFw0yODA5MDIyMzU5NTlaMDMxCzAJBgNVBAYTAlVTMRYw
FAYDVQQKEw1MZXQncyBFbmNyeXB0MQwwCgYDVQQDEwNZUjIwggEiMA0GCSqGSIb3
DQEBAQUAA4IBDwAwggEKAoIBAQDZ0LxwBppqh84luqMerV/eeL/fXQ7mLQQv1Lnp
WKZbyvGpx6wh6AfnslAnF6ewTkcHA+gSOoBvm3Dfm06AuGiF+KRut4fAcowqnAQQ
CW98+QPP/eOv/wug7Iyk4NkOxf2I6g2f55T6nJoOTLFcukeRq80JGQEYan+dPFr9
OGUgQK2hGKgNkW87pappsOAuUJcroYhRt5uUis4qaZireiseu32gzDJNBAiKtsvd
6HX4v25bpkRNcS/B/Gtc9kVbUpD+2PLPxdei3Tim55k4tfAEXwD2qyiPTxrTNq6l
N+AMr5g2c1dNqkOTwjxeV6L5lpP1rGiYvLnRaPlOqyZRPW+5AgMBAAGjge4wgesw
DgYDVR0PAQH/BAQDAgGGMBMGA1UdJQQMMAoGCCsGAQUFBwMBMBIGA1UdEwEB/wQI
MAYBAf8CAQAwHQYDVR0OBBYEFEAVLSZ57TIgnt+ach3WMh+BDIEMMB8GA1UdIwQY
MBaAFN7nW2DQIm1AKH0/DQH+pLVStFGUMDIGCCsGAQUFBwEBBCYwJDAiBggrBgEF
BQcwAoYWaHR0cDovL3lyLmkubGVuY3Iub3JnLzATBgNVHSAEDDAKMAgGBmeBDAEC
ATAnBgNVHR8EIDAeMBygGqAYhhZodHRwOi8veXIuYy5sZW5jci5vcmcvMA0GCSqG
SIb3DQEBCwUAA4ICAQB0ZUQWZ9/Yn9COEpo+JfecMnB0h0vwDm/M66IqXqw3LoaL
mx9lZvRTeDIS67PUeI3yCA2W6PKRD0/FE/G57lOmS+Xy5AaaL00ICGOqjNcCaMWW
8o8nevHOd4i4lqgtznE/28QwlcdJyF8yBiWHpnyjhEpmNWJURgOCOg2xpwRMBCsj
MScqYPtOhBeuYQvSwAEeTML2Ukh6uGuX4E14q65Ja8cdjF5bAldnP1eE4FBaAwsZ
G2fOqqrKV03Y85Nw2btedP1AtliQuJZs/Jo/gXxXdc7LrH3McgnpnbTiAncX7yES
hP6kzQejllqMCIt52HOjxDGWafS7Xw+DKwqmH+Eqy8dcbOuag/1AYlQoKNVK3F5q
Hh6tEDiMqQcLIibGKteE6iHo4A/bIScbzrhXUYuism42ZYzmc48FMVIH3qy4L84E
TdAH2gtxw0PAhvRVXp8HP7wfngpzsN/8xOTpeRSbM4+Qbc56G6+Bifmv6sk1ieQb
NA3wJdl4DDUuQSV8hBgx6zoI1ZSGORprDFux7c6rhc77QZMSRrEgomBeklervEve
86ylWmZ3WWHV6RLMi8xNvjd71r4EPIGgY7BZU/VPBkq+uA7Gb6mbJnFgV43uh3xy
LRFgxIAphIukwTGSMZZR+AI+Qnp0BYTWovHXozOf3H8r6hozEoT02JHn0AeTfA==
-----END CERTIFICATE-----";

type Doc = (DocHeader, Option<String>, String);

/// (órgão, número, ano) de um acórdão; o órgão é o código da URL.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
struct Chave {
    ano: u32,
    orgao: &'static str,
    numero: u32,
}

impl Chave {
    fn titulo(&self) -> String {
        format!(
            "Acórdão TARF/DF {} nº {}/{}",
            nome_do_orgao(self.orgao),
            self.numero,
            self.ano
        )
    }

    fn url(&self) -> String {
        format!(
            "{ACORDAO}?Camara={}&Acordao={}&AnoAcordao={}",
            self.orgao, self.numero, self.ano
        )
    }
}

fn nome_do_orgao(orgao: &str) -> &'static str {
    ORGAOS
        .iter()
        .find(|(c, _)| *c == orgao)
        .map_or("", |(_, nome)| nome)
}

fn lista_url(orgao: &str, ano: u32) -> String {
    format!(
        "{LISTA}?FromRec=1&NumeroResultados=1000&TipoRecurso=0&CamaraAcordao={orgao}&NumeroAcordaoAno={ano}"
    )
}

pub fn run(data_dir: &str, use_cache: bool) -> Result<()> {
    let corrente = ano_corrente();
    let mut problemas = Vec::new();
    let mut chaves = Vec::new();
    for ano in ANO_MINIMO..=corrente {
        for (orgao, _) in ORGAOS {
            let url = lista_url(orgao, ano);
            let html = lista_html(data_dir, &url, use_cache)?;
            match lista(&html, orgao, ano, ano == corrente) {
                Ok(ks) => chaves.extend(ks),
                Err(e) => problemas.push(format!("{url}: {e}")),
            }
        }
    }
    // As súmulas antes das páginas: o portal do TARF é outro host, com outra cadeia TLS, e a falha dele deve parar a
    // rodada antes dos ~4.000 pedidos, não depois.
    let agente = (!use_cache).then(agente_do_portal);
    let mut docs = Vec::new();
    match ler_sumulas(&sumulas_html(agente.as_ref(), data_dir)?) {
        Ok(s) => docs.extend(s),
        Err(e) => problemas.push(format!("{SUMULAS}: {e}")),
    }
    let n_sumulas = docs.len();

    let dir = Path::new(DOCS_DIR);
    let novas = fora_da_arvore(dir, &chaves);
    println!(
        "📇 Listas do TARF/DF de {ANO_MINIMO} a {corrente}: {} acórdãos, {} já na árvore, {} a ler.",
        chaves.len(),
        chaves.len() - novas.len(),
        novas.len()
    );

    let mut desconhecidos: BTreeMap<String, usize> = BTreeMap::new();
    for k in &novas {
        let html = acordao_html(data_dir, &k.url(), use_cache)?;
        match acordao(&html, k) {
            Ok((doc, rotulos)) => {
                docs.push(doc);
                for r in rotulos {
                    *desconhecidos.entry(r).or_default() += 1;
                }
            }
            Err(e) => problemas.push(format!("{}: {e}", k.url())),
        }
    }

    if !problemas.is_empty() {
        for p in &problemas {
            eprintln!("❌ {p}");
        }
        bail!(
            "{} problema(s) na leitura do TARF/DF: nada foi gravado",
            problemas.len()
        );
    }
    for (rotulo, n) in &desconhecidos {
        println!(
            "⚠️  rótulo de cabeçalho desconhecido \"{rotulo}\" em {n} acórdão(s): fora do corpo"
        );
    }
    println!(
        "📚 {} acórdãos lidos e {n_sumulas} súmulas vigentes.",
        docs.len() - n_sumulas
    );

    std::fs::create_dir_all(dir).with_context(|| format!("criar {DOCS_DIR}"))?;
    let (criados, pulados) = mddoc::escrever_lote_se_ausente_com_resumo(dir, &docs)?;
    println!(
        "✅ árvore {}: {criados} novo(s), {pulados} já existente(s) (pulados). Rode `scripts/build-packs.sh df \
         acordaos` para indexar.",
        dir.display()
    );
    Ok(())
}

/// As chaves cujo `.md` ainda não está na árvore (o nome do arquivo é o slug do título): só essas vão à página.
fn fora_da_arvore(dir: &Path, chaves: &[Chave]) -> Vec<Chave> {
    chaves
        .iter()
        .filter(|k| {
            !dir.join(format!("{}.md", mddoc::slug(&k.titulo())))
                .exists()
        })
        .copied()
        .collect()
}

/// O ano corrente (UTC).
fn ano_corrente() -> u32 {
    ano_de(
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |d| d.as_secs() / 86_400),
    )
}

/// O ano do dia `dias` contado de 01/01/1970.
fn ano_de(mut dias: u64) -> u32 {
    let mut ano = 1970;
    loop {
        let n = if (ano % 4 == 0 && ano % 100 != 0) || ano % 400 == 0 {
            366
        } else {
            365
        };
        if dias < n {
            return ano;
        }
        dias -= n;
        ano += 1;
    }
}

// ───────────────────────────── rede ─────────────────────────────

/// Um GET pelo curl (WAF por impressão TLS), com a cortesia antes.
fn curl(url: &str) -> Result<String> {
    sleep(CORTESIA);
    auli_scraper_kit::http::get_via_curl(
        url,
        crate::UA,
        &GetOpts {
            log_prefix: LOG,
            attempts: TENTATIVAS,
            base_delay: ESPERA,
            ..Default::default()
        },
    )
}

/// A lista, sempre da rede (e gravada no cache) ou, no `--usecache`, do cache.
fn lista_html(data_dir: &str, url: &str, use_cache: bool) -> Result<String> {
    if use_cache {
        return cache::read(data_dir, CACHE, url)
            .ok_or_else(|| anyhow!("cache miss para {url} (modo --usecache, sem rede)"));
    }
    let html = curl(url)?;
    cache::write(data_dir, CACHE, url, &html);
    Ok(html)
}

/// A página do acórdão: do cache, se já veio; senão da rede, e o cache guarda só o trecho do acórdão.
fn acordao_html(data_dir: &str, url: &str, use_cache: bool) -> Result<String> {
    if let Some(html) = cache::read(data_dir, CACHE, url) {
        return Ok(html);
    }
    if use_cache {
        bail!("cache miss para {url} (modo --usecache, sem rede)");
    }
    let html = recorte(&curl(url)?).to_string();
    cache::write(data_dir, CACHE, url, &html);
    Ok(html)
}

/// O `ureq` do portal do TARF, com o intermediário certo como âncora.
fn agente_do_portal() -> ureq::Agent {
    let cert = Certificate::from_pem(LETS_ENCRYPT_YR2_PEM.as_bytes()).expect("PEM do YR2 válido");
    ureq::Agent::config_builder()
        .user_agent(crate::UA)
        .timeout_global(Some(Duration::from_secs(60)))
        .tls_config(
            TlsConfig::builder()
                .root_certs(RootCerts::new_with_certs(&[cert]))
                .build(),
        )
        .build()
        .into()
}

/// A página de súmulas (o trecho das súmulas), da rede ou, no `--usecache`, do cache.
fn sumulas_html(agente: Option<&ureq::Agent>, data_dir: &str) -> Result<String> {
    let Some(agente) = agente else {
        return cache::read(data_dir, CACHE, SUMULAS)
            .ok_or_else(|| anyhow!("cache miss para {SUMULAS} (modo --usecache, sem rede)"));
    };
    sleep(CORTESIA);
    let html = auli_scraper_kit::http::get_string(
        agente,
        SUMULAS,
        &GetOpts {
            log_prefix: LOG,
            attempts: TENTATIVAS,
            base_delay: ESPERA,
            ..Default::default()
        },
    )?;
    let trecho = recorte_das_sumulas(&html).to_string();
    cache::write(data_dir, CACHE, SUMULAS, &trecho);
    Ok(trecho)
}

// ───────────────────────────── as listas ─────────────────────────────

/// "Resultado: Acórdão(s) <b>1</b> a <b>86</b> de <b>86</b> encontrado(s)."
static CONTAGEM: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"de\s*<b>\s*(\d+)\s*</b>\s*encontrado").unwrap());
static NENHUM: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)Nenhum\s+Ac(?:ó|&oacute;|o)rd(?:ã|&atilde;|a)o\s+encontrado").unwrap()
});
/// O link de cada linha (três por linha: a data, o acórdão e o recorrente); o host às vezes é o `mobile.`.
static LINK: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"TelaSaidaAcordao\.cfm\?Camara=(\w+)&(?:amp;)?Acordao=(\d+)&(?:amp;)?AnoAcordao=(\d+)",
    )
    .unwrap()
});

/// As chaves de uma lista, conferidas com a contagem que ela anuncia e com o órgão e o ano pedidos.
fn lista(html: &str, orgao: &'static str, ano: u32, pode_vazia: bool) -> Result<Vec<Chave>> {
    if NENHUM.is_match(html) {
        if pode_vazia {
            return Ok(Vec::new());
        }
        bail!("a lista não tem nenhum acórdão");
    }
    let total: usize = CONTAGEM
        .captures(html)
        .ok_or_else(|| anyhow!("a lista não traz a contagem (\"de N encontrado(s)\")"))?[1]
        .parse()?;
    let mut chaves: Vec<Chave> = Vec::new();
    for c in LINK.captures_iter(html) {
        let (o, numero, a) = (&c[1], c[2].parse::<u32>()?, c[3].parse::<u32>()?);
        if o != orgao || a != ano {
            bail!("a lista de {orgao}/{ano} traz o acórdão {o} {numero}/{a}");
        }
        let k = Chave { ano, orgao, numero };
        if !chaves.contains(&k) {
            chaves.push(k);
        }
    }
    if chaves.len() != total {
        bail!("a lista anuncia {total} acórdão(s) e traz {}", chaves.len());
    }
    Ok(chaves)
}

// ───────────────────────────── a página do acórdão ─────────────────────────────

/// O trecho do acórdão: depois da tabela do ícone de impressão, até o aviso "Somente produzem efeito legais…". Sem o
/// ícone, o texto já é o trecho (o que o cache guarda), e volta como está.
fn recorte(html: &str) -> &str {
    let Some(i) = html.find("icone_impressora") else {
        return html;
    };
    let ini = html[i..]
        .find("</table>")
        .map_or(i, |k| i + k + "</table>".len());
    let fim = html[ini..]
        .find("Somente produzem")
        .map_or(html.len(), |k| ini + k);
    &html[ini..fim]
}

/// "ACÓRDÃO DA 1a. CÂMARA No. 173 / 2024", "ACÓRDÃO DO TRIBUNAL PLENO No. 97 / 2026".
static TITULO: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"(?i)^AC[ÓO]RD[ÃA]O\s+(?:DA\s+([12])\s*[aª]?\.?\s*C[ÂA]MARA|DO\s+(TRIBUNAL\s+)?PLENO)\s+N[oº°]?\.?\s*(\d+)\s*/\s*(\d{4})\s*$",
    )
    .unwrap()
});
/// "Processo Nº: …", "Recurso : …": um campo do cabeçalho.
static CAMPO: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^(\p{L}[\p{L} .º°ª/]{0,40}?)\s*:\s*(.*)$").unwrap());
static EMENTA: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)^EMENTA\s*:\s*").unwrap());
static DECISAO: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)^DECIS[ÃA]O\s*:\s*").unwrap());
/// A nota de publicação no fim da decisão: "(Publicado no DODF nº 18, de 27/01/2025, pág. 9)".
static NOTA_DODF: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)\s*\(\s*publicad[oa]\s+no\s+D\.?O\.?D\.?F\.?[^)]*\)\s*\.?\s*$").unwrap()
});
/// A assinatura depois da decisão é curta (o nome em maiúsculas, "Presidente", "Redator"); mais que isso é texto.
const ASSINATURA_MAX: usize = 80;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Campo {
    Processo,
    Recurso,
    Recorrentes,
    Advogado,
    Recorridas,
    Representante,
    Relator,
    Julgamento,
    Publicacao,
}

fn campo(rotulo: &str) -> Option<Campo> {
    let r = rotulo.to_lowercase();
    Some(if r.starts_with("processo") {
        Campo::Processo
    } else if r.starts_with("recurso") {
        Campo::Recurso
    } else if r.starts_with("recorrente") {
        Campo::Recorrentes
    } else if r.starts_with("advogad") {
        Campo::Advogado
    } else if r.starts_with("recorrid") {
        Campo::Recorridas
    } else if r.starts_with("representante") {
        Campo::Representante
    } else if r.starts_with("relator") {
        Campo::Relator
    } else if r.starts_with("data do julgamento") {
        Campo::Julgamento
    } else if r.starts_with("data da publica") {
        Campo::Publicacao
    } else {
        return None;
    })
}

/// Uma cópia do acórdão na página (a página repete o acórdão uma vez por recurso julgado junto).
#[derive(Debug, Default, PartialEq)]
struct Copia {
    campos: Vec<(String, String)>,
    titulo: String,
    ementa: Vec<String>,
    decisao: String,
}

impl Copia {
    fn sem_recurso(&self) -> Copia {
        Copia {
            campos: self
                .campos
                .iter()
                .filter(|(r, _)| campo(r) != Some(Campo::Recurso))
                .cloned()
                .collect(),
            titulo: self.titulo.clone(),
            ementa: self.ementa.clone(),
            decisao: self.decisao.clone(),
        }
    }

    fn valor(&self, c: Campo) -> Option<&str> {
        self.campos
            .iter()
            .find(|(r, _)| campo(r) == Some(c))
            .map(|(_, v)| v.as_str())
            .filter(|v| !v.is_empty())
    }
}

#[derive(PartialEq)]
enum Estado {
    Cabecalho,
    Titulo,
    Ementa,
    Assinaturas,
}

/// As cópias da página, na ordem. Uma linha de campo depois da decisão abre a cópia seguinte.
fn copias(linhas: &[&str]) -> Result<Vec<Copia>> {
    let mut out: Vec<Copia> = Vec::new();
    let mut atual = Copia::default();
    let mut estado = Estado::Cabecalho;
    for &l in linhas {
        if estado == Estado::Assinaturas && CAMPO.is_match(l) && !TITULO.is_match(l) {
            out.push(std::mem::take(&mut atual));
            estado = Estado::Cabecalho;
        }
        match estado {
            Estado::Cabecalho => {
                if TITULO.is_match(l) {
                    atual.titulo = l.to_string();
                    estado = Estado::Titulo;
                } else if let Some(c) = CAMPO.captures(l) {
                    atual
                        .campos
                        .push((c[1].trim().to_string(), c[2].trim().to_string()));
                } else if let Some((_, v)) = atual.campos.last_mut() {
                    // O valor que continua na linha seguinte.
                    v.push(' ');
                    v.push_str(l);
                } else {
                    bail!("linha antes do cabeçalho: \"{}\"", trecho(l));
                }
            }
            Estado::Titulo => {
                if !EMENTA.is_match(l) {
                    bail!("depois do título vem \"{}\", não a ementa", trecho(l));
                }
                atual.ementa.push(EMENTA.replace(l, "").into_owned());
                estado = Estado::Ementa;
            }
            Estado::Ementa => {
                if DECISAO.is_match(l) {
                    atual.decisao = DECISAO.replace(l, "").into_owned();
                    estado = Estado::Assinaturas;
                } else {
                    atual.ementa.push(l.to_string());
                }
            }
            Estado::Assinaturas => {
                // O portal às vezes põe no nome de quem assina o começo da própria decisão (o Pleno 8/2022): é
                // cópia, não texto que se perde.
                if l.chars().count() > ASSINATURA_MAX && !atual.decisao.starts_with(l) {
                    bail!("texto depois da decisão: \"{}\"", trecho(l));
                }
            }
        }
    }
    match estado {
        Estado::Assinaturas => out.push(atual),
        Estado::Cabecalho => bail!("sem o título do acórdão"),
        Estado::Titulo => bail!("sem a ementa"),
        Estado::Ementa => bail!("sem a decisão"),
    }
    Ok(out)
}

/// O documento de um acórdão e os rótulos de cabeçalho que a leitura não conhece (que ficam fora do corpo).
fn acordao(html: &str, k: &Chave) -> Result<(Doc, Vec<String>)> {
    let texto = html_para_texto(recorte(html), Opcoes::default());
    let linhas: Vec<&str> = texto
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .collect();
    let cs = copias(&linhas)?;
    let c = &cs[0];
    if let Some(outra) = cs[1..].iter().find(|o| o.sem_recurso() != c.sem_recurso()) {
        bail!(
            "a página repete o acórdão com outro texto além da linha \"Recurso\" (\"{}\")",
            trecho(&outra.titulo)
        );
    }
    let t = TITULO.captures(&c.titulo).unwrap();
    let orgao = t.get(1).map_or("P", |m| m.as_str());
    let (numero, ano): (u32, u32) = (t[3].parse()?, t[4].parse()?);
    if (orgao, numero, ano) != (k.orgao, k.numero, k.ano) {
        bail!("o título da página é de outro acórdão: \"{}\"", c.titulo);
    }
    let mut recursos: Vec<String> = Vec::new();
    for r in cs
        .iter()
        .filter_map(|c| c.valor(Campo::Recurso))
        .map(recurso)
    {
        if !recursos.contains(&r) {
            recursos.push(r);
        }
    }
    if recursos.is_empty() {
        bail!("sem a linha \"Recurso\"");
    }
    // Os nomes de pessoa, a placa, o CPF e o CNPJ não vão para o texto (D-TARFDF-9).
    let nomes =
        pessoas([Campo::Recorrentes, Campo::Recorridas].map(|l| c.valor(l).unwrap_or_default()));
    let mut marcas = Marcas::default();
    let ementa = marcas.tirar(&sem_dados_pessoais(&c.ementa.join("\n"), &nomes));
    if ementa.trim().is_empty() {
        bail!("a ementa está vazia");
    }
    let decisao = marcas.tirar(&sem_dados_pessoais(&c.decisao, &nomes));
    let mut decisao = NOTA_DODF.replace(&decisao, "").trim_end().to_string();
    if decisao.is_empty() {
        bail!("a decisão está vazia");
    }
    if !decisao.ends_with('.') {
        decisao.push('.');
    }

    // A 1ª linha do resumo (D-TARFDF-7, D-TARFDF-8): os recursos, quem recorreu, o órgão, a data e a votação do
    // julgamento, e a publicação.
    let mut primeira = enumerar(&recursos);
    if let Some(p) = c.valor(Campo::Recorrentes).and_then(papel) {
        primeira.push_str(&format!(", {}", de(&p)));
    }
    let julgado = if recursos.len() > 1 {
        "julgados"
    } else {
        "julgado"
    };
    let pelo = if k.orgao == "P" { "pelo" } else { "pela" };
    primeira.push_str(&format!(
        ", {julgado} {pelo} {} do TARF/DF",
        nome_do_orgao(k.orgao)
    ));
    if let Some(d) = c.valor(Campo::Julgamento) {
        primeira.push_str(&format!(" em {}", data(d)));
    }
    let votos = votacao(&decisao);
    if !votos.is_empty() {
        primeira.push_str(&format!(", {votos}"));
    }
    if let Some(d) = c.valor(Campo::Publicacao) {
        primeira.push_str(&format!("; acórdão publicado em {}", data(d)));
    }
    primeira.push('.');
    let mut resumo = [primeira, ementa.clone(), format!("Decisão: {decisao}")].join("\n\n");

    // O corpo: o cabeçalho com as partes trocadas pelo papel e sem o advogado (D-TARFDF-9), a ementa e a decisão.
    let mut corpo: Vec<String> = Vec::new();
    let mut desconhecidos = Vec::new();
    let mut recursos_postos = false;
    for (rotulo, valor) in &c.campos {
        match campo(rotulo) {
            Some(Campo::Recurso) => {
                if !recursos_postos {
                    corpo.extend(recursos.iter().map(|r| format!("Recurso: {r}")));
                    recursos_postos = true;
                }
            }
            Some(Campo::Recorrentes | Campo::Recorridas) => {
                if let Some(p) = papel(valor) {
                    corpo.push(format!("{rotulo}: {p}"));
                }
            }
            Some(Campo::Advogado) => {}
            Some(_) => corpo.push(format!("{rotulo}: {valor}")),
            None => desconhecidos.push(rotulo.clone()),
        }
    }
    corpo.push(c.titulo.clone());
    corpo.push(format!("EMENTA: {ementa}"));
    corpo.push(format!("DECISÃO: {decisao}"));

    let mut h = mddoc::cabecalho_jurisprudencia(
        &k.titulo(),
        &manchete(&ementa.replace('\n', " ")),
        &k.url(),
    );
    let mut corpo = corpo.join("\n");
    marcas.fechar(&mut [&mut h.ementa, &mut resumo, &mut corpo]);
    Ok(((h, Some(resumo), corpo), desconhecidos))
}

/// "Recurso Voluntário - 159/2022" → "Recurso Voluntário nº 159/2022"; outra forma fica como está.
fn recurso(valor: &str) -> String {
    static NUMERO: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"^(.*?)\s*-\s*(\d+)\s*/\s*(\d{4})\s*$").unwrap());
    match NUMERO.captures(valor) {
        Some(c) => format!("{} nº {}/{}", &c[1], &c[2], &c[3]),
        None => valor.trim().to_string(),
    }
}

static FAZENDA: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)fazenda\s+p[úu]blica(?:\s+do\s+(?:distrito\s+federal|df))?").unwrap()
});

/// O papel de quem está na linha, sem o nome (D-TARFDF-9): a Fazenda Pública, o contribuinte ou os dois. Nos embargos
/// e no recurso extraordinário a recorrida é a câmara do TARF ("1.ª Câmara do TARF"), que fica como está.
fn papel(valor: &str) -> Option<String> {
    static ORGAO_DO_TARF: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"(?i)\b(?:c[âa]mara|pleno)\b.*\bTARF\b").unwrap());
    let v = valor.trim();
    if ORGAO_DO_TARF.is_match(v) {
        return Some(v.to_string());
    }
    let fazenda = FAZENDA.is_match(v);
    let resto = FAZENDA.replace_all(v, "");
    let outro = resto.split(|c: char| !c.is_alphanumeric()).any(|w| {
        w.chars().count() >= 2 && !["do", "da", "df", "null"].contains(&w.to_lowercase().as_str())
    });
    let p = match (fazenda, outro) {
        (true, false) => "a Fazenda Pública do Distrito Federal",
        (true, true) => "a Fazenda Pública do Distrito Federal e o contribuinte",
        (false, true) => "o contribuinte",
        (false, false) => return None,
    };
    Some(p.to_string())
}

/// "o contribuinte" → "do contribuinte", "a Fazenda Pública do Distrito Federal e o contribuinte" → "da Fazenda Pública
/// do Distrito Federal e do contribuinte".
fn de(papel: &str) -> String {
    let p = if papel.starts_with("o ") || papel.starts_with("a ") {
        format!("d{papel}")
    } else {
        format!("de {papel}")
    };
    p.replace(" e o ", " e do ")
}

/// "A", "A e B", "A, B e C".
fn enumerar(itens: &[String]) -> String {
    match itens {
        [] => String::new(),
        [um] => um.clone(),
        [inicio @ .., ultimo] => format!("{} e {ultimo}", inicio.join(", ")),
    }
}

/// "10 de Dezembro de 2024" → "10/12/2024"; outra forma fica como está.
fn data(valor: &str) -> String {
    static EXTENSO: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"^(\d{1,2})[º°]?\s+de\s+(\p{L}+)\s+de\s+(\d{4})$").unwrap());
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
    let v = valor.trim();
    if let Some(c) = EXTENSO.captures(v)
        && let Some(m) = MESES.iter().position(|m| *m == c[2].to_lowercase())
    {
        return format!("{:0>2}/{:02}/{}", &c[1], m + 1, &c[3]);
    }
    v.to_string()
}

/// "por unanimidade", "por maioria" ou, com duas votações (a preliminar e o mérito), as duas, na ordem.
fn votacao(decisao: &str) -> String {
    static VOTO: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"(?i)\b(unanimidade|maioria)\b").unwrap());
    let mut votos: Vec<String> = Vec::new();
    for c in VOTO.captures_iter(decisao) {
        let v = format!("por {}", c[1].to_lowercase());
        if !votos.contains(&v) {
            votos.push(v);
        }
    }
    votos.join(" e ")
}

/// A manchete da ementa: as frases em maiúsculas do começo, até a 1ª frase em texto corrido ou o item "1."; sem
/// nenhuma, a 1ª frase.
fn manchete(ementa: &str) -> String {
    static CORRIDO: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\p{Ll}{4,}").unwrap());
    static ITEM: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^\d{1,2}\s*[.)\-–]").unwrap());
    let frases: Vec<&str> = ementa.split_inclusive(". ").map(str::trim).collect();
    let em_maiusculas: Vec<&str> = frases
        .iter()
        .take_while(|f| !ITEM.is_match(f) && !CORRIDO.is_match(f))
        .copied()
        .collect();
    if em_maiusculas.is_empty() {
        frases.first().copied().unwrap_or_default().to_string()
    } else {
        em_maiusculas.join(" ")
    }
}

fn trecho(s: &str) -> String {
    s.chars().take(80).collect()
}

// ───────────────────────────── as súmulas ─────────────────────────────

/// O trecho das súmulas na página do portal: o artigo "Súmulas", até o `<script>` que o fecha. Sem o artigo, o texto
/// já é o trecho (o que o cache guarda).
fn recorte_das_sumulas(html: &str) -> &str {
    let Some(i) = html.find(r#"data-analytics-asset-title="Súmulas""#) else {
        return html;
    };
    let ini = html[i..].find('>').map_or(i, |k| i + k + 1);
    let fim = html[ini..].find("<script").map_or(html.len(), |k| ini + k);
    &html[ini..fim]
}

/// "SÚMULA Nº 12/2025", "SÚMULA Nº 009/2019" (e o "CANCELADA…" que às vezes vem na mesma linha).
static SUMULA: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)^S[ÚU]MULA\s+N[º°o.]*\s*(\d+)\s*/\s*(\d{4})\b\s*(.*)$").unwrap()
});
/// O que fecha o bloco de uma súmula: o endereço do rodapé de cada uma, ou o título do grupo do ano seguinte.
static FIM_DA_SUMULA: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)^(?:Endere[çc]o\s*:|\d+\.\s+ANO\s+\d{4}$)").unwrap());
static ORGAO_JULGADOR: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)^[ÓO]rg[ãa]o\s+Julgador").unwrap());
static FORA_DE_VIGOR: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)\b(?:cancelad|revogad)").unwrap());
/// O enunciado vai até a "Referência Legislativa" (que às vezes vem no mesmo parágrafo) ou até o fim da linha.
static ENUNCIADO: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?im)Enunciado\s*:\s*(.*?)\s*(?:Refer[êe]ncia\s+Legislativa|$)").unwrap()
});
static APROVACAO: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"(?i)Data\s+d[ao]\s+(?:Aprova[çc][ãa]o|Julgamento)\s*:\s*(\d{1,2}/\d{1,2}/\d{4}|\d{1,2}[º°]?\s+de\s+\p{L}+\s+de\s+\d{4})",
    )
    .unwrap()
});

/// As súmulas vigentes da página (D-TARFDF-10), na ordem da página, sem as canceladas e as revogadas. A mesma
/// súmula repetida com o mesmo texto vira uma; com textos diferentes, é erro.
fn ler_sumulas(html: &str) -> Result<Vec<Doc>> {
    let texto = html_para_texto(recorte_das_sumulas(html), Opcoes::default());
    let linhas: Vec<&str> = texto
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .collect();
    let mut blocos: Vec<(u32, u32, Vec<&str>)> = Vec::new();
    let mut aberto = false;
    for &l in &linhas {
        if let Some(c) = SUMULA.captures(l) {
            blocos.push((
                c[1].parse()?,
                c[2].parse()?,
                vec![c.get(3).unwrap().as_str()],
            ));
            aberto = true;
        } else if FIM_DA_SUMULA.is_match(l) {
            aberto = false;
        } else if aberto && let Some((_, _, ls)) = blocos.last_mut() {
            ls.push(l);
        }
    }
    let mut vigentes: BTreeMap<(u32, u32), (usize, Doc)> = BTreeMap::new();
    for (ordem, (numero, ano, ls)) in blocos.into_iter().enumerate() {
        let corpo_ini = ls
            .iter()
            .position(|l| ORGAO_JULGADOR.is_match(l))
            .ok_or_else(|| anyhow!("a súmula {numero}/{ano} não tem o \"Órgão Julgador\""))?;
        if FORA_DE_VIGOR.is_match(&ls[..corpo_ini].join(" ")) {
            continue;
        }
        let corpo_ls = &ls[corpo_ini..];
        let junto = corpo_ls.join("\n");
        let enunciado = ENUNCIADO
            .captures(&junto)
            .map(|c| c[1].split_whitespace().collect::<Vec<_>>().join(" "))
            .filter(|e| !e.is_empty())
            .ok_or_else(|| anyhow!("a súmula {numero}/{ano} não tem o enunciado"))?;
        let aprovada = APROVACAO
            .captures(&junto)
            .map_or_else(String::new, |c| format!(" em {}", data(&c[1])));
        // Fora do corpo: a publicação no DODF e a assinatura (o nome e, na linha seguinte, "Presidente").
        let mut corpo: Vec<&str> = Vec::new();
        for &l in corpo_ls {
            if l.eq_ignore_ascii_case("Presidente") {
                corpo.pop();
            } else if !l.to_lowercase().starts_with("publicad") {
                corpo.push(l);
            }
        }
        let titulo = format!("Súmula TARF/DF nº {numero}/{ano}");
        let mut resumo = format!(
            "Súmula do Tribunal Administrativo de Recursos Fiscais do Distrito Federal, aprovada pelo Pleno{aprovada}.\
             \n\n{enunciado}"
        );
        let mut h = mddoc::cabecalho_jurisprudencia(&titulo, &enunciado, SUMULAS);
        let mut corpo = corpo.join("\n");
        Marcas::default().fechar(&mut [&mut h.ementa, &mut resumo, &mut corpo]);
        let doc = (h, Some(resumo), corpo);
        match vigentes.entry((numero, ano)) {
            Entry::Vacant(v) => {
                v.insert((ordem, doc));
            }
            Entry::Occupied(o) => {
                if o.get().1 != doc {
                    bail!("a súmula {numero}/{ano} aparece duas vezes com textos diferentes");
                }
            }
        }
    }
    if vigentes.is_empty() {
        bail!("nenhuma súmula vigente na página");
    }
    let mut docs: Vec<(usize, Doc)> = vigentes.into_values().collect();
    docs.sort_by_key(|(ordem, _)| *ordem);
    Ok(docs.into_iter().map(|(_, d)| d).collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    // Páginas reais do TARF/DF, com os nomes das partes, dos advogados, dos conselheiros e dos procuradores e os
    // números dos processos trocados por fictícios. A 1-173-2024 é a página inteira (com o menu e o aviso do rodapé);
    // as outras são o trecho do acórdão, como o cache guarda.
    const PAGINA_173: &str = include_str!("../tests/fixtures/df-tarf-1-173-2024.html");
    const DUAS_COPIAS: &str = include_str!("../tests/fixtures/df-tarf-1-112-2026.html");
    const TRES_COPIAS: &str = include_str!("../tests/fixtures/df-tarf-2-137-2026.html");
    const SEM_PROCESSO: &str = include_str!("../tests/fixtures/df-tarf-1-267-2021.html");
    const PLENO_DESEMPATE: &str = include_str!("../tests/fixtures/df-tarf-P-18-2024.html");
    const EMBARGOS: &str = include_str!("../tests/fixtures/df-tarf-1-3-2020.html");
    const REEXAME: &str = include_str!("../tests/fixtures/df-tarf-2-2-2023.html");
    const EXTRAORDINARIO: &str = include_str!("../tests/fixtures/df-tarf-P-3-2020.html");
    // A lista da 2ª Câmara de 2022 (só o resultado, com os recorrentes trocados) e a lista vazia.
    const LISTA_2022: &str = include_str!("../tests/fixtures/df-tarf-lista-2-2022.html");
    const LISTA_VAZIA: &str = include_str!("../tests/fixtures/df-tarf-lista-vazia.html");
    // O trecho das súmulas da página do portal do TARF, com o nome dos presidentes trocado.
    const SUMULAS_HTML: &str = include_str!("../tests/fixtures/df-tarf-sumulas.html");

    fn k(orgao: &'static str, numero: u32, ano: u32) -> Chave {
        Chave { ano, orgao, numero }
    }

    fn ler(html: &str, chave: Chave) -> Doc {
        let (doc, desconhecidos) = acordao(html, &chave).unwrap();
        assert!(desconhecidos.is_empty(), "{desconhecidos:?}");
        doc
    }

    fn partes(doc: &Doc) -> Vec<&str> {
        doc.1.as_deref().unwrap().split("\n\n").collect()
    }

    #[test]
    fn a_lista_traz_os_acordaos_que_anuncia() {
        let ks = lista(LISTA_2022, "2", 2022, false).unwrap();
        assert_eq!(ks.len(), 86);
        assert_eq!(ks[0], k("2", 3, 2022));
        assert!(ks.iter().all(|c| c.orgao == "2" && c.ano == 2022));
        assert_eq!(
            lista_url("P", 2026),
            "https://www.receita.fazenda.df.gov.br/aplicacoes/tarf/TelaSaidaListaAcordaos.cfm?FromRec=1&\
             NumeroResultados=1000&TipoRecurso=0&CamaraAcordao=P&NumeroAcordaoAno=2026"
        );
    }

    #[test]
    fn a_lista_que_nao_fecha_com_a_contagem_para() {
        let err = lista(
            &LISTA_2022.replace("de <b>86</b>", "de <b>87</b>"),
            "2",
            2022,
            false,
        )
        .unwrap_err()
        .to_string();
        assert!(err.contains("anuncia 87 acórdão(s) e traz 86"), "{err}");
        let err = lista(&LISTA_2022.replace("encontrado(s)", ""), "2", 2022, false)
            .unwrap_err()
            .to_string();
        assert!(err.contains("não traz a contagem"), "{err}");
    }

    #[test]
    fn a_lista_de_outro_orgao_ou_ano_para() {
        let err = lista(LISTA_2022, "1", 2022, false).unwrap_err().to_string();
        assert!(
            err.contains("a lista de 1/2022 traz o acórdão 2 3/2022"),
            "{err}"
        );
        assert!(lista(LISTA_2022, "2", 2023, false).is_err());
    }

    #[test]
    fn a_lista_vazia_so_passa_no_ano_corrente() {
        assert!(lista(LISTA_VAZIA, "1", 2027, true).unwrap().is_empty());
        let err = lista(LISTA_VAZIA, "1", 2025, false)
            .unwrap_err()
            .to_string();
        assert!(err.contains("nenhum acórdão"), "{err}");
    }

    #[test]
    fn o_recorte_tira_o_menu_e_o_aviso_e_nao_muda_o_que_ja_e_recorte() {
        let r = recorte(PAGINA_173);
        assert!(r.len() < PAGINA_173.len() / 5, "{}", r.len());
        assert!(r.contains("Processo N"));
        for fora in ["icone_impressora", "Somente produzem", "links_diversos"] {
            assert!(!r.contains(fora), "{fora}");
        }
        assert_eq!(recorte(r), r);
        assert_eq!(
            acordao(PAGINA_173, &k("1", 173, 2024)).unwrap(),
            acordao(r, &k("1", 173, 2024)).unwrap()
        );
    }

    #[test]
    fn o_acordao_comum() {
        let doc = ler(PAGINA_173, k("1", 173, 2024));
        let (h, _, corpo) = &doc;
        assert_eq!(h.titulo, "Acórdão TARF/DF 1ª Câmara nº 173/2024");
        assert_eq!(
            h.ementa,
            "ICMS. AUTO DE INFRAÇÃO. PRELIMINAR DE NULIDADE DA AUTUAÇÃO. SUPOSTA EXTRAPOLAÇÃO DO OBJETO DA ORDEM DE \
             SERVIÇO Nº 231/2020. NÃO COMPROVAÇÃO."
        );
        assert_eq!(
            h.link,
            "https://www.receita.fazenda.df.gov.br/aplicacoes/tarf/TelaSaidaAcordao.cfm?Camara=1&Acordao=173&\
             AnoAcordao=2024"
        );
        let p = partes(&doc);
        assert_eq!(p.len(), 3);
        assert_eq!(
            p[0],
            "Recurso Voluntário nº 159/2022, do contribuinte, julgado pela 1ª Câmara do TARF/DF em 10/12/2024, por \
             unanimidade; acórdão publicado em 27/01/2025."
        );
        assert!(p[1].starts_with("ICMS. AUTO DE INFRAÇÃO."));
        assert!(p[1].ends_with(
            "com redução, de ofício, do percentual da multa sobre o principal de 100% para 50%."
        ));
        assert!(p[2].starts_with("Decisão: Acorda a 1.ª Câmara do TARF, à unanimidade"));
        assert!(
            p[2].ends_with("respectivamente, pelas Cons. Suplentes Íris Exemplo e Gisela Exemplo."),
            "{}",
            p[2]
        );
        assert!(corpo.starts_with(
            "Processo Nº: 000.000.000.001 / 2020 - 88\nRecurso: Recurso Voluntário nº 159/2022\nRecorrentes: o \
             contribuinte\nRecorridas: a Fazenda Pública do Distrito Federal\nRepresentante da Fazenda: Procuradora \
             Nina Exemplo\nRelator: Conselheiro Marcos Exemplo\nData do Julgamento: 10 de Dezembro de 2024\nData da \
             Publicação: 27 de Janeiro de 2025\nACÓRDÃO DA 1a. CÂMARA No. 173 / 2024\nEMENTA: ICMS. AUTO DE INFRAÇÃO."
        ));
        assert!(corpo.ends_with("\nDECISÃO: Acorda a 1.ª Câmara do TARF, à unanimidade, em conhecer do recurso, para, também à unanimidade, negar-lhe provimento, e, de ofício reduzir o percentual da multa sobre o principal de 100% para 50%, com base na Lei nº 6.900/2021, nos termos do voto do Conselheiro Relator. Ausentes, justificadamente, os Cons. Hugo Exemplo e Lara Exemplo, sendo substituídos, respectivamente, pelas Cons. Suplentes Íris Exemplo e Gisela Exemplo."));
        // D-TARFDF-9 e D-TARFDF-8: sem a parte, o advogado, as assinaturas e a nota do DODF.
        let tudo = format!("{}\n{corpo}", doc.1.as_deref().unwrap());
        for fora in [
            "FICTÍCIA",
            "Advogado",
            "Beltrana",
            "OAB",
            "VERA EXEMPLO",
            "MARCOS EXEMPLO",
            "Presidente",
            "Redator",
            "DODF",
            "*",
        ] {
            assert!(!tudo.contains(fora), "{fora}");
        }
    }

    #[test]
    fn as_copias_viram_um_documento_com_os_recursos() {
        let doc = ler(DUAS_COPIAS, k("1", 112, 2026));
        assert_eq!(
            partes(&doc)[0],
            "Recurso Voluntário nº 82/2025 e Reexame Necessário nº 51/2025, da Fazenda Pública do Distrito Federal, \
             julgados pela 1ª Câmara do TARF/DF em 10/07/2026, por unanimidade; acórdão publicado em 02/10/2026."
        );
        let corpo = &doc.2;
        assert!(corpo.contains(
            "\nRecurso: Recurso Voluntário nº 82/2025\nRecurso: Reexame Necessário nº 51/2025\nRecorrentes: a Fazenda \
             Pública do Distrito Federal\nRecorridas: o contribuinte\n"
        ));
        assert_eq!(corpo.matches("EMENTA:").count(), 1);
        // A nota do DODF fechava a decisão antes do ponto final: o ponto fica.
        assert!(
            corpo.ends_with("pelo Cons. Suplente Raul Exemplo."),
            "{corpo}"
        );
        assert!(!corpo.contains("ADMINISTRADORA"));

        let doc = ler(TRES_COPIAS, k("2", 137, 2026));
        assert!(partes(&doc)[0].starts_with(
            "Recurso Voluntário nº 72/2026, Recurso Voluntário nº 73/2026 e Reexame Necessário nº 29/2026, do \
             contribuinte, julgados pela 2ª Câmara do TARF/DF em 17/09/2026"
        ));
        assert_eq!(doc.2.matches("\nRecurso: ").count(), 3);
        assert!(!doc.2.contains("FICTÍCI"));
    }

    #[test]
    fn as_copias_que_diferem_fora_do_recurso_param() {
        let fim = "5. Recurso Voluntário e Reexame Necessário conhecidos e desprovidos.";
        let i = DUAS_COPIAS.rfind(fim).unwrap();
        let mudada = format!(
            "{}5. Recurso Voluntário conhecido e provido.{}",
            &DUAS_COPIAS[..i],
            &DUAS_COPIAS[i + fim.len()..]
        );
        let err = acordao(&mudada, &k("1", 112, 2026))
            .unwrap_err()
            .to_string();
        assert!(
            err.contains("outro texto além da linha \"Recurso\""),
            "{err}"
        );
    }

    #[test]
    fn o_acordao_sem_processo_e_sem_advogado() {
        let doc = ler(SEM_PROCESSO, k("1", 267, 2021));
        assert_eq!(doc.0.titulo, "Acórdão TARF/DF 1ª Câmara nº 267/2021");
        assert_eq!(
            doc.0.ementa,
            "ICMS. ISENÇÃO. CONVÊNIO Nº 38/12. DECRETO Nº 18.955/1997. AQUISIÇÃO DE VEÍCULO NOVO. DOCUMENTOS \
             APRESENTADOS. IMPOSSIBILIDADE DE VERIFICAÇÃO DAS CONDIÇÕES."
        );
        assert!(doc.2.starts_with(
            "Recurso: Recurso de Jurisdição Voluntária nº 17/2020\nRecorrentes: o contribuinte\n"
        ));
        assert!(
            doc.2
                .ends_with("sendo substituída pelo Conselheiro Suplente Félix Exemplo."),
            "{}",
            doc.2
        );
        assert!(!doc.2.contains("FULANA") && !doc.2.contains("Não identificado"));
    }

    #[test]
    fn o_pleno_com_duas_votacoes() {
        let doc = ler(PLENO_DESEMPATE, k("P", 18, 2024));
        assert_eq!(doc.0.titulo, "Acórdão TARF/DF Pleno nº 18/2024");
        assert_eq!(
            doc.0.link,
            "https://www.receita.fazenda.df.gov.br/aplicacoes/tarf/TelaSaidaAcordao.cfm?Camara=P&Acordao=18&\
             AnoAcordao=2024"
        );
        assert_eq!(
            partes(&doc)[0],
            "Recurso de Jurisdição Voluntária nº 88/2023, do contribuinte, julgado pelo Pleno do TARF/DF em \
             18/01/2024, por unanimidade e por maioria; acórdão publicado em 20/03/2024."
        );
        assert!(doc.2.ends_with("ocupou o assento na bancada."), "{}", doc.2);
        assert!(!doc.2.contains("BELTRANA") && !doc.2.contains("PUBLICADO"));
    }

    #[test]
    fn os_embargos_e_o_extraordinario_tem_a_camara_como_recorrida() {
        let doc = ler(EMBARGOS, k("1", 3, 2020));
        assert!(partes(&doc)[0].starts_with(
            "Embargos de Declaração nº 96/2019, do contribuinte, julgado pela 1ª Câmara"
        ));
        assert!(
            doc.2
                .contains("\nRecorrentes: o contribuinte\nRecorridas: 1.ª Câmara do TARF\n")
        );
        assert!(!doc.2.contains("null") && !doc.2.contains("ALIMENTOS"));

        let doc = ler(EXTRAORDINARIO, k("P", 3, 2020));
        assert_eq!(
            doc.0.ementa,
            "ICMS. PRELIMINAR. LEI N.º 4.567/2011. RECURSO EXTRAORDINÁRIO. NÃO CONHECIMENTO."
        );
        assert!(partes(&doc)[0].starts_with(
            "Recurso Extraordinário nº 120/2018, do contribuinte, julgado pelo Pleno"
        ));
        assert!(!doc.2.contains("RESTAURANTES") && !doc.2.contains("OAB"));
    }

    #[test]
    fn o_reexame_da_fazenda() {
        let doc = ler(REEXAME, k("2", 2, 2023));
        assert!(partes(&doc)[0].starts_with(
            "Reexame Necessário nº 25/2022, da Fazenda Pública do Distrito Federal, julgado pela 2ª Câmara do TARF/DF \
             em 12/12/2022, por unanimidade; acórdão publicado em 16/03/2023."
        ));
        assert!(doc.2.contains(
            "\nRecorrentes: a Fazenda Pública do Distrito Federal\nRecorridas: o contribuinte\n"
        ));
        assert!(!doc.2.contains("Embalagens"));
    }

    #[test]
    fn a_pagina_que_nao_se_le_para() {
        let r = recorte(PAGINA_173);
        let erro = |html: &str, chave: Chave| acordao(html, &chave).unwrap_err().to_string();
        let troca = |de: &str, para: &str| {
            assert_eq!(r.matches(de).count(), 1, "{de}");
            r.replace(de, para)
        };
        let e = erro(r, k("1", 174, 2024));
        assert!(e.contains("é de outro acórdão"), "{e}");
        let e = erro(&troca("C&Acirc;MARA", "SESS&Atilde;O"), k("1", 173, 2024));
        assert!(e.contains("sem o título"), "{e}");
        let e = erro(&troca("<b>EMENTA</b>", "<b>RESUMO</b>"), k("1", 173, 2024));
        assert!(e.contains("não a ementa"), "{e}");
        let e = erro(
            &troca("DECIS&Atilde;O</b>", "CONCLUS&Atilde;O</b>"),
            k("1", 173, 2024),
        );
        assert!(e.contains("sem a decisão"), "{e}");
        let longo = format!(
            "{r}<p>{}</p>",
            "Texto que não é assinatura e vem depois da decisão. ".repeat(3)
        );
        let e = erro(&longo, k("1", 173, 2024));
        assert!(e.contains("texto depois da decisão"), "{e}");
    }

    #[test]
    fn a_assinatura_com_o_comeco_da_decisao_nao_para() {
        // O Pleno 8/2022: o nome do presidente é o começo da decisão, cortado em 100 caracteres.
        let r = recorte(PAGINA_173);
        let de = "<b>VERA EXEMPLO </b>";
        assert_eq!(r.matches(de).count(), 1);
        let copia = r.replace(
            de,
            "<b>Acorda a 1.ª Câmara do TARF, à unanimidade, em conhecer do recurso, para, também à unanimidade, negar-lhe</b>",
        );
        let k173 = || k("1", 173, 2024);
        assert_eq!(
            format!("{:?}", ler(&copia, k173())),
            format!("{:?}", ler(r, k173()))
        );
    }

    #[test]
    fn o_rotulo_desconhecido_sai_do_corpo_e_avisa() {
        let r = recorte(PAGINA_173);
        let i = r.find("<p>Recurso").unwrap();
        let com = format!(
            "{}<p>Interessado : <b>FULANO DE TAL</b></p>{}",
            &r[..i],
            &r[i..]
        );
        let ((_, resumo, corpo), desconhecidos) = acordao(&com, &k("1", 173, 2024)).unwrap();
        assert_eq!(desconhecidos, ["Interessado"]);
        assert!(!corpo.contains("FULANO") && !resumo.unwrap().contains("FULANO"));
    }

    #[test]
    fn o_papel_no_lugar_do_nome() {
        let casos: [(&str, Option<&str>); 8] = [
            (
                "Fazenda Pública do Distrito Federal",
                Some("a Fazenda Pública do Distrito Federal"),
            ),
            (
                "FAZENDA PÚBLICA DO DISTRITO FEDERAL",
                Some("a Fazenda Pública do Distrito Federal"),
            ),
            (
                "Fazenda Publica do DF",
                Some("a Fazenda Pública do Distrito Federal"),
            ),
            ("EMPRESA FICTÍCIA LTDA", Some("o contribuinte")),
            (
                "EMPRESA FICTÍCIA LTDA e Fazenda Pública do Distrito Federal",
                Some("a Fazenda Pública do Distrito Federal e o contribuinte"),
            ),
            ("2ª Câmara do TARF", Some("2ª Câmara do TARF")),
            ("null", None),
            ("", None),
        ];
        for (valor, esperado) in casos {
            assert_eq!(papel(valor).as_deref(), esperado, "{valor}");
        }
        assert_eq!(de("o contribuinte"), "do contribuinte");
        assert_eq!(
            de("a Fazenda Pública do Distrito Federal e o contribuinte"),
            "da Fazenda Pública do Distrito Federal e do contribuinte"
        );
    }

    #[test]
    fn o_ex_advogado_que_hoje_e_conselheiro_fica() {
        let html = PAGINA_173.replace("Drª Beltrana de Tal", "Hugo Exemplo");
        let (_, _, corpo) = ler(&html, k("1", 173, 2024));
        assert!(
            corpo.contains("os Cons. Hugo Exemplo e Lara Exemplo"),
            "{corpo}"
        );
    }

    #[test]
    fn o_documento_nao_nomeia_a_pessoa_em_lugar_nenhum() {
        // Tanto faz a linha das partes em que ela está.
        for parte in [
            "Recorrentes : <b>COMERCIAL FICTÍCIA DE ALIMENTOS LTDA",
            "Recorridas : <b>Fazenda Pública do Distrito Federal",
        ] {
            let mut html = PAGINA_173.to_string();
            let (rotulo, _) = parte.split_once("<b>").unwrap();
            for (de, por) in [
                (parte, format!("{rotulo}<b>FULANO D. EXEMPLO").as_str()),
                ("ICMS. AUTO DE", "ICMS DE FULANO D. EXEMPLO. AUTO DE"),
                (
                    "negar-lhe provimento, e,",
                    "negar provimento ao recurso de Fulano D. Exemplo, e,",
                ),
            ] {
                assert!(html.contains(de), "{de}");
                html = html.replacen(de, por, 1);
            }
            let (h, resumo, corpo) = ler(&html, k("1", 173, 2024));
            assert_eq!(
                h.ementa,
                "ICMS DE [NOME OMITIDO]. AUTO DE INFRAÇÃO. PRELIMINAR DE NULIDADE DA AUTUAÇÃO. SUPOSTA EXTRAPOLAÇÃO DO \
                 OBJETO DA ORDEM DE SERVIÇO Nº 231/2020. NÃO COMPROVAÇÃO."
            );
            let resumo = resumo.unwrap();
            for texto in [&resumo, &corpo] {
                assert!(texto.contains("recurso de [NOME OMITIDO], e, de ofício"));
                assert_eq!(texto.matches("[NOME OMITIDO]").count(), 2);
                assert!(!texto.to_lowercase().contains("fulano"), "{texto}");
            }
        }
    }

    /// O número fica no 1º trecho em maiúsculas, que vira a manchete, com o nome ao lado.
    #[test]
    fn o_cpf_e_o_cnpj_saem_da_manchete_da_decisao_e_da_sumula() {
        let mut html = PAGINA_173.to_string();
        for (de, por) in [
            (
                "Recorrentes : <b>COMERCIAL FICTÍCIA DE ALIMENTOS LTDA",
                "Recorrentes : <b>FULANO D. EXEMPLO",
            ),
            (
                "ICMS. AUTO DE",
                "ICMS DE FULANO D. EXEMPLO, CPF 529.982.247-25, CNPJ 11.222.333/0001-81. AUTO DE",
            ),
            (
                "<b>Conselheiro Marcos Exemplo",
                "<b>Conselheiro Marcos Exemplo, CPF 111.444.777-35",
            ),
            (
                "negar-lhe provimento, e,",
                "negar provimento ao recurso do CPF 111.444.777-35 e do CPF 529.982.247-25, e,",
            ),
        ] {
            assert!(html.contains(de), "{de}");
            html = html.replacen(de, por, 1);
        }
        let (h, resumo, corpo) = ler(&html, k("1", 173, 2024));
        assert!(
            h.ementa
                .starts_with("ICMS DE [NOME OMITIDO], CPF [CPF 1], CNPJ [CNPJ 1]. AUTO DE"),
            "{}",
            h.ementa
        );
        for texto in [&resumo.unwrap(), &corpo] {
            assert!(texto.contains("[NOME OMITIDO], CPF [CPF 1], CNPJ [CNPJ 1]. AUTO DE"));
            assert!(texto.contains("recurso do CPF [CPF 2] e do CPF [CPF 1], e,"));
        }
        assert!(corpo.contains("Relator: Conselheiro Marcos Exemplo, CPF [CPF 2]\n"));

        // O ponto do número não acaba a frase da manchete.
        let html = PAGINA_173.replacen(
            "ICMS. AUTO DE",
            "CNPJ 11. 222.333/0001-81 emite nota. AUTO DE",
            1,
        );
        let (h, ..) = ler(&html, k("1", 173, 2024));
        assert_eq!(h.ementa, "CNPJ [CNPJ 1] emite nota.");

        let html = SUMULAS_HTML
            .replacen("visão monocular", "visão do CNPJ 11.222.333/0001-81", 1)
            .replacen(
                "Pleno do TARF. Data",
                "Pleno do TARF, CNPJ 11.444.777/0001-61. Data",
                1,
            );
        let (h, resumo, corpo) = ler_sumulas(&html).unwrap().remove(0);
        for texto in [&h.ementa, &resumo.unwrap(), &corpo] {
            assert!(texto.contains("visão do CNPJ [CNPJ 1] "), "{texto}");
            assert!(!texto.contains("11.222.333"), "{texto}");
        }
        assert!(
            corpo.starts_with("Órgão Julgador: Pleno do TARF, CNPJ [CNPJ 2]."),
            "{corpo}"
        );
    }

    #[test]
    fn os_campos_pequenos() {
        assert_eq!(
            recurso("Recurso Voluntário - 159/2022"),
            "Recurso Voluntário nº 159/2022"
        );
        assert_eq!(
            recurso("Recurso de Jurisdição Voluntária - 17 / 2020"),
            "Recurso de Jurisdição Voluntária nº 17/2020"
        );
        assert_eq!(recurso("Recurso Voluntário"), "Recurso Voluntário");
        assert_eq!(data("10 de Dezembro de 2024"), "10/12/2024");
        assert_eq!(data("1º de março de 2023"), "01/03/2023");
        assert_eq!(data("sem data"), "sem data");
        assert_eq!(
            votacao("à unanimidade, em conhecer, para, também à unanimidade, negar"),
            "por unanimidade"
        );
        assert_eq!(
            votacao("à unanimidade, conhecer; à maioria de votos, negar"),
            "por unanimidade e por maioria"
        );
        assert_eq!(votacao("conhecer e negar provimento"), "");
        assert_eq!(enumerar(&["A".to_string()]), "A");
        assert_eq!(
            enumerar(&["A".to_string(), "B".to_string(), "C".to_string()]),
            "A, B e C"
        );
    }

    #[test]
    fn a_manchete_e_as_frases_em_maiusculas_do_comeco() {
        assert_eq!(
            manchete(
                "IPVA. ISENÇÃO. LEI Nº 6.466/2019. VISÃO MONOCULAR. A visão monocular não é contemplada."
            ),
            "IPVA. ISENÇÃO. LEI Nº 6.466/2019. VISÃO MONOCULAR."
        );
        assert_eq!(
            manchete("ICMS. MULTA. 1. A multa é devida. 2. Recurso desprovido."),
            "ICMS. MULTA."
        );
        assert_eq!(
            manchete("Recurso conhecido e desprovido. ICMS."),
            "Recurso conhecido e desprovido."
        );
    }

    #[test]
    fn as_sumulas_vigentes_sem_as_canceladas_e_sem_repeticao() {
        let docs = ler_sumulas(SUMULAS_HTML).unwrap();
        let titulos: Vec<&str> = docs.iter().map(|d| d.0.titulo.as_str()).collect();
        assert_eq!(
            titulos,
            [
                "Súmula TARF/DF nº 12/2025",
                "Súmula TARF/DF nº 11/2023",
                "Súmula TARF/DF nº 10/2020",
                "Súmula TARF/DF nº 8/2019",
                "Súmula TARF/DF nº 5/2015",
                "Súmula TARF/DF nº 4/2015",
                "Súmula TARF/DF nº 3/2015",
                "Súmula TARF/DF nº 2/2014",
                "Súmula TARF/DF nº 1/2014",
            ]
        );
        assert!(docs.iter().all(|d| d.0.link == SUMULAS));

        let (h, resumo, corpo) = &docs[0];
        assert!(
            h.ementa
                .starts_with("A visão monocular somente gera direito à isenção do IPVA e do ICMS")
        );
        assert!(
            h.ementa
                .ends_with("ou ocorrência simultânea de ambas as situações."),
            "{}",
            h.ementa
        );
        assert_eq!(
            resumo.as_deref().unwrap(),
            format!(
                "Súmula do Tribunal Administrativo de Recursos Fiscais do Distrito Federal, aprovada pelo Pleno em \
                 10/09/2025.\n\n{}",
                h.ementa
            )
        );
        assert!(corpo.starts_with(
            "Órgão Julgador: Pleno do TARF. Data da Aprovação: 10 de setembro de 2025. Enunciado:"
        ));
        assert!(
            corpo.ends_with("\nIndexação: isenção - visão monocular."),
            "{corpo}"
        );
        for fora in ["VERA EXEMPLO", "Presidente", "Publicado", "Endereço"] {
            assert!(!corpo.contains(fora), "{fora}");
        }
        // O enunciado da 11/2023 vem no mesmo parágrafo da referência; a 2/2014 tem "Data do Julgamento".
        assert!(
            docs[1]
                .0
                .ementa
                .ends_with("não há que se acolher a pretensão do recorrente."),
            "{}",
            docs[1].0.ementa
        );
        assert!(
            docs[7]
                .1
                .as_deref()
                .unwrap()
                .contains("aprovada pelo Pleno em 13/03/2014.")
        );
    }

    #[test]
    fn a_sumula_repetida_com_outro_texto_para() {
        let mudada = SUMULAS_HTML.replacen("pago a maior", "pago a menor", 1);
        let err = ler_sumulas(&mudada).unwrap_err().to_string();
        assert!(
            err.contains("a súmula 11/2023 aparece duas vezes com textos diferentes"),
            "{err}"
        );
        assert!(ler_sumulas("<p>nada</p>").is_err());
    }

    #[test]
    fn o_recorte_das_sumulas() {
        let pagina = format!(
            "<html><p>menu</p><div class=\"journal-content-article \" data-analytics-asset-title=\"Súmulas\">\
             {SUMULAS_HTML}</div><script>var p_auth = 1;</script></html>"
        );
        let r = recorte_das_sumulas(&pagina);
        assert_eq!(r, format!("{SUMULAS_HTML}</div>"));
        assert_eq!(recorte_das_sumulas(SUMULAS_HTML), SUMULAS_HTML);
    }

    #[test]
    fn o_ano_do_dia() {
        assert_eq!(ano_de(0), 1970);
        assert_eq!(ano_de(1095), 1972);
        assert_eq!(ano_de(1096), 1973);
        assert_eq!(ano_de(11_016), 2000);
        assert_eq!(ano_de(11_322), 2000);
        assert_eq!(ano_de(20_811), 2026);
        assert_eq!(ano_de(20_819), 2027);
    }

    #[test]
    fn so_vai_a_pagina_o_que_nao_esta_na_arvore() {
        let dir = std::env::temp_dir().join(format!("auli-df-acordaos-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let (ja, nova) = (k("1", 173, 2024), k("P", 18, 2024));
        std::fs::write(dir.join(format!("{}.md", mddoc::slug(&ja.titulo()))), "x").unwrap();
        assert_eq!(fora_da_arvore(&dir, &[ja, nova]), [nova]);
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
