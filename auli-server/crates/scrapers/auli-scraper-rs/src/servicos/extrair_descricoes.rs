use regex::{Captures, Regex};
use scraper::{Html, Selector};
use serde::Deserialize;
use std::collections::HashMap;
use std::sync::LazyLock;
use std::thread::sleep;
use std::time::Duration;
use ureq::Agent;

use super::types::{Servico, TipoServicos};
use super::utils::{get_tipo_servicos, save_servicos_to_json, scrape_recovery_path};
use auli_scraper_kit::html::{Opcoes, html_para_texto};
use auli_scraper_kit::http::GetOpts;

const ACCEPT: &str = "text/html,application/xhtml+xml,application/xml;q=0.9,*/*;q=0.8";
const ACCEPT_LANGUAGE: &str = "pt-BR,pt;q=0.9,en-US;q=0.8,en;q=0.7";
// O F5 na frente de `_service/*` (desde out/2026) rejeita o ureq pela impressão do cliente e devolve
// um desafio JS, com 200, a quem pede a API como página (`Accept: text/html` ou sem `Referer` do
// site). Passa o curl com o `Accept` do `$.getJSON` do capaservicos.js e o `Referer` da página.
const ACCEPT_JSON: &str = "application/json, text/javascript, */*; q=0.01";

pub fn extrair_descricoes_json(
    data_dir: &str,
    use_cache: bool,
) -> Result<Vec<String>, Box<dyn std::error::Error>> {
    // Initialize the HTTP agent (ureq). Accept headers are set per request in fetch_html.
    // D-FROTA-UA: UA de navegador por legado — anterior à regra "AuliBot por padrão" e nunca testado
    // com o AuliBot neste portal. Trocar só com recoleta verificada (docs/auli_scraper_pendências.md §11).
    let http_client =
        auli_scraper_kit::build_agent(auli_scraper_kit::USER_AGENT, Some(Duration::from_secs(30)));

    // Initializa o Vetor de Tipos de Serviços
    let vec_tipo_servicos = get_tipo_servicos();

    // URLs de páginas de detalhe que falharam ao carregar; reportadas ao final do programa.
    let mut failed_urls: Vec<String> = Vec::new();

    // Subdiretório próprio da recuperação incremental (não colide com os per-público do `process`).
    std::fs::create_dir_all(format!("{}/scrape", data_dir))?;

    // Para cada Tipo de Serviço extrai a lista de Serviços
    for tipo_servicos in &vec_tipo_servicos {
        let tipo_s = &tipo_servicos.tipo;
        let file_s = &tipo_servicos.filename;
        let url_s = &tipo_servicos.url;
        println!("Tipo: {}, File: {} Url: {}", tipo_s, file_s, url_s);

        let filename_json = scrape_recovery_path(data_dir, file_s);

        let servicos = extrair_servicos_da_api(data_dir, &http_client, tipo_servicos, use_cache)?;

        let mut new_vec_servicos_com_descricao: Vec<Servico> = Vec::new();

        for service in &servicos {
            println!(" ");
            println!("------------------------------");
            println!("ID: {}", service.id);
            println!("Tipo: {}", service.tipo);
            println!("Classe: {}", service.classe);
            println!("Orgao: {}", service.orgao);
            println!("Link: {}", service.link);
            println!("Titulo: {}", service.titulo);
            println!();

            let cleaned_output = match fetch_cleaned_output_with_retry(
                data_dir,
                &http_client,
                &service.link,
                use_cache,
            ) {
                Ok(content) => content,
                Err(error) => {
                    eprintln!("Error loading content from {}: {}", service.link, error);
                    failed_urls.push(service.link.clone());
                    continue;
                }
            };

            // As três primeiras linhas são colunas próprias no snapshot; o `aggregate_servicos` as tira.
            let descricao = format!(
                "{}\n{}\n{}\n{}",
                service.tipo, service.classe, service.titulo, cleaned_output
            );

            println!("--------------------------------------------------------------");
            println!("Descricao: {:?}\n", descricao);
            println!("--------------------------------------------------------------");
            println!("Cleaned Output:\n{}", cleaned_output);
            println!("--------------------------------------------------------------");

            new_vec_servicos_com_descricao.push(Servico {
                id: service.id,
                tipo: service.tipo.clone(),
                classe: service.classe.clone(),
                orgao: service.orgao.clone(),
                link: service.link.clone(),
                titulo: service.titulo.clone(),
                descricao,
            });

            // Save incrementally so progress is not lost on crash
            save_servicos_to_json(&new_vec_servicos_com_descricao, &filename_json)?;
        }
    }

    Ok(failed_urls)
}

/// Base do endpoint interno do CMS Matriz (PROCERGS) que devolve os serviços de cada público em
/// JSON. As 5 listagens do RS são montadas NO CLIENTE por `capaservicos.js` a partir dele — não há
/// barreira de JS de fato, então o ureq basta e dispensa navegador headless.
const SERVICOS_API_BASE: &str = "https://www.fazenda.rs.gov.br/_service/tudofacil/capaservicos";

/// O `parent` (ids separados por vírgula) que a API espera vem do atributo `data-servico-parent` do
/// HTML-esqueleto, que já vem server-rendered (visível sem executar JS).
static PARENT_REGEX: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r#"data-servico-parent="([^"]+)""#).unwrap());

/// Um serviço no JSON da API. Campos que não usamos (`id`, `link`) são ignorados na desserialização.
#[derive(Deserialize)]
struct ApiServico {
    href: String,
    text: String,
    #[serde(rename = "siglaOrgao", default)]
    sigla_orgao: String,
}

/// Uma página da API: `categoria -> serviços`, mais o flag de paginação.
#[derive(Deserialize)]
struct ApiPage {
    resultados: HashMap<String, Vec<ApiServico>>,
    #[serde(rename = "mais-resultados", default)]
    mais_resultados: bool,
}

/// Deriva o rótulo curto do órgão exibido no card, replicando `getOrgao(siglaOrgao)` de
/// capaservicos.js (substring case-insensitive, nesta ordem de prioridade). É fiel ao JS — inclusive
/// no `"te"` genérico do fallback — porque o objetivo é reproduzir exatamente o card renderizado.
fn orgao_do_card(sigla: &str) -> &'static str {
    let s = sigla.to_lowercase();
    let contem = |palavras: &[&str]| palavras.iter().any(|p| s.contains(p));
    if contem(&["fazenda", "sefaz"]) {
        "FAZENDA"
    } else if contem(&["receita"]) {
        "RECEITA"
    } else if contem(&["cage"]) {
        "CAGE"
    } else if contem(&["tesouro", "te"]) {
        "TESOURO"
    } else {
        ""
    }
}

/// Monta os `Servico` de um público a partir das páginas da API do mesmo jeito que
/// `capaservicos.js` monta os cards: categorias em ordem alfabética com `"Outros"` por último, órgão
/// derivado do 1º serviço da categoria (aplicado a todos), link `<url>/<href>` e título aparado.
/// Produz a MESMA lista e ordem que o parser do DOM renderizado pelo Chrome produzia (mesmos `id`s).
fn montar_servicos(tipo: &TipoServicos, paginas: Vec<ApiPage>) -> Vec<Servico> {
    // Consolida por categoria preservando a ordem de chegada DENTRO da categoria (Vec).
    let mut categorias: Vec<String> = Vec::new();
    let mut por_categoria: HashMap<String, Vec<ApiServico>> = HashMap::new();
    for page in paginas {
        for (categoria, lista) in page.resultados {
            if !por_categoria.contains_key(&categoria) {
                categorias.push(categoria.clone());
            }
            por_categoria.entry(categoria).or_default().extend(lista);
        }
    }

    // Ordem de renderização do capaservicos.js: alfabética, com "Outros" sempre por último.
    categorias.sort();
    if let Some(pos) = categorias.iter().position(|c| c == "Outros") {
        let outros = categorias.remove(pos);
        categorias.push(outros);
    }

    let mut servicos = Vec::new();
    let mut id: usize = 1;
    for categoria in &categorias {
        let lista = &por_categoria[categoria];
        let Some(primeiro) = lista.first() else {
            continue;
        };
        let orgao = orgao_do_card(&primeiro.sigla_orgao).to_string();
        for s in lista {
            servicos.push(Servico {
                id,
                tipo: tipo.tipo.clone(),
                classe: categoria.clone(),
                orgao: orgao.clone(),
                // `${window.location.href}/${href}` no JS — reproduz o href exato do card do Chrome.
                link: format!("{}/{}", tipo.url, s.href),
                titulo: s.text.trim().to_string(),
                descricao: String::new(),
            });
            id += 1;
        }
    }
    servicos
}

/// Busca os serviços de um público direto do endpoint JSON (sem navegador): lê o `parent` do shell,
/// pagina a API e delega a montagem/ordenação a `montar_servicos`. O `fetch_html` cuida do
/// cache-first, do modo `--usecache` e das retentativas — igual às páginas de detalhe.
fn extrair_servicos_da_api(
    data_dir: &str,
    client: &Agent,
    tipo: &TipoServicos,
    use_cache: bool,
) -> Result<Vec<Servico>, Box<dyn std::error::Error>> {
    let shell = fetch_html(data_dir, client, &tipo.url, use_cache)?;
    let parent = PARENT_REGEX
        .captures(&shell)
        .and_then(|c| c.get(1))
        .map(|m| m.as_str().to_string())
        .ok_or_else(|| format!("atributo data-servico-parent ausente em {}", tipo.url))?;

    let mut paginas = Vec::new();
    let mut pagina = 1;
    loop {
        let url = format!("{}?parent={}&page={}", SERVICOS_API_BASE, parent, pagina);
        let raw = fetch_api(data_dir, &url, &tipo.url, use_cache)?;
        let page: ApiPage = serde_json::from_str(&raw)
            .map_err(|e| format!("JSON inválido da API de serviços em {}: {}", url, e))?;
        let mais = page.mais_resultados;
        paginas.push(page);
        if !mais {
            break;
        }
        pagina += 1;
    }

    Ok(montar_servicos(tipo, paginas))
}

fn fetch_html(
    data_dir: &str,
    client: &Agent,
    url: &str,
    use_cache: bool,
) -> Result<String, Box<dyn std::error::Error>> {
    // Retry/backoff é o kit::http::get_string (headers Accept + Accept-Language via GetOpts);
    // bridge map_err p/ o Box<dyn Error> deste crate. Cache-write no wrapper.
    if let Some(cached) =
        auli_scraper_kit::cache::read_or_bail(data_dir, "servicos", url, use_cache)
            .map_err(|e| e.to_string())?
    {
        return Ok(cached);
    }
    let body = auli_scraper_kit::http::get_string(
        client,
        url,
        &GetOpts {
            log_prefix: "RS",
            headers: &[("Accept", ACCEPT), ("Accept-Language", ACCEPT_LANGUAGE)],
            ..Default::default()
        },
    )
    .map_err(|e| e.to_string())?;
    // Vem com 200: sem esta guarda, entraria no cache e as próximas rodadas a leriam como página.
    if crate::f5::bloqueio_f5(&body) {
        return Err(format!("{}: o F5 devolveu desafio/bloqueio no lugar da página", url).into());
    }
    auli_scraper_kit::cache::write(data_dir, "servicos", url, &body);
    Ok(body)
}

/// A API `_service/*` via curl (ver `ACCEPT_JSON`); cache-first como o `fetch_html`.
fn fetch_api(
    data_dir: &str,
    url: &str,
    referer: &str,
    use_cache: bool,
) -> Result<String, Box<dyn std::error::Error>> {
    if let Some(cached) =
        auli_scraper_kit::cache::read_or_bail(data_dir, "servicos", url, use_cache)
            .map_err(|e| e.to_string())?
    {
        return Ok(cached);
    }
    let body = auli_scraper_kit::http::get_via_curl(
        url,
        // D-FROTA-UA: UA de navegador por legado, nunca testado com o AuliBot neste host.
        auli_scraper_kit::USER_AGENT,
        &GetOpts {
            log_prefix: "RS",
            headers: &[
                ("Accept", ACCEPT_JSON),
                ("Accept-Language", ACCEPT_LANGUAGE),
                ("Referer", referer),
            ],
            ..Default::default()
        },
    )
    .map_err(|e| e.to_string())?;
    // Só JSON entra no cache: o desafio do F5 vem com 200 e, gravado, envenenava as rodadas seguintes.
    if let Err(e) = serde_json::from_str::<serde::de::IgnoredAny>(&body) {
        let f5 = if crate::f5::bloqueio_f5(&body) {
            " (desafio/bloqueio do F5)"
        } else {
            ""
        };
        return Err(format!("{}: resposta não é JSON{}: {}", url, f5, e).into());
    }
    auli_scraper_kit::cache::write(data_dir, "servicos", url, &body);
    Ok(body)
}

fn fetch_cleaned_output_with_retry(
    data_dir: &str,
    client: &Agent,
    url: &str,
    use_cache: bool,
) -> Result<String, String> {
    // In --usecache mode a miss is permanent, so don't retry (and don't sleep between attempts).
    let max_attempts = if use_cache { 1 } else { 3 };
    let mut retry_delay = Duration::from_millis(1000);
    let mut last_error = String::new();

    for attempt in 1..=max_attempts {
        match fetch_html(data_dir, client, url, use_cache) {
            Ok(html_code) => match descricao_da_ficha(&html_code) {
                Some(texto) if !texto.is_empty() => return Ok(texto),
                _ => last_error = "página sem a ficha do serviço".to_string(),
            },
            Err(error) => {
                last_error = format!("http request failed: {}", error);
            }
        }

        if attempt < max_attempts {
            eprintln!(
                "Load failed for {} (attempt {}/{}): {}. Retrying in {:?}...",
                url, attempt, max_attempts, last_error, retry_delay
            );
            sleep(retry_delay);
            retry_delay = retry_delay.saturating_mul(2);
        }
    }

    Err(last_error)
}

/// As seções que ficam fora da descrição: os canais de contato e de acompanhamento da Receita, texto-padrão que
/// se repete palavra por palavra em 394 das 593 páginas (21/12/2026) e tomaria o lugar do serviço no contexto.
const SECOES_FORA: [&str; 3] = [
    "Mecanismos de Comunicação",
    "Procedimentos para Receber e Responder as Manifestações",
    "Mecanismos de Consulta sobre o Andamento do Serviço e Manifestação",
];

/// As linhas que são SÓ um aviso genérico do protocolo eletrônico, iguais em mais de 200 serviços. A que traz
/// algo mais na mesma linha fica (no 1899: "A declaração do item 4 acima deve ser assinada digitalmente").
fn aviso_generico(linha: &str) -> bool {
    linha
        .trim_end_matches(['.', ';'])
        .ends_with("nos locais e formatos indicados dentro do próprio serviço")
        || linha.starts_with("Assinatura Eletrônica, PDF, P7S e solução de erros")
}

/// A seção "Prazo". Na ficha ela é quanto o órgão leva para atender, mas a página não diz isso: lendo só
/// "Prazo: Até 300 (trezentos) dias." no "Recurso ao TARF", o chat respondeu que era o prazo para recorrer.
/// Ganha a explicação só quando é um tempo solto. A que se explica sozinha, ou que conta da ciência do
/// contribuinte (2073: "15 dias da ciência […], para envio do recurso"), fica como está no portal.
fn secao_prazo(corpo: &str) -> String {
    let minusculas = corpo.to_lowercase();
    let tempo_solto = minusculas.starts_with(|c: char| c.is_ascii_digit())
        || minusculas.starts_with("até ")
        || minusculas.starts_with("em até ")
        || minusculas.contains("será analisado em até ");
    if tempo_solto && !minusculas.contains("ciência") && !minusculas.contains("cientific") {
        format!(
            "Prazo de atendimento:\n{corpo}\nEsse é o tempo que o órgão leva para concluir, e não o prazo para \
             pedir ou recorrer."
        )
    } else {
        format!("Prazo:\n{corpo}")
    }
}

/// A tabela do 1701 ("Parcelamentos - Informações Gerais"): quantas parcelas, que entrada e com que garantia. O
/// portal a publica como figura, e sem ela o chat dizia que o ICMS da GIA não se parcela sem garantia. Foi
/// digitada em 31/12/2026 e só vale para a figura daquele dia ([`FIGURA_PARCELAMENTO`]): se o portal a trocar, a
/// tabela sai do texto, e a coleta avisa. Vem separada por garantia porque, linha a linha como na figura, o chat
/// deu "30 parcelas sem garantia".
const TABELA_PARCELAMENTO: &str = "<p>Número máximo de parcelas e entrada mínima, por pedido.</p>\
<p>Sem garantia, pela internet:</p><ul>\
<li>ICMS informado em GIA, GIA-SN, GIA-ST e DeSTDA: até 12 parcelas, com entrada mínima de 1/12.</li>\
<li>Demais naturezas (ICMS não declarado, multas formais, ITCD, taxas, não tributários etc.): até 36 parcelas, com \
entrada mínima de 1/36.</li>\
<li>IPVA (Auto de Lançamento e Dívida Ativa): até 5 parcelas, com entrada mínima de 1/5.</li></ul>\
<p>Com garantia (fiança pessoal, seguro garantia, fiança bancária ou hipoteca), por Protocolo Eletrônico:</p><ul>\
<li>ICMS informado em GIA, GIA-SN, GIA-ST e DeSTDA: até 30 parcelas, com entrada mínima de 1/30, ou até 60 \
parcelas, com entrada mínima de 6%.</li>\
<li>Demais naturezas (ICMS não declarado, multas formais, ITCD, taxas, não tributários etc.): até 60 parcelas, com \
entrada mínima de 6%.</li></ul>";

/// A impressão digital (FNV-1a) do `src` da figura que a [`TABELA_PARCELAMENTO`] transcreve.
const FIGURA_PARCELAMENTO: u64 = 0x1b2c_9792_1a48_58ad;

/// Abre a descrição do 1701, com as palavras de quem pergunta. A página é longa, trata de muita coisa e não diz
/// "débitos com o Estado": com ela inteira no índice, a ficha chega ao chat em 16 de 20 perguntas sobre parcelar
/// sem o começo desta frase, e nas 20 com ele.
pub(super) const ABERTURA_PARCELAMENTO: &str = "Como parcelar débitos com o Estado: número máximo de parcelas, \
entrada mínima e garantia para parcelar ICMS informado em GIA, auto de lançamento, dívida ativa, ITCD, multas e taxas.";

fn impressao_digital(texto: &str) -> u64 {
    texto.bytes().fold(0xcbf2_9ce4_8422_2325, |h, b| {
        (h ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3)
    })
}

static IMG: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r#"<img\b(?:[^>]*?\bsrc="([^"]*)")?[^>]*>"#).unwrap());

static FICHA: LazyLock<Selector> =
    LazyLock::new(|| Selector::parse("div.ficha-carta-servico").unwrap());

/// A descrição do serviço: todas as seções da ficha, na ordem da página, menos as [`SECOES_FORA`]. A seção
/// desconhecida ENTRA: o portal cria título novo sem avisar, e a lista do que sai é curta e conhecida.
///
/// O texto da "Descrição" vai primeiro e sem título, porque os 300 primeiros caracteres são o que a busca
/// vetoriza; o botão "Acessar o serviço", que na página vem no topo, vai para o fim pelo mesmo motivo.
fn descricao_da_ficha(html: &str) -> Option<String> {
    descricao_com_tabela(html, FIGURA_PARCELAMENTO)
}

/// [`descricao_da_ficha`], com a [`TABELA_PARCELAMENTO`] no lugar da figura de impressão digital `figura`.
fn descricao_com_tabela(html: &str, figura: u64) -> Option<String> {
    let doc = Html::parse_document(html);
    // A imagem sai e o link em volta dela fica. Quase todas são telas e botões; das poucas tabelas coladas como
    // figura (1701, 1815, 2977, 4485, 4548), que não têm texto que se possa ler aqui, só a do 1701 foi digitada.
    let ficha = doc.select(&FICHA).next()?.html();
    let mut com_tabela = false;
    let ficha = IMG.replace_all(&ficha, |img: &Captures| {
        let e_a_tabela = img
            .get(1)
            .is_some_and(|src| impressao_digital(src.as_str()) == figura);
        com_tabela |= e_a_tabela;
        if e_a_tabela { TABELA_PARCELAMENTO } else { "" }
    });
    let texto = |h: &str| {
        let opcoes = Opcoes {
            base: Some(SERVICOS_API_BASE),
            quebras_do_fonte: false,
        };
        html_para_texto(h, opcoes)
            .lines()
            .filter(|l| !aviso_generico(l))
            .collect::<Vec<_>>()
            .join("\n")
    };
    let (botao, secoes) = ficha.split_once("<h4>")?;
    let mut partes: Vec<String> = secoes
        .split("<h4>")
        .filter_map(|secao| {
            let (titulo, corpo) = secao.split_once("</h4>")?;
            let (titulo, corpo) = (texto(titulo), texto(corpo));
            let vazia = !corpo.contains(char::is_alphanumeric);
            if vazia || SECOES_FORA.contains(&titulo.as_str()) {
                None
            } else if titulo == "Descrição" {
                Some(corpo)
            } else if titulo.ends_with('?') {
                Some(format!("{titulo}\n{corpo}"))
            } else if titulo == "Prazo" {
                Some(secao_prazo(&corpo))
            } else {
                Some(format!("{titulo}:\n{corpo}"))
            }
        })
        .collect();
    partes.retain(|p| !p.is_empty());
    let mut ficha = partes.join("\n\n");
    if com_tabela {
        ficha = format!("{ABERTURA_PARCELAMENTO}\n{ficha}");
    }
    // Do topo (o botão e os links dos aplicativos) só entra a linha com endereço que o texto ainda não tem.
    for linha in texto(botao).lines() {
        let mut urls = linha.split('"').skip(1).step_by(2);
        if urls.any(|u| !ficha.contains(u.trim_end_matches('/'))) {
            ficha.push_str("\n\n");
            ficha.push_str(linha);
        }
    }
    Some(ficha)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::f5::teste::{DESAFIO, arquivos, dir_vazio, servidor_local};

    fn agente() -> Agent {
        auli_scraper_kit::build_agent(auli_scraper_kit::USER_AGENT, Some(Duration::from_secs(5)))
    }

    #[test]
    fn fetch_html_nao_grava_no_cache_a_pagina_do_f5() {
        let dir = dir_vazio("svc-html-f5");
        let url = format!("{}/servicos-ao-cidadao", servidor_local(DESAFIO));
        let r = fetch_html(dir.to_str().unwrap(), &agente(), &url, false);
        let n = arquivos(&dir);
        let _ = std::fs::remove_dir_all(&dir);
        assert!(r.is_err(), "a página do F5 tem de ser erro, não conteúdo");
        assert_eq!(n, 0, "a página do F5 não pode entrar no cache");
    }

    #[test]
    fn fetch_html_grava_no_cache_a_pagina_legitima() {
        // Controle: o mesmo caminho grava quando o conteúdo é bom — o "0 arquivos" acima não é vácuo.
        let dir = dir_vazio("svc-html-ok");
        let url = format!("{}/servicos-ao-cidadao", servidor_local("<html>ok</html>"));
        let r = fetch_html(dir.to_str().unwrap(), &agente(), &url, false);
        let n = arquivos(&dir);
        let _ = std::fs::remove_dir_all(&dir);
        assert_eq!(r.unwrap(), "<html>ok</html>");
        assert_eq!(n, 1);
    }

    #[test]
    fn fetch_api_nao_grava_no_cache_o_que_nao_e_json() {
        let dir = dir_vazio("svc-api-f5");
        let url = format!(
            "{}/_service/tudofacil/capaservicos",
            servidor_local(DESAFIO)
        );
        let r = fetch_api(dir.to_str().unwrap(), &url, "http://ref.test/", false);
        let n = arquivos(&dir);
        let _ = std::fs::remove_dir_all(&dir);
        assert!(r.unwrap_err().to_string().contains("F5"));
        assert_eq!(n, 0, "o desafio do F5 não pode entrar no cache");
    }

    #[test]
    fn fetch_api_grava_no_cache_o_json() {
        let dir = dir_vazio("svc-api-ok");
        let url = format!(
            "{}/_service/tudofacil/capaservicos",
            servidor_local(r#"{"a":1}"#)
        );
        let r = fetch_api(dir.to_str().unwrap(), &url, "http://ref.test/", false);
        let n = arquivos(&dir);
        let _ = std::fs::remove_dir_all(&dir);
        assert_eq!(r.unwrap(), r#"{"a":1}"#);
        assert_eq!(n, 1);
    }

    #[test]
    fn orgao_do_card_replica_o_getorgao_do_js() {
        assert_eq!(orgao_do_card("SECRETARIA DA FAZENDA"), "FAZENDA");
        assert_eq!(orgao_do_card("SEFAZ/RS"), "FAZENDA");
        assert_eq!(
            orgao_do_card("RECEITA ESTADUAL  - ICMS, IPVA E ITDC"),
            "RECEITA"
        );
        assert_eq!(orgao_do_card("CAGE - Contadoria e Auditoria-Geral"), "CAGE");
        assert_eq!(orgao_do_card("TESOURO DO ESTADO"), "TESOURO");
        // Fallback genérico "te" do JS (peculiar, mas replicado fielmente).
        assert_eq!(orgao_do_card("COMITE GESTOR"), "TESOURO");
        // Nada casa -> rótulo vazio (o card renderiza um `.label` vazio, que o pipeline lê como "").
        assert_eq!(orgao_do_card("PROCERGS"), "");
    }

    #[test]
    fn montar_servicos_ordena_e_mapeia_como_o_js() {
        let tipo = TipoServicos {
            tipo: "Empresas".into(),
            filename: "servicos-a-empresas".into(),
            url: "https://www.fazenda.rs.gov.br/servicos-a-empresas".into(),
        };
        // "Outros" declarado primeiro e categorias fora de ordem, de propósito.
        let json = r#"{
            "resultados": {
                "Outros": [
                    {"id":9,"href":"servicos?servico=9","text":"Zeta","siglaOrgao":"PROCERGS"}
                ],
                "Cadastro": [
                    {"id":1,"href":"servicos?servico=1","text":"  Alfa  ","siglaOrgao":"RECEITA ESTADUAL"},
                    {"id":2,"href":"servicos?servico=2","text":"Beta","siglaOrgao":"SEFAZ"}
                ],
                "Atendimento": [
                    {"id":3,"href":"servicos?servico=3","text":"Gama","siglaOrgao":"SECRETARIA DA FAZENDA"}
                ]
            },
            "mais-resultados": false
        }"#;
        let page: ApiPage = serde_json::from_str(json).unwrap();
        let servicos = montar_servicos(&tipo, vec![page]);

        // Ordem: categorias alfabéticas, "Outros" por último; ids sequenciais na ordem de render.
        let vistos: Vec<(&str, &str)> = servicos
            .iter()
            .map(|s| (s.classe.as_str(), s.titulo.as_str()))
            .collect();
        assert_eq!(
            vistos,
            vec![
                ("Atendimento", "Gama"),
                ("Cadastro", "Alfa"),
                ("Cadastro", "Beta"),
                ("Outros", "Zeta"),
            ]
        );
        assert_eq!(
            servicos.iter().map(|s| s.id).collect::<Vec<_>>(),
            vec![1, 2, 3, 4]
        );

        // Órgão vem do 1º serviço da categoria e vale para todos: Cadastro -> RECEITA (não SEFAZ).
        assert_eq!(servicos[1].orgao, "RECEITA");
        assert_eq!(servicos[2].orgao, "RECEITA");
        assert_eq!(servicos[0].orgao, "FAZENDA");
        assert_eq!(servicos[3].orgao, ""); // PROCERGS não casa

        // Link reconstruído e título aparado.
        assert_eq!(
            servicos[1].link,
            "https://www.fazenda.rs.gov.br/servicos-a-empresas/servicos?servico=1"
        );
        assert_eq!(servicos[1].titulo, "Alfa");
    }

    /// Uma ficha com o que as páginas do portal têm: botão no topo, link com negrito dentro, `http`, link da
    /// raiz, lista, imagem de loja, seção vazia, seção desconhecida e as três que ficam de fora.
    const FICHA_DE_TESTE: &str = r#"<div class="artigo__texto">Compartilhar</div>
        <div class="artigo__texto ficha-carta-servico">
        <div id="FichaAcesso"><a href="https://exemplo.test/servico">Acessar o serviço</a></div><hr>
        <h4>Descri&ccedil;&atilde;o</h4><div><p>Consulta de débitos.</p><p>Veja a <a href="http://lei.test/a"><b>Instrução</b></a>.</p></div><hr>
        <h4>Público</h4><div>--</div><hr>
        <h4>Etapas para realização do serviço</h4><div><ul><li>Primeiro</li><li>Depois, <a href="/ajuda">ajuda</a></li></ul><a href="https://loja.test/app"><img src="/btn.png"></a></div><hr>
        <h4>Mecanismos de Comunicação</h4><div>Texto padrão um</div><hr>
        <h4>Procedimentos para Receber e Responder as Manifestações</h4><div>Texto padrão dois</div><hr>
        <h4>Mecanismos de Consulta sobre o Andamento do Serviço e Manifestação</h4><div>Texto padrão três</div><hr>
        <h4>Quanto custa?</h4><div>Sem custo.</div><hr>
        <h4>Seção que o portal criou ontem</h4><div>Vale também.</div>
        </div><footer>Quem somos</footer>"#;

    #[test]
    fn descricao_da_ficha_traz_todas_as_secoes_menos_as_tres() {
        assert_eq!(
            descricao_da_ficha(FICHA_DE_TESTE).unwrap(),
            "Consulta de débitos.\nVeja a Instrução \"http://lei.test/a\".\n\n\
             Etapas para realização do serviço:\nPrimeiro\nDepois, ajuda \"https://www.fazenda.rs.gov.br/ajuda\"\n\"https://loja.test/app\"\n\n\
             Quanto custa?\nSem custo.\n\n\
             Seção que o portal criou ontem:\nVale também.\n\n\
             Acessar o serviço \"https://exemplo.test/servico\""
        );
    }

    #[test]
    fn sai_a_linha_que_e_so_aviso_e_o_botao_que_o_texto_ja_tem() {
        let ficha = r#"<div class="ficha-carta-servico"><a href="https://exemplo.test/portal/">Acessar o serviço</a>
            <h4>Descrição</h4><p>Pelo <a href="https://exemplo.test/portal">portal</a>.</p>
            <h4>Documentos Necessários</h4>
            <p>Formulário.</p>
            <p>Obs.: Os documentos devem ser anexados no Protocolo Eletrônico nos locais e formatos indicados dentro do próprio serviço.</p>
            <p>Assinatura Eletrônica, PDF, P7S e solução de erros - saiba mais <a href="https://exemplo.test/cards">aqui</a>.</p>
            <p>Obs.: Os documentos devem ser anexados nos locais e formatos indicados dentro do próprio serviço. A declaração deve ser assinada.</p></div>"#;
        assert_eq!(
            descricao_da_ficha(ficha).unwrap(),
            "Pelo portal \"https://exemplo.test/portal\".\n\nDocumentos Necessários:\nFormulário.\nObs.: Os documentos devem ser \
             anexados nos locais e formatos indicados dentro do próprio serviço. A declaração deve ser assinada."
        );
    }

    #[test]
    fn o_prazo_que_e_do_orgao_diz_que_nao_e_do_contribuinte() {
        for (corpo, do_orgao) in [
            ("Até 300 (trezentos) dias.", true),
            ("10 (dez) dias úteis contados do protocolo.", true),
            ("Em até 10 (dez) dias úteis.", true),
            (
                "O pedido de Revisão será analisado em até 20 (vinte) dias.",
                true,
            ),
            ("Imediato.", false),
            ("Prazos do Programa: adesão até 30/11/2026.", false),
            (
                "15 dias da ciência da notificação, para envio do recurso.",
                false,
            ),
            (
                "Em até 15 dias após publicação do ato cientificando as entidades.",
                false,
            ),
        ] {
            let ficha =
                format!(r#"<div class="ficha-carta-servico"><h4>Prazo</h4><p>{corpo}</p></div>"#);
            let esperado = if do_orgao {
                format!(
                    "Prazo de atendimento:\n{corpo}\nEsse é o tempo que o órgão leva para concluir, e não o \
                     prazo para pedir ou recorrer."
                )
            } else {
                format!("Prazo:\n{corpo}")
            };
            assert_eq!(descricao_da_ficha(&ficha).unwrap(), esperado);
        }
    }

    #[test]
    fn a_tabela_digitada_so_entra_no_lugar_da_figura_que_ela_transcreve() {
        let ficha = r#"<div class="ficha-carta-servico"><h4>Descrição</h4><p>Nas seguintes condições:</p>
            <p><img style="width: 9px" src="data:image/jpeg;base64,TABELA"></p><p>Regras.</p>
            <p><img src="data:image/png;base64,OUTRA"></p><h4>Público</h4><p>Todos</p></div>"#;
        let da_tabela = impressao_digital("data:image/jpeg;base64,TABELA");
        let com = descricao_com_tabela(ficha, da_tabela).unwrap();
        let abre =
            format!("{ABERTURA_PARCELAMENTO}\nNas seguintes condições:\nNúmero máximo de parcelas");
        assert!(com.starts_with(&abre), "{com}");
        assert_eq!(com.matches("até 12 parcelas").count(), 1, "{com}");
        let sem_garantia = com.split_once("Com garantia").unwrap().0;
        assert!(!sem_garantia.contains("até 30 parcelas"), "{com}");
        assert!(
            com.ends_with("entrada mínima de 6%.\nRegras.\n\nPúblico:\nTodos"),
            "{com}"
        );
        // O portal trocou a figura: a ficha sai como a de qualquer serviço.
        assert_eq!(
            descricao_com_tabela(ficha, da_tabela ^ 1).unwrap(),
            "Nas seguintes condições:\nRegras.\n\nPúblico:\nTodos"
        );
    }

    #[test]
    fn pagina_sem_ficha_nao_vira_descricao_vazia() {
        assert_eq!(descricao_da_ficha("<html><p>Manutenção</p></html>"), None);
    }
}
