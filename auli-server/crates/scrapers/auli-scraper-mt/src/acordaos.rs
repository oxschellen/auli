//! acordaos — as ementas dos acórdãos do Conselho de Contribuintes do Estado de Mato Grosso (CCMT), a segunda
//! instância administrativa de MT (o par do TARF do RS, do TAT de SC, do CCRF do PR, do TIT de SP, do CCMG de MG e do
//! TATE de PE). Estudo e decisões D-CCMT-1..9: `docs/ESTUDO-MT-Consultas-Acordaos.md` (§5).
//!
//! FONTE (D-CCMT-2) — a "Consulta de ementas" da Plenária Virtual (`conecta.sefaz.mt.gov.br`, ServiceNow). A lista
//! vem do widget da página, 10 ementas por vez, num POST que exige o cookie e o token `g_ck` que a página HTML entrega
//! a qualquer visitante, sem login (a sessão anônima do `csm.rs` do MG). O POST responde 201.
//!
//! RECORTE (D-CCMT-3) — tudo o que o site publica (126 em 21/12/2026, desde 04/12/2025). Todas as páginas são lidas em
//! toda rodada; o processo que já tem `.md` é pulado.
//!
//! IDENTIDADE (D-CCMT-5) — o número do processo: o site não publica número de acórdão. Título `Acórdão CCMT – Processo
//! nº 51521148/2026`.
//!
//! DOCUMENTO (D-CCMT-6, D-CCMT-7) — `ementa` = o cabeçalho, até "I. CASO EM EXAME"; `## resumo` = o resultado, a data
//! de publicação, o cabeçalho, o dispositivo e a tese, sem LLM; `## corpo` = o aviso de que só a ementa é publicada, o
//! resultado e o texto inteiro da ementa. O resultado do site fala do LANÇAMENTO, não do recurso ("Procedente" = o
//! contribuinte perdeu): vai por extenso, com o termo do site entre parênteses.
//!
//! LINK (D-CCMT-8, D-CCMT-9) — o arquivo da ementa no Google Drive, na forma `…/file/d/<id>/view`. O arquivo não é lido:
//! o texto vem do site.
//!
//! GUARDAS — todas antes de gravar: a paginação que não fecha, o processo repetido, o resultado desconhecido, a ementa
//! vazia (o portal omitiu o texto: no MG, o mesmo sistema faz isso com robôs), a data ou o link fora do padrão. O
//! `--usecache` lê as páginas do cache, sem rede.

use std::collections::HashSet;
use std::path::Path;
use std::sync::LazyLock;
use std::thread::sleep;
use std::time::Duration;

use anyhow::{Context, Result, anyhow, bail};
use regex::Regex;
use serde_json::{Value, json};

use auli_contract::mddoc::{self, DocHeader};
use auli_scraper_kit::cache;
use auli_scraper_kit::http::GetOpts;
use auli_scraper_kit::pessoais::Marcas;

const BASE: &str = "https://conecta.sefaz.mt.gov.br";
/// A página "Consulta de ementas" do portal `plenarias`.
const PAGINA: &str = "consulta_ementas";
/// O widget "Lista simples HTML (Plenária)" da página, que lista a tabela `x_sde21_plenaria_processos_julgados`.
const RETANGULO: &str = "5ca0d5b6fb59aa10f6d5f9d38eefdce5";
const DOCS_DIR: &str = "../data/mt/docs/acordaos";
/// Antes de cada pedido (D-FROTA-ROBOTS).
const CORTESIA: Duration = Duration::from_secs(1);
const LOG: &str = "MT acórdãos";

const AVISO: &str = "O Conselho de Contribuintes do Estado de Mato Grosso publica só a ementa do acórdão: o \
                     relatório e o voto não são publicados.";

/// O resultado do site, que fala do lançamento (§5.3 do estudo), por extenso.
const RESULTADOS: [(&str, &str); 3] = [
    ("Procedente", "lançamento mantido"),
    ("Improcedente", "lançamento cancelado"),
    ("Procedente Parcial", "lançamento mantido em parte"),
];

/// Uma ementa da lista, como o site a publica.
#[derive(Debug)]
struct Item {
    processo: String,
    data: String,
    resultado: String,
    ementa: String,
    arquivo: String,
}

pub fn run(data_dir: &str, use_cache: bool) -> Result<()> {
    let sessao = if use_cache {
        None
    } else {
        Some(Sessao::abrir()?)
    };
    let itens = listar(|n| pagina(sessao.as_ref(), data_dir, n))?;
    println!("📇 Consulta de ementas: {} ementas.", itens.len());
    let docs = itens
        .iter()
        .map(|i| documento(i).with_context(|| format!("processo {}", i.processo)))
        .collect::<Result<Vec<_>>>()?;

    let dir = Path::new(DOCS_DIR);
    std::fs::create_dir_all(dir).with_context(|| format!("criar {DOCS_DIR}"))?;
    let (criados, pulados) = mddoc::escrever_lote_se_ausente_com_resumo(dir, &docs)?;
    println!(
        "✅ árvore {}: {criados} novo(s), {pulados} já existente(s) (pulados). Rode `scripts/build-packs.sh mt \
         acordaos` para indexar.",
        dir.display()
    );
    Ok(())
}

// ───────────────────────────── rede ─────────────────────────────

/// A sessão anônima que o portal abre para qualquer visitante.
struct Sessao {
    agente: ureq::Agent,
    cookie: String,
    token: String,
}

static G_CK: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r#"g_ck\s*=\s*['"]([^'"]+)['"]"#).unwrap());

impl Sessao {
    /// Os cookies do GET da página e o token `g_ck` que ela traz no HTML: sem eles o POST da lista é recusado.
    fn abrir() -> Result<Self> {
        let agente = auli_scraper_kit::build_agent(crate::faqs::UA, Some(Duration::from_secs(60)));
        let url = format!("{BASE}/plenarias?id={PAGINA}");
        sleep(CORTESIA);
        println!("Fetching: {url}");
        let mut resp = agente
            .get(&url)
            .call()
            .map_err(|e| anyhow!("{LOG}: GET {url}: {e}"))?;
        let cookie = resp
            .headers()
            .get_all("set-cookie")
            .iter()
            .filter_map(|v| v.to_str().ok())
            .filter_map(|c| c.split(';').next())
            .map(str::trim)
            .filter(|c| !c.is_empty())
            .collect::<Vec<_>>()
            .join("; ");
        let html = resp.body_mut().read_to_string()?;
        let token = G_CK
            .captures(&html)
            .map(|c| c[1].to_string())
            .ok_or_else(|| anyhow!("a página {url} não trouxe o token `g_ck` — o portal mudou?"))?;
        Ok(Self {
            agente,
            cookie,
            token,
        })
    }
}

/// A página `n` da lista (JSON). Da rede, gravando o cache; com `--usecache`, só do cache.
fn pagina(sessao: Option<&Sessao>, data_dir: &str, n: usize) -> Result<String> {
    let url = format!("{BASE}/api/now/sp/rectangle/{RETANGULO}?id={PAGINA}");
    // A url do POST é a mesma em todas as páginas; a chave do cache leva o número.
    let chave = format!("{url}&currentPage={n}");
    let Some(s) = sessao else {
        return cache::read(data_dir, "acordaos", &chave)
            .ok_or_else(|| anyhow!("cache miss para {chave} (modo --usecache, sem rede)"));
    };
    sleep(CORTESIA);
    println!("Posting: {chave}");
    // Os filtros vazios são os que a página manda quando ninguém filtra.
    let corpo = json!({
        "currentPage": n,
        "filtroProcesso": "",
        "filtroEmenta": "",
        "filtroResultado": "",
        "filtroDataInicial": "",
        "filtroDataFinal": "",
    });
    let json = auli_scraper_kit::http::post_json(
        &s.agente,
        &url,
        &[
            ("Cookie", &s.cookie),
            ("X-UserToken", &s.token),
            ("X-Requested-With", "XMLHttpRequest"),
        ],
        &corpo,
        &GetOpts {
            log_prefix: LOG,
            accept: Some("application/json"),
            base_delay: Duration::from_secs(5),
            ..Default::default()
        },
    )?;
    cache::write(data_dir, "acordaos", &chave, &json);
    Ok(json)
}

// ───────────────────────────── lista ─────────────────────────────

/// As ementas de todas as páginas, com as guardas da paginação: a página que volta com outro número, o total de
/// páginas que muda no meio, a página do meio incompleta, a última vazia e o processo repetido.
fn listar(mut buscar: impl FnMut(usize) -> Result<String>) -> Result<Vec<Item>> {
    let mut itens = Vec::new();
    let (mut n, mut total) = (1, None);
    while total.is_none_or(|t| n <= t) {
        let p = ler_pagina(&buscar(n)?).with_context(|| format!("página {n} da lista"))?;
        if p.atual != n {
            bail!("pedi a página {n} da lista e veio a {}", p.atual);
        }
        if *total.get_or_insert(p.total) != p.total {
            bail!(
                "a lista tinha {} páginas e a {n} diz {}: mudou no meio da rodada?",
                total.unwrap_or_default(),
                p.total
            );
        }
        let ultima = n == p.total;
        if (!ultima && p.itens.len() != p.por_pagina)
            || (ultima && !(1..=p.por_pagina).contains(&p.itens.len()))
        {
            bail!(
                "a página {n} de {} trouxe {} ementas, com {} por página",
                p.total,
                p.itens.len(),
                p.por_pagina
            );
        }
        itens.extend(p.itens);
        n += 1;
    }
    let mut vistos = HashSet::new();
    if let Some(i) = itens.iter().find(|i| !vistos.insert(i.processo.as_str())) {
        bail!("o processo {} aparece duas vezes na lista", i.processo);
    }
    Ok(itens)
}

struct Pagina {
    atual: usize,
    total: usize,
    por_pagina: usize,
    itens: Vec<Item>,
}

fn ler_pagina(json: &str) -> Result<Pagina> {
    let v: Value = serde_json::from_str(json).context("a resposta não é JSON")?;
    let d = &v["result"]["data"];
    let numero = |campo: &str| {
        d[campo]
            .as_u64()
            .map(|x| x as usize)
            .ok_or_else(|| anyhow!("a resposta não traz `{campo}`"))
    };
    let texto = |m: &Value, campo: &str| m[campo].as_str().unwrap_or_default().trim().to_string();
    let itens = d["meetings"]
        .as_array()
        .ok_or_else(|| anyhow!("a resposta não traz a lista `meetings`"))?
        .iter()
        .map(|m| Item {
            processo: texto(m, "processo"),
            data: texto(m, "data_de_publicacao"),
            resultado: texto(m, "resultado"),
            ementa: m["ementa"].as_str().unwrap_or_default().to_string(),
            arquivo: texto(m, "arquivo"),
        })
        .collect();
    Ok(Pagina {
        atual: numero("currentPage")?,
        total: numero("totalPages")?,
        por_pagina: numero("pageSize")?,
        itens,
    })
}

// ───────────────────────────── documento ─────────────────────────────

static PROCESSO: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^\d{7,8}/\d{4}$").unwrap());
static DATA: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^\d{2}/\d{2}/\d{4}$").unwrap());
/// O id do arquivo nas formas de endereço do Drive que o site usa (`uc?id=`, `u/6/uc?id=`, `file/d/<id>/view`).
static DRIVE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^https://drive(?:\.usercontent)?\.google\.com/(?:u/\d+/)?(?:uc\?id=|file/d/)([\w-]{20,})(?:[&/?]|$)")
        .unwrap()
});

/// Os títulos das seções do padrão "I. Caso em exame … IV. Dispositivo e tese" (V. Teses de julgamento em algumas).
const SECOES: &str = r"(?:I|II|III|IV|V)\s*\.\s*(?:caso\s+em\s+exame|quest[ãa]o\s+em\s+discuss[ãa]o|raz[õo]es\s+de\s+decidir|dispositivo(?:\s+e\s+teses?)?|teses?\s+de\s+julgamento)\s*[:.]?";
static SECAO: LazyLock<Regex> = LazyLock::new(|| Regex::new(&format!(r"(?i)^{SECOES}$")).unwrap());
/// O título de seção no meio da linha: a ementa que veio inteira numa linha só.
static SECAO_NA_LINHA: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(&format!(r"(?i)[^\S\n]+({SECOES})[^\S\n]*")).unwrap());
static DISPOSITIVO: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)^IV\s*\.\s*dispositivo").unwrap());
/// O parágrafo numerado ("1. Recurso…", "1.Recurso…"), não o número de lei ("7.098/1998").
static NUMERADO: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^\d+\s*[.)](?:\s|[^\d\s])").unwrap());
/// As linhas do começo que saem: o número do processo e o rótulo da ementa sozinho.
static PROCESSO_NA_LINHA: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)^(?:e-?\s*process|processo)\b\s*(?:n\s*[º°o.]*)?\s*\d+/\d{4}\.?$").unwrap()
});
static ROTULO: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)^ementa\b\s*[:.]?\s*").unwrap());
/// A lista de dispositivos e de jurisprudência citados, que fecha a ementa.
static CITADOS: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)^(?:dispositivos?|legisla[çc][ãa]o|jurisprud[êe]ncias?)\b[^:]{0,40}\bcitad")
        .unwrap()
});
/// O timbre do PDF que o site colou no meio da frase, na quebra de página (51362333/2025).
const TIMBRE: [&str; 3] = [
    "Governo do Estado de Mato Grosso",
    "SEFAZ - Secretaria de Estado de Fazenda",
    "Conselho de Contribuintes",
];
static SO_O_NUMERO: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^\d+\s*[.)]$").unwrap());
/// O local e a data antes das assinaturas ("Cuiabá/MT, 03 de março de 2026."; "Cuiabá (MT), 06 de março de 2026."), no
/// começo da linha ou depois do ponto final, na ementa que veio numa linha só.
static LOCAL_E_DATA: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"(?i)(?:^|[.;]\s+)([\p{L} ]+(?:/MT|\s*\(MT\)),\s*\d{1,2}º?\s+de\s+\p{L}+\s+de\s+\d{4})",
    )
    .unwrap()
});

fn documento(i: &Item) -> Result<(DocHeader, Option<String>, String)> {
    if !PROCESSO.is_match(&i.processo) {
        bail!("número de processo fora do padrão: {:?}", i.processo);
    }
    if !DATA.is_match(&i.data) {
        bail!("data de publicação fora do padrão: {:?}", i.data);
    }
    let resultado = RESULTADOS
        .iter()
        .find(|(site, _)| *site == i.resultado)
        .map(|(site, extenso)| format!("Resultado: {extenso} ({site}). Publicação: {}.", i.data))
        .ok_or_else(|| anyhow!("resultado desconhecido: {:?}", i.resultado))?;
    let link = DRIVE
        .captures(&i.arquivo)
        .map(|c| format!("https://drive.google.com/file/d/{}/view", &c[1]))
        .ok_or_else(|| anyhow!("o link do arquivo não é do Google Drive: {:?}", i.arquivo))?;

    let mut marcas = Marcas::default();
    let linhas = linhas(&marcas.tirar(&i.ementa));
    if linhas.is_empty() {
        bail!("ementa vazia: o portal omitiu o texto?");
    }
    let fim = linhas
        .iter()
        .position(|l| SECAO.is_match(l) || NUMERADO.is_match(l))
        .unwrap_or(linhas.len());
    let cabecalho = linhas[..fim].join(" ");
    if cabecalho.is_empty() {
        bail!("a ementa não tem cabeçalho antes de {:?}", linhas[0]);
    }

    let mut resumo = format!("{resultado}\n\n{cabecalho}");
    if let Some(iv) = linhas.iter().position(|l| DISPOSITIVO.is_match(l)) {
        let dispositivo: Vec<&str> = linhas[iv + 1..]
            .iter()
            .take_while(|l| !CITADOS.is_match(l))
            .map(String::as_str)
            .collect();
        if !dispositivo.is_empty() {
            resumo.push_str("\n\n");
            resumo.push_str(&dispositivo.join("\n"));
        }
    }
    // O cabeçalho numa linha só, como no resumo: o PDF às vezes o quebra no meio da caixa alta.
    let texto: Vec<&str> = std::iter::once(cabecalho.as_str())
        .chain(linhas[fim..].iter().map(String::as_str))
        .collect();
    let mut corpo = format!("{AVISO}\n{resultado}\n\n{}", texto.join("\n"));
    let titulo = format!("Acórdão CCMT – Processo nº {}", i.processo);
    let mut h = mddoc::cabecalho_jurisprudencia(&titulo, &cabecalho, &link);
    marcas.fechar(&mut [&mut h.ementa, &mut resumo, &mut corpo]);
    Ok((h, Some(resumo), corpo))
}

/// As linhas da ementa, limpas: sem o número do processo e o rótulo do começo, sem as linhas de sublinhado, sem o
/// local, a data e as assinaturas do fim, sem o timbre que o PDF repete na quebra de página; os títulos de seção cada um
/// na sua linha e a linha que o PDF quebrou no meio da frase emendada.
fn linhas(ementa: &str) -> Vec<String> {
    let texto = SECAO_NA_LINHA.replace_all(ementa, "\n$1\n");
    let mut linhas: Vec<String> = texto
        .lines()
        .map(|l| l.split_whitespace().collect::<Vec<_>>().join(" "))
        .filter(|l| !l.is_empty() && !l.chars().all(|c| c == '_') && !TIMBRE.contains(&l.as_str()))
        .collect();

    // O começo: "E-Process nº …", depois "EMENTA" sozinho ou "EMENTA:" antes do cabeçalho.
    if linhas
        .first()
        .is_some_and(|l| PROCESSO_NA_LINHA.is_match(l))
    {
        linhas.remove(0);
    }
    if let Some(l) = linhas.first_mut() {
        *l = ROTULO.replace(l, "").into_owned();
        if l.is_empty() {
            linhas.remove(0);
        }
    }
    if let Some((i, inicio)) = linhas.iter().enumerate().find_map(|(i, l)| {
        LOCAL_E_DATA
            .captures(l)
            .map(|c| (i, c.get(1).unwrap().start()))
    }) {
        linhas.truncate(i + 1);
        let resto = linhas[i][..inicio].trim_end().to_string();
        if resto.is_empty() {
            linhas.pop();
        } else {
            linhas[i] = resto;
        }
    }

    let mut emendadas: Vec<String> = Vec::with_capacity(linhas.len());
    for l in linhas {
        match emendadas.last_mut() {
            Some(anterior) if quebrada(anterior, &l) => {
                anterior.push(' ');
                anterior.push_str(&l);
            }
            _ => emendadas.push(l),
        }
    }
    emendadas
}

/// A linha que o PDF quebrou no meio da frase: a anterior não fecha com pontuação e a seguinte continua em
/// minúscula, ou em algarismo que não abre parágrafo ("… Lei nº" / "7.098/1998, art. 11"); ou a anterior é só o
/// número do parágrafo ("8." / "Recurso voluntário…").
fn quebrada(anterior: &str, seguinte: &str) -> bool {
    if SO_O_NUMERO.is_match(anterior) {
        return true;
    }
    let fecha = anterior.ends_with(['.', ';', ':', '!', '?', '”', '"', ')', '»']);
    let continua = seguinte
        .chars()
        .next()
        .is_some_and(|c| c.is_lowercase() || (c.is_ascii_digit() && !NUMERADO.is_match(seguinte)));
    !fecha && continua && !SECAO.is_match(seguinte) && !SECAO.is_match(anterior)
}

#[cfg(test)]
mod tests {
    use super::*;

    const PAGINA_FIXTURE: &str = include_str!("../tests/fixtures/mt-ementas-pagina.json");

    fn itens() -> Vec<Item> {
        ler_pagina(PAGINA_FIXTURE).unwrap().itens
    }

    fn item(processo: &str) -> Item {
        itens()
            .into_iter()
            .find(|i| i.processo == processo)
            .unwrap()
    }

    fn doc(processo: &str) -> (DocHeader, String, String) {
        let (h, r, c) = documento(&item(processo)).unwrap();
        (h, r.unwrap(), c)
    }

    /// Uma página sintética de `n` de `total`, com `qtos` processos a partir de `primeiro`.
    fn pagina_sintetica(n: usize, total: usize, qtos: usize, primeiro: usize) -> String {
        let meetings: Vec<Value> = (0..qtos)
            .map(
                |k| json!({"processo": format!("{}/2026", 51000000 + primeiro + k), "ementa": "x"}),
            )
            .collect();
        json!({"result": {"data": {"currentPage": n, "totalPages": total, "pageSize": 10, "meetings": meetings}}})
            .to_string()
    }

    #[test]
    fn a_lista_inteira_e_as_guardas_da_paginacao() {
        let ok =
            listar(|n| Ok(pagina_sintetica(n, 3, if n == 3 { 4 } else { 10 }, n * 100))).unwrap();
        assert_eq!(ok.len(), 24);

        let outra = listar(|n| Ok(pagina_sintetica(if n == 2 { 3 } else { n }, 3, 10, n * 100)));
        assert!(format!("{:#}", outra.unwrap_err()).contains("veio a 3"));

        let mudou = listar(|n| Ok(pagina_sintetica(n, if n == 1 { 3 } else { 4 }, 10, n * 100)));
        assert!(format!("{:#}", mudou.unwrap_err()).contains("mudou no meio"));

        let incompleta =
            listar(|n| Ok(pagina_sintetica(n, 3, if n == 2 { 9 } else { 10 }, n * 100)));
        assert!(format!("{:#}", incompleta.unwrap_err()).contains("trouxe 9"));

        let vazia = listar(|n| Ok(pagina_sintetica(n, 2, if n == 2 { 0 } else { 10 }, n * 100)));
        assert!(format!("{:#}", vazia.unwrap_err()).contains("trouxe 0"));

        let repetido = listar(|n| Ok(pagina_sintetica(n, 2, 10, if n == 2 { 105 } else { 100 })));
        assert!(
            format!("{:#}", repetido.unwrap_err()).contains("51000105/2026 aparece duas vezes")
        );
    }

    #[test]
    fn a_ementa_com_as_quatro_secoes() {
        let (h, resumo, corpo) = doc("51521148/2026");
        assert_eq!(h.titulo, "Acórdão CCMT – Processo nº 51521148/2026");
        assert_eq!(
            h.link,
            "https://drive.google.com/file/d/1JYT9ri1JZKcZ4DILYoJskgrlXZsI-6Dz/view"
        );
        assert!(h.trilha.is_empty());
        assert!(
            h.ementa
                .starts_with("RECURSO VOLUNTÁRIO. ICMS. PRESUNÇÃO LEGAL")
        );
        assert!(h.ementa.ends_with("PROVIMENTO PARCIAL."));

        // O resumo: o resultado por extenso, a data, o cabeçalho, o dispositivo e a tese, sem os citados.
        assert!(resumo.starts_with(
            "Resultado: lançamento mantido em parte (Procedente Parcial). Publicação: 15/12/2026.\n\nRECURSO VOLUNTÁRIO."
        ));
        assert!(resumo.contains("\n\n9. Notificação/Auto de Infração procedente parcialmente"));
        assert!(resumo.contains("\nTese de julgamento: “1. Comprovada"));
        assert!(!resumo.contains("Dispositivos relevantes citados"));
        assert!(!resumo.contains("I. CASO EM EXAME"));

        // O corpo: o aviso, o resultado e a ementa inteira, com os citados.
        assert!(corpo.starts_with(&format!("{AVISO}\nResultado: lançamento mantido em parte")));
        assert!(corpo.contains("\nI. CASO EM EXAME\n1. Recurso voluntário"));
        assert!(corpo.ends_with("processo nº 51439261/2025."));
    }

    #[test]
    fn o_resultado_por_extenso() {
        assert!(
            doc("51362333/2025")
                .1
                .starts_with("Resultado: lançamento mantido (Procedente).")
        );
        assert!(
            doc("51439648/2025")
                .1
                .starts_with("Resultado: lançamento cancelado (Improcedente).")
        );
        let mut i = item("51521148/2026");
        i.resultado = "Provido".into();
        assert!(format!("{:#}", documento(&i).unwrap_err()).contains("resultado desconhecido"));
    }

    #[test]
    fn o_processo_e_o_rotulo_do_comeco_saem() {
        // "E-process 51514971/2026" e "EMENTA" sozinho; a ementa em texto corrido, sem as seções.
        let (h, resumo, corpo) = doc("51514971/2026");
        assert!(
            h.ementa
                .starts_with("ICMS – RECURSO VOLUNTÁRIO – TRANSPORTE INTERESTADUAL")
        );
        assert!(!corpo.contains("E-process") && !corpo.contains("\nEMENTA"));
        assert!(corpo.contains("\n1. O transporte de bem"));
        assert_eq!(
            resumo.matches("\n\n").count(),
            1,
            "sem seção IV, o resumo é o resultado e o cabeçalho"
        );

        // "Ementa:" na mesma linha do cabeçalho, e o título de seção com tabulação e dois pontos.
        let (h, _, corpo) = doc("51486188/2026");
        assert!(
            h.ementa
                .starts_with("DIREITO TRIBUTÁRIO. RECURSO VOLUNTÁRIO.")
        );
        assert!(corpo.contains("\nI. CASO EM EXAME:\n1. Recurso"));
        // A linha de sublinhado antes da tese sai.
        assert!(corpo.contains("\nTese de Julgamento:") && !corpo.contains("___"));
    }

    #[test]
    fn o_numero_vira_marca_no_cabecalho_no_resumo_e_no_corpo() {
        let mut i = item("51439648/2025");
        let (h, ..) = documento(&i).unwrap();
        // Um no texto do cabeçalho; o outro depois dele, partido na linha.
        let comeco = h.ementa.split('.').next().unwrap().to_string();
        assert!(i.ementa.contains(&comeco), "{comeco}");
        i.ementa = i
            .ementa
            .replacen(&comeco, &format!("{comeco} DO CNPJ 11.222.333/0001-81"), 1)
            .replacen(
                "reformando a decisão recorrida",
                "reformando a decisão sobre o CPF 529.982.247-\n25 e o CNPJ 11.222.333/0001-81",
                1,
            )
            // Este só vai no corpo, antes do dispositivo.
            .replacen(
                "Contribuinte comprovou",
                "O CPF 111.444.777-35 comprovou",
                1,
            );
        let (h, resumo, corpo) = documento(&i).unwrap();
        assert!(h.ementa.contains(" DO CNPJ [CNPJ 1]"), "{}", h.ementa);
        assert!(corpo.contains("O CPF [CPF 2] comprovou"), "{corpo}");
        for texto in [&resumo.unwrap(), &corpo] {
            assert!(
                texto.contains("a decisão sobre o CPF [CPF 1] e o CNPJ [CNPJ 1]"),
                "{texto}"
            );
        }
    }

    #[test]
    fn a_ementa_numa_linha_so() {
        let (h, resumo, corpo) = doc("51439648/2025");
        // O local, a data e a assinatura vêm na mesma linha, depois do dispositivo.
        assert!(
            corpo.ends_with("reformando a decisão recorrida."),
            "{}",
            &corpo[corpo.len() - 120..]
        );
        assert!(!corpo.contains("Cuiabá") && !resumo.contains("Diretor da Turma"));
        assert!(
            h.ementa.ends_with("DECISÃO SINGULAR REFORMADA."),
            "{}",
            h.ementa
        );
        assert!(corpo.contains("\nI. CASO EM EXAME\n1. Recurso Voluntário"));
        assert!(corpo.contains("\nIV. DISPOSITIVO.\nRecurso"));
        assert!(resumo.ends_with(&corpo[corpo.find("IV. DISPOSITIVO.\n").unwrap() + 17..]));
    }

    #[test]
    fn a_linha_quebrada_pelo_pdf_e_emendada() {
        let (h, _, corpo) = doc("51362333/2025");
        assert!(
            h.ementa
                .contains("VENDA DE MERCADORIAS SEM EMISSÃO DE DOCUMENTO FISCAL.")
        );
        let texto = &corpo[corpo.find("\n\n").unwrap() + 2..];
        let quebradas: Vec<&str> = texto
            .lines()
            .filter(|l| !SECAO.is_match(l) && !l.ends_with(['.', ';', ':', '”', '"', ')']))
            .collect();
        // Fica uma: o PDF perdeu o hífen de "47-E" na quebra ("… 35-C e 47" / "E, IV…"), e a linha seguinte abre
        // em maiúscula, como uma frase nova.
        assert_eq!(quebradas.len(), 1, "{quebradas:#?}");
        assert!(quebradas[0].ends_with("35-C e 47"));
        // O timbre da quebra de página sai, e o número sozinho vai para o parágrafo dele.
        assert!(!corpo.contains("Governo do Estado"));
        assert!(corpo.contains("\n8. Recurso voluntário conhecido e desprovido."));
        // O parágrafo numerado e o item da lista não são emendados na linha de cima.
        assert!(!quebrada(
            "a questão é saber se o lançamento; e",
            "(ii) se a multa"
        ));
        assert!(!quebrada("da emissão das notas", "4. O art. 124"));
        assert!(quebrada("Lei estadual nº", "7.098/1998, art. 17"));
        assert!(quebrada("decisão que julgou", "procedente o lançamento"));
    }

    #[test]
    fn o_local_a_data_e_as_assinaturas_saem() {
        let (_, resumo, corpo) = doc("51352627/2025");
        assert!(corpo.ends_with("considerou procedente o lançamento tributário."));
        assert!(
            !corpo.contains("Fulano") && !resumo.contains("Fulano") && !corpo.contains("Cuiabá/MT")
        );
    }

    #[test]
    fn as_formas_do_link_do_drive() {
        let formas = [
            "https://drive.google.com/uc?id=1AbCdEfGhIjKlMnOpQrStUvWxYz&export=download",
            "https://drive.usercontent.google.com/u/6/uc?id=1AbCdEfGhIjKlMnOpQrStUvWxYz&export=download",
            "https://drive.usercontent.google.com/u/0/uc?id=1AbCdEfGhIjKlMnOpQrStUvWxYz&export=download",
            "https://drive.google.com/file/d/1AbCdEfGhIjKlMnOpQrStUvWxYz/view?usp=sharing",
            "https://drive.google.com/file/d/1AbCdEfGhIjKlMnOpQrStUvWxYz/view",
            "https://drive.google.com/file/d/1AbCdEfGhIjKlMnOpQrStUvWxYz/view?usp=drive_link",
        ];
        for f in formas {
            let mut i = item("51521148/2026");
            i.arquivo = f.into();
            assert_eq!(
                documento(&i).unwrap().0.link,
                "https://drive.google.com/file/d/1AbCdEfGhIjKlMnOpQrStUvWxYz/view",
                "{f}"
            );
        }
        let mut i = item("51521148/2026");
        i.arquivo = "https://exemplo.gov.br/ementa.pdf".into();
        assert!(format!("{:#}", documento(&i).unwrap_err()).contains("não é do Google Drive"));
    }

    #[test]
    fn as_guardas_do_item() {
        let mut i = item("51521148/2026");
        i.ementa = "  \r\n ".into();
        assert!(format!("{:#}", documento(&i).unwrap_err()).contains("ementa vazia"));
        let mut i = item("51521148/2026");
        i.processo = "51521148".into();
        assert!(format!("{:#}", documento(&i).unwrap_err()).contains("processo fora do padrão"));
        let mut i = item("51521148/2026");
        i.data = "2026-12-15".into();
        assert!(format!("{:#}", documento(&i).unwrap_err()).contains("data de publicação"));
        // O processo de 7 dígitos que o site publica (5838446/2020) passa.
        let mut i = item("51521148/2026");
        i.processo = "5838446/2020".into();
        assert!(documento(&i).is_ok());
    }
}
