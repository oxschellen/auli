//! Coleta do catálogo "Nossos Serviços" da SEFAZ-RJ.
//!
//! A fonte é UMA página WordPress server-rendered (D-RJ1): um menu com âncoras dá a ordem e os
//! nomes (em caixa mista) das ~14 categorias temáticas; cada âncora aponta para a seção com o
//! `<ul>` de links do serviço. Não há descrições (D-RJ3) nem eixo de público — modelamos um
//! público único "Serviços" (D-RJ4) com `classe` = categoria.
//!
//! O link NÃO é único no catálogo (CISC 2×, DARJ/ITD na mesma URL…): a identidade é
//! **`(link, titulo)`** (D-RJ2) e o mesmo par em mais de uma categoria vira UM `ServicoRaw` com
//! uma `Ocorrencia` por categoria. Por isso montamos `ServicoRaw` direto (padrão SP), sem o
//! `aggregate_servicos` do kit.
//!
//! Guards D-RJ5: a raspagem falha alto (nunca degrada) se vier página capada — na descoberta o
//! portal devolveu 1× a página vazia. Pela mesma razão, o cache só é gravado DEPOIS dos guards.
//!
//! ⚠️ ACESSO (D-RJ-WAF, 02/11/2026, docs/auli_pendencias.md §43): o portal passou a barrar coleta
//! automatizada em dois portões — UA de robô (AuliBot, curl, `HeadlessChrome`) recebe uma página de
//! "IP bloqueado" (o IP é o mesmo do navegador que abre a página), e qualquer outro UA recebe um
//! desafio JavaScript da proteção anti-robô. Só um navegador que execute o desafio recebe o
//! catálogo. Decisão do mantenedor: buscar a página por um Chromium headless — a única exceção da
//! frota à regra "sem navegador headless" —, uma navegação por rodada. Antes, um GET simples pelo
//! `ureq`: se o portal voltar a servir a página, o Chromium nem abre (o critério para desfazer a
//! exceção).
//!
//! Em 11/12/2026 o mantenedor estendeu a exceção à **sonda de descoberta das FAQs** ([`sondar`]):
//! o mesmo Chromium abre páginas avulsas e grava o HTML para o estudo, sem coleta nem snapshot. No
//! mesmo dia, à **coleta das FAQs** (D-RJFAQ-2): [`buscar_paginas`] traz as três páginas pelo mesmo
//! critério de saída do catálogo; o parse é do `faqs.rs`.

use std::collections::{HashMap, HashSet};
use std::time::Duration;

use anyhow::{Context, Result, anyhow, bail};
use auli_contract::{Ocorrencia, Publico, ServicoRaw};
use auli_scraper_kit::clean;
use auli_scraper_kit::http::GetOpts;
use scraper::{ElementRef, Html, Selector};

/// A página única do catálogo (D-RJ1).
pub const CATALOGO_URL: &str = "https://portal2.fazenda.rj.gov.br/nossos-servicos/";
/// Host para absolutizar links relativos.
const BASE: &str = "https://portal2.fazenda.rj.gov.br";

/// O público único do RJ (D-RJ4).
const PUBLICO_NOME: &str = "Serviços";
const PUBLICO_SLUG: &str = "nossos-servicos";

/// Guards D-RJ5 — mínimos observados na descoberta (14 categorias, ~90 ocorrências) com folga
/// para flutuação editorial, mas apertados o bastante para rejeitar página capada.
const MIN_CATEGORIAS_COM_ITENS: usize = 12;
const MIN_OCORRENCIAS: usize = 60;

/// Resultado do parse da página, antes dos guards. Separado de [`scrape`] para os testes
/// exercitarem o parser com fixtures (que são menores que os mínimos dos guards).
struct Catalogo {
    /// Um `ServicoRaw` por `(link, titulo)`, na ordem de descoberta.
    items: Vec<ServicoRaw>,
    /// `(nome, nº de itens)` por categoria, na ordem do menu.
    categorias: Vec<(String, usize)>,
    /// Links descartados pela regra de exclusão (href não-http após absolutização).
    excluidos: usize,
}

/// Raspa o catálogo e devolve `(items, publicos_ordem)` prontos para o snapshot v3.
pub fn scrape(
    data_dir: &str,
    use_cache: bool,
) -> Result<(Vec<ServicoRaw>, Vec<Publico>), Box<dyn std::error::Error>> {
    let (html, veio_do_cache) = fetch_catalogo(data_dir, use_cache)?;

    let catalogo = parse_catalogo(&html)?;
    for (nome, n) in &catalogo.categorias {
        println!("RJ: {} — {} itens", nome, n);
    }
    if catalogo.excluidos > 0 {
        eprintln!(
            "⚠️  RJ: {} link(s) descartado(s) pela regra de exclusão (href não-http).",
            catalogo.excluidos
        );
    }

    validar(&catalogo)?;

    // Cache só DEPOIS dos guards (D-RJ5): uma página capada nunca envenena o cache. (No hit de
    // cache os guards rodam de novo de graça — se um cache antigo reprovar, o erro manda limpar.)
    if !veio_do_cache {
        auli_scraper_kit::cache::write(data_dir, "servicos", CATALOGO_URL, &html);
    }

    let ocorrencias: usize = catalogo.items.iter().map(|s| s.ocorrencias.len()).sum();
    println!(
        "RJ: {} serviços ({} ocorrências) em {} categorias",
        catalogo.items.len(),
        ocorrencias,
        catalogo.categorias.len()
    );

    let publicos_ordem = vec![Publico {
        nome: PUBLICO_NOME.to_string(),
        slug: PUBLICO_SLUG.to_string(),
    }];
    Ok((catalogo.items, publicos_ordem))
}

/// Busca a página do catálogo: rede sempre; o cache só é lido com `--usecache`, e miss é erro
/// (D-RJ-WAF-5 — o cache-first escondeu meses de bloqueio). O fetch NÃO grava o cache — quem grava
/// é o [`scrape`], depois dos guards (D-RJ5). Retorna `(html, veio_do_cache)`.
fn fetch_catalogo(data_dir: &str, use_cache: bool) -> Result<(String, bool)> {
    if use_cache {
        let html = auli_scraper_kit::cache::read(data_dir, "servicos", CATALOGO_URL)
            .ok_or_else(|| anyhow!("cache miss para {CATALOGO_URL} (modo --usecache, sem rede)"))?;
        return Ok((html, true));
    }
    Ok((buscar_catalogo()?, false))
}

/// UA de navegador do Chromium (D-RJ-WAF): o headless novo se anuncia `HeadlessChrome`, que o
/// portal barra junto com o AuliBot e o curl.
const UA_NAVEGADOR: &str = "Mozilla/5.0 (X11; Linux x86_64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/130.0.0.0 Safari/537.36";
/// Quanto o Chromium espera o menu aparecer — o desafio executa e recarrega a página (3,5 s medidos).
const ESPERA_DO_MENU: Duration = Duration::from_secs(45);
/// Cortesia entre duas páginas da mesma rodada (sonda, FAQs e a sonda dos PDFs).
pub(crate) const CORTESIA: Duration = Duration::from_secs(1);

/// O que o portal devolveu. Só nomeia o erro: quem decide se a página serve são o parser e os
/// guards D-RJ5 (D-RJ-WAF-4) — `TSPD` não serve de critério, a proteção injeta o script dela também
/// na página boa.
#[derive(Debug, PartialEq)]
pub(crate) enum Resposta {
    /// A página de "IP bloqueado" que o portal dá a UA de robô (AuliBot, curl, `HeadlessChrome`).
    Bloqueio,
    /// O desafio JavaScript da proteção anti-robô, ainda não resolvido.
    Desafio,
    Pagina,
}

pub(crate) fn classificar(html: &str) -> Resposta {
    if html.contains("bloqueia acessos provenientes") {
        Resposta::Bloqueio
    } else if html.contains("Please enable JavaScript") {
        Resposta::Desafio
    } else {
        Resposta::Pagina
    }
}

/// Primeiro um GET simples, com o UA do kit: é o critério de saída da D-RJ-WAF — se o portal voltar a
/// servir a página sem o desafio, o navegador nem abre. Senão, o Chromium.
///
/// D-FROTA-UA: UA de navegador porque o portal responde ao AuliBot com a página de "IP bloqueado", não
/// com o desafio (docs/auli_scraper_pendências.md §4).
fn buscar_catalogo() -> Result<String> {
    let agent =
        auli_scraper_kit::build_agent(auli_scraper_kit::USER_AGENT, Some(Duration::from_secs(30)));
    let html = auli_scraper_kit::http::get_string(
        &agent,
        CATALOGO_URL,
        &GetOpts {
            log_prefix: "RJ",
            ..Default::default()
        },
    )?;
    match classificar(&html) {
        Resposta::Pagina => {
            eprintln!(
                "⚠️  RJ: o portal serviu o catálogo sem o desafio JavaScript — a exceção D-RJ-WAF (Chromium) pode cair."
            );
            Ok(html)
        }
        r => {
            println!("RJ: GET simples → {r:?}; buscando pelo Chromium (D-RJ-WAF)");
            buscar_com_chromium()
        }
    }
}

/// Abre o Chromium headless com o UA de navegador (D-RJ-WAF). O `Browser` fecha o processo no drop,
/// inclusive no caminho de erro (D-RJ-WAF-7).
pub(crate) fn abrir_chromium() -> Result<headless_chrome::Browser> {
    use headless_chrome::{Browser, LaunchOptions};
    use std::ffi::OsStr;

    let chrome = caminho_do_chromium()?;
    println!("RJ: Chromium {}", chrome.display());
    let ua = format!("--user-agent={UA_NAVEGADOR}");
    let opcoes = LaunchOptions::default_builder()
        .path(Some(chrome))
        .headless(true)
        .window_size(Some((1366, 768)))
        .idle_browser_timeout(Duration::from_secs(120))
        .args(vec![OsStr::new(&ua), OsStr::new("--lang=pt-BR")])
        .build()
        .map_err(|e| anyhow!("opções do Chromium: {e}"))?;
    Browser::new(opcoes)
}

/// Uma navegação pelo Chromium headless: espera o menu de categorias e devolve o HTML renderizado.
fn buscar_com_chromium() -> Result<String> {
    let browser = abrir_chromium()?;
    let tab = browser.new_tab()?;
    tab.navigate_to(CATALOGO_URL)?;
    let menu = tab.wait_for_element_with_custom_timeout("a[href^='#']", ESPERA_DO_MENU);
    let html = tab.get_content()?;
    match (classificar(&html), menu) {
        (Resposta::Pagina, Ok(_)) => Ok(html),
        (Resposta::Bloqueio, _) => {
            bail!(
                "o portal barrou o Chromium pelo UA (a página de \"IP bloqueado\") — o UA_NAVEGADOR mudou?"
            )
        }
        (r, _) => bail!(
            "o desafio JavaScript não se resolveu em {}s ({r:?}, {} B) — a proteção passou a detectar o Chromium headless?",
            ESPERA_DO_MENU.as_secs(),
            html.len()
        ),
    }
}

/// O Chromium do Playwright (`npx playwright install chromium`): `AULI_CHROME_PATH`, se definida;
/// senão a versão mais nova em `~/.cache/ms-playwright/` — o diretório leva o número da versão e muda
/// a cada instalação, então não vale fixar o caminho.
fn caminho_do_chromium() -> Result<std::path::PathBuf> {
    if let Some(p) = std::env::var_os("AULI_CHROME_PATH") {
        return Ok(p.into());
    }
    let raiz = std::path::Path::new(&std::env::var("HOME")?).join(".cache/ms-playwright");
    let nomes: Vec<String> = std::fs::read_dir(&raiz)
        .map(|d| {
            d.filter_map(|e| e.ok()?.file_name().into_string().ok())
                .collect()
        })
        .unwrap_or_default();
    escolher_chromium(&nomes)
        .map(|n| raiz.join(n).join("chrome-linux64/chrome"))
        .filter(|p| p.is_file())
        .ok_or_else(|| {
            anyhow!(
                "sem Chromium para o RJ (D-RJ-WAF): defina AULI_CHROME_PATH ou rode `npx playwright install chromium`"
            )
        })
}

/// O diretório `chromium-<N>` de maior `N`. O `chromium_headless_shell-*` fica de fora: é outro
/// binário, o headless antigo.
fn escolher_chromium(nomes: &[String]) -> Option<&str> {
    nomes
        .iter()
        .filter_map(|n| {
            Some((
                n.strip_prefix("chromium-")?.parse::<u32>().ok()?,
                n.as_str(),
            ))
        })
        .max()
        .map(|(_, n)| n)
}

/// As páginas de FAQ achadas por busca na web em 11/12/2026, sem tocar o portal
/// (docs/auli_scraper_pendências.md §4). O `sonda` sem URLs abre estas.
pub const SONDA_URLS: &[&str] = &[
    "https://portal.fazenda.rj.gov.br/ouvidoria/perguntas-frequentes-faq/",
    "https://portal.fazenda.rj.gov.br/scdi/perguntas-frequentes/",
    "https://portal.fazenda.rj.gov.br/pagamentos/duvidas-frequentes/",
    "https://portal.fazenda.rj.gov.br/declan-ipm/duvidas-frequentes/",
    "https://portal.fazenda.rj.gov.br/fale-conosco",
];

/// Sonda de descoberta das FAQs (D-RJ-WAF estendida pelo mantenedor em 11/12/2026): abre cada URL no
/// mesmo Chromium, espera o desafio se resolver e grava o HTML renderizado em `cache/sonda/`, para o
/// estudo ler sem rede. Não faz parse nem grava snapshot. Uma navegação por URL, 1 s entre elas.
pub fn sondar(data_dir: &str, urls: &[&str]) -> Result<()> {
    let browser = abrir_chromium()?;
    let tab = browser.new_tab()?;
    let mut falhas = 0;
    for (i, url) in urls.iter().enumerate() {
        if i > 0 {
            std::thread::sleep(CORTESIA);
        }
        match navegar(&tab, url) {
            Ok(html) => {
                auli_scraper_kit::cache::write(data_dir, "sonda", url, &html);
                println!(
                    "RJ sonda: ✅ {url} — {} B, título \"{}\"",
                    html.len(),
                    titulo(&html)
                );
                // O arquivo leva a URL pedida; um redirecionamento é achado para o estudo.
                let final_ = tab.get_url();
                if final_ != *url {
                    println!("           → a aba terminou em {final_}");
                }
            }
            Err(e) => {
                falhas += 1;
                eprintln!("RJ sonda: ❌ {url} — {e}");
            }
        }
    }
    println!(
        "RJ sonda: {} de {} páginas gravadas em {data_dir}/cache/sonda/",
        urls.len() - falhas,
        urls.len()
    );
    if falhas > 0 {
        bail!("{falhas} página(s) da sonda não vieram");
    }
    Ok(())
}

/// Páginas avulsas do portal — as FAQs (D-RJFAQ-2) — pelo critério de saída do catálogo: um GET
/// simples na primeira; se o portal a servir sem o desafio, as outras vão pelo GET também e o
/// Chromium nem abre. Senão, um Chromium para todas, uma navegação por página, 1 s entre elas.
/// Devolve o HTML na ordem das URLs; quem decide se a página serve é o parser. Não grava cache.
pub(crate) fn buscar_paginas(urls: &[&str]) -> Result<Vec<String>> {
    let Some(primeira) = urls.first() else {
        return Ok(Vec::new());
    };
    let agent =
        auli_scraper_kit::build_agent(auli_scraper_kit::USER_AGENT, Some(Duration::from_secs(30)));
    let get = |url: &str| {
        auli_scraper_kit::http::get_string(
            &agent,
            url,
            &GetOpts {
                log_prefix: "RJ",
                ..Default::default()
            },
        )
    };
    let html = get(primeira)?;
    let r = classificar(&html);
    if r == Resposta::Pagina {
        eprintln!(
            "⚠️  RJ: o portal serviu {primeira} sem o desafio JavaScript — a exceção D-RJ-WAF (Chromium) pode cair."
        );
        let mut paginas = vec![html];
        for url in &urls[1..] {
            std::thread::sleep(CORTESIA);
            paginas.push(get(url)?);
        }
        return Ok(paginas);
    }
    println!("RJ: GET simples → {r:?}; buscando pelo Chromium (D-RJ-WAF)");
    let browser = abrir_chromium()?;
    let tab = browser.new_tab()?;
    let mut paginas = Vec::new();
    for (i, url) in urls.iter().enumerate() {
        if i > 0 {
            std::thread::sleep(CORTESIA);
        }
        paginas.push(navegar(&tab, url).with_context(|| format!("RJ: {url}"))?);
    }
    Ok(paginas)
}

/// Uma navegação da aba: vai à URL e espera a página ficar pronta ([`esperar_pagina`]).
pub(crate) fn navegar(tab: &headless_chrome::Tab, url: &str) -> Result<String> {
    tab.navigate_to(url)?.wait_until_navigated()?;
    esperar_pagina(tab)
}

/// Espera a aba chegar à página pedida: a sonda não conhece a página, então não há elemento a
/// esperar como o menu do catálogo — relê o conteúdo até [`pagina_pronta`].
fn esperar_pagina(tab: &headless_chrome::Tab) -> Result<String> {
    let inicio = std::time::Instant::now();
    loop {
        let html = tab.get_content().unwrap_or_default();
        if pagina_pronta(&html) {
            return Ok(html);
        }
        let r = classificar(&html);
        if r == Resposta::Bloqueio {
            bail!(
                "o portal barrou o Chromium pelo UA (a página de \"IP bloqueado\") — o UA_NAVEGADOR mudou?"
            );
        }
        if inicio.elapsed() > ESPERA_DO_MENU {
            bail!(
                "a página não ficou pronta em {}s ({r:?}, {} B) — a proteção passou a detectar o Chromium headless?",
                ESPERA_DO_MENU.as_secs(),
                html.len()
            );
        }
        std::thread::sleep(Duration::from_millis(500));
    }
}

/// A página chegou quando não é bloqueio nem desafio e tem `<title>` com texto: a aba em branco e a
/// recarga do desafio não têm, a página de "IP bloqueado" também não.
fn pagina_pronta(html: &str) -> bool {
    classificar(html) == Resposta::Pagina && !titulo(html).is_empty()
}

/// O texto do `<title>`, sem espaços nas pontas; vazio se não houver.
pub(crate) fn titulo(html: &str) -> String {
    let sel = Selector::parse("title").unwrap();
    Html::parse_document(html)
        .select(&sel)
        .next()
        .map(|t| t.text().collect::<String>().trim().to_string())
        .unwrap_or_default()
}

/// Faz o parse da página inteira: menu → categorias na ordem; seção de cada categoria → itens;
/// dobra por `(link, titulo)` acumulando ocorrências (D-RJ2). Falha se uma âncora do menu não
/// tiver seção correspondente (guard de estrutura, parte do D-RJ5).
fn parse_catalogo(html: &str) -> Result<Catalogo> {
    let doc = Html::parse_document(html);

    // Todos os elementos com id, para validar âncoras e localizar seções (primeiro id vence).
    let sel_com_id = Selector::parse("[id]").unwrap();
    let mut por_id: HashMap<String, ElementRef> = HashMap::new();
    for el in doc.select(&sel_com_id) {
        if let Some(id) = el.value().attr("id") {
            por_id.entry(id.to_string()).or_insert(el);
        }
    }

    let menu = extrair_menu(&doc, &por_id)?;
    let ids_menu: HashSet<String> = menu.iter().map(|(id, _)| id.clone()).collect();

    let mut items: Vec<ServicoRaw> = Vec::new();
    let mut indice: HashMap<(String, String), usize> = HashMap::new();
    let mut categorias: Vec<(String, usize)> = Vec::new();
    let mut excluidos = 0usize;

    for (id, nome) in &menu {
        let alvo = por_id.get(id).ok_or_else(|| {
            anyhow!(
                "âncora '#{}' do menu ('{}') sem seção correspondente — markup mudou?",
                id,
                nome
            )
        })?;

        let mut n_itens = 0usize;
        for (titulo, href) in links_da_categoria(*alvo, &ids_menu) {
            let Some(link) = canonical(&href) else {
                excluidos += 1;
                continue;
            };
            let titulo = clean(&titulo);
            if titulo.is_empty() {
                excluidos += 1;
                continue;
            }
            n_itens += 1;

            let chave = (link.clone(), titulo.clone());
            let idx = *indice.entry(chave).or_insert_with(|| {
                items.push(ServicoRaw {
                    titulo,
                    descricao: String::new(), // D-RJ3: a página não tem corpo; v1 sem descrição.
                    link,
                    orgao: "SEFAZ-RJ".to_string(),
                    ocorrencias: Vec::new(),
                });
                items.len() - 1
            });
            let oc = &mut items[idx].ocorrencias;
            if !oc.iter().any(|o| o.classe == *nome) {
                oc.push(Ocorrencia {
                    publico: PUBLICO_NOME.to_string(),
                    classe: nome.clone(),
                });
            }
        }
        categorias.push((nome.clone(), n_itens));
    }

    Ok(Catalogo {
        items,
        categorias,
        excluidos,
    })
}

/// Extrai do documento a lista ordenada `(id_da_âncora, nome_em_caixa_mista)` das categorias.
///
/// Heurística sem dependência de classes CSS do tema: candidatos são todos os `<a href="#…">`
/// cujo alvo existe no documento; o menu é o MAIOR grupo de candidatos sob o mesmo contêiner
/// (`ul`/`ol`/`nav` ancestral — a página tem poucas âncoras fora dele, como "voltar ao topo").
fn extrair_menu(doc: &Html, por_id: &HashMap<String, ElementRef>) -> Result<Vec<(String, String)>> {
    let sel_ancora = Selector::parse(r##"a[href^="#"]"##).unwrap();

    // (chave do contêiner, id alvo, nome), em ordem de documento.
    let mut candidatos: Vec<(usize, String, String)> = Vec::new();
    let mut chaves: HashMap<_, usize> = HashMap::new();

    for a in doc.select(&sel_ancora) {
        let Some(href) = a.value().attr("href") else {
            continue;
        };
        let alvo = href.trim_start_matches('#');
        if alvo.is_empty() || !por_id.contains_key(alvo) {
            continue;
        }
        let nome = clean(&a.text().collect::<String>());
        if nome.is_empty() {
            continue;
        }
        // Chave de agrupamento: o `ul`/`ol`/`nav` ancestral mais próximo (o `<a>` vive dentro de
        // um `<li>`, então o pai direto não agruparia nada). Fallback: o pai direto. O tipo
        // (`NodeId` do ego_tree) fica inferido para não depender do re-export do `scraper`.
        let node_chave = {
            let mut chave = a.parent().map(|p| p.id()).unwrap_or_else(|| a.id());
            for anc in a.ancestors() {
                if let Some(el) = ElementRef::wrap(anc) {
                    let tag = el.value().name();
                    if tag == "ul" || tag == "ol" || tag == "nav" {
                        chave = anc.id();
                        break;
                    }
                }
            }
            chave
        };
        let proximo = chaves.len();
        let chave = *chaves.entry(node_chave).or_insert(proximo);
        candidatos.push((chave, alvo.to_string(), nome));
    }

    if candidatos.is_empty() {
        bail!("menu de categorias não encontrado (nenhuma âncora interna válida) — markup mudou?");
    }

    // O maior grupo é o menu; empate resolve pela primeira aparição no documento.
    let mut contagem: HashMap<usize, usize> = HashMap::new();
    for (chave, ..) in &candidatos {
        *contagem.entry(*chave).or_insert(0) += 1;
    }
    let melhor = candidatos
        .iter()
        .map(|(chave, ..)| *chave)
        .max_by_key(|chave| (contagem[chave], usize::MAX - *chave))
        .unwrap();

    let mut vistos = HashSet::new();
    let menu: Vec<(String, String)> = candidatos
        .into_iter()
        .filter(|(chave, id, _)| *chave == melhor && vistos.insert(id.clone()))
        .map(|(_, id, nome)| (id, nome))
        .collect();

    Ok(menu)
}

/// Coleta os `(titulo, href)` da seção de uma categoria, dado o elemento-alvo da âncora.
///
/// Cobre os formatos usuais de âncora do WordPress:
/// 1. id num contêiner que envolve a lista → os links estão DENTRO do alvo;
/// 2. id no heading (ou num span/anchor vazio) → os links estão nos IRMÃOS seguintes, até
///    aparecer a próxima seção (um irmão que é/contém outro id do menu);
/// 3. id num filho do heading → idem, subindo um nível (irmãos do pai).
fn links_da_categoria(alvo: ElementRef, ids_menu: &HashSet<String>) -> Vec<(String, String)> {
    let sel_link = Selector::parse("li a[href]").unwrap();

    // 1. Dentro do próprio alvo.
    let dentro: Vec<(String, String)> = colher_links(alvo, &sel_link);
    if !dentro.is_empty() {
        return dentro;
    }

    // 2. Irmãos seguintes do alvo, até a próxima seção.
    let nos_irmaos = colher_ate_proxima_secao(alvo, ids_menu, &sel_link);
    if !nos_irmaos.is_empty() {
        return nos_irmaos;
    }

    // 3. Irmãos seguintes do PAI do alvo (id em filho do heading).
    if let Some(pai) = alvo.parent().and_then(ElementRef::wrap) {
        return colher_ate_proxima_secao(pai, ids_menu, &sel_link);
    }
    Vec::new()
}

/// Links `li > a[href]` dentro de um elemento.
fn colher_links(el: ElementRef, sel_link: &Selector) -> Vec<(String, String)> {
    el.select(sel_link)
        .filter_map(|a| {
            let href = a.value().attr("href")?.to_string();
            Some((a.text().collect::<String>(), href))
        })
        .collect()
}

/// Percorre os irmãos seguintes de `inicio` colhendo links, parando ANTES do irmão que é (ou
/// contém) outra âncora do menu — a próxima seção.
fn colher_ate_proxima_secao(
    inicio: ElementRef,
    ids_menu: &HashSet<String>,
    sel_link: &Selector,
) -> Vec<(String, String)> {
    let sel_com_id = Selector::parse("[id]").unwrap();
    let mut out = Vec::new();
    for irmao in inicio.next_siblings() {
        let Some(el) = ElementRef::wrap(irmao) else {
            continue;
        };
        let proprio = el
            .value()
            .attr("id")
            .map(|id| ids_menu.contains(id))
            .unwrap_or(false);
        let contem = el.select(&sel_com_id).any(|d| {
            d.value()
                .attr("id")
                .map(|id| ids_menu.contains(id))
                .unwrap_or(false)
        });
        if proprio || contem {
            break;
        }
        out.extend(colher_links(el, sel_link));
    }
    out
}

/// Guards D-RJ5 — reprovam página capada com erro descritivo.
fn validar(catalogo: &Catalogo) -> Result<()> {
    let com_itens = catalogo.categorias.iter().filter(|(_, n)| *n > 0).count();
    if com_itens < MIN_CATEGORIAS_COM_ITENS {
        bail!(
            "página capada? só {} categoria(s) com itens (mínimo {}). Se veio do cache, limpe \
             data/rj/raw/cache/ e re-raspe.",
            com_itens,
            MIN_CATEGORIAS_COM_ITENS
        );
    }
    let ocorrencias: usize = catalogo.items.iter().map(|s| s.ocorrencias.len()).sum();
    if ocorrencias < MIN_OCORRENCIAS {
        bail!(
            "página capada? só {} ocorrência(s) no total (mínimo {}). Se veio do cache, limpe \
             data/rj/raw/cache/ e re-raspe.",
            ocorrencias,
            MIN_OCORRENCIAS
        );
    }
    Ok(())
}

/// URL canônica do item: trim; absoluto fica; protocol-relative ganha `https:`; relativo `/…`
/// ganha o host do portal. Devolve `None` para o que a regra de exclusão descarta (âncoras,
/// `javascript:`, `mailto:`, `tel:` e qualquer resultado não-http).
fn canonical(url: &str) -> Option<String> {
    let u = url.trim();
    let abs = if u.starts_with("http://") || u.starts_with("https://") {
        u.to_string()
    } else if let Some(rest) = u.strip_prefix("//") {
        format!("https://{}", rest)
    } else if u.starts_with('/') {
        format!("{}{}", BASE, u)
    } else {
        return None; // '#…', 'javascript:…', 'mailto:…', 'tel:…', relativo sem barra…
    };
    Some(abs)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Fixture sintética: menu (ul de âncoras) + seções passadas pelo chamador.
    fn pagina(menu: &str, secoes: &str) -> String {
        format!(
            r##"<html><body>
            <a href="#conteudo">Ir para o conteúdo</a>
            <nav><ul>{menu}</ul></nav>
            <div id="conteudo">{secoes}</div>
            </body></html>"##
        )
    }

    const MENU_2: &str = r##"
        <li><a href="#Atendimento">Atendimento</a></li>
        <li><a href="#Cadastros">Cadastro</a></li>"##;

    #[test]
    fn menu_da_ordem_e_nomes_e_secao_por_wrapper() {
        // Caso 1 de links_da_categoria: id num wrapper que contém a lista.
        let html = pagina(
            MENU_2,
            r##"
            <div id="Atendimento"><h2>ATENDIMENTO</h2>
              <ul><li><a href="https://a.rj.gov.br/x">Agendamento</a></li></ul></div>
            <div id="Cadastros"><h2>CADASTROS</h2>
              <ul><li><a href="https://b.rj.gov.br/y">CISC</a></li></ul></div>"##,
        );
        let c = parse_catalogo(&html).unwrap();
        assert_eq!(
            c.categorias,
            vec![("Atendimento".to_string(), 1), ("Cadastro".to_string(), 1)],
            "ordem e nomes vêm do MENU (caixa mista), não dos headings"
        );
        assert_eq!(c.items.len(), 2);
        assert_eq!(c.items[0].ocorrencias[0].classe, "Atendimento");
        assert_eq!(c.items[0].ocorrencias[0].publico, PUBLICO_NOME);
    }

    #[test]
    fn secao_por_heading_com_id_e_irmaos() {
        // Caso 2: id no heading, lista como irmã — colhe até a próxima seção e para nela.
        let html = pagina(
            MENU_2,
            r##"
            <h2 id="Atendimento">ATENDIMENTO</h2>
            <ul><li><a href="https://a.rj.gov.br/1">Um</a></li>
                <li><a href="https://a.rj.gov.br/2">Dois</a></li></ul>
            <h2 id="Cadastros">CADASTROS</h2>
            <ul><li><a href="https://b.rj.gov.br/3">Três</a></li></ul>"##,
        );
        let c = parse_catalogo(&html).unwrap();
        assert_eq!(
            c.categorias,
            vec![("Atendimento".into(), 2), ("Cadastro".into(), 1)]
        );
        assert!(c.items.iter().all(|s| s.ocorrencias.len() == 1));
    }

    #[test]
    fn mesmo_link_e_titulo_em_duas_categorias_vira_um_servico_com_duas_ocorrencias() {
        // D-RJ2, lado "fiel depositário".
        let html = pagina(
            MENU_2,
            r##"
            <div id="Atendimento"><ul><li><a href="/scdi">SCDI Fiel Depositário</a></li></ul></div>
            <div id="Cadastros"><ul><li><a href="/scdi">SCDI Fiel Depositário</a></li></ul></div>"##,
        );
        let c = parse_catalogo(&html).unwrap();
        assert_eq!(c.items.len(), 1);
        assert_eq!(
            c.items[0].link,
            format!("{}/scdi", BASE),
            "relativo absolutizado"
        );
        let classes: Vec<_> = c.items[0]
            .ocorrencias
            .iter()
            .map(|o| o.classe.as_str())
            .collect();
        assert_eq!(classes, vec!["Atendimento", "Cadastro"]);
    }

    #[test]
    fn mesmo_link_com_titulos_diferentes_sao_dois_servicos() {
        // D-RJ2, lado "DARJ/ITD": a identidade é (link, titulo).
        let html = pagina(
            MENU_2,
            r##"
            <div id="Atendimento"><ul>
              <li><a href="https://faz.rj.gov.br/pagamento">Emissão DARJ</a></li>
              <li><a href="https://faz.rj.gov.br/pagamento">Emitir pagamento de ITD</a></li>
            </ul></div>
            <div id="Cadastros"><ul><li><a href="https://b.rj/x">Outro</a></li></ul></div>"##,
        );
        let c = parse_catalogo(&html).unwrap();
        assert_eq!(c.items.len(), 3);
        assert_eq!(c.categorias[0].1, 2);
    }

    #[test]
    fn exclui_ancoras_javascript_e_titulo_vazio() {
        let html = pagina(
            MENU_2,
            r##"
            <div id="Atendimento"><ul>
              <li><a href="#topo">Voltar ao topo</a></li>
              <li><a href="javascript:void(0)">Clique</a></li>
              <li><a href="https://ok.rj.gov.br/s">Serviço válido</a></li>
            </ul></div>
            <div id="Cadastros"><ul><li><a href="https://b.rj/x">Outro</a></li></ul></div>"##,
        );
        let c = parse_catalogo(&html).unwrap();
        assert_eq!(c.items.len(), 2);
        assert_eq!(c.excluidos, 2);
        assert_eq!(c.categorias[0].1, 1);
    }

    #[test]
    fn ancora_sem_alvo_no_documento_nao_vira_categoria() {
        let html = pagina(
            r##"<li><a href="#Atendimento">Atendimento</a></li>
                <li><a href="#NaoExiste">Fantasma</a></li>"##,
            r##"<div id="Atendimento"><ul><li><a href="https://a.rj/1">Um</a></li></ul></div>"##,
        );
        // "#NaoExiste" não tem alvo no documento: nem entra como candidato de menu — e aí o
        // fantasma simplesmente não vira categoria. O erro de "âncora sem seção" cobre o caso de
        // o alvo sumir DEPOIS (id existe em outro lugar mas markup quebrado) — aqui validamos o
        // comportamento de não inventar categoria.
        let c = parse_catalogo(&html).unwrap();
        assert_eq!(c.categorias.len(), 1);
    }

    #[test]
    fn guards_reprovam_pagina_capada() {
        let html = pagina(
            MENU_2,
            r##"
            <div id="Atendimento"><ul><li><a href="https://a.rj/1">Um</a></li></ul></div>
            <div id="Cadastros"><ul><li><a href="https://b.rj/2">Dois</a></li></ul></div>"##,
        );
        let c = parse_catalogo(&html).unwrap();
        let err = validar(&c).unwrap_err().to_string();
        assert!(
            err.contains("categoria"),
            "esperava reprovação por categorias, veio: {err}"
        );
    }

    #[test]
    fn canonical_cobre_os_formatos() {
        assert_eq!(
            canonical(" https://x.gov.br/a "),
            Some("https://x.gov.br/a".into())
        );
        assert_eq!(canonical("/darj"), Some(format!("{}/darj", BASE)));
        assert_eq!(
            canonical("//gnre.pe.gov.br/x"),
            Some("https://gnre.pe.gov.br/x".into())
        );
        assert_eq!(canonical("#Cadastros"), None);
        assert_eq!(canonical("javascript:void(0)"), None);
        assert_eq!(canonical("mailto:x@y.br"), None);
    }

    // Recortes das respostas reais de 02/11/2026 (D-RJ-WAF): a página de "IP bloqueado" que o AuliBot
    // recebe; o desafio JavaScript que o UA do kit recebe (sem o script ofuscado nem a imagem e o
    // áudio do captcha); e o começo do catálogo que o Chromium recebe — com o script `TSPD` que a
    // proteção injeta também na página boa.
    const BLOQUEIO: &str = include_str!("../tests/fixtures/rj-bloqueio.html");
    const DESAFIO: &str = include_str!("../tests/fixtures/rj-desafio.html");
    const PAGINA_INICIO: &str = include_str!("../tests/fixtures/rj-pagina-inicio.html");

    #[test]
    fn classifica_bloqueio_desafio_e_pagina_mesmo_com_tspd() {
        assert_eq!(classificar(BLOQUEIO), Resposta::Bloqueio);
        assert_eq!(classificar(DESAFIO), Resposta::Desafio);
        assert!(PAGINA_INICIO.contains("TSPD"));
        assert_eq!(classificar(PAGINA_INICIO), Resposta::Pagina);
    }

    #[test]
    fn sonda_so_aceita_pagina_com_titulo_que_nao_seja_bloqueio_nem_desafio() {
        // O título do catálogo renderizado em 02/11 vem em várias linhas.
        let pagina = "<html><head><title>\n   Nossos Serviços - Secretaria de Estado de Fazenda do Rio de Janeiro   \n</title></head><body></body></html>";
        assert!(pagina_pronta(pagina));
        assert_eq!(
            titulo(pagina),
            "Nossos Serviços - Secretaria de Estado de Fazenda do Rio de Janeiro"
        );
        // A aba em branco: antes da navegação e na recarga do desafio.
        assert!(!pagina_pronta("<html><head></head><body></body></html>"));
        assert!(!pagina_pronta(""));
        assert!(!pagina_pronta(BLOQUEIO));
        assert!(!pagina_pronta(DESAFIO));
        // O desafio não vira página só por ganhar um título.
        let desafio_com_titulo = DESAFIO.replacen("<head>", "<head><title>Aguarde</title>", 1);
        assert_eq!(titulo(&desafio_com_titulo), "Aguarde");
        assert!(!pagina_pronta(&desafio_com_titulo));
    }

    #[test]
    fn chromium_mais_novo_do_playwright_sem_o_headless_shell() {
        let nomes: Vec<String> = [
            "chromium-1208",
            "chromium_headless_shell-1300",
            "chromium-1248",
            "ffmpeg-1013",
        ]
        .map(String::from)
        .to_vec();
        assert_eq!(escolher_chromium(&nomes), Some("chromium-1248"));
        assert_eq!(escolher_chromium(&["ffmpeg-1011".to_string()]), None);
    }
}
