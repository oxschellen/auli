// SEFAZ-RJ FAQs — as páginas de dúvidas frequentes de três subsites do WordPress multisite em
// `portal.fazenda.rj.gov.br`: Pagamentos, DECLAN-IPM e Ouvidoria. Estudo, medições e decisões:
// docs/faqs/ESTUDO-RJ-Faqs.md (D-RJFAQ-1..6).
//
// Sem página central e sem API acessível: uma lista curada de 3 páginas, HTML server-side, atrás da mesma
// proteção anti-robô do catálogo — vêm pelo `rj::buscar_paginas` (D-RJ-WAF estendida às FAQs, D-RJFAQ-2).
// Dois moldes de acordeão:
//   - Easy Accordion (Pagamentos, Ouvidoria): um bloco `div.sp-easy-accordion` por tema, cujo nome é o
//     `h2.wp-block-heading` anterior; cada pergunta é um `h3.ea-header` com âncora `#ea-header-<N>`.
//   - O acordeão do tema (DECLAN-IPM): seções Bootstrap; o botão dá o nome da seção, e o corpo traz as
//     perguntas em `<h3>` (sem âncora), com a resposta nos irmãos até a próxima.

use std::collections::{HashMap, HashSet};
use std::path::Path;
use std::sync::LazyLock;

use anyhow::{Context, Result, anyhow, bail};
use regex::Regex;
use scraper::{ElementRef, Html, Selector};

use auli_contract::FaqRaw;
use auli_scraper_kit::clean;
use auli_scraper_kit::faqtree::{FaqItem, FaqNode, PageType};
use auli_scraper_kit::html::{Opcoes, html_para_texto};

use crate::rj;

const BASE: &str = "https://portal.fazenda.rj.gov.br";

#[derive(Clone, Copy)]
enum Molde {
    EasyAccordion,
    AcordeaoDoTema,
}

/// As FAQs da v1 (D-RJFAQ-1: as três páginas): `(nome, url, molde)`. O nome abre a trilha.
const FONTES: &[(&str, &str, Molde)] = &[
    (
        "Pagamentos",
        "https://portal.fazenda.rj.gov.br/pagamentos/duvidas-frequentes/",
        Molde::EasyAccordion,
    ),
    (
        "DECLAN-IPM",
        "https://portal.fazenda.rj.gov.br/declan-ipm/duvidas-frequentes/",
        Molde::AcordeaoDoTema,
    ),
    (
        "Ouvidoria",
        "https://portal.fazenda.rj.gov.br/ouvidoria/perguntas-frequentes-faq/",
        Molde::EasyAccordion,
    ),
];

/// Seções do DECLAN-IPM que não são pergunta e ficam de fora (D-RJFAQ-3), pelo nome sem o número: o aviso
/// de prazo. Outra seção sem pergunta é erro.
const SECOES_FORA: &[&str] = &["Prazo de entrega"];

/// Piso: 110 perguntas em 11/12/2026 (52 + 51 + 7).
const PISO: usize = 90;

/// Coleta as FAQs e grava a árvore do frontend (`<id>-faqs-tree.json`) e o snapshot. As três páginas são
/// coletadas e conferidas antes de qualquer gravação: rodada que falha deixa os arquivos anteriores intactos.
pub fn run(data_dir: &str, use_cache: bool) -> Result<()> {
    let urls: Vec<&str> = FONTES.iter().map(|(_, url, _)| *url).collect();
    let htmls = if use_cache {
        urls.iter()
            .map(|url| {
                auli_scraper_kit::cache::read(data_dir, "faqs", url)
                    .ok_or_else(|| anyhow!("cache miss para {url} (modo --usecache, sem rede)"))
            })
            .collect::<Result<Vec<_>>>()?
    } else {
        rj::buscar_paginas(&urls)?
    };

    let mut paginas = Vec::new();
    for ((nome, url, molde), html) in FONTES.iter().zip(&htmls) {
        let grupos =
            extrair(html, url, *molde).with_context(|| format!("RJ FAQs: {nome} ({url})"))?;
        let n: usize = grupos.iter().map(|g| g.perguntas.len()).sum();
        println!(
            "RJ FAQs: {nome}: {n} perguntas em {} grupo(s)",
            grupos.len()
        );
        paginas.push(Pagina {
            nome,
            url: url.to_string(),
            grupos,
        });
    }
    let faqs = consolidar(&paginas)?;
    piso(faqs.len())?;

    // Cache só depois das guardas, como o catálogo (D-RJ5): uma página capada não vira o `--usecache`.
    if !use_cache {
        for (url, html) in urls.iter().zip(&htmls) {
            auli_scraper_kit::cache::write(data_dir, "faqs", url, html);
        }
    }

    // Atômico pelo mesmo motivo das outras entidades: a árvore não tem outra fonte (o snapshot achatado não a
    // reconstrói) e é o único artefato de coleta que o frontend lê direto.
    let tree_path = format!("{data_dir}/{}-faqs-tree.json", crate::ENTITY);
    auli_contract::arquivo::escrever_atomico(
        Path::new(&tree_path),
        &serde_json::to_string_pretty(&montar_arvore(&paginas))?,
    )?;
    println!("Wrote {tree_path} (árvore de FAQ p/ o frontend)");

    auli_contract::snapshot::write_faqs(
        crate::ENTITY,
        data_dir,
        &auli_contract::ScraperInfo::new(env!("CARGO_PKG_NAME"), env!("CARGO_PKG_VERSION")),
        faqs,
    )?;
    println!("🎉 Coleta de FAQs gravada no snapshot.");
    Ok(())
}

struct Pagina {
    nome: &'static str,
    url: String,
    grupos: Vec<Grupo>,
}

/// Um tema (Pagamentos), uma seção (DECLAN-IPM) ou a página inteira (Ouvidoria, `tema` = `None`).
struct Grupo {
    tema: Option<String>,
    perguntas: Vec<Pergunta>,
}

struct Pergunta {
    titulo: String,
    resposta: String,
    /// `página#ea-header-<N>` no Easy Accordion; a página no DECLAN-IPM, cujos `<h3>` não têm âncora (D-RJFAQ-4).
    link: String,
}

/// O HTML da página → os grupos, na ordem da página. Página sem acordeão é erro, com o `<title>` no recado: é
/// assim que chegam o 404 do WordPress e a página de bloqueio.
fn extrair(html: &str, url: &str, molde: Molde) -> Result<Vec<Grupo>> {
    let doc = Html::parse_document(html);
    let grupos = match molde {
        Molde::EasyAccordion => easy_accordion(&doc, url)?,
        Molde::AcordeaoDoTema => acordeao_do_tema(&doc, url)?,
    };
    if grupos.is_empty() {
        bail!(
            "a página não tem o acordeão das perguntas (título \"{}\") — 404, bloqueio ou o layout mudou?",
            clean(&rj::titulo(html))
        );
    }
    Ok(grupos)
}

static TEMA_OU_BLOCO: LazyLock<Selector> =
    LazyLock::new(|| Selector::parse("h2.wp-block-heading, div.sp-easy-accordion").unwrap());
static CARTAO: LazyLock<Selector> = LazyLock::new(|| Selector::parse("div.ea-card").unwrap());
static CABECALHO: LazyLock<Selector> =
    LazyLock::new(|| Selector::parse(r#"h3.ea-header a[id^="ea-header-"]"#).unwrap());
static CORPO_EA: LazyLock<Selector> = LazyLock::new(|| Selector::parse("div.ea-body").unwrap());

/// Easy Accordion: o tema de um bloco é o último `h2.wp-block-heading` antes dele (a Ouvidoria não tem: `None`).
/// Cada cartão tem exatamente um cabeçalho com âncora e um corpo.
fn easy_accordion(doc: &Html, url: &str) -> Result<Vec<Grupo>> {
    let mut tema = None;
    let mut grupos = Vec::new();
    for el in doc.select(&TEMA_OU_BLOCO) {
        if el.value().name() == "h2" {
            tema = Some(clean(&el.text().collect::<String>())).filter(|t| !t.is_empty());
            continue;
        }
        let mut perguntas = Vec::new();
        for cartao in el.select(&CARTAO) {
            let cabecalhos: Vec<ElementRef> = cartao.select(&CABECALHO).collect();
            let corpos: Vec<ElementRef> = cartao.select(&CORPO_EA).collect();
            let ([cabecalho], [corpo]) = (cabecalhos.as_slice(), corpos.as_slice()) else {
                bail!(
                    "um cartão do acordeão (tema {tema:?}) tem {} cabeçalho(s) com âncora e {} corpo(s) — esperava 1 e 1",
                    cabecalhos.len(),
                    corpos.len()
                );
            };
            let titulo = clean(&cabecalho.text().collect::<String>());
            let resposta = texto(&corpo.inner_html());
            if titulo.is_empty() || resposta.is_empty() {
                bail!("pergunta {titulo:?} (tema {tema:?}) sem texto ou sem resposta");
            }
            let ancora = cabecalho.value().attr("id").unwrap_or_default();
            perguntas.push(Pergunta {
                titulo,
                resposta,
                link: format!("{url}#{ancora}"),
            });
        }
        if perguntas.is_empty() {
            bail!("o bloco do tema {tema:?} não tem pergunta");
        }
        grupos.push(Grupo {
            tema: tema.clone(),
            perguntas,
        });
    }
    Ok(grupos)
}

static CORPO_TEMA: LazyLock<Selector> =
    LazyLock::new(|| Selector::parse("div.accordion-body").unwrap());
static BOTAO: LazyLock<Selector> =
    LazyLock::new(|| Selector::parse("button[aria-controls]").unwrap());
static NEGRITO: LazyLock<Selector> = LazyLock::new(|| Selector::parse("strong").unwrap());
/// O número que abre o título da seção: "1 – ", "19 – ".
static NUMERO_SECAO: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^\d+\s*[–-]\s*").unwrap());
/// Subpergunta em parágrafo negrito, não em `<h3>`: "19.1 – Ao transmitir … O que fazer?".
static SUBPERGUNTA: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^\d+\.\d+\s*[–-]\s*\S").unwrap());

/// O acordeão do tema: uma seção por `div.accordion-body`, nomeada pelo botão que controla o colapso dela. A
/// pergunta é o `<h3>` ou o parágrafo todo em negrito numerado "N.M –" e terminado em "?"; a resposta, os irmãos
/// até a próxima. Seção sem pergunta cujo título é a pergunta (a 19) vira uma, com o texto antes da primeira como
/// resposta; a que não é pergunta só passa se estiver em [`SECOES_FORA`].
fn acordeao_do_tema(doc: &Html, url: &str) -> Result<Vec<Grupo>> {
    let botoes: HashMap<&str, String> = doc
        .select(&BOTAO)
        .filter_map(|b| {
            let alvo = b.value().attr("aria-controls")?;
            Some((alvo, clean(&b.text().collect::<String>())))
        })
        .collect();
    let mut grupos = Vec::new();
    for corpo in doc.select(&CORPO_TEMA) {
        let secao = corpo
            .parent()
            .and_then(ElementRef::wrap)
            .and_then(|c| c.value().attr("id"))
            .and_then(|id| botoes.get(id))
            .filter(|t| !t.is_empty())
            .ok_or_else(|| anyhow!("uma seção do acordeão não tem o botão com o título"))?;

        // Os filhos em blocos: o texto antes da 1ª pergunta e, para cada pergunta, o HTML até a próxima.
        let mut antes = String::new();
        let mut blocos: Vec<(String, String)> = Vec::new();
        for no in corpo.children() {
            let html = match ElementRef::wrap(no) {
                Some(el) => {
                    if let Some(p) = pergunta_do_bloco(el) {
                        blocos.push((p, String::new()));
                        continue;
                    }
                    el.html()
                }
                None => no
                    .value()
                    .as_text()
                    .map(|t| t.replace('&', "&amp;").replace('<', "&lt;"))
                    .unwrap_or_default(),
            };
            match blocos.last_mut() {
                Some((_, resposta)) => resposta.push_str(&html),
                None => antes.push_str(&html),
            }
        }

        let antes = texto(&antes);
        let mut perguntas = Vec::new();
        if secao.ends_with('?') {
            if antes.is_empty() {
                bail!("a seção-pergunta {secao:?} ficou sem resposta");
            }
            perguntas.push((secao.clone(), antes));
        } else if !antes.is_empty() && !blocos.is_empty() {
            bail!("a seção {secao:?} tem texto antes da 1ª pergunta — ficaria sem dono");
        }
        for (titulo, html) in blocos {
            let resposta = texto(&html);
            if resposta.is_empty() {
                bail!("a pergunta {titulo:?} (seção {secao:?}) ficou sem resposta");
            }
            perguntas.push((titulo, resposta));
        }
        if perguntas.is_empty() {
            if SECOES_FORA.contains(&NUMERO_SECAO.replace(secao, "").as_ref()) {
                println!("RJ FAQs: seção {secao:?} fora (aviso, não pergunta — D-RJFAQ-3)");
                continue;
            }
            bail!("a seção {secao:?} não tem pergunta");
        }
        grupos.push(Grupo {
            tema: Some(secao.clone()),
            perguntas: perguntas
                .into_iter()
                .map(|(titulo, resposta)| Pergunta {
                    titulo,
                    resposta,
                    link: url.to_string(),
                })
                .collect(),
        });
    }
    Ok(grupos)
}

/// A pergunta que o filho do corpo abre, se abrir: o `<h3>`, ou o parágrafo inteiro em negrito numerado "N.M –"
/// e terminado em "?".
fn pergunta_do_bloco(el: ElementRef) -> Option<String> {
    let t = clean(&el.text().collect::<String>());
    match el.value().name() {
        "h3" => Some(t),
        "p" if SUBPERGUNTA.is_match(&t) && t.ends_with('?') => {
            let negrito = clean(
                &el.select(&NEGRITO)
                    .flat_map(|s| s.text())
                    .collect::<String>(),
            );
            (negrito == t).then_some(t)
        }
        _ => None,
    }
}

fn texto(html: &str) -> String {
    html_para_texto(
        html,
        Opcoes {
            base: Some(BASE),
            quebras_do_fonte: false,
        },
    )
}

/// A trilha: o nome da página, e o tema ou a seção quando há.
fn trilha(nome: &str, g: &Grupo) -> String {
    match &g.tema {
        Some(t) => format!("{nome} | {t}"),
        None => nome.to_string(),
    }
}

/// As páginas → `FaqRaw`. O par (link, pergunta) repetido é erro: o nome do `.md` sai dele.
fn consolidar(paginas: &[Pagina]) -> Result<Vec<FaqRaw>> {
    let mut vistas = HashSet::new();
    let mut out = Vec::new();
    for p in paginas {
        for g in &p.grupos {
            for q in &g.perguntas {
                if !vistas.insert((q.link.as_str(), q.titulo.as_str())) {
                    bail!("{} traz {:?} duas vezes", q.link, q.titulo);
                }
                out.push(FaqRaw {
                    pergunta: q.titulo.clone(),
                    resposta: q.resposta.clone(),
                    origin: trilha(p.nome, g),
                    url: q.link.clone(),
                });
            }
        }
    }
    Ok(out)
}

/// Coleta capada é `Err`, não snapshot menor.
fn piso(n: usize) -> Result<()> {
    if n < PISO {
        bail!("RJ FAQs: {n} perguntas (piso {PISO}) — o portal mudou?");
    }
    Ok(())
}

/// A árvore da aba de FAQs: raiz → uma página por fonte → os temas ou seções, quando há; a página de um grupo só
/// sem tema (Ouvidoria) é ela mesma a folha.
fn montar_arvore(paginas: &[Pagina]) -> FaqNode {
    let folha = |p: &Pagina, g: &Grupo| FaqNode {
        title: g.tema.clone().unwrap_or_else(|| p.nome.to_string()),
        url: p.url.clone(),
        page_type: PageType::Faq,
        origin: trilha(p.nome, g),
        children: Vec::new(),
        faq_items: g
            .perguntas
            .iter()
            .map(|q| FaqItem {
                pergunta: q.titulo.clone(),
                resposta: q.resposta.clone(),
                url: Some(q.link.clone()),
            })
            .collect(),
    };
    FaqNode {
        title: "Perguntas frequentes".to_string(),
        url: format!("{BASE}/"),
        page_type: PageType::Menu,
        origin: String::new(),
        children: paginas
            .iter()
            .map(|p| match p.grupos.as_slice() {
                [g] if g.tema.is_none() => folha(p, g),
                gs => FaqNode {
                    title: p.nome.to_string(),
                    url: p.url.clone(),
                    page_type: PageType::Menu,
                    origin: String::new(),
                    children: gs.iter().map(|g| folha(p, g)).collect(),
                    faq_items: Vec::new(),
                },
            })
            .collect(),
        faq_items: Vec::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // As páginas reais da sonda de 11/12/2026, cortadas ao `<title>` e à coluna de conteúdo, sem scripts.
    const PAGAMENTOS: &str = include_str!("../tests/fixtures/rj-faqs-pagamentos.html");
    const DECLAN: &str = include_str!("../tests/fixtures/rj-faqs-declan-ipm.html");
    const OUVIDORIA: &str = include_str!("../tests/fixtures/rj-faqs-ouvidoria.html");
    const URL: &str = "https://portal.fazenda.rj.gov.br/x/duvidas-frequentes/";

    fn erro<T>(r: Result<T>) -> String {
        match r {
            Ok(_) => panic!("esperava Err"),
            Err(e) => format!("{e:#}"),
        }
    }

    fn n(grupos: &[Grupo]) -> usize {
        grupos.iter().map(|g| g.perguntas.len()).sum()
    }

    /// Um bloco Easy Accordion com os cartões `(id, pergunta, corpo)`.
    fn bloco_ea(cartoes: &[(&str, &str, &str)]) -> String {
        let cs: String = cartoes
            .iter()
            .map(|(id, p, c)| {
                format!(
                    r##"<div class="ea-card"><h3 class="ea-header"><a id="ea-header-{id}" data-sptarget="#collapse{id}" href="#">{p}</a></h3><div id="collapse{id}" class="sp-collapse"><div class="ea-body">{c}</div></div></div>"##
                )
            })
            .collect();
        format!(r#"<div><div class="sp-easy-accordion">{cs}</div></div>"#)
    }

    /// Uma seção do acordeão do tema: `(id, título do botão, corpo)`.
    fn secao(id: &str, titulo: &str, corpo: &str) -> String {
        format!(
            r#"<div class="card-header"><h5><button aria-controls="{id}">{titulo} <span></span></button></h5><div class="collapse" id="{id}"><div class="accordion-body">{corpo}</div></div></div>"#
        )
    }

    fn pagina(corpo: &str) -> String {
        format!("<html><head><title>T</title></head><body>{corpo}</body></html>")
    }

    #[test]
    fn pagamentos_52_em_9_temas_com_ancora() {
        let gs = extrair(PAGAMENTOS, URL, Molde::EasyAccordion).unwrap();
        let temas: Vec<_> = gs.iter().map(|g| g.tema.as_deref().unwrap()).collect();
        assert_eq!(
            temas,
            [
                "IPVA",
                "ITD",
                "ICMS",
                "ICMS IMPORTAÇÃO",
                "AUTO DE INFRAÇÃO",
                "TAXAS DE SERVIÇOS ESTADUAIS",
                "RESTITUIÇÃO DE INDÉBITO",
                "OUTRAS RECEITAS",
                "OUTRAS DÚVIDAS"
            ]
        );
        assert_eq!(n(&gs), 52);
        let q = &gs[0].perguntas[0];
        assert_eq!(q.titulo, "1) Como efetuar o pagamento do IPVA?");
        assert_eq!(q.link, format!("{URL}#ea-header-5130"));
        assert!(q.resposta.starts_with("Atenção: A partir de 01/12/2024"));
        // Link relativo da resposta vira absoluto; o aviso da rede arrecadadora, fora dos blocos, não entra.
        assert!(
            gs.iter()
                .flat_map(|g| &g.perguntas)
                .all(|q| !q.resposta.contains("REDE ARRECADADORA"))
        );
    }

    #[test]
    fn ouvidoria_7_sem_tema() {
        let gs = extrair(OUVIDORIA, URL, Molde::EasyAccordion).unwrap();
        assert_eq!(gs.len(), 1);
        assert_eq!(gs[0].tema, None);
        assert_eq!(n(&gs), 7);
        assert_eq!(gs[0].perguntas[0].titulo, "1. Quando recorrer à Ouvidoria?");
    }

    #[test]
    fn declan_51_em_21_secoes_sem_o_prazo() {
        let gs = extrair(DECLAN, URL, Molde::AcordeaoDoTema).unwrap();
        assert_eq!(gs.len(), 21);
        assert_eq!(n(&gs), 51);
        assert_eq!(
            gs[0].tema.as_deref(),
            Some("1 – Obrigatoriedade de entrega")
        );
        assert!(
            gs.iter()
                .all(|g| g.tema.as_deref() != Some("2 – Prazo de entrega"))
        );
        let q = &gs[0].perguntas[0];
        assert_eq!(
            q.titulo,
            "1.1 – Quem está obrigado a apresentar a DECLAN-IPM?"
        );
        assert_eq!(q.link, URL);
        assert!(
            q.resposta
                .starts_with("De acordo com o disposto no art. 2º")
        );
        // A resposta é só até a próxima pergunta.
        assert!(!q.resposta.contains("1.2 –"));
    }

    #[test]
    fn declan_secao_19_e_pergunta_e_tem_a_19_1_em_negrito() {
        let gs = extrair(DECLAN, URL, Molde::AcordeaoDoTema).unwrap();
        let g = gs
            .iter()
            .find(|g| g.tema.as_deref().is_some_and(|t| t.starts_with("19 –")))
            .unwrap();
        assert_eq!(g.perguntas.len(), 2);
        assert_eq!(g.perguntas[0].titulo, *g.tema.as_ref().unwrap());
        assert!(
            g.perguntas[0]
                .resposta
                .starts_with("Enquanto não for disponibilizada")
        );
        assert!(!g.perguntas[0].resposta.contains("19.1"));
        assert!(g.perguntas[1].titulo.starts_with("19.1 – Ao transmitir"));
        assert!(
            g.perguntas[1]
                .resposta
                .starts_with("A tecla “gerar e transmitir”")
        );
    }

    #[test]
    fn pagina_sem_acordeao_e_erro_com_o_titulo() {
        let p = "<html><head><title>Ops! Página não encontrada</title></head><body><p>x</p></body></html>";
        assert!(erro(extrair(p, URL, Molde::EasyAccordion)).contains("Ops! Página não encontrada"));
        assert!(erro(extrair(p, URL, Molde::AcordeaoDoTema)).contains("não tem o acordeão"));
    }

    #[test]
    fn easy_accordion_cartao_quebrado_ou_vazio_e_erro() {
        let sem_resposta = pagina(&bloco_ea(&[("1", "P?", "")]));
        assert!(erro(extrair(&sem_resposta, URL, Molde::EasyAccordion)).contains("sem resposta"));
        let sem_ancora = pagina(
            r#"<div class="sp-easy-accordion"><div class="ea-card"><h3 class="ea-header"><a>P?</a></h3><div class="ea-body">R.</div></div></div>"#,
        );
        assert!(erro(extrair(&sem_ancora, URL, Molde::EasyAccordion)).contains("0 cabeçalho"));
        let vazio = pagina(r#"<div class="sp-easy-accordion"></div>"#);
        assert!(erro(extrair(&vazio, URL, Molde::EasyAccordion)).contains("não tem pergunta"));
    }

    #[test]
    fn easy_accordion_tema_e_o_h2_anterior() {
        let html = pagina(&format!(
            r#"<h2 class="wp-block-heading">IPVA</h2>{}<h2 class="wp-block-heading">ITD</h2>{}"#,
            bloco_ea(&[("1", "1) P?", "<p>R.</p>")]),
            bloco_ea(&[("2", "1) Q?", "<p>S.</p>")])
        ));
        let gs = extrair(&html, URL, Molde::EasyAccordion).unwrap();
        assert_eq!(gs[0].tema.as_deref(), Some("IPVA"));
        assert_eq!(gs[1].tema.as_deref(), Some("ITD"));
        assert_eq!(gs[1].perguntas[0].link, format!("{URL}#ea-header-2"));
    }

    #[test]
    fn acordeao_do_tema_guardas() {
        let so_aviso = pagina(&secao("c1", "3 – Calendário", "<p>Até 30/05.</p>"));
        assert!(erro(extrair(&so_aviso, URL, Molde::AcordeaoDoTema)).contains("não tem pergunta"));
        let prazo = pagina(&format!(
            "{}{}",
            secao("c1", "2 – Prazo de entrega", "<p>Até 30/05.</p>"),
            secao("c2", "3 – Outra", "<h3>3.1 – P?</h3><p>R.</p>")
        ));
        let gs = extrair(&prazo, URL, Molde::AcordeaoDoTema).unwrap();
        assert_eq!(gs.len(), 1);
        let sobra = pagina(&secao(
            "c1",
            "4 – Tema",
            "<p>Nota.</p><h3>4.1 – P?</h3><p>R.</p>",
        ));
        assert!(erro(extrair(&sobra, URL, Molde::AcordeaoDoTema)).contains("antes da 1ª pergunta"));
        let sem_resposta = pagina(&secao("c1", "5 – Tema", "<h3>5.1 – P?</h3>"));
        assert!(erro(extrair(&sem_resposta, URL, Molde::AcordeaoDoTema)).contains("sem resposta"));
        let sem_botao = pagina(
            r#"<div class="collapse" id="c9"><div class="accordion-body"><h3>P?</h3><p>R.</p></div></div>"#,
        );
        assert!(erro(extrair(&sem_botao, URL, Molde::AcordeaoDoTema)).contains("botão"));
    }

    #[test]
    fn negrito_numerado_so_e_pergunta_inteiro_e_com_interrogacao() {
        let html = pagina(&secao(
            "c1",
            "6 – Tema",
            "<h3>6.1 – P?</h3><p><strong>6.2 – Atenção</strong></p><p><strong>6.3 –</strong> vale mesmo?</p><p>R.</p>",
        ));
        let gs = extrair(&html, URL, Molde::AcordeaoDoTema).unwrap();
        assert_eq!(gs[0].perguntas.len(), 1);
        assert!(gs[0].perguntas[0].resposta.contains("6.2 – Atenção"));
        assert!(gs[0].perguntas[0].resposta.contains("6.3 – vale mesmo?"));
    }

    /// `(tema, [(pergunta, link)])` de cada grupo.
    type Grupos<'a> = Vec<(Option<&'a str>, &'a [(&'a str, &'a str)])>;

    fn pag(nome: &'static str, grupos: Grupos) -> Pagina {
        Pagina {
            nome,
            url: URL.to_string(),
            grupos: grupos
                .into_iter()
                .map(|(tema, qs)| Grupo {
                    tema: tema.map(str::to_string),
                    perguntas: qs
                        .iter()
                        .map(|(t, l)| Pergunta {
                            titulo: t.to_string(),
                            resposta: "R.".to_string(),
                            link: l.to_string(),
                        })
                        .collect(),
                })
                .collect(),
        }
    }

    #[test]
    fn trilha_e_link_e_repetida_e_erro() {
        let ps = [
            pag(
                "Pagamentos",
                vec![(Some("IPVA"), &[("1) P?", "u#ea-header-1")])],
            ),
            pag("Ouvidoria", vec![(None, &[("1. Q?", "v#ea-header-2")])]),
        ];
        let faqs = consolidar(&ps).unwrap();
        assert_eq!(faqs[0].origin, "Pagamentos | IPVA");
        assert_eq!(faqs[0].url, "u#ea-header-1");
        assert_eq!(faqs[1].origin, "Ouvidoria");
        let dup = [pag(
            "DECLAN-IPM",
            vec![(Some("1 – A"), &[("P?", "u"), ("P?", "u")])],
        )];
        assert!(erro(consolidar(&dup)).contains("duas vezes"));
    }

    #[test]
    fn piso() {
        assert!(super::piso(PISO).is_ok());
        assert!(erro(super::piso(PISO - 1)).contains("piso"));
    }

    #[test]
    fn arvore_pagina_com_temas_vira_menu_e_sem_tema_vira_folha() {
        let t = montar_arvore(&[
            pag(
                "Pagamentos",
                vec![
                    (Some("IPVA"), &[("1) P?", "u#ea-header-1")]),
                    (Some("ITD"), &[("1) Q?", "u#ea-header-2")]),
                ],
            ),
            pag("Ouvidoria", vec![(None, &[("1. R?", "v#ea-header-3")])]),
        ]);
        assert_eq!(t.children.len(), 2);
        let p = &t.children[0];
        assert_eq!(p.page_type, PageType::Menu);
        assert_eq!(p.children.len(), 2);
        assert_eq!(p.children[1].title, "ITD");
        assert_eq!(p.children[1].origin, "Pagamentos | ITD");
        assert_eq!(
            p.children[1].faq_items[0].url.as_deref(),
            Some("u#ea-header-2")
        );
        let o = &t.children[1];
        assert_eq!(o.page_type, PageType::Faq);
        assert_eq!(o.title, "Ouvidoria");
        assert_eq!(o.faq_items.len(), 1);
    }
}
