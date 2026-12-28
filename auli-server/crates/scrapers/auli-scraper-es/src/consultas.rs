//! consultas — os pareceres da GETRI (Gerência Tributária) da Secretaria de Estado da Fazenda do Espírito Santo.
//! Estudo e decisões D-ESCON-1..12: `docs/ESTUDO-ES-Consultas.md`.
//!
//! FONTE (D-ESCON-2) — "Pareceres Tributários", no site de serviços da SEFAZ (`s1-internet.sefaz.es.gov.br`, o das
//! FAQs): uma lista paginada (`POST …/pareceres/procurar`, 25 por página, do mais novo para o mais antigo) com número,
//! ementa e o link do PDF; e um PDF por parecer, lido pelo [`auli_scraper_kit::pdf`].
//!
//! RECORTE (D-ESCON-1) — o ano do número, de 2020 em diante: 380 na lista de 25/12/2026.
//!
//! IDENTIDADE (D-ESCON-3) — (número, ano) do alto do texto; sem ele, vale o da lista (o 38/2022). O PDF que traz o
//! número de outra linha da lista é um arquivo trocado e fica de fora (o "21/2020" é o 21/2021); o que traz um número
//! que a lista não tem é gravado com o do texto (o "1339/2022" é o 79/2022).
//!
//! FORA, COM AVISO EM TODA RODADA (D-ESCON-4) — o arquivo trocado, a consulta indeferida, o parecer sobre o caso
//! particular de uma pessoa (o texto traz o CPF dela), o PDF que o site não entrega e a linha da lista sem link ou com o
//! número fora do formato. Com rede, cada um é baixado de novo em toda rodada: o site pode corrigir o arquivo.
//!
//! DOCUMENTO (D-ESCON-5..9, 11) — título `Parecer GETRI nº 853/2026`; `trilha` = `Parecer Consultivo` ou `Parecer
//! Informativo`; `ementa` = a do PDF (a da lista vem cortada em 1.024 caracteres); `## corpo` = "Assunto:" e
//! "Dispositivos interpretados:", o texto do "RELATÓRIO" até a data, e do despacho de aprovação só a frase que cancela
//! outro parecer e a ressalva que troca uma resposta; `link` = o endereço do PDF que respondeu. O `## resumo` é a sinopse
//! do `auli-collections es sinopse`.
//!
//! QUEM CONSULTOU (D-ESCON-7) — os dados do cabeçalho (até 2023) não são gravados. No texto, o nome da empresa, a
//! inscrição estadual e o e-mail viram "(...)"; o CPF e o CNPJ, `[CPF 1]` e `[CNPJ 1]` ([`Marcas`]); o nome de pessoa e a
//! placa saem pelo [`auli_scraper_kit::pessoais`]. Ficam os autores citados e quem fala pelo Estado.
//!
//! INCREMENTAL — a lista vai sempre à rede, inteira; o parecer que já tem `.md`, pelo número ou pelo link, nem baixa. O
//! texto de cada PDF fica em `cache/consultas/` — o texto, não o arquivo. O `.md` cujo link saiu da lista é avisado
//! (D-ESCON-10): o ES tira do ar o parecer cancelado. O `--usecache` lê a lista e os textos do cache, sem rede.

use std::collections::HashSet;
use std::path::Path;
use std::sync::LazyLock;
use std::thread::sleep;
use std::time::Duration;

use anyhow::{Context, Result, anyhow, bail};
use regex::Regex;
use scraper::{Html, Selector};

use auli_contract::mddoc::{self, DocHeader};
use auli_scraper_kit::http::{GetOpts, post_json};
use auli_scraper_kit::pessoais::{
    Marcas, NOME_OMITIDO, pessoas_do_texto, sem_dados_pessoais, tem_cpf,
};
use auli_scraper_kit::{cache, clean, docs, pdf};

const HOST: &str = "https://s1-internet.sefaz.es.gov.br";
const PROCURAR: &str =
    "https://s1-internet.sefaz.es.gov.br/site-internet/informacoes/tributacao/pareceres/procurar";
const DOCS_DIR: &str = "../data/es/docs/consultas";
const CACHE: &str = "consultas";
const ANO_MINIMO: u32 = 2020;
/// Antes de cada pedido (D-FROTA-ROBOTS).
const CORTESIA: Duration = Duration::from_secs(1);
const TENTATIVAS: u32 = 3;
/// A espera antes da 2ª tentativa; dobra na 3ª.
const ESPERA: Duration = Duration::from_secs(5);
const MAX_FALHAS_SEGUIDAS: usize = 5;
/// O que entra no lugar do nome da empresa que consultou, da inscrição estadual e do e-mail: a marca que os
/// pareceres novos já usam. O nome de pessoa vira o [`NOME_OMITIDO`] do kit.
const OMITIDO: &str = "(...)";

/// Uma linha da lista.
#[derive(Debug, Clone, PartialEq)]
struct Item {
    numero: u32,
    ano: u32,
    ementa: String,
    /// Os endereços a tentar: o da lista e, se ele tem o ponto repetido, o de um ponto só (§4.3 do estudo).
    urls: Vec<String>,
}

#[derive(Debug, PartialEq)]
struct Lido {
    numero: u32,
    ano: u32,
    trilha: String,
    ementa: String,
    corpo: String,
    /// Quantas vezes o nome de quem consultou, ou o de uma pessoa, saiu do texto.
    nomes_omitidos: usize,
}

fn titulo(numero: u32, ano: u32) -> String {
    format!("Parecer GETRI nº {numero}/{ano}")
}

pub fn run(data_dir: &str, use_cache: bool) -> Result<()> {
    let agente = (!use_cache)
        .then(|| auli_scraper_kit::build_agent(crate::UA, Some(Duration::from_secs(60))));

    // 1) A lista inteira, antes de baixar qualquer parecer.
    let (lista, ilegiveis) = listar(|rota| pagina_da_lista(agente.as_ref(), data_dir, rota))?;
    println!(
        "📇 Lista: {} pareceres de {ANO_MINIMO} em diante.",
        lista.len()
    );

    // 2) Os que ainda não têm `.md`, nem pelo número nem pelo link (o "1339/2022" gravou o 79/2022).
    let dir = Path::new(DOCS_DIR);
    std::fs::create_dir_all(dir).with_context(|| format!("criar {DOCS_DIR}"))?;
    let arvore = arvore(dir)?;
    for (titulo, link) in sumidos(&arvore, &lista) {
        println!(
            "⚠️  {titulo} saiu da lista, ou mudou de arquivo ({link}): cancelado? Apagar é com o `auli remover`."
        );
    }
    let links: HashSet<&str> = arvore.iter().map(|(_, link)| link.as_str()).collect();
    let existe = |numero, ano| {
        dir.join(format!("{}.md", mddoc::slug(&titulo(numero, ano))))
            .exists()
    };
    let pendentes: Vec<&Item> = lista
        .iter()
        .filter(|i| !i.urls.iter().any(|u| links.contains(u.as_str())) && !existe(i.numero, i.ano))
        .collect();

    // 3) O texto de cada um.
    let Colhidos {
        lidos,
        mut fora,
        falhas,
    } = colher(&pendentes, &lista, existe, |item, serve| {
        obter(agente.as_ref(), data_dir, item, serve)
    });
    fora.extend(
        ilegiveis
            .into_iter()
            .map(|l| (l, "sem o link ou com o número fora do formato".to_string())),
    );

    // 4) Os `.md` novos, pendentes de sinopse.
    let lote: Vec<(DocHeader, String)> = lidos
        .iter()
        .map(|(url, l)| {
            let mut h = mddoc::cabecalho_jurisprudencia(&titulo(l.numero, l.ano), &l.ementa, url);
            h.trilha = l.trilha.clone();
            (h, l.corpo.clone())
        })
        .collect();
    let (criados, _) = mddoc::escrever_lote_se_ausente(dir, &lote)?;
    let omitidos: Vec<String> = lidos
        .iter()
        .filter(|(_, l)| l.nomes_omitidos > 0)
        .map(|(_, l)| format!("{}/{} ({}×)", l.numero, l.ano, l.nomes_omitidos))
        .collect();
    if !omitidos.is_empty() {
        println!(
            "🔒 Nome de quem consultou, ou de uma pessoa, trocado no texto: {}",
            omitidos.join(", ")
        );
    }
    for (rotulo, motivo) in &fora {
        eprintln!("  ⤫ {rotulo}: {motivo}");
    }
    for (rotulo, erro) in &falhas {
        eprintln!("  ❌ {rotulo}: {erro}");
    }
    docs::relatar(dir, criados, lista.len() - pendentes.len());
    if !fora.is_empty() {
        println!("  {} parecer(es) fora (lista acima).", fora.len());
    }
    if !falhas.is_empty() {
        bail!("a coleta ficou incompleta (lista acima); a próxima rodada tenta só o que falta");
    }
    Ok(())
}

/// O que os pareceres pendentes deram.
#[derive(Debug, Default)]
struct Colhidos {
    /// O endereço que respondeu e o parecer.
    lidos: Vec<(String, Lido)>,
    /// O parecer que não vira documento e o motivo.
    fora: Vec<(String, String)>,
    /// O que a rede não deu, e a próxima rodada tenta de novo.
    falhas: Vec<(String, String)>,
}

/// Lê os pareceres `pendentes`. `obter` dá o endereço e o texto de um deles, e recebe a pergunta "este texto vira
/// documento?". Para com [`MAX_FALHAS_SEGUIDAS`] falhas em sequência, que são o site fora do ar; o link quebrado (404) é
/// de um parecer só, fica na lista dos de fora e não conta.
fn colher(
    pendentes: &[&Item],
    lista: &[Item],
    existe: impl Fn(u32, u32) -> bool,
    obter: impl Fn(&Item, &dyn Fn(&str) -> bool) -> Result<Option<(String, String)>>,
) -> Colhidos {
    let mut c = Colhidos::default();
    let mut seguidas = 0;
    for (n, item) in pendentes.iter().enumerate() {
        let rotulo = titulo(item.numero, item.ano);
        let ler = |texto: &str| {
            let gravado =
                |n, a| existe(n, a) || c.lidos.iter().any(|(_, l)| (l.numero, l.ano) == (n, a));
            ler(texto, item).and_then(|l| conferir(l, item, lista, gravado))
        };
        match obter(item, &|texto| ler(texto).is_ok()) {
            Ok(Some((url, texto))) => {
                seguidas = 0;
                match ler(&texto) {
                    Ok(l) => {
                        if (l.numero, l.ano) != (item.numero, item.ano) {
                            println!(
                                "  ↪️  {}/{} da lista é o {}: vale o texto.",
                                item.numero,
                                item.ano,
                                titulo(l.numero, l.ano)
                            );
                        }
                        c.lidos.push((url, l));
                    }
                    Err(motivo) => c.fora.push((rotulo, motivo)),
                }
            }
            Ok(None) => c
                .fora
                .push((rotulo, format!("o PDF não veio ({})", item.urls[0]))),
            Err(erro) => {
                c.falhas.push((rotulo, format!("{erro:#}")));
                seguidas += 1;
            }
        }
        if seguidas == MAX_FALHAS_SEGUIDAS {
            c.falhas.push((
                format!("{} pareceres", pendentes.len() - n - 1),
                format!(
                    "sem tentar: {MAX_FALHAS_SEGUIDAS} falharam em sequência, e a rodada parou"
                ),
            ));
            break;
        }
        if (n + 1) % 100 == 0 {
            println!("  … {}/{}", n + 1, pendentes.len());
        }
    }
    c
}

/// O título e o link de cada `.md` da árvore.
fn arvore(dir: &Path) -> Result<Vec<(String, String)>> {
    let mut out = Vec::new();
    for entrada in std::fs::read_dir(dir)? {
        let caminho = entrada?.path();
        if caminho.extension().is_none_or(|e| e != "md") {
            continue;
        }
        let (h, _, _) = mddoc::parse_doc(&std::fs::read_to_string(&caminho)?)
            .with_context(|| format!("{} ilegível", caminho.display()))?;
        out.push((h.titulo, h.link));
    }
    out.sort();
    Ok(out)
}

/// Os `.md` cujo link não está mais na lista (D-ESCON-10).
fn sumidos<'a>(arvore: &'a [(String, String)], lista: &[Item]) -> Vec<&'a (String, String)> {
    let links: HashSet<&String> = lista.iter().flat_map(|i| &i.urls).collect();
    arvore
        .iter()
        .filter(|(_, link)| !links.contains(link))
        .collect()
}

/// O número do texto contra a lista (D-ESCON-3 e 4).
fn conferir(
    l: Lido,
    item: &Item,
    lista: &[Item],
    existe: impl Fn(u32, u32) -> bool,
) -> Result<Lido, String> {
    let do_texto = titulo(l.numero, l.ano);
    let certo = (l.numero, l.ano) == (item.numero, item.ano);
    let na_lista = || lista.iter().any(|i| (i.numero, i.ano) == (l.numero, l.ano));
    if existe(l.numero, l.ano) || (!certo && na_lista()) {
        return Err(format!(
            "arquivo trocado: o PDF é o {do_texto}, que vem de outro link"
        ));
    }
    if l.ano < ANO_MINIMO {
        return Err(format!("o PDF é o {do_texto}, de antes de {ANO_MINIMO}"));
    }
    Ok(l)
}

// ───────────────────────────── rede ─────────────────────────────

/// O HTML de uma página da lista: a 1ª sem `rota`, as outras com o endereço que a anterior traz. Sempre da rede, fora do
/// `--usecache`.
fn pagina_da_lista(
    agente: Option<&ureq::Agent>,
    data_dir: &str,
    rota: Option<&str>,
) -> Result<String> {
    let chave = format!("{PROCURAR} {}", rota.unwrap_or_default());
    let Some(agente) = agente else {
        return cache::read(data_dir, CACHE, &chave)
            .with_context(|| format!("cache miss para {chave} (modo --usecache, sem rede)"));
    };
    sleep(CORTESIA);
    let html = post_json(
        agente,
        PROCURAR,
        &[],
        &serde_json::json!({ "ementa": "", "rotaPaginacao": rota }),
        &GetOpts {
            log_prefix: "ES pareceres",
            base_delay: ESPERA,
            ..Default::default()
        },
    )?;
    // Só a página que se lê vai para o cache.
    ler_pagina(&html).with_context(|| chave.clone())?;
    cache::write(data_dir, CACHE, &chave, &html);
    Ok(html)
}

/// O endereço que respondeu e o texto do PDF, do cache ou da rede; `None` se o site não tem o arquivo (404) ou, no
/// `--usecache`, se ele não está no cache. Com rede, o texto do cache só vale se `serve`: o que deixou o parecer de fora é
/// baixado de novo, porque o site pode ter corrigido o arquivo sem mudar o endereço (o "21/2020").
fn obter(
    agente: Option<&ureq::Agent>,
    data_dir: &str,
    item: &Item,
    serve: &dyn Fn(&str) -> bool,
) -> Result<Option<(String, String)>> {
    for url in &item.urls {
        if let Some(texto) = cache::read(data_dir, CACHE, url)
            && (agente.is_none() || serve(&texto))
        {
            return Ok(Some((url.clone(), texto)));
        }
    }
    let Some(agente) = agente else {
        return Ok(None);
    };
    for url in &item.urls {
        let Some(bytes) = baixar(agente, url)? else {
            continue;
        };
        // O que não é PDF é desafio ou erro com 200: falha, que a próxima rodada tenta de novo.
        if !bytes.starts_with(b"%PDF") {
            bail!("{url}: a resposta não é um PDF");
        }
        let texto = pdf::extrair(&bytes)?.texto;
        cache::write(data_dir, CACHE, url, &texto);
        return Ok(Some((url.clone(), texto)));
    }
    Ok(None)
}

/// Os bytes de um GET: 1 s antes de cada pedido, um por vez, 3 tentativas. O 404 é resposta (`None`), sem nova tentativa.
fn baixar(agente: &ureq::Agent, url: &str) -> Result<Option<Vec<u8>>> {
    let mut espera = ESPERA;
    let mut ultimo = anyhow!("sem tentativa");
    for tentativa in 1..=TENTATIVAS {
        sleep(CORTESIA);
        match agente
            .get(url)
            .call()
            .and_then(|mut r| r.body_mut().read_to_vec())
        {
            Ok(b) if !b.is_empty() => return Ok(Some(b)),
            Ok(_) => ultimo = anyhow!("resposta vazia"),
            Err(ureq::Error::StatusCode(404)) => return Ok(None),
            Err(e) => ultimo = anyhow!(e),
        }
        if tentativa < TENTATIVAS {
            eprintln!("⚠️  {url}: tentativa {tentativa} falhou ({ultimo}); de novo em {espera:?}");
            sleep(espera);
            espera *= 2;
        }
    }
    Err(anyhow!("{url}: {TENTATIVAS} tentativas falharam: {ultimo}"))
}

// ───────────────────────────── a lista ─────────────────────────────

/// Os pareceres de [`ANO_MINIMO`] em diante e as linhas que não deu para ler. `pagina` dá o HTML de cada página. A lista
/// vem do parecer mais novo para o mais antigo e segue até 2016: se ela acaba, ou volta a uma página já lida, antes de
/// chegar a um parecer anterior ao corte, veio cortada; se um parecer vem depois de um mais antigo, a ordem mudou, e pode
/// haver outros depois do corte ou entre duas páginas. Nos dois casos a rodada para antes de gravar.
fn listar(pagina: impl Fn(Option<&str>) -> Result<String>) -> Result<(Vec<Item>, Vec<String>)> {
    let mut itens: Vec<Item> = Vec::new();
    let mut ilegiveis: Vec<String> = Vec::new();
    let mut rotas: Vec<String> = Vec::new();
    loop {
        let (linhas, sem_ler, proxima) = ler_pagina(&pagina(rotas.last().map(String::as_str))?)?;
        ilegiveis.extend(sem_ler);
        for i in linhas {
            // A linha repetida é a que mudou de página com um parecer publicado durante a rodada.
            if itens.contains(&i) {
                continue;
            }
            if let Some(u) = itens.last()
                && (i.ano, i.numero) > (u.ano, u.numero)
            {
                bail!(
                    "a lista mudou de ordem: o {}/{} vem depois do {}/{}",
                    i.numero,
                    i.ano,
                    u.numero,
                    u.ano
                );
            }
            itens.push(i);
        }
        if itens.last().is_some_and(|i| i.ano < ANO_MINIMO) {
            itens.retain(|i| i.ano >= ANO_MINIMO);
            return Ok((itens, ilegiveis));
        }
        match proxima {
            Some(p) if !rotas.contains(&p) => rotas.push(p),
            _ => bail!(
                "a lista acabou na página {}, sem chegar aos pareceres de antes de {ANO_MINIMO}: veio cortada?",
                rotas.len() + 1
            ),
        }
    }
}

/// As linhas de uma página da lista, as que estão sem o link ou com um número fora do formato (que não podem parar a
/// coleta das outras) e o endereço da página seguinte.
fn ler_pagina(html: &str) -> Result<(Vec<Item>, Vec<String>, Option<String>)> {
    static LINHA: LazyLock<Selector> =
        LazyLock::new(|| Selector::parse("table.app-table tbody tr").unwrap());
    static CELULA: LazyLock<Selector> = LazyLock::new(|| Selector::parse("td").unwrap());
    static LINK: LazyLock<Selector> = LazyLock::new(|| Selector::parse("a[href]").unwrap());
    static PROXIMA: LazyLock<Selector> =
        LazyLock::new(|| Selector::parse("a[title='Proxima pagina']").unwrap());
    static NUMERO: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^(\d{1,4})/(\d{4})$").unwrap());
    static ROTA: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"irParaProximaPagina\('([^']+)'\)").unwrap());

    let doc = Html::parse_document(html);
    let mut itens = Vec::new();
    let mut ilegiveis = Vec::new();
    for tr in doc.select(&LINHA) {
        let celulas: Vec<String> = tr
            .select(&CELULA)
            .map(|td| clean(&td.text().collect::<String>()))
            .collect();
        let numero = celulas.first().map_or("", String::as_str);
        let href = tr.select(&LINK).next().and_then(|a| a.value().attr("href"));
        let (Some(n), Some(href)) = (NUMERO.captures(numero), href) else {
            ilegiveis.push(format!("linha \"{numero}\" da lista"));
            continue;
        };
        itens.push(Item {
            numero: n[1].parse()?,
            ano: n[2].parse()?,
            ementa: celulas.get(1).cloned().unwrap_or_default(),
            urls: urls(href),
        });
    }
    if itens.is_empty() {
        bail!("a página não traz a lista de pareceres");
    }
    let proxima = doc
        .select(&PROXIMA)
        .next()
        .and_then(|a| ROTA.captures(a.value().attr("onclick")?))
        .map(|c| c[1].to_string());
    Ok((itens, ilegiveis, proxima))
}

/// Os endereços a tentar para um link da lista, com os espaços e os acentos codificados.
fn urls(href: &str) -> Vec<String> {
    let mut codificado = HOST.to_string();
    for b in href.bytes() {
        if b.is_ascii_alphanumeric() || b"-._~/%()".contains(&b) {
            codificado.push(b as char);
        } else {
            codificado.push_str(&format!("%{b:02X}"));
        }
    }
    let um_ponto = codificado.replace("..", ".");
    if um_ponto == codificado {
        vec![codificado]
    } else {
        vec![codificado, um_ponto]
    }
}

// ───────────────────────────── o texto ─────────────────────────────

/// Uma linha do PDF: o texto limpo e a coluna onde começa. Vazia = linha em branco.
#[derive(Debug, Clone, PartialEq)]
struct Linha {
    recuo: usize,
    /// A coluna onde acaba.
    fim: usize,
    /// Tem um vão de 3 espaços ou mais no meio: linha de tabela (ou de texto muito esticado).
    vao: bool,
    texto: String,
    /// O `slug` do texto: é nele que as marcas do parecer são procuradas, sem acento, caixa nem pontuação.
    slug: String,
}

impl Linha {
    fn nova(crua: &str) -> Self {
        let util = crua.trim_end();
        let recuo = util.chars().take_while(|c| c.is_whitespace()).count();
        // O marcador e o traço da fonte Symbol vêm como caractere de uso privado, sem desenho na tela (5 pareceres).
        let texto = clean(util)
            .replace('\u{f0b7}', "•")
            .replace('\u{f02d}', "–");
        Linha {
            recuo,
            fim: util.chars().count(),
            vao: util.trim_start().contains("   "),
            slug: mddoc::slug(&texto),
            texto,
        }
    }

    fn vazia(&self) -> bool {
        self.texto.is_empty()
    }

    /// Acaba com a pontuação que fecha uma frase ou abre uma citação.
    fn fecha(&self) -> bool {
        self.texto.ends_with(['.', ';', ':', '?', '!'])
    }

    /// O cabeçalho e o rodapé que se repetem em cada página (§5.4). A comparação é sem espaços: às vezes o cabeçalho
    /// quebra uma palavra ("ORIENTA ÇÃ O"). A linha que acaba em ponto é fim de frase do parecer, salvo no endereço. A que
    /// só tem números é moldura quando traz o número da página ("8" ou "8/13", na 8ª): "19.559,67?" e "17% = 70.006,00"
    /// são o fim de uma frase. E a do número de um parecer, quando outra página a repete: "Parecer Consultivo n.º
    /// 421/2022", uma vez só, é o título de um parecer transcrito.
    fn moldura(&self, pagina: usize, repete: bool) -> bool {
        static NUMERO_DA_PAGINA: LazyLock<Regex> =
            LazyLock::new(|| Regex::new(r"^(\d+)(?:\s*/\s*\d+)?$").unwrap());
        static NUMERO_DE_PARECER: LazyLock<Regex> = LazyLock::new(|| {
            Regex::new(
                r"^(?:minuta|parecer|consultivo|informativo|(?:de)?orientacaointerna|no?)+(?:\d+|x+)(?:processo\w*)?$",
            )
            .unwrap()
        });
        static ENDERECO: LazyLock<Regex> = LazyLock::new(|| {
            Regex::new(r"^avjoaobatistaparra.*cep\d{8}(?:tel\d*|cnpj\d{14})?$").unwrap()
        });
        static MOLDURA: LazyLock<Regex> = LazyLock::new(|| {
            Regex::new(
                r"^(?:governodoestadodoespiritosanto(?:pagina\d+de\d+)?|secretaria(?:deestado)?dafazenda(?:doespiritosanto)?|subsecretaria(?:deestado)?dareceita(?:estadual)?|gerenciatributaria(?:parecerno?\d+)?|sefazessubsergerenciatributaria|subgerenciade(?:julgamentodeprocessos|legislacao|orientacao)\w*|(?:orientacao)?tributaria(?:su\w{3,4}getri)?|pagina\d+(?:de)?\d*|https?\w*sefazesgovbr\w*informacoestributacaopareceres(?:php)?|cnpj27080571000130|processo(?:no?)?(?:\d\w*|x+)?|tel\d{8,12}|aprovacaodoparecerconsultivo\w*)$",
            )
            .unwrap()
        });
        if let Some(n) = NUMERO_DA_PAGINA.captures(&self.texto) {
            return n[1].parse() == Ok(pagina);
        }
        let junto = self.slug.replace('-', "");
        ENDERECO.is_match(&junto)
            || ((MOLDURA.is_match(&junto) || (repete && NUMERO_DE_PARECER.is_match(&junto)))
                && !self.texto.ends_with(['.', ',', ';', ':']))
    }
}

/// As linhas do parecer, sem o cabeçalho e o rodapé de cada página nem o carimbo do e-Docs, que sai na margem, à altura
/// de qualquer linha. A virada de página vira linha em branco, menos no meio de uma frase.
fn linhas(texto: &str) -> Vec<Linha> {
    static CARIMBO: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(
            r"^(?:20\d{2}-[A-Z0-9]{6} - E.*|\d{2}/\d{2}/\d{4} \d{2}:\d{0,2}|PÁGINA \d+ / \d+)$",
        )
        .unwrap()
    });
    let paginas: Vec<Vec<Linha>> = texto
        .split('\u{c}')
        .map(|p| {
            p.lines()
                .map(Linha::nova)
                .filter(|l| !CARIMBO.is_match(&l.texto))
                .collect()
        })
        .collect();
    let em_quantas = |slug: &str| {
        let tem = |p: &&Vec<Linha>| p.iter().any(|l| l.slug == slug);
        paginas.iter().filter(tem).count()
    };
    let mut out: Vec<Linha> = Vec::new();
    for (n, pagina) in paginas.iter().enumerate() {
        let do_texto = |l: &Linha| !l.vazia() && !l.moldura(n + 1, em_quantas(&l.slug) > 1);
        let ini = pagina.iter().position(do_texto).unwrap_or(pagina.len());
        let fim = pagina.iter().rposition(do_texto).map_or(ini, |i| i + 1);
        let ls = pagina[ini..fim].to_vec();
        let (Some(primeira), Some(ultima)) = (ls.first(), out.last()) else {
            out.extend(ls);
            continue;
        };
        if ultima.fecha()
            || ultima.texto.contains("http")
            // O título de seção, em maiúsculas.
            || !ultima.texto.contains(char::is_lowercase)
            || primeira.recuo > ultima.recuo + RECUO_DE_PARAGRAFO
        {
            out.push(Linha::nova(""));
        }
        out.extend(ls);
    }
    sem_silabas_partidas(&mut out);
    out
}

/// Desfaz a separação de sílabas no fim da linha ("merca-" / "doria", "ME-" / "TALMECÂNICA"), que alguns pareceres de 2020
/// e 2021 têm. Só quando a palavra inteira aparece noutro ponto do texto: "latino-" / "americana" e "refere-" / "se" ficam
/// com o hífen. E "INVEST-" / "ES" também: em maiúsculas, a sílaba curta é uma sigla.
fn sem_silabas_partidas(ls: &mut [Linha]) {
    let palavras: HashSet<String> = ls
        .iter()
        .flat_map(|l| l.texto.split(|c: char| !c.is_alphanumeric()))
        .map(str::to_lowercase)
        .collect();
    let uteis: Vec<usize> = (0..ls.len()).filter(|&i| !ls[i].vazia()).collect();
    for par in uteis.windows(2) {
        let Some(antes) = ls[par[0]].texto.strip_suffix('-') else {
            continue;
        };
        let Some(ultima) = antes.chars().next_back().filter(|c| c.is_alphabetic()) else {
            continue;
        };
        let depois = &ls[par[1]].texto;
        let fim = depois
            .find(|c: char| !c.is_alphabetic() || c.is_lowercase() != ultima.is_lowercase())
            .unwrap_or(depois.len());
        let silaba = depois[..fim].chars().count();
        if silaba == 0 || (ultima.is_uppercase() && silaba < 3) {
            continue;
        }
        let inicio = antes
            .rsplit(|c: char| !c.is_alphanumeric())
            .next()
            .unwrap_or_default();
        if palavras.contains(&format!("{inicio}{}", &depois[..fim]).to_lowercase()) {
            // A pontuação que vem colada à sílaba vai junto com ela.
            let fim = depois.find(' ').unwrap_or(depois.len());
            let inteira = format!("{antes}{}", &depois[..fim]);
            let resto = depois[fim..].trim_start().to_string();
            ls[par[0]].texto = inteira;
            ls[par[1]].texto = resto;
        }
    }
}

const RECUO_DE_PARAGRAFO: usize = 3;
/// A folga na conta de caber mais uma palavra na linha: a fonte é proporcional, e a coluna do `-layout`, aproximada.
const FOLGA: usize = 10;

/// O texto com as linhas do PDF juntas em parágrafos. A linha em branco separa os parágrafos; dentro do bloco, a linha
/// nova só continua a anterior quando esta foi até a margem e nenhuma das duas é de tabela, nem ela é um item. A que
/// começa em minúscula no meio de uma frase continua sempre.
fn paragrafos(ls: &[Linha]) -> String {
    static ITEM: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(
            r"^(?:\(?[a-z]{1,4}\)|[IVXL]+\s*[-–—.)]|\d+(?:\.\d+)*\s?[-–.)]|§|Art\.|Parágrafo|Resposta|RESPOSTA)",
        )
        .unwrap()
    });
    let mut out = String::new();
    let mut anterior: Option<&Linha> = None;
    for bloco in ls.split(Linha::vazia).filter(|b| !b.is_empty()) {
        let margem = bloco.iter().map(|l| l.fim).max().unwrap_or(0);
        for (i, l) in bloco.iter().enumerate() {
            if let Some(a) = anterior {
                let item = ITEM.is_match(&l.texto);
                let palavra = l.texto.split(' ').next().unwrap_or("").chars().count();
                let separador = if partida(&a.texto) {
                    ""
                } else if l.texto.starts_with(char::is_lowercase)
                    && !item
                    && !a.fecha()
                    && !a.texto.contains("http")
                {
                    " "
                } else if i == 0 {
                    "\n\n"
                } else if a.vao
                    || l.vao
                    || a.fim + 1 + palavra + FOLGA <= margem
                    || (a.fecha() && (item || l.recuo > a.recuo + RECUO_DE_PARAGRAFO))
                {
                    "\n"
                } else {
                    " "
                };
                out.push_str(separador);
            }
            out.push_str(&l.texto);
            anterior = Some(l);
        }
    }
    out
}

/// A palavra composta ou o endereço partido no hífen do fim da linha ("nova-versao-do-" / "guia-pratico").
fn partida(s: &str) -> bool {
    s.strip_suffix('-')
        .is_some_and(|s| s.ends_with(char::is_alphanumeric))
}

/// As linhas numa só.
fn junto(ls: &[Linha]) -> String {
    let mut out = String::new();
    for l in ls.iter().filter(|l| !l.vazia()) {
        if !out.is_empty() && !partida(&out) {
            out.push(' ');
        }
        out.push_str(&l.texto);
    }
    out
}

/// "PARECER Nº 853/2026", "PARECER CONSULTIVO Nº 093/2022", "PARECER N.º 648-2026", "Nº 1.099/2024", "n.º 012 / 2020".
static NUMERO: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"(?i)\bPARECER\s*(CONSULTIVO|INFORMATIVO|DE\s+ORIENTA[ÇC][ÃA]O\s+INTERNA)?\s*N[.º°ªo\s]*:?\s*((?:\d\.)?\d{1,4})\s*[/-]\s*(\d{4})\b",
    )
    .unwrap()
});
/// "Vitória/ES, 05 de julho de 2022.", "Vitória-ES, 18 de dezembro de 2026.", "Vitória, 06/03/2020.", no `slug`.
static DATA: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"^vitoria(?:-es|-espirito-santo)?(?:-em)?-\d{1,2}o?-(?:(?:de-)?(?:janeiro|fevereiro|marco|abril|maio|junho|julho|agosto|setembro|outubro|novembro|dezembro)(?:-d[eo])?-(\d{4})|\d{1,2}-(\d{4}))",
    )
    .unwrap()
});
static ASSINADO: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^(?:documento-)?assinad[oa]-(?:digital|eletronica)mente(?:-por.*)?$").unwrap()
});
static RELATORIO: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^(?:\d-|i-)?(?:do-)?relatorio$").unwrap());

/// O rótulo de uma linha do cabeçalho (em `slug`) e o que vem depois dos dois-pontos.
fn rotulo(l: &Linha) -> Option<(String, &str)> {
    static ROTULO: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(
            r"^(?:tipo|assunto|dispos\w*-interpretados?|consulentes?|requerentes?|interessad[oa]s?|c[njp]{3,4}(?:-.*)?|cpf|i-?e|inscricao-estadual|endereco|cep|processo.{0,8}|materia-juridica|ementa)$",
        )
        .unwrap()
    });
    let (antes, depois) = l.texto.split_once(':')?;
    let r = mddoc::slug(antes);
    ROTULO.is_match(&r).then(|| (r, depois.trim()))
}

/// O valor de um campo do cabeçalho: do rótulo até o rótulo seguinte.
fn campo(cabecalho: &[Linha], nome: &Regex) -> String {
    let Some(i) = cabecalho
        .iter()
        .position(|l| rotulo(l).is_some_and(|(r, _)| nome.is_match(&r)))
    else {
        return String::new();
    };
    let fim = (i + 1..cabecalho.len())
        .find(|&j| rotulo(&cabecalho[j]).is_some())
        .unwrap_or(cabecalho.len());
    let mut primeira = cabecalho[i].clone();
    primeira.texto = rotulo(&primeira).map_or(String::new(), |(_, v)| v.to_string());
    let valor: Vec<Linha> = std::iter::once(primeira)
        .chain(cabecalho[i + 1..fim].iter().cloned())
        .collect();
    junto(&valor)
}

fn ler(texto: &str, item: &Item) -> Result<Lido, String> {
    static TIPO: LazyLock<Regex> = LazyLock::new(|| Regex::new("^tipo$").unwrap());
    static ASSUNTO: LazyLock<Regex> = LazyLock::new(|| Regex::new("^assunto$").unwrap());
    static DISPOSITIVOS: LazyLock<Regex> = LazyLock::new(|| Regex::new("^dispos").unwrap());
    static QUEM: LazyLock<Regex> =
        LazyLock::new(|| Regex::new("^(?:consulente|requerente|interessad)").unwrap());
    static EMENTA: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"(?i)^\W*EMENTA\b\s*[:–-]*\s*").unwrap());

    let ls = linhas(texto);
    let relatorio = ls.iter().position(|l| RELATORIO.is_match(&l.slug));
    let da_lista = mddoc::slug(EMENTA.replace(&item.ementa, "").trim());
    // A ementa começa no rótulo ou, sem ele (5 de 2026), na linha que abre a ementa da lista.
    let ini_ementa = ls[..relatorio.unwrap_or(ls.len())]
        .iter()
        .position(|l| {
            EMENTA.is_match(&l.texto) || (l.slug.len() > 10 && da_lista.starts_with(&l.slug))
        })
        .ok_or("sem a ementa")?;
    // E vai até o relatório; sem ele (os 5 que cancelam um parecer antigo), até o primeiro parágrafo recuado.
    let fim_ementa = relatorio
        .or_else(|| {
            (ini_ementa + 1..ls.len())
                .find(|&i| ls[i].recuo > ls[ini_ementa].recuo + RECUO_DE_PARAGRAFO)
        })
        .ok_or("sem o relatório nem o texto depois da ementa")?;
    let ementa = junto(&ls[ini_ementa..fim_ementa]);
    let ementa = EMENTA.replace(&ementa, "").trim().to_string();
    if mddoc::slug(&ementa).contains("indefiro-a-presente-consulta") {
        return Err("consulta indeferida, sem resposta".to_string());
    }

    let cabecalho = &ls[..ini_ementa];
    // O número pode estar na linha que é cabeçalho de página ("GERÊNCIA TRIBUTÁRIA - PARECER Nº 806/2026"): procura-se no
    // texto cru, até o "ASSUNTO:", que pode citar outro parecer.
    let alto: Vec<String> = texto
        .lines()
        .map(clean)
        .filter(|l| !l.is_empty())
        .take_while(|l| !l.to_uppercase().starts_with("ASSUNTO"))
        .take(16)
        .collect();
    let do_alto = alto.iter().find_map(|l| NUMERO.captures(l));
    let (numero, ano) = do_alto.as_ref().map_or((item.numero, item.ano), |c| {
        (
            c[2].replace('.', "").parse().unwrap_or(0),
            c[3].parse().unwrap_or(0),
        )
    });

    let (fim, data) = fim_do_parecer(&ls, fim_ementa, ano)?;
    let mut texto_do_parecer = paragrafos(&ls[fim_ementa..fim]);
    if let Some(d) = data {
        let data = ls[d].texto.split(" (").next().unwrap_or_default();
        texto_do_parecer.push_str(&format!("\n\n{data}"));
    }
    if CPF.is_match(&texto_do_parecer) {
        return Err("traz o CPF de uma pessoa: é o caso particular dela".to_string());
    }

    let assunto = campo(cabecalho, &ASSUNTO);
    let tipo_do_titulo = do_alto
        .as_ref()
        .and_then(|c| c.get(1))
        .map_or("", |m| m.as_str());
    let trilha = tipo(&campo(cabecalho, &TIPO))
        .or_else(|| tipo(&assunto))
        .or_else(|| tipo(tipo_do_titulo))
        .unwrap_or_default();
    let dispositivos = campo(cabecalho, &DISPOSITIVOS);
    let mut corpo = String::new();
    if !assunto.is_empty() && tipo(&assunto).is_none() && !SO_CONSULTA.is_match(&assunto) {
        corpo.push_str(&format!("Assunto: {assunto}\n"));
    }
    if !dispositivos.is_empty() {
        corpo.push_str(&format!("Dispositivos interpretados: {dispositivos}\n"));
    }
    if !corpo.is_empty() {
        corpo.push('\n');
    }
    corpo.push_str(&texto_do_parecer);
    let despacho = junto(&ls[fim..]);
    for frase in cancelamentos(&despacho) {
        corpo.push_str(&format!("\n\nDespacho de aprovação: {frase}."));
    }
    if let Some(ressalva) = ressalva(&despacho) {
        corpo.push_str(&format!("\n\nDespacho de aprovação: {ressalva}"));
    }

    let quem = campo(cabecalho, &QUEM);
    let empresa = empresa(&quem);
    // Quem o corpo apresenta sai também da ementa.
    let mut pessoas = pessoas_do_texto(&corpo);
    pessoas.extend(pessoa_fisica(&quem, cabecalho));
    // As marcas vêm antes da inscrição estadual, que levaria um pedaço do número ao lado.
    let mut marcas = Marcas::default();
    let mut limpo = |t: &str| sem_identificacao(&marcas.tirar(t), empresa.as_ref(), &pessoas);
    let ((mut corpo, no_corpo), (mut ementa, na_ementa)) = (limpo(&corpo), limpo(&ementa));
    marcas.fechar(&mut [&mut ementa, &mut corpo]);
    Ok(Lido {
        numero,
        ano,
        trilha,
        ementa,
        corpo,
        nomes_omitidos: no_corpo + na_ementa,
    })
}

/// "ASSUNTO: CONSULTA TRIBUTÁRIA" e "SOLUÇÃO DE CONSULTA", que não dizem o tema.
static SO_CONSULTA: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)^\W*(?:SOLUÇÃO DE )?CONSULTA(?: TRIBUTÁRIA)?\W*$").unwrap());

/// O tipo do parecer, quando o texto é só ele: "PARECER CONSULTIVO", "INFORMATIVO".
fn tipo(s: &str) -> Option<String> {
    match mddoc::slug(s).trim_start_matches("parecer-") {
        "consultivo" => Some("Parecer Consultivo".to_string()),
        "informativo" => Some("Parecer Informativo".to_string()),
        _ => None,
    }
}

/// A linha onde o parecer acaba, exclusive, e a do local e da data, se ele tem.
///
/// O parecer acaba na data que vem antes da 1ª assinatura. A última data do texto não serve: em 2022 o despacho de
/// aprovação tem a sua. Nem a primeira: há resoluções e pareceres antigos transcritos com local e data. Por isso a data
/// é a que está logo acima da assinatura (5 linhas) ou, mais acima (com uma nota de rodapé no meio), a do ano do parecer
/// ou do seguinte. Sem ela (o 620/2022 foi assinado antes da data, e o 199/2024 não tem data), o parecer vai até a
/// assinatura.
fn fim_do_parecer(ls: &[Linha], inicio: usize, ano: u32) -> Result<(usize, Option<usize>), String> {
    let uteis: Vec<usize> = (inicio..ls.len()).filter(|&i| !ls[i].vazia()).collect();
    let ano_da_data = |i: usize| -> Option<u32> {
        let c = DATA.captures(&ls[i].slug)?;
        c.get(1).or(c.get(2))?.as_str().parse().ok()
    };
    let assinatura = uteis.iter().position(|&i| ASSINADO.is_match(&ls[i].slug));
    let antes = &uteis[..assinatura.unwrap_or(uteis.len())];
    if let Some(&d) = antes.iter().enumerate().rev().find_map(|(n, i)| {
        let a = ano_da_data(*i)?;
        (a == ano || a == ano + 1 || (assinatura.is_some() && n + 5 >= antes.len())).then_some(i)
    }) {
        return Ok((d, Some(d)));
    }
    let a = assinatura.ok_or("sem a data nem a assinatura")?;
    let depois = uteis[a..]
        .iter()
        .copied()
        .find(|&i| ano_da_data(i).is_some());
    Ok((uteis[a], depois))
}

/// As frases do despacho de aprovação que cancelam ou revogam outro parecer pelo número (D-ESCON-9): "Cancelo o Parecer
/// Consultivo nº 281/2023". A revogação genérica dos "pareceres com orientação divergente" não diz quais e não entra.
fn cancelamentos(despacho: &str) -> Vec<String> {
    static CANCELA: LazyLock<Regex> = LazyLock::new(|| {
        let n = r"\d{1,4}\s*/\s*\d{4}";
        Regex::new(&format!(
            r"(?i)\b(?:ficam?\s+)?(?:cancel|revog)[^.;]{{0,40}}?\bparecer(?:es)?\s+(?:(?:consultivo|informativo)s?\s+)?(?:n[.º°ªos]*\s*)?{n}(?:(?:\s*,\s*|\s+e\s+)(?:n[.º°ªos]*\s*)?{n})*"
        ))
        .unwrap()
    });
    CANCELA
        .find_iter(despacho)
        .map(|m| m.as_str().to_string())
        .collect()
}

/// O texto do despacho que aprova o parecer com ressalva ou só em parte, ou que não o aprova: ele troca uma resposta (a da pergunta 2 do
/// 196/2022), e sem ele o corpo traria a resposta que não vale. Vai até a frase de praxe que o segue.
fn ressalva(despacho: &str) -> Option<String> {
    static RESSALVA: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(
            r"(?i)\b((?:não\s+aprovo|deixo\s+de\s+aprovar|aprovo\s+(?:com\s+ressalvas?|parcialmente|em\s+parte))\b.*?)\s*(?:\bse\s+a\s+(?:parte\s+)?consulente\s+já|\bcomuni(?:que|car)|\bremeta|\bvitória(?:/ES)?,|\(?(?:documento\s+)?assinado|$)",
        )
        .unwrap()
    });
    RESSALVA.captures(despacho).map(|c| c[1].to_string())
}

// ───────────────────────────── quem consultou ─────────────────────────────

static CPF: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\b\d{3}\.\d{3}\.\d{3}\s*-\s*\d{2}\b").unwrap());

const SUFIXO: &str = r"[\s–-]+(?:LTDA\b\.?|S\s*/\s*A\b|S\.\s*A\b\.?|SA\b|EIREL+I\b|ME\b|EPP\b)";

/// A expressão que acha no texto o nome da empresa que consultou, inteiro, com ou sem o "LTDA". O órgão público, a
/// associação e o sindicato ficam: o nome deles é também o de quem decide ou é citado na lei (a "Procuradoria Geral do
/// Estado" do 52/2020).
fn empresa(quem: &str) -> Option<Regex> {
    static EMPRESA: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(&format!(r"(?i)^(.+?)(?:{SUFIXO})+")).unwrap());
    let nome: Vec<String> = EMPRESA.captures(quem)?[1]
        .split_whitespace()
        .map(sem_diferenca_de_acento)
        .collect();
    // Uma palavra só é também palavra comum ou nome de lugar.
    if nome.len() < 2 {
        return None;
    }
    Regex::new(&format!(r"(?i)\b{}(?:{SUFIXO})*", nome.join(r"\s+"))).ok()
}

/// A que acha o nome da pessoa física que consultou (a que tem CPF no cabeçalho), do primeiro nome ao último: os do meio
/// mudam de grafia entre o cabeçalho e o texto (o 94/2022), e o `pessoas` do kit não os acharia.
fn pessoa_fisica(quem: &str, cabecalho: &[Linha]) -> Option<Regex> {
    if !cabecalho.iter().any(|l| tem_cpf(&l.texto)) {
        return None;
    }
    let nome: Vec<&str> = quem
        .split(|c: char| !c.is_alphabetic() && c != ' ')
        .next()?
        .split_whitespace()
        .collect();
    Regex::new(&format!(
        r"(?i)\b{}(?:\s+\p{{L}}+){{0,4}}?\s+{}\b",
        sem_diferenca_de_acento(nome.first()?),
        sem_diferenca_de_acento(nome.last()?)
    ))
    .ok()
}

/// A palavra como expressão que casa com e sem acento.
fn sem_diferenca_de_acento(palavra: &str) -> String {
    mddoc::slug(palavra)
        .chars()
        .map(|c| match c {
            'a' => "[aáàâã]".to_string(),
            'e' => "[eéê]".to_string(),
            'i' => "[ií]".to_string(),
            'o' => "[oóôõ]".to_string(),
            'u' => "[uúü]".to_string(),
            'c' => "[cç]".to_string(),
            '-' => r"\W?".to_string(),
            c => c.to_string(),
        })
        .collect()
}

/// O texto sem o nome da empresa que consultou, os nomes de pessoas (os dados e os que ele mesmo apresenta), a
/// inscrição estadual, o e-mail e a placa; e quantos nomes saíram (D-ESCON-7).
fn sem_identificacao(texto: &str, empresa: Option<&Regex>, pessoas: &[Regex]) -> (String, usize) {
    static EMAIL: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"[\w.+-]+@[\w-]+(?:\.[\w-]+)+").unwrap());
    static INSCRICAO: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"(?i)((?:inscri[çc][ãa]o\s+estadual|\bI\.?E\b)[^\d,;]{0,20})\d[\d.\-/]{5,}\d")
            .unwrap()
    });
    let vezes = empresa.map_or(0, |r| r.find_iter(texto).count());
    let texto = empresa.map_or(texto.into(), |r| r.replace_all(texto, OMITIDO));
    let texto = EMAIL.replace_all(&texto, OMITIDO);
    let texto = INSCRICAO.replace_all(&texto, |c: &regex::Captures| format!("{}{OMITIDO}", &c[1]));
    let texto = sem_dados_pessoais(&texto, pessoas);
    let vezes = vezes + texto.matches(NOME_OMITIDO).count();
    (texto, vezes)
}

#[cfg(test)]
mod tests {
    use super::*;

    const RECENTE: &str = include_str!("../tests/fixtures/es-getri-recente.txt");
    const ANTIGO: &str = include_str!("../tests/fixtures/es-getri-antigo.txt");
    const CANCELA: &str = include_str!("../tests/fixtures/es-getri-cancela.txt");
    const LISTA: &str = include_str!("../tests/fixtures/es-getri-lista.html");

    fn item(numero: u32, ano: u32) -> Item {
        Item {
            numero,
            ano,
            ementa: "ICMS – EMENTA DA LISTA".to_string(),
            urls: vec![format!("https://exemplo/{numero}_{ano}.pdf")],
        }
    }

    /// Um parecer mínimo: o cabeçalho, o texto depois do relatório e o que vem no fim.
    fn parecer(cabecalho: &str, texto: &str, fim: &str) -> String {
        format!(
            "{cabecalho}\n\nEMENTA: ICMS – TEMA.\n\n              1. RELATÓRIO\n\n{texto}\n\n{fim}\n"
        )
    }

    const FIM: &str = "       Vitória/ES, 05 de julho de 2022.\n\n            (assinado digitalmente)\n          FULANO DE TAL";

    fn corpo(cabecalho: &str, texto: &str) -> String {
        ler(&parecer(cabecalho, texto, FIM), &item(7, 2022))
            .unwrap()
            .corpo
    }

    #[test]
    fn a_pagina_da_lista() {
        let (itens, ilegiveis, proxima) = ler_pagina(LISTA).unwrap();
        assert_eq!((itens.len(), ilegiveis.len()), (3, 0));
        assert_eq!((itens[0].numero, itens[0].ano), (706, 2026));
        assert_eq!(
            itens[0].ementa,
            "ICMS – APURAÇÃO. 1. O crédito é do adquirente."
        );
        // O link com o ponto repetido dá dois endereços; os espaços e os acentos vão codificados.
        assert_eq!(
            itens[0].urls,
            [
                "https://s1-internet.sefaz.es.gov.br/site-internet/informacoes/tributacao/pareceres/download/Parecer_706_2026_Parecer%20706-2026%20X..pdf",
                "https://s1-internet.sefaz.es.gov.br/site-internet/informacoes/tributacao/pareceres/download/Parecer_706_2026_Parecer%20706-2026%20X.pdf"
            ]
        );
        assert_eq!(
            itens[1].urls,
            [
                "https://s1-internet.sefaz.es.gov.br/site-internet/informacoes/tributacao/pareceres/download/Parecer_45_2026_Revis%C3%A3o.pdf"
            ]
        );
        assert_eq!((itens[2].numero, itens[2].ano), (21, 2020));
        // A página tem o endereço da anterior e o da próxima.
        assert_eq!(
            proxima.as_deref(),
            Some("https://interno.exemplo/ementaParecer/?offset=75")
        );
    }

    #[test]
    fn a_pagina_que_nao_e_a_lista_e_erro() {
        assert!(ler_pagina("<html><body>Erro</body></html>").is_err());
        let sem_link = LISTA.replace("href=\"/site", "data-x=\"/site");
        assert!(ler_pagina(&sem_link).is_err());
    }

    #[test]
    fn a_linha_que_nao_da_para_ler_nao_para_as_outras() {
        let l = LISTA.replace("0045/2026", "0045-A/2026");
        let l = l.replacen("href=\"/site", "data-x=\"/site", 1);
        let (itens, ilegiveis, _) = ler_pagina(&l).unwrap();
        assert_eq!((itens[0].numero, itens.len()), (21, 1));
        assert_eq!(
            ilegiveis,
            [
                "linha \"0706/2026\" da lista",
                "linha \"0045-A/2026\" da lista"
            ]
        );
        let (_, ilegiveis) = listar(|_| Ok(l.replace("0021/2020", "0021/2019"))).unwrap();
        assert_eq!(ilegiveis.len(), 2);
    }

    /// Uma página da lista com os números dados e, se houver, o endereço da próxima.
    fn html(numeros: &[&str], proxima: Option<&str>) -> String {
        let linhas: String = numeros
            .iter()
            .map(|n| {
                format!("<tr><td>{n}</td><td>ICMS</td><td><a href=\"/p/{n}.pdf\">x</a></td></tr>")
            })
            .collect();
        let nav = proxima.map_or(String::new(), |p| {
            format!("<a title=\"Proxima pagina\" onclick=\"irParaProximaPagina('{p}')\">x</a>")
        });
        format!("<table class=\"app-table\"><tbody>{linhas}</tbody></table>{nav}")
    }

    #[test]
    fn a_lista_para_no_corte_e_nao_repete_linha() {
        let (lista, _) = listar(|rota| {
            Ok(match rota {
                None => html(&["0003/2021", "0002/2021"], Some("b")),
                Some("b") => html(&["0002/2021", "0009/2020", "0400/2019"], Some("c")),
                outra => bail!("não devia pedir {outra:?}"),
            })
        })
        .unwrap();
        let numeros: Vec<_> = lista.iter().map(|i| (i.numero, i.ano)).collect();
        assert_eq!(numeros, [(3, 2021), (2, 2021), (9, 2020)]);
    }

    #[test]
    fn a_lista_cortada_para_a_rodada() {
        assert!(listar(|_| Ok(html(&["0003/2021"], None))).is_err());
        // A página que aponta para ela mesma não vira um laço.
        assert!(listar(|_| Ok(html(&["0003/2021"], Some("b")))).is_err());
    }

    #[test]
    fn a_lista_fora_de_ordem_para_a_rodada() {
        // Na mesma página, depois de um parecer de antes do corte, e entre duas páginas.
        assert!(listar(|_| Ok(html(&["0400/2019", "0003/2021"], None))).is_err());
        assert!(
            listar(|rota| Ok(match rota {
                None => html(&["0009/2021", "0002/2021"], Some("b")),
                _ => html(&["0007/2021", "0400/2019"], None),
            }))
            .is_err()
        );
    }

    /// O texto de um parecer mínimo com o número dado.
    fn texto(numero: &str) -> String {
        parecer(&format!("PARECER Nº {numero}"), "Texto.", FIM)
    }

    #[test]
    fn o_link_quebrado_nao_para_a_rodada_e_o_site_fora_do_ar_para() {
        let itens: Vec<Item> = (1..=8).rev().map(|n| item(n, 2022)).collect();
        let pendentes: Vec<&Item> = itens.iter().collect();
        let colher = |falha: fn() -> Result<Option<(String, String)>>| {
            colher(
                &pendentes,
                &itens,
                |_, _| false,
                |i, _| {
                    if i.numero == 1 {
                        Ok(Some((i.urls[0].clone(), texto("1/2022"))))
                    } else {
                        falha()
                    }
                },
            )
        };
        let c = colher(|| Ok(None));
        assert_eq!((c.lidos.len(), c.fora.len(), c.falhas.len()), (1, 7, 0));
        let c = colher(|| bail!("sem rede"));
        assert_eq!((c.lidos.len(), c.fora.len(), c.falhas.len()), (0, 0, 6));
        assert!(c.falhas[5].0.starts_with("3 pareceres"));
    }

    #[test]
    fn o_texto_que_deixa_o_parecer_de_fora_nao_serve_e_o_numero_repetido_e_avisado() {
        // Os dois últimos: o 2º arquivo com o número 79/2020 do texto, e o 2º com o 21/2021 da lista.
        let mut itens = [
            (21, 2021),
            (21, 2020),
            (1340, 2020),
            (1339, 2020),
            (21, 2021),
        ]
        .map(|(numero, ano)| item(numero, ano));
        itens[4].urls = vec!["https://exemplo/outro.pdf".to_string()];
        let pendentes: Vec<&Item> = itens.iter().collect();
        let c = colher(
            &pendentes,
            &itens,
            |_, _| false,
            |i, serve| {
                let t = texto(if i.numero == 21 { "21/2021" } else { "79/2020" });
                let url = i.urls[0].clone();
                let bom = ["21_2021", "1340_2020"].iter().any(|n| url.contains(n));
                assert_eq!(serve(&t), bom, "{url}");
                Ok(Some((url, t)))
            },
        );
        let lidos: Vec<_> = c.lidos.iter().map(|(_, l)| (l.numero, l.ano)).collect();
        assert_eq!(lidos, [(21, 2021), (79, 2020)]);
        let fora: Vec<_> = c.fora.iter().map(|(r, _)| r.as_str()).collect();
        assert_eq!(
            fora,
            [
                "Parecer GETRI nº 21/2020",
                "Parecer GETRI nº 1339/2020",
                "Parecer GETRI nº 21/2021"
            ]
        );
    }

    #[test]
    fn com_rede_o_texto_do_cache_que_nao_serve_e_baixado_de_novo() {
        use std::io::{Read, Write};
        // Um site de mentira, que responde 404 ao único pedido.
        let site = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let mut i = item(7, 2022);
        i.urls = vec![format!("http://{}/7.pdf", site.local_addr().unwrap())];
        let pedido = std::thread::spawn(move || {
            let (mut c, _) = site.accept().unwrap();
            let _ = c.read(&mut [0; 2048]).unwrap();
            c.write_all(b"HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\n\r\n")
                .unwrap();
        });
        let dir = std::env::temp_dir().join(format!("auli-es-consultas-{}", std::process::id()));
        let dir = dir.to_str().unwrap();
        cache::write(dir, CACHE, &i.urls[0], "texto");
        let agente = auli_scraper_kit::build_agent(crate::UA, None);
        let texto = |agente, serve: bool| obter(agente, dir, &i, &|_| serve).unwrap();
        let (sem_rede, serve, nao_serve) = (
            texto(None, false),
            texto(Some(&agente), true),
            texto(Some(&agente), false),
        );
        std::fs::remove_dir_all(dir).unwrap();
        assert_eq!(sem_rede.unwrap().1, "texto");
        assert_eq!(serve.unwrap().1, "texto");
        assert_eq!(nao_serve, None);
        pedido.join().unwrap();
    }

    #[test]
    fn o_parecer_recente() {
        let l = ler(RECENTE, &item(853, 2026)).unwrap();
        assert_eq!((l.numero, l.ano), (853, 2026));
        assert_eq!(l.trilha, "Parecer Consultivo");
        assert_eq!(
            l.ementa,
            "ICMS – CRÉDITO – ATIVO IMOBILIZADO – OPERAÇÕES DE 2027 1. O crédito do ativo é apropriado em quarenta e oito parcelas. 2. A parcela é proporcional às saídas tributadas."
        );
        assert_eq!(
            l.corpo,
            "Assunto: crédito do ativo imobilizado a partir de 01 de janeiro de 2027\n\
             Dispositivos interpretados: 1. Lei nº 7.000/2001 2. Parecer 939/2025\n\n\
             1. RELATÓRIO\n\
             Versam os autos sobre pedido de consulta a fim de dirimir dúvidas pertinentes à legislação estadual que rege o imposto no Estado do Espírito Santo.\n\n\
             A parte consulente informa que exerce o comércio atacadista e que tem dúvida sobre o crédito do ICMS relativo a máquina e do diferencial de alíquotas, quando devido a este Estado.\n\n\
             2. APRECIAÇÃO\n\n\
             Conforme o Parecer nº 939/2025, o crédito é proporcional.\n\n\
             É o parecer.\n\n\
             Vitória-ES, 18 de dezembro de 2026."
        );
        assert_eq!(l.nomes_omitidos, 0);
    }

    #[test]
    fn os_dados_de_quem_consultou_nao_sao_gravados() {
        let l = ler(ANTIGO, &item(12, 2021)).unwrap();
        assert_eq!((l.numero, l.ano), (12, 2021));
        // "ASSUNTO: CONSULTA TRIBUTÁRIA" não é o tema nem o tipo.
        assert_eq!(l.trilha, "");
        assert_eq!(l.nomes_omitidos, 2);
        assert_eq!(
            l.corpo,
            "RELATÓRIO\n\n\
             Trata-se de consulta formulada pela empresa (...), inscrição estadual nº (...), CNPJ [CNPJ 1], quanto ao regime das peças de reposição.\n\n\
             1) a (...) vende mercadoria e pergunta;\n\
             2) se o regime alcança a mercadoria;\n\n\
             A resposta vai para (...).\n\n\
             É o parecer! Remeta-se ao Gerente Tributário.\n\n\
             Vitória, 04 de março de 2021."
        );
    }

    #[test]
    fn o_nome_de_pessoa_sai_de_todo_o_parecer() {
        let p = parecer(
            "PARECER Nº 7/2022\nCONSULENTE: SICRANO EXEMPLO PRADO 12345678909",
            "Sicrano Exemplo Prado pergunta pelo sócio Beltrano de Tal Exemplo, dono do veículo de placa ABC1D23, com a \
             autorização do Auditor Fiscal Fulano de Tal. Segundo Celso de Tal, incide.\n\nBeltrano de Tal Exemplo \
             vendeu a Sicrano Exemplo Prado 12345678909, inscrição estadual 11.444.777 / 0001-61.",
            FIM,
        )
        .replace("ICMS – TEMA.", "ICMS – VENDA DE BELTRANO DE TAL EXEMPLO AO CNPJ 11.222.333/0001-81.");
        let l = ler(&p, &item(7, 2022)).unwrap();
        assert_eq!(l.ementa, "ICMS – VENDA DE [NOME OMITIDO] AO CNPJ [CNPJ 1].");
        assert_eq!(
            l.corpo,
            "1. RELATÓRIO\n\n[NOME OMITIDO] pergunta pelo sócio [NOME OMITIDO], dono do veículo de placa [PLACA OMITIDA], com \
             a autorização do Auditor Fiscal Fulano de Tal. Segundo Celso de Tal, incide.\n\n[NOME OMITIDO] vendeu a \
             [NOME OMITIDO] [CPF 1], inscrição estadual [CNPJ 2].\n\nVitória/ES, 05 de julho de 2022."
        );
        assert_eq!(l.nomes_omitidos, 5);
    }

    #[test]
    fn o_nome_so_sai_quando_e_de_empresa_ou_de_pessoa() {
        let texto =
            "A PROCURADORIA GERAL DO MUNICÍPIO decide. A Beltrana Souza Lima assinou. A lua nasce.";
        for (cabecalho, fica) in [
            (
                "REQUERENTE: PROCURADORIA GERAL DO MUNICÍPIO",
                texto.to_string(),
            ),
            ("CONSULENTE: LUA LTDA", texto.to_string()),
            // O nome do meio muda de grafia entre o cabeçalho e o texto.
            (
                "CONSULENTE: BELTRANA SOUSA LIMA\nCPF: 111.222.333-44",
                texto.replace("Beltrana Souza Lima", NOME_OMITIDO),
            ),
        ] {
            let c = corpo(&format!("PARECER Nº 7/2022\n{cabecalho}"), texto);
            assert!(c.contains(&fica), "{cabecalho}: {c}");
        }
    }

    #[test]
    fn o_parecer_que_traz_o_cpf_de_uma_pessoa_fica_fora() {
        let p = parecer(
            "PARECER Nº 7/2022",
            "Os herdeiros são Fulano (CPF nº 111.222.333-44) e outros.",
            FIM,
        );
        assert!(ler(&p, &item(7, 2022)).unwrap_err().contains("CPF"));
    }

    #[test]
    fn a_consulta_indeferida_fica_fora() {
        let p = parecer("PARECER Nº 7/2022", "Texto.", FIM).replace(
            "ICMS – TEMA.",
            "PELA AUSÊNCIA DE LEGITIMIDADE, INDEFIRO A\nPRESENTE CONSULTA.",
        );
        assert!(ler(&p, &item(7, 2022)).unwrap_err().contains("indeferida"));
    }

    #[test]
    fn o_numero_do_texto_e_as_suas_formas() {
        for (linha, esperado) in [
            ("PARECER CONSULTIVO Nº 0093/2022", (93, 2022)),
            ("PARECER N.º 648-2026", (648, 2026)),
            ("PARECER N° 0012/2021", (12, 2021)),
            ("PARECER CONSULTIVO Nº 1.099/2024", (1099, 2024)),
            ("PARECER n.º 012 / 2020", (12, 2020)),
            ("PARECER DE ORIENTAÇÃO INTERNA Nº 440/2022", (440, 2022)),
            // Na linha que se repete no alto de cada página.
            ("GERÊNCIA TRIBUTÁRIA - PARECER Nº 806/2026", (806, 2026)),
            // Sem número no alto, vale o da lista, e não o do parecer que o assunto cita.
            (
                "ASSUNTO: CANCELA O PARECER INFORMATIVO Nº 369/2012",
                (7, 2022),
            ),
        ] {
            let p = parecer(linha, "Texto.", FIM);
            let l = ler(&p, &item(7, 2022)).unwrap();
            assert_eq!((l.numero, l.ano), esperado, "{linha}");
        }
    }

    #[test]
    fn o_tipo_vem_do_campo_do_assunto_ou_do_titulo() {
        for (cabecalho, esperado) in [
            (
                "PARECER Nº 7/2022\nTIPO: PARECER INFORMATIVO",
                "Parecer Informativo",
            ),
            (
                "PARECER Nº 7/2022\nTIPO:    CONSULTIVO",
                "Parecer Consultivo",
            ),
            (
                "PARECER Nº 7/2022\nASSUNTO: PARECER CONSULTIVO",
                "Parecer Consultivo",
            ),
            (
                "PARECER INFORMATIVO Nº 7/2022\nASSUNTO: FRETE",
                "Parecer Informativo",
            ),
            // O tipo do parecer cancelado não é o deste.
            (
                "PARECER Nº 7/2022\nASSUNTO: CANCELA O PARECER CONSULTIVO Nº 394/2020",
                "",
            ),
        ] {
            let l = ler(&parecer(cabecalho, "Texto.", FIM), &item(7, 2022)).unwrap();
            assert_eq!(l.trilha, esperado, "{cabecalho}");
        }
        // O assunto que é só o tipo não vira a linha "Assunto:".
        assert!(
            corpo("PARECER Nº 7/2022\nASSUNTO: PARECER CONSULTIVO", "Texto.")
                .starts_with("1. RELATÓRIO")
        );
    }

    #[test]
    fn o_numero_do_texto_contra_a_lista() {
        let lista = [item(21, 2020), item(21, 2021), item(1339, 2022)];
        let l = |numero, ano| Lido {
            numero,
            ano,
            ..ler(RECENTE, &item(853, 2026)).unwrap()
        };
        let nenhum = |_, _| false;
        assert!(conferir(l(21, 2021), &lista[1], &lista, nenhum).is_ok());
        // Arquivo trocado: o do texto tem a sua linha na lista, ou já tem `.md`.
        assert!(conferir(l(21, 2021), &lista[0], &lista, nenhum).is_err());
        assert!(conferir(l(79, 2022), &lista[2], &lista, |n, a| (n, a) == (79, 2022)).is_err());
        // Número errado na lista: vale o do texto.
        assert_eq!(
            conferir(l(79, 2022), &lista[2], &lista, nenhum)
                .unwrap()
                .numero,
            79
        );
        assert!(conferir(l(79, 2019), &lista[2], &lista, nenhum).is_err());
    }

    #[test]
    fn o_parecer_que_saiu_da_lista_e_avisado() {
        let arvore = [
            (
                "Parecer GETRI nº 1/2022".to_string(),
                "https://exemplo/1_2022.pdf".to_string(),
            ),
            (
                "Parecer GETRI nº 2/2022".to_string(),
                "https://exemplo/2_2022.pdf".to_string(),
            ),
        ];
        assert_eq!(
            sumidos(&arvore, &[item(2, 2022), item(3, 2022)]),
            [&arvore[0]]
        );
    }

    #[test]
    fn o_parecer_acaba_na_data_dele() {
        let acaba = |texto: &str, fim: &str| -> String {
            let p = parecer("PARECER Nº 7/2022", texto, fim);
            let c = ler(&p, &item(7, 2022)).unwrap().corpo;
            c.strip_prefix("1. RELATÓRIO\n\n").unwrap().to_string()
        };
        // O despacho de aprovação tem a sua data; a linha da data pode trazer a marca da assinatura.
        assert_eq!(
            acaba(
                "É o parecer.",
                "Vitória, 06/07/2022. (Assinado digitalmente)\nFULANO\n\n(assinado digitalmente)\nBELTRANO\n\nAprovo o Parecer nº 7/2022.\n\nVitória/ES, 12/12/2022.\n(assinado digitalmente)"
            ),
            "É o parecer.\n\nVitória, 06/07/2022."
        );
        // A resolução transcrita tem local e data do mesmo ano.
        assert_eq!(
            acaba(
                &format!(
                    "Vitória, 04 de maio de 2022.\n\n{}É o parecer.",
                    "Texto do parecer.\n\n".repeat(6)
                ),
                FIM
            ),
            format!(
                "Vitória, 04 de maio de 2022.\n\n{}É o parecer.\n\nVitória/ES, 05 de julho de 2022.",
                "Texto do parecer.\n\n".repeat(6)
            )
        );
        // A assinatura antes da data, e a data depois dela.
        assert_eq!(
            acaba(
                "É o parecer.",
                "(Documento assinado digitalmente)\nFULANO DE TAL\nMat. 1.234\n\nVitória/ES, 03/11/2022."
            ),
            "É o parecer.\n\nVitória/ES, 03/11/2022."
        );
        // Sem data nenhuma, até a assinatura; sem a marca da assinatura, até a data.
        assert_eq!(
            acaba("É o parecer.", "(assinado digitalmente)\nFULANO"),
            "É o parecer."
        );
        assert_eq!(
            acaba("É o parecer.", "Vitória, 05 de julho 2022.\n\nFULANO"),
            "É o parecer.\n\nVitória, 05 de julho 2022."
        );
        // O ano com erro de digitação, logo acima da assinatura.
        assert_eq!(
            acaba(
                "É o parecer.",
                "Vitória, 05 de julho de 2012.\n\n(assinado digitalmente)"
            ),
            "É o parecer.\n\nVitória, 05 de julho de 2012."
        );
        // A nota de rodapé entre a data e a assinatura.
        assert_eq!(
            acaba(
                "É o parecer.",
                &format!(
                    "Vitória, 05 de julho de 2022.\n\n{}(assinado digitalmente)",
                    "nota\n".repeat(8)
                )
            ),
            "É o parecer.\n\nVitória, 05 de julho de 2022."
        );
        let sem_fim = parecer("PARECER Nº 7/2022", "É o parecer.", "FULANO DE TAL");
        assert!(ler(&sem_fim, &item(7, 2022)).is_err());
    }

    #[test]
    fn o_parecer_que_cancela_outro_nao_tem_relatorio() {
        let l = ler(CANCELA, &item(307, 2023)).unwrap();
        assert_eq!(
            l.ementa,
            "MUDANÇA DE CRITÉRIO JURÍDICO – ART. 146 DO CTN – FILIAL ADMINISTRATIVA 1. O estabelecimento só administrativo não se inscreve."
        );
        assert_eq!(
            l.corpo,
            "Assunto: CANCELA O PARECER CONSULTIVO Nº 394/2022\n\n\
             O Parecer Consultivo nº 394/2022 entendeu que a inscrição era obrigatória.\n\n\
             É o parecer.\n\n\
             Vitória/ES, 24 de maio de 2023.\n\n\
             Despacho de aprovação: cancelo o Parecer Consultivo nº 394/2022."
        );
    }

    #[test]
    fn o_despacho_que_cancela_outro_parecer() {
        let c = cancelamentos;
        assert_eq!(
            c(
                "Cancelo o Parecer Consultivo nº 281/2023 e aprovo o Parecer Consultivo nº 370/2023."
            ),
            ["Cancelo o Parecer Consultivo nº 281/2023"]
        );
        assert_eq!(
            c("Ficam revogados os Pareceres 538/2022, 586/2022 e 981/2022 Comunique-se."),
            ["Ficam revogados os Pareceres 538/2022, 586/2022 e 981/2022"]
        );
        assert_eq!(
            c("Aprovo o Parecer nº 370/2023, revogando-se o Parecer n.º 0170/2020."),
            ["revogando-se o Parecer n.º 0170/2020"]
        );
        assert_eq!(
            c(
                "Nos termos do artigo 111, I, da Lei nº 7.000/01, ficam revogados os pareceres com orientação divergente à interpretação deste Parecer Consultivo nº 370/2023."
            ),
            [""; 0]
        );
    }

    #[test]
    fn a_ressalva_do_despacho_entra_no_corpo() {
        let com = |despacho: &str| {
            let fim = format!(
                "{FIM}\n\n{despacho}\n\nVitória/ES, 14/12/2022.\n(assinado digitalmente)\nBELTRANO"
            );
            ler(
                &parecer("PARECER Nº 7/2022", "Texto.", &fim),
                &item(7, 2022),
            )
            .unwrap()
            .corpo
            .split_once("05 de julho de 2022.")
            .unwrap()
            .1
            .to_string()
        };
        assert_eq!(
            com(
                "APROVO COM RESSALVA, nesta data, o Parecer nº 7/2022.\n   Na pergunta 2 fica estabelecida a\nseguinte resposta: não.\n\n   Se a consulente já vem adotando o entendimento, que o mantenha."
            ),
            "\n\nDespacho de aprovação: APROVO COM RESSALVA, nesta data, o Parecer nº 7/2022. Na pergunta 2 fica estabelecida a seguinte resposta: não."
        );
        assert_eq!(
            com("Aprovo parcialmente o Parecer nº 7/2022, sem o item 3."),
            "\n\nDespacho de aprovação: Aprovo parcialmente o Parecer nº 7/2022, sem o item 3."
        );
        assert_eq!(
            com("Deixo de aprovar o Parecer nº 7/2022. Comunique a consulente."),
            "\n\nDespacho de aprovação: Deixo de aprovar o Parecer nº 7/2022."
        );
        assert_eq!(com("APROVO, nesta data, o Parecer nº 7/2022."), "");
    }

    #[test]
    fn a_ementa_sem_o_rotulo_comeca_onde_comeca_a_da_lista() {
        let p = "PARECER N.º 648-2026\nTIPO: INFORMATIVO\nDISPOSITIVOS INTERPRETADOS:\n1. art. 105 da Lei n.º 7.000/2001.\n\n\
                 ICMS – DÉBITO DECLARADO –\nPARCELAMENTO – VEDAÇÃO.\n\n        I - RELATÓRIO\n\nTexto.\n\n"
            .to_string()
            + FIM;
        let mut i = item(648, 2026);
        i.ementa = "EMENTA: ICMS – DÉBITO DECLARADO – PARCELAMENTO – VEDAÇÃO.".to_string();
        let l = ler(&p, &i).unwrap();
        assert_eq!(
            l.ementa,
            "ICMS – DÉBITO DECLARADO – PARCELAMENTO – VEDAÇÃO."
        );
        assert!(l.corpo.starts_with(
            "Dispositivos interpretados: 1. art. 105 da Lei n.º 7.000/2001.\n\nI - RELATÓRIO"
        ));
        i.ementa = "Outra ementa, que não está no texto.".to_string();
        assert!(ler(&p, &i).is_err());
    }

    #[test]
    fn as_linhas_do_pdf_viram_paragrafos() {
        let t = |s: &str| paragrafos(&linhas(s));
        // A linha que não vai até a margem fecha o parágrafo; a que vai continua na de baixo.
        assert_eq!(
            t(
                "  O imposto é devido na saída da mercadoria do estabelecimento do\ncontribuinte, conforme a Lei nº\n7.000, de 2001, e o regulamento que a detalha em todos os artigos\ndo título."
            ),
            "O imposto é devido na saída da mercadoria do estabelecimento do contribuinte, conforme a Lei nº\n7.000, de 2001, e o regulamento que a detalha em todos os artigos do título."
        );
        // As linhas de tabela e os itens ficam cada um na sua linha.
        assert_eq!(
            t(
                "8703.21.00          Automóveis          12%\n8703.23.10          Outros              17%"
            ),
            "8703.21.00 Automóveis 12%\n8703.23.10 Outros 17%"
        );
        assert_eq!(
            t(
                "I - a saída da mercadoria do estabelecimento do contribuinte;\nII - a entrada da mercadoria no estabelecimento do contribuinte;"
            ),
            "I - a saída da mercadoria do estabelecimento do contribuinte;\nII - a entrada da mercadoria no estabelecimento do contribuinte;"
        );
        // O endereço partido no hífen é um só.
        assert_eq!(
            t("https://exemplo.gov.br/nova-\nversao.pdf"),
            "https://exemplo.gov.br/nova-versao.pdf"
        );
    }

    #[test]
    fn o_marcador_e_o_traco_da_fonte_symbol_viram_os_comuns() {
        assert_eq!(
            Linha::nova("  \u{f0b7} Biscoito \u{f02d} NCM 1905;").texto,
            "• Biscoito – NCM 1905;"
        );
    }

    #[test]
    fn a_silaba_partida_volta_quando_a_palavra_existe_no_texto() {
        let t = |s: &str| paragrafos(&linhas(s));
        assert_eq!(
            t(
                "A venda de merca-\ndoria, e a mercadoria latino-\namericana, que se refere-\nse ao frete."
            ),
            "A venda de mercadoria, e a mercadoria latino-americana, que se refere-se ao frete."
        );
        // Em maiúsculas, a ementa; "INVEST-ES" é um nome, mesmo que o texto também o traga sem o hífen.
        assert_eq!(
            t(
                "SUBS-\nTITUIÇÃO TRIBUTÁRIA NO INVEST-\nES, a substituição do Investes, ICMS -\nMULTA e multa."
            ),
            "SUBSTITUIÇÃO\nTRIBUTÁRIA NO INVEST-ES, a substituição do Investes, ICMS - MULTA e multa."
        );
    }

    #[test]
    fn a_linha_so_de_numeros_e_o_titulo_de_outro_parecer_nao_sao_moldura() {
        // Três páginas, com o número da página e o do parecer no rodapé de cada uma.
        let paginas = |fim_da_1a: &str, alto_da_3a: &str| {
            let corpos = [
                format!("Texto da multa, que passou de R$ 2.726,12 para R$\n{fim_da_1a}"),
                "Segunda.".to_string(),
                format!("{alto_da_3a}\nTerceira."),
            ];
            let paginas: Vec<String> = (1..=3)
                .map(|n| {
                    format!(
                        "   GERÊNCIA TRIBUTÁRIA\n\n{}\n\n   Parecer Consultivo nº 7/2022\n   {n}/3\n",
                        corpos[n - 1]
                    )
                })
                .collect();
            paragrafos(&linhas(&paginas.join("\u{c}")))
        };
        for (fim, alto) in [
            ("19.559,67?", "3208"),
            ("17% = 70.006,00", "47"),
            ("2012", "PARECER Nº 149/2019"),
            ("8703230700;                    8703.23.1001", "23/09/2022"),
        ] {
            let t = paginas(fim, alto).replace('\n', " ");
            let esperado = format!("para R$ {}  Segunda.  {alto} Terceira.", clean(fim));
            assert!(t.ends_with(&esperado), "{t}");
        }
        // O número da página, sem o total.
        assert_eq!(
            paragrafos(&linhas("Um.\n\n   1\n\u{c}Dois.\n\n   2\n")),
            "Um.\n\nDois."
        );
    }

    #[test]
    fn a_moldura_da_pagina_e_o_carimbo_saem() {
        let cabeca = "      GOVERNO DO ESTADO DO ESPÍRITO SANTO       Página 2 de 6\n   SECRETARIA DE ESTADO DA FAZENDA\n  SUBGERÊNCIA DE JULGAMENTO DE PROCESSOS E ORIENTA ÇÃ O\n        TRIBUTÁRIA – SUJUP/GETRI\n\n";
        let pe = |n: u32| {
            format!(
                "\n\n   Av. João Batista Parra, nº 600, 3º andar, Enseada do Suá – Vitória/ES – CEP 29.050-375\n  https://internet.sefaz.es.gov.br/informacoes/tributacao/pareceres.php\n    Parecer Consultivo nº 0094/2021\n    Processo nº\n    {n}\n"
            )
        };
        // A frase atravessa a página; o carimbo do e-Docs cai no meio dela.
        let (p1, p2, p3) = (pe(1), pe(2), pe(3));
        let s = format!(
            "{cabeca}O frete integra a base de cálculo do imposto devido na saída da Lei\n                    2021-0ZGHW9 - E-DOCS - DOCUMENTO ORIGINAL\n                    10/08/2022 14:17\n                    PÁGINA 2 / 7{p1}\u{c}{cabeca}7.000, de 2001, conforme o entendimento que a Gerência já tinha dado no{p2}\u{c}{cabeca}Parecer nº 239/2022.{p3}"
        );
        assert_eq!(
            paragrafos(&linhas(&s)),
            "O frete integra a base de cálculo do imposto devido na saída da Lei 7.000, de 2001, conforme o entendimento que a Gerência já tinha dado no Parecer nº 239/2022."
        );
        // O parágrafo que acaba no fim da página não se junta ao da página seguinte.
        assert_eq!(
            paragrafos(&linhas(&format!(
                "Fim da frase.{p1}\u{c}{cabeca}Outra frase.{p2}"
            ))),
            "Fim da frase.\n\nOutra frase."
        );
        // Nem o título de seção ao que vem na página seguinte.
        assert_eq!(
            paragrafos(&linhas(&format!(
                "          APRECIAÇÃO{p1}\u{c}{cabeca}PRELIMINAR{p2}"
            ))),
            "APRECIAÇÃO\n\nPRELIMINAR"
        );
    }
}
