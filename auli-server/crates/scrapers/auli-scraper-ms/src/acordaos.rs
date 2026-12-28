//! acordaos — os acórdãos do Tribunal Administrativo Tributário de Mato Grosso do Sul (TAT/MS), a segunda instância
//! administrativa do MS (o par do TARF do RS, do TAT de SC, do CCRF do PR, do TIT de SP, do CCMG de MG, do TATE de PE,
//! do CCMT de MT e do CERF do ES), e as súmulas vigentes do Tribunal. Estudo e decisões D-TATMS-1..12:
//! `docs/ESTUDO-MS-Acordaos.md`.
//!
//! FONTE (D-TATMS-2) — a "Pesquisa de Acórdãos" (`www.sefaz.ms.gov.br/pesquisa-de-acordaos/`): a página sem parâmetro
//! traz o menu dos anos ("Acórdãos TAT 2026" → `post_id`), e a página de cada ano (`?post_id=<id>`) traz o texto de
//! todos os acórdãos do ano, como saíram no DOE. Todas vão à rede em toda rodada: o ano corrente cresce, o anterior
//! recebe acórdãos até fevereiro, e uma republicação cai em qualquer ano. O cache guarda a última cópia para o
//! `--usecache`. As súmulas vêm do PDF da Resolução/TAT/MS nº 8/2022, que as consolida (D-TATMS-9).
//!
//! RECORTE (D-TATMS-1, D-TATMS-5, D-TATMS-9) — as páginas de 2020 em diante, com todos os tipos de recurso; as
//! súmulas vigentes, sem as revogadas.
//!
//! IDENTIDADE (D-TATMS-3, D-TATMS-4) — (número, ano) da linha "ACÓRDÃO n. 001/2026 –" (o "n." às vezes falta). O
//! título é `Acórdão TAT/MS nº 1/2026`, sem os zeros; a súmula é `Súmula TAT/MS nº 14`. A mesma identidade duas vezes:
//! com o documento igual, fica um; com o documento diferente, fica o de publicação mais recente no DOE, e a rodada
//! avisa.
//!
//! DOCUMENTO (D-TATMS-6, D-TATMS-7, D-TATMS-10) — `ementa` = a manchete depois de "EMENTA:"; `## resumo` = o
//! resultado sobre a cobrança, a decisão de 1ª instância, a votação, a publicação no DOE e a ementa, sem LLM;
//! `## corpo` = do cabeçalho ao fim da decisão, sem as linhas de publicação, o local e a data, as assinaturas e quem
//! tomou parte do julgamento. O resultado só é traduzido quando a manchete o diz ("EXIGÊNCIA FISCAL PROCEDENTE",
//! "IMPROCEDENTE", "PROCEDENTE EM PARTE"…), com o escopo que ela traz; sem isso, o resumo repete a decisão. "Provido"
//! nunca é traduzido sozinho: depende de quem recorreu. O `link` é a página do ano com um fragmento de texto
//! (`#:~:text=`) que leva ao cabeçalho.
//!
//! NOMES (D-TATMS-12, a regra do DF) — o nome das partes não é gravado, seja de pessoa ou de empresa: o campo diz o papel
//! ("RECORRENTE: o contribuinte") e o município, e a inscrição estadual e os advogados saem com o nome. O nome de uma
//! pessoa que a ementa ou a decisão repetem vira "[NOME OMITIDO]" ([`auli_scraper_kit::pessoais`]); o de empresa fica no
//! texto, e o dos conselheiros também. O CPF e o CNPJ viram `[CPF 1]` e `[CNPJ 1]` ([`Marcas`]).
//!
//! GUARDAS — a rodada lê tudo antes de gravar e junta numa lista o que não reconheceu: a página sem o conteúdo, a
//! linha solta fora de um acórdão, o acórdão sem a decisão ou sem a manchete, o tipo de recurso desconhecido, o
//! cabeçalho sem nenhuma parte ou com um trecho desconhecido antes dela (que pode ser um nome), a página de ano sem
//! acórdão (salvo a do ano mais novo) ou com números de menos (se o site passar a paginar o conteúdo), a mesma
//! identidade com documentos diferentes e a mesma data, a súmula que não se lê. Com a lista não vazia, nada é gravado.
//! O menu sem um dos anos de 2020 em diante para a rodada antes de baixar as páginas.

use std::collections::btree_map::Entry;
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use std::sync::LazyLock;
use std::thread::sleep;
use std::time::Duration;

use anyhow::{Context, Result, anyhow, bail};
use regex::Regex;

use auli_contract::mddoc::{self, DocHeader};
use auli_scraper_kit::cache;
use auli_scraper_kit::html::{Opcoes, html_para_texto};
use auli_scraper_kit::http::GetOpts;
use auli_scraper_kit::pessoais::{
    Marcas, NOME_OMITIDO, pessoas, pessoas_do_texto, sem_dados_pessoais,
};

const PESQUISA: &str = "https://www.sefaz.ms.gov.br/pesquisa-de-acordaos/";
/// A Resolução/TAT/MS nº 8/2022, que consolida as súmulas (D-TATMS-9).
const SUMULAS: &str = "https://www.sefaz.ms.gov.br/wp-content/uploads/2025/11/\
                       Resolucao-TAT-n.-8-2022-de-12-de-setembro-de-2022-consolidacao-de-sumulas.pdf";
const DOCS_DIR: &str = "../data/ms/docs/acordaos";
const CACHE: &str = "acordaos";
/// Antes de cada pedido (D-FROTA-ROBOTS).
const CORTESIA: Duration = Duration::from_secs(1);
const TENTATIVAS: u32 = 3;
const ESPERA: Duration = Duration::from_secs(5);
/// O corte de ano dos acórdãos (D-TATMS-1); as súmulas não têm corte.
const ANO_MINIMO: u32 = 2020;
/// Os números que podem faltar numa página de ano: em 2024 e em 2025 falta um (o 75 e o 348), que não saiu no DOE.
/// Mais que isso é a página que perdeu acórdãos, como seria se o site passasse a paginar o conteúdo.
const FALTAS_TOLERADAS: usize = 5;
const LOG: &str = "MS acórdãos";

type Doc = (DocHeader, Option<String>, String);
type Data = (u32, u32, u32);

pub fn run(data_dir: &str, use_cache: bool) -> Result<()> {
    let agente = (!use_cache)
        .then(|| auli_scraper_kit::build_agent(crate::faqs::UA, Some(Duration::from_secs(60))));
    let anos = menu(&pagina(agente.as_ref(), data_dir, PESQUISA)?)?;
    println!(
        "📇 Menu do TAT/MS: {} páginas de ano, de {ANO_MINIMO} a {}.",
        anos.len(),
        anos.last().map_or(ANO_MINIMO, |(ano, _)| *ano)
    );
    let mut paginas = Vec::new();
    for (ano, id) in anos {
        let url = format!("{PESQUISA}?post_id={id}");
        let linhas =
            conteudo(&pagina(agente.as_ref(), data_dir, &url)?).with_context(|| url.clone())?;
        paginas.push(Pagina { ano, url, linhas });
    }
    let sumulas = texto_das_sumulas(agente.as_ref(), data_dir)?;

    let (l, problemas) = ler(&paginas, &sumulas);
    if !problemas.is_empty() {
        for p in &problemas {
            eprintln!("❌ {p}");
        }
        bail!(
            "{} problema(s) na leitura do TAT/MS: nada foi gravado",
            problemas.len()
        );
    }
    for aviso in &l.avisos {
        println!("⚠️  {aviso}");
    }
    println!(
        "📚 {} acórdãos de {ANO_MINIMO} em diante e {} súmulas vigentes; fora: {} cópias iguais e {} acórdãos de antes \
         de {ANO_MINIMO}.",
        l.docs.len() - l.sumulas,
        l.sumulas,
        l.copias,
        l.antigos
    );

    let dir = Path::new(DOCS_DIR);
    std::fs::create_dir_all(dir).with_context(|| format!("criar {DOCS_DIR}"))?;
    let (criados, pulados) = mddoc::escrever_lote_se_ausente_com_resumo(dir, &l.docs)?;
    println!(
        "✅ árvore {}: {criados} novo(s), {pulados} já existente(s) (pulados). Rode `scripts/build-packs.sh ms \
         acordaos` para indexar.",
        dir.display()
    );
    Ok(())
}

// ───────────────────────────── rede ─────────────────────────────

/// Uma página do site, da rede (e gravada no cache) ou, no `--usecache`, do cache.
fn pagina(agente: Option<&ureq::Agent>, data_dir: &str, url: &str) -> Result<String> {
    let Some(agente) = agente else {
        return cache::read(data_dir, CACHE, url)
            .ok_or_else(|| anyhow!("cache miss para {url} (modo --usecache, sem rede)"));
    };
    sleep(CORTESIA);
    let html = auli_scraper_kit::http::get_string(
        agente,
        url,
        &GetOpts {
            log_prefix: LOG,
            attempts: TENTATIVAS,
            base_delay: ESPERA,
            ..Default::default()
        },
    )?;
    cache::write(data_dir, CACHE, url, &html);
    Ok(html)
}

/// O texto do PDF das súmulas. O cache guarda o texto já extraído: o `--usecache` não precisa do poppler.
fn texto_das_sumulas(agente: Option<&ureq::Agent>, data_dir: &str) -> Result<String> {
    let chave = format!("{SUMULAS}#pdftotext");
    let Some(agente) = agente else {
        return cache::read(data_dir, CACHE, &chave)
            .ok_or_else(|| anyhow!("cache miss para {chave} (modo --usecache, sem rede)"));
    };
    let texto = auli_scraper_kit::pdf::extrair(&baixar(agente, SUMULAS)?)?.texto;
    cache::write(data_dir, CACHE, &chave, &texto);
    Ok(texto)
}

fn baixar(agente: &ureq::Agent, url: &str) -> Result<Vec<u8>> {
    println!("Fetching: {url}");
    let mut espera = ESPERA;
    let mut ultimo = anyhow!("sem tentativa");
    for tentativa in 1..=TENTATIVAS {
        sleep(CORTESIA);
        match agente
            .get(url)
            .call()
            .and_then(|mut r| r.body_mut().read_to_vec())
        {
            Ok(b) if !b.is_empty() => return Ok(b),
            Ok(_) => ultimo = anyhow!("resposta vazia"),
            Err(e) => ultimo = anyhow!(e),
        }
        if tentativa < TENTATIVAS {
            eprintln!(
                "⚠️  {LOG}: {url}: tentativa {tentativa} falhou ({ultimo}); de novo em {espera:?}"
            );
            sleep(espera);
            espera *= 2;
        }
    }
    Err(anyhow!("{url}: {TENTATIVAS} tentativas falharam: {ultimo}"))
}

// ───────────────────────────── as páginas ─────────────────────────────

/// "Acórdãos TAT 2026", o rótulo do menu, com o `post_id` no `href`.
static ANO_DO_MENU: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"href="[^"]*\bpost_id=(\d+)[^"]*"[^>]*>\s*Ac[óo]rd[ãa]os\s+TAT\s+(\d{4})\s*<"#)
        .unwrap()
});

/// Os anos do menu de 2020 em diante, em ordem, com o `post_id` de cada um. Falta de um ano é erro: o menu mostra 10
/// anos por página, e o 2020 passa para a 2ª página em 2030.
fn menu(html: &str) -> Result<Vec<(u32, String)>> {
    let mut anos: BTreeMap<u32, String> = BTreeMap::new();
    for c in ANO_DO_MENU.captures_iter(html) {
        let ano: u32 = c[2].parse()?;
        if ano < ANO_MINIMO {
            continue;
        }
        if let Some(outro) = anos.insert(ano, c[1].to_string())
            && outro != c[1]
        {
            bail!(
                "o menu traz duas páginas para {ano}: post_id {outro} e {}",
                &c[1]
            );
        }
    }
    let Some(&ultimo) = anos.keys().last() else {
        bail!(
            "o menu da {PESQUISA} não traz nenhum \"Acórdãos TAT <ano>\" de {ANO_MINIMO} em diante"
        );
    };
    if let Some(falta) = (ANO_MINIMO..=ultimo).find(|a| !anos.contains_key(a)) {
        bail!("o menu da {PESQUISA} não traz o ano {falta} (vai até {ultimo})");
    }
    Ok(anos.into_iter().collect())
}

struct Pagina {
    ano: u32,
    url: String,
    linhas: Vec<String>,
}

/// O texto do `div.entry-content`, uma linha por parágrafo ou `<br>`. O conteúdo acaba antes da frase "Nenhum
/// resultado encontrado…" da caixa de busca; sem esse corte, o último acórdão levaria o rodapé do site.
fn conteudo(html: &str) -> Result<Vec<String>> {
    let rotulo = html
        .find(r#"id="content-wrapper""#)
        .ok_or_else(|| anyhow!("a página não tem o conteúdo (id=\"content-wrapper\")"))?;
    let inicio = rotulo
        + html[rotulo..]
            .find('>')
            .ok_or_else(|| anyhow!("a tag do conteúdo não fecha"))?
        + 1;
    let frase = inicio
        + html[inicio..]
            .find("Nenhum resultado encontrado")
            .ok_or_else(|| {
                anyhow!("o conteúdo não acaba na frase \"Nenhum resultado encontrado\"")
            })?;
    let fim = html[inicio..frase].rfind('<').map_or(frase, |k| inicio + k);
    Ok(html_para_texto(&html[inicio..fim], Opcoes::default())
        .lines()
        .map(String::from)
        .collect())
}

// ───────────────────────────── a leitura ─────────────────────────────

/// "ACÓRDÃO n. 001/2026 –", "ACÓRDÃO 594/2026 –": o rótulo (o texto do fragmento do link), o número e o ano.
static CABECALHO: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)^(AC[ÓO]RD[ÃA]O\s*(?:n\s*[º°o.]*)?\s*(\d+)\s*/\s*(\d{4}))\s*[–-]").unwrap()
});
/// "PUBLICADO NO DOE n. 12.062, de 30/1/2026, p. 12.", "REPUBLICADO…", "RETIFICADO…", "PUBLICADA…".
static PUBLICACAO: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)^(RE)?PUBLICAD[OA]\b|^RETIFICAD[OA]\b").unwrap());
/// "30/1/2026"; o dia 1 às vezes vem "1º/9/2021".
static DATA: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\b(\d{1,2})[º°]?/(\d{1,2})/(\d{4})\b").unwrap());
/// "EMENTA:", "EMENTA." ou "EMENTA" antes da manchete.
static EMENTA: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)^EMENTA\b\s*[:.]?\s*").unwrap());
/// A linha "ACÓRDÃO" entre a ementa e a decisão.
static ROTULO_DECISAO: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)^AC[ÓO]RD[ÃA]O$").unwrap());
static VISTOS: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)^Vistos\b").unwrap());
/// O último campo do cabeçalho: "DECISÃO DE 1ª INSTÂNCIA: Procedente.", "DECISÃO DE 2ª INSTÂNCIA: …" (no pedido de
/// esclarecimento), "ATO DE REVISÃO: Procedente em Parte." (no ato de revisão).
static INSTANCIA: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)\b(decis[ãa]o\s+de\s+[12]\s*[ªa]\s*inst[âa]ncia|ato\s+de\s+revis[ãa]o)\s*:\s*([^–]+?)\s*\.?\s*$")
        .unwrap()
});
static VOTACAO: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)\b(?:por|à)\s+(unanimidade|maioria)\b").unwrap());
/// O que a decisão decidiu, depois da votação: "por unanimidade, pelo conhecimento e desprovimento do recurso…" (também
/// "à unanimidade de votos,").
static CLAUSULA: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)\b(?:por|à)\s+(?:unanimidade|maioria)(?:\s+de\s+votos)?\s*,\s*(.+)$").unwrap()
});
static ACORDAM: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)\bacordam\b.*$").unwrap());
/// O resultado sobre a cobrança na manchete (D-TATMS-6), com o escopo que vem depois ("NA PARTE RECORRIDA").
static RESULTADO: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(concat!(
        r"EXIG[ÊE]NCIAS?\s+FISCA(?:L|IS)\s+",
        r"((?:PARCIALMENTE|INTEGRALMENTE|TOTALMENTE)\s+(?:IM)?PROCEDENTES?|(?:IM)?PROCEDENTES?(?:\s+EM\s+PARTE)?)\b",
        r"([^.–;]*)"
    ))
    .unwrap()
});

/// Um acórdão como está na página: as linhas de publicação antes do cabeçalho e as linhas do cabeçalho em diante.
struct Entrada<'a> {
    publicacao: Vec<&'a str>,
    linhas: Vec<&'a str>,
}

/// As entradas da página e as linhas que não cabem em nenhuma (antes do 1º cabeçalho, ou publicação sem cabeçalho
/// depois).
fn entradas(linhas: &[String]) -> (Vec<Entrada<'_>>, Vec<&str>) {
    let (mut out, mut soltas, mut publicacao) = (Vec::<Entrada>::new(), Vec::new(), Vec::new());
    for l in linhas {
        if CABECALHO.is_match(l) {
            out.push(Entrada {
                publicacao: std::mem::take(&mut publicacao),
                linhas: vec![l.as_str()],
            });
        } else if PUBLICACAO.is_match(l) {
            publicacao.push(l.as_str());
        } else if let Some(e) = out.last_mut() {
            e.linhas.push(l.as_str());
        } else {
            soltas.push(l.as_str());
        }
    }
    soltas.extend(publicacao);
    (out, soltas)
}

struct Acordao {
    ano: u32,
    numero: u32,
    /// A data mais recente das linhas de publicação (publicação, republicação, retificação).
    publicado: Option<Data>,
    doc: Doc,
}

fn acordao(e: &Entrada, url: &str) -> Result<Acordao> {
    let linhas = &e.linhas;
    let c = CABECALHO.captures(linhas[0]).unwrap();
    let (rotulo, numero, ano) = (&c[1], c[2].parse::<u32>()?, c[3].parse::<u32>()?);

    let vistos = linhas
        .iter()
        .position(|l| VISTOS.is_match(l))
        .ok_or_else(|| anyhow!("sem a decisão (\"Vistos, relatados e discutidos…\")"))?;
    // O cabeçalho às vezes continua na linha seguinte; sem o rótulo EMENTA, a manchete é a linha depois dele.
    let (fim_cabecalho, manchete) = match linhas[1..vistos].iter().position(|l| EMENTA.is_match(l))
    {
        Some(i) => (i + 1, EMENTA.replace(linhas[i + 1], "").into_owned()),
        None => (
            1,
            linhas
                .get(1)
                .filter(|_| vistos > 1)
                .map(|l| l.to_string())
                .unwrap_or_default(),
        ),
    };
    if manchete.is_empty() {
        bail!("sem a manchete da ementa");
    }
    let cabecalho = linhas[..fim_cabecalho].join(" ");
    let fim_ementa = linhas[..vistos]
        .iter()
        .rposition(|l| ROTULO_DECISAO.is_match(l))
        .filter(|&i| i > fim_cabecalho)
        .unwrap_or(vistos);
    let razoes = linhas[fim_cabecalho + 1..fim_ementa].join("\n");
    // A decisão às vezes continua num parágrafo seguinte, que começa em minúscula.
    let fim = vistos
        + 1
        + linhas[vistos + 1..]
            .iter()
            .take_while(|l| l.chars().next().is_some_and(char::is_lowercase))
            .count();
    let decisao = linhas[vistos..fim].join(" ");
    let texto = linhas[fim_cabecalho..fim].join("\n");

    let tipo =
        tipo(&cabecalho).ok_or_else(|| anyhow!("tipo de recurso não reconhecido no cabeçalho"))?;

    // Os nomes não vão para o documento (D-TATMS-12).
    let (sem_nomes, partes) = sem_partes(&linhas[..fim_cabecalho].join("\n"))
        .ok_or_else(|| anyhow!("as partes do cabeçalho não foram reconhecidas"))?;
    let mut nomes = pessoas(
        partes
            .iter()
            .map(String::as_str)
            .chain(quem_recorreu(&texto)),
    );
    nomes.extend(pessoas_do_texto(&texto));
    let mut marcas = Marcas::default();
    let mut limpo = |s: &str| marcas.tirar(&sem_dados_pessoais(s, &nomes));
    let (manchete, razoes, decisao) = (limpo(&manchete), limpo(&razoes), limpo(&decisao));

    let mut primeira = match resultado(&manchete) {
        Some(r) => format!("Resultado: {r}."),
        None => format!("Decisão: {}", com_ponto(&clausula(&decisao))),
    };
    primeira.push_str(&format!(" {tipo}"));
    if let Some(i) = INSTANCIA.captures(&cabecalho) {
        primeira.push_str(&format!(
            "; {}: {}",
            i[1].to_lowercase(),
            i[2].to_lowercase()
        ));
    }
    primeira.push('.');
    let votos = votacao(&decisao);
    if !votos.is_empty() {
        primeira.push_str(&format!(" Votação: {votos}."));
    }
    let (publicacao, publicado) = publicacao(&e.publicacao);
    if let Some(p) = publicacao {
        primeira.push_str(&format!(" Publicação no DOE: {p}."));
    }
    let mut resumo = [primeira, manchete.clone(), razoes]
        .into_iter()
        .filter(|p| !p.is_empty())
        .collect::<Vec<_>>()
        .join("\n\n");

    let titulo = format!("Acórdão TAT/MS nº {numero}/{ano}");
    let link = format!("{url}#:~:text={}", fragmento(rotulo));
    let mut h = mddoc::cabecalho_jurisprudencia(&titulo, &manchete, &link);
    let mut corpo = format!("{sem_nomes}\n{}", limpo(&texto));
    marcas.fechar(&mut [&mut h.ementa, &mut resumo, &mut corpo]);
    Ok(Acordao {
        ano,
        numero,
        publicado,
        doc: (h, Some(resumo), corpo),
    })
}

/// "Campo Grande-MS", "Três Lagoas/MS", "Campo Grande – MS".
const MUNICIPIO: &str = r"\p{Lu}[\p{L}\s'’]+?\s*[=/–-]+\s*(?:AC|AL|AM|AP|BA|CE|DF|ES|GO|MA|MG|MS|MT|PA|PB|PE|PI|PR|RJ|RN|RO|RR|RS|SC|SE|SP|TO)\b";
const CONTRIBUINTE: &str = "o contribuinte";

/// O cabeçalho com o papel no lugar do nome das partes e sem os advogados, e os nomes das partes (D-TATMS-12); `None` se
/// ele não traz nenhuma, ou se traz antes do primeiro campo algo que não se reconhece e que pode ser um nome. Da parte
/// ficam só o papel e o município: o que mais vier até o campo seguinte (a inscrição, o CNPJ, o advogado sem o rótulo)
/// sai com o nome.
fn sem_partes(cabecalho: &str) -> Option<(String, Vec<String>)> {
    // O "RECORRENTE" às vezes vem sem os dois pontos.
    static CAMPO: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(concat!(
            r"(?i)\b(?:(?P<parte>(?:correspons[áa]vel/)?(?:recorrentes?|recorrid[oa]s?|interessad[oa]s?|sujeitos?\s+passivos?",
            r"|agravantes?|agravad[oa]s?|requerentes?|requerid[oa]s?|contribuintes?))\s*:",
            r"|(?-i:(?P<sem_pontos>RECORRENTE)\s)|(?P<advogado>advogad[oa]s?(?:\(a\))?)\s*:",
            r"|(?:decis[ãa]o(?:\s+de\s+[12]\s*[ªa]\s*inst[âa]ncia)?|ato\s+de\s+revis[ãa]o)\s*:)"
        ))
        .unwrap()
    });
    // Antes do primeiro campo o cabeçalho acaba no recurso ou na parte sem o rótulo, logo depois dele: "– Fictícia Ltda. –
    // I.E. n. … – Campo Grande-MS –".
    static ANTES_DOS_CAMPOS: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(&format!(
            r"(?s)^(.*–\s*(?i:recursos?|ree?xame|pedido|ato)\b(?:\([^()]*\)|[^–(])*?)(?:–\s*(.+?)\s*–\s*({MUNICIPIO}))?[\s–]*$"
        ))
        .unwrap()
    });
    static DA_PARTE: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(&format!(r"[–,]\s*({MUNICIPIO})\s*(?:[–.]|$)")).unwrap());
    // O que vem no campo do advogado e não é dele: a outra interessada e a decisão sem o rótulo.
    static DEPOIS_DO_ADVOGADO: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"\be\s+Fazenda\s+P[úu]blica\s+Estadual$|\bRecursos?\s+Volunt[áa]rios?\s[^–]+$")
            .unwrap()
    });
    let separador = |c: char| c.is_whitespace() || c == '–';
    let nome = |valor: &str| {
        valor
            .split('–')
            .next()
            .unwrap_or_default()
            .trim()
            .to_string()
    };

    let achados: Vec<_> = CAMPO.captures_iter(cabecalho).collect();
    let inicio = |i: usize| {
        achados
            .get(i)
            .map_or(cabecalho.len(), |c| c.get(0).unwrap().start())
    };
    let campos: Vec<_> = achados
        .iter()
        .enumerate()
        .map(|(i, c)| {
            let inteiro = &cabecalho[inicio(i)..inicio(i + 1)];
            let valor = inteiro[c[0].len()..].trim_matches(separador);
            let rotulo = c.name("parte").or(c.name("sem_pontos"));
            let papel = rotulo.map(|r| (r.as_str(), papel(r.as_str(), valor)));
            (papel, c.name("advogado").is_some(), inteiro, valor)
        })
        .collect();
    let contribuintes = campos
        .iter()
        .filter(|c| c.0.as_ref().is_some_and(|(_, p)| p == CONTRIBUINTE))
        .count();

    let mut partes = Vec::new();
    let antes = ANTES_DOS_CAMPOS.captures(&cabecalho[..inicio(0)])?;
    let mut novo = match (antes.get(2), antes.get(3)) {
        (Some(parte), Some(municipio)) => {
            partes.push(nome(parte.as_str()));
            format!("{}– {CONTRIBUINTE} – {} – ", &antes[1], municipio.as_str())
        }
        _ => antes[0].to_string(),
    };
    for (papel, do_advogado, inteiro, valor) in campos {
        if let Some((rotulo, papel)) = papel {
            let municipio = DA_PARTE.captures(valor);
            // Quem recorre contra o contribuinte em nome próprio: o cabeçalho não diz quem é.
            let papel = if papel == CONTRIBUINTE && contribuintes > 1 && municipio.is_none() {
                NOME_OMITIDO
            } else {
                &papel
            };
            novo.push_str(&format!("{rotulo}: {papel} – "));
            if let Some(m) = municipio {
                novo.push_str(&format!("{} – ", &m[1]));
            }
            partes.push(nome(valor));
        } else if do_advogado {
            if let Some(m) = DEPOIS_DO_ADVOGADO.find(valor) {
                novo.push_str(&format!("{} – ", m.as_str()));
            }
        } else {
            novo.push_str(inteiro);
        }
    }
    let mut novo = novo.trim_end_matches(separador).to_string();
    if cabecalho.ends_with('.') && !novo.ends_with('.') {
        novo.push('.');
    }
    (!partes.is_empty()).then_some((novo, partes))
}

/// O papel de quem está no campo, sem o nome. O Estado fica como está escrito ("Fazenda Pública Estadual (Auditor Fiscal
/// da Receita Estadual)", "Órgão Julgador de 2ª Instância").
fn papel(rotulo: &str, valor: &str) -> String {
    static ESTADO: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(concat!(
            r"(?i)^(?:fazenda\s+p[úu]blica\s+estadual|procuradoria\s+geral\s+do\s+estado|(?:[óo]rg[ãa]o\s+)?julgador",
            r"\s+de\s+(?:[12]\s*[ªa]|primeira|segunda)\s+inst[âa]ncia)(?:\s*\([^()]*\)?)?"
        ))
        .unwrap()
    });
    match ESTADO.find(valor) {
        Some(m) if valor[m.end()..].trim_start().starts_with("e ") => {
            format!("{} e {CONTRIBUINTE}", m.as_str())
        }
        Some(m) => m.as_str().to_string(),
        None if rotulo.to_uppercase().starts_with("CORRESPONS") => "o responsável solidário".into(),
        None => CONTRIBUINTE.into(),
    }
}

/// Quem a decisão nomeia ao julgar mais de um recurso: "do recurso voluntário interposto por Fulano de Tal", "dos recursos
/// voluntários, relativos a Fulano de Tal e Beltrano de Tal".
fn quem_recorreu(texto: &str) -> impl Iterator<Item = &str> {
    static RECURSO_DE: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"(?i)\brecursos?\s+volunt[áa]rios?\s*,?\s*(?:interpost[oa]s?\s+por|relativ[oa]s?\s+a)\s+([^,;]+)")
            .unwrap()
    });
    RECURSO_DE
        .captures_iter(texto)
        .map(|c| c.get(1).unwrap().as_str())
}

/// "RECURSO ESPECIAL n. …", "RECURSO: Especial n. …", "RECURSOS ESPECIAIS n. … e n. …".
static ESPECIAL: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\bRECURSOS?\s*:?\s*ESPECIA(?:L|IS)\b").unwrap());

/// O tipo do recurso (D-TATMS-5), lido no cabeçalho antes do campo da decisão (que, no pedido de esclarecimento,
/// fala do recurso voluntário julgado antes).
fn tipo(cabecalho: &str) -> Option<&'static str> {
    let c = cabecalho.to_uppercase();
    let c = c.split("DECISÃO DE").next().unwrap_or_default();
    let reexame = c.contains("REEXAME") || c.contains("REXAME");
    Some(
        if c.contains("ATO SUBMETIDO") || c.contains("TERMO DE REVIS") {
            "Ato de revisão submetido ao TAT"
        } else if c.contains("ESCLARECIMENTO") {
            "Pedido de esclarecimento"
        } else if ESPECIAL.is_match(c) {
            "Recurso especial"
        } else if c.contains("AGRAVO") {
            "Agravo"
        } else if reexame && c.contains("RECURSO VOLUNTÁRIO") {
            "Reexame necessário e recurso voluntário"
        } else if reexame {
            "Reexame necessário"
        } else if c.contains("RECURSO VOLUNTÁRIO") {
            "Recurso voluntário"
        } else {
            return None;
        },
    )
}

/// O resultado sobre a cobrança, como a manchete o diz: "cobrança mantida na parte recorrida (exigência fiscal
/// procedente na parte recorrida)". Mais de um na manchete: todos, na ordem. Nenhum: `None`.
fn resultado(manchete: &str) -> Option<String> {
    let mut vistos: Vec<String> = Vec::new();
    for c in RESULTADO.captures_iter(manchete) {
        let forma = &c[1];
        let cobranca = if forma.contains("PARCIALMENTE") || forma.contains("EM PARTE") {
            "cobrança mantida em parte"
        } else if forma.contains("IMPROCEDENTE") {
            "cobrança cancelada"
        } else {
            "cobrança mantida"
        };
        let escopo = minusculas(c[2].trim());
        let escopo = if escopo.is_empty() {
            String::new()
        } else {
            format!(" {escopo}")
        };
        let r = format!("{cobranca}{escopo} ({})", minusculas(c[0].trim()));
        if !vistos.contains(&r) {
            vistos.push(r);
        }
    }
    (!vistos.is_empty()).then(|| vistos.join("; "))
}

/// Em minúsculas, menos as marcas, que as [`Marcas`] ainda vão pôr em ordem.
fn minusculas(s: &str) -> String {
    static MARCA: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"\[(?:cpf|cnpj|chave_nfe) \d+\]").unwrap());
    MARCA
        .replace_all(&s.to_lowercase(), |c: &regex::Captures| c[0].to_uppercase())
        .into_owned()
}

/// O que a decisão decidiu: o trecho depois da votação ou, sem ela, do "acordam" em diante.
fn clausula(decisao: &str) -> String {
    if let Some(c) = CLAUSULA.captures(decisao) {
        return c[1].to_string();
    }
    ACORDAM
        .find(decisao)
        .map_or(decisao, |m| m.as_str())
        .to_string()
}

fn com_ponto(s: &str) -> String {
    if s.ends_with('.') {
        s.to_string()
    } else {
        format!("{s}.")
    }
}

/// "por unanimidade", "por maioria" ou, com duas votações (a preliminar e o mérito), as duas, na ordem. O "à unanimidade"
/// de algumas decisões sai como "por unanimidade".
fn votacao(decisao: &str) -> String {
    let mut votos: Vec<String> = Vec::new();
    for c in VOTACAO.captures_iter(decisao) {
        let v = format!("por {}", c[1].to_lowercase());
        if !votos.contains(&v) {
            votos.push(v);
        }
    }
    votos.join(" e ")
}

/// A publicação no DOE para o resumo ("30/01/2026 (republicação: 04/02/2026)") e a data mais recente das linhas.
fn publicacao(linhas: &[&str]) -> (Option<String>, Option<Data>) {
    let mut primeira = None;
    let mut outras = Vec::new();
    let mut ultima = None;
    for l in linhas {
        let Some(c) = DATA.captures(l) else { continue };
        let d: Data = (
            c[3].parse().unwrap(),
            c[2].parse().unwrap(),
            c[1].parse().unwrap(),
        );
        ultima = ultima.max(Some(d));
        let maiusc = l.to_uppercase();
        let tipo = if maiusc.starts_with("REPUBLICAD") {
            "republicação"
        } else if maiusc.starts_with("RETIFICAD") {
            "retificação"
        } else {
            "publicação"
        };
        if tipo == "publicação" && primeira.is_none() {
            primeira = Some(data(d));
        } else {
            outras.push(format!("{tipo}: {}", data(d)));
        }
    }
    let texto = match (primeira, outras.is_empty()) {
        (Some(p), true) => Some(p),
        (Some(p), false) => Some(format!("{p} ({})", outras.join("; "))),
        (None, false) => Some(outras.join("; ")),
        (None, true) => None,
    };
    (texto, ultima)
}

fn data((ano, mes, dia): Data) -> String {
    format!("{dia:02}/{mes:02}/{ano}")
}

/// O texto de um fragmento `#:~:text=`: fora letras, dígitos e `._~`, tudo vai em `%XX` (o `-`, a `,` e o `&` têm
/// sentido no fragmento).
fn fragmento(texto: &str) -> String {
    let mut out = String::with_capacity(texto.len() * 2);
    for b in texto.bytes() {
        if b.is_ascii_alphanumeric() || b"._~".contains(&b) {
            out.push(b as char);
        } else {
            out.push_str(&format!("%{b:02X}"));
        }
    }
    out
}

fn trecho(s: &str) -> String {
    s.chars().take(80).collect()
}

struct Leitura {
    docs: Vec<Doc>,
    avisos: Vec<String>,
    sumulas: usize,
    copias: usize,
    antigos: usize,
}

/// Lê as páginas e as súmulas, e junta os problemas (as guardas do topo do módulo): com algum, o `run` não grava nada.
fn ler(paginas: &[Pagina], sumulas: &str) -> (Leitura, Vec<String>) {
    let mut problemas = Vec::new();
    let mut avisos = Vec::new();
    let mut por_id: BTreeMap<(u32, u32), Acordao> = BTreeMap::new();
    let (mut copias, mut antigos) = (0, 0);
    let mais_novo = paginas.iter().map(|p| p.ano).max();
    for p in paginas {
        let (es, soltas) = entradas(&p.linhas);
        if let Some(l) = soltas.first() {
            problemas.push(format!(
                "{}: {} linha(s) fora de um acórdão; a 1ª: \"{}\"",
                p.url,
                soltas.len(),
                trecho(l)
            ));
        }
        if es.is_empty() && Some(p.ano) != mais_novo {
            problemas.push(format!(
                "{}: a página de {} não tem nenhum acórdão",
                p.url, p.ano
            ));
        }
        let mut do_ano = BTreeSet::new();
        for e in &es {
            let a = match acordao(e, &p.url) {
                Ok(a) => a,
                Err(err) => {
                    problemas.push(format!("{}: \"{}\": {err}", p.url, trecho(e.linhas[0])));
                    continue;
                }
            };
            if a.ano == p.ano {
                do_ano.insert(a.numero);
            }
            if a.ano < ANO_MINIMO {
                antigos += 1;
                continue;
            }
            match por_id.entry((a.ano, a.numero)) {
                Entry::Vacant(v) => {
                    v.insert(a);
                }
                Entry::Occupied(mut o) => {
                    let atual = o.get();
                    let titulo = atual.doc.0.titulo.clone();
                    if atual.doc == a.doc {
                        copias += 1;
                    } else if atual.publicado == a.publicado {
                        problemas.push(format!(
                            "{titulo}: duas versões diferentes com a mesma data de publicação (a 2ª em {})",
                            p.url
                        ));
                    } else {
                        let fica = atual
                            .publicado
                            .max(a.publicado)
                            .map_or_else(String::new, data);
                        avisos.push(format!(
                            "{titulo}: duas versões diferentes; fica a publicada em {fica}"
                        ));
                        if a.publicado > atual.publicado {
                            o.insert(a);
                        }
                    }
                }
            }
        }
        if let Some(&maior) = do_ano.last() {
            let faltam = maior as usize - do_ano.len();
            if faltam > FALTAS_TOLERADAS {
                problemas.push(format!(
                    "{}: {} acórdãos de {}, mas o maior número é {maior}: faltam {faltam} (o site paginou o \
                     conteúdo?)",
                    p.url,
                    do_ano.len(),
                    p.ano
                ));
            }
        }
    }
    let sumulas = match ler_sumulas(sumulas) {
        Ok(s) => s,
        Err(err) => {
            problemas.push(format!("{SUMULAS}: {err}"));
            Vec::new()
        }
    };
    let n_sumulas = sumulas.len();
    let docs = por_id.into_values().map(|a| a.doc).chain(sumulas).collect();
    let leitura = Leitura {
        docs,
        avisos,
        sumulas: n_sumulas,
        copias,
        antigos,
    };
    (leitura, problemas)
}

// ───────────────────────────── as súmulas ─────────────────────────────

/// "14. Havendo no Auto de Lançamento…": o número da súmula no começo da linha.
static ITEM: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^(\d{1,2})\.\s+(.+)$").unwrap());
static REFERENCIA: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)^Refer[êe]ncias?\b").unwrap());

/// As súmulas vigentes da resolução de consolidação (D-TATMS-9): os itens numerados do "Art. 1º" ao "Art. 2º", sem
/// as revogadas. Cada uma tem o enunciado e, depois de "Referência:", a lei e os acórdãos que a originaram.
fn ler_sumulas(texto: &str) -> Result<Vec<Doc>> {
    let linhas: Vec<&str> = texto
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .collect();
    let inicio = linhas
        .iter()
        .position(|l| l.starts_with("Art. 1"))
        .ok_or_else(|| anyhow!("sem o \"Art. 1º\" da resolução"))?;
    let fim = inicio
        + linhas[inicio..]
            .iter()
            .position(|l| l.starts_with("Art. 2"))
            .ok_or_else(|| anyhow!("sem o \"Art. 2º\" da resolução"))?;
    // O número seguinte abre a súmula seguinte; o resto da linha do "Art. 1º" vem antes da 1ª.
    let mut itens: Vec<(usize, Vec<&str>)> = Vec::new();
    for l in &linhas[inicio + 1..fim] {
        let proximo = itens.len() + 1;
        match ITEM.captures(l) {
            Some(c) if c[1].parse::<usize>().ok() == Some(proximo) => {
                itens.push((proximo, vec![c.get(2).unwrap().as_str()]));
            }
            _ => {
                if let Some((_, ls)) = itens.last_mut() {
                    ls.push(l);
                }
            }
        }
    }
    if itens.is_empty() {
        bail!("nenhuma súmula numerada entre o \"Art. 1º\" e o \"Art. 2º\"");
    }
    let mut docs = Vec::new();
    for (numero, ls) in itens {
        if ls[0].starts_with("REVOGADA") {
            continue;
        }
        let r = ls
            .iter()
            .position(|l| REFERENCIA.is_match(l))
            .filter(|&r| r > 0)
            .ok_or_else(|| anyhow!("a súmula {numero} não tem o enunciado e a \"Referência\""))?;
        let enunciado = ls[..r].join(" ");
        let titulo = format!("Súmula TAT/MS nº {numero}");
        let mut resumo = format!(
            "Súmula do Tribunal Administrativo Tributário de Mato Grosso do Sul, vigente na consolidação da \
             Resolução/TAT/MS nº 8/2022.\n\n{enunciado}"
        );
        let mut corpo = format!("{numero}. {enunciado}\n{}", ls[r..].join("\n"));
        let mut h = mddoc::cabecalho_jurisprudencia(&titulo, &enunciado, SUMULAS);
        Marcas::default().fechar(&mut [&mut h.ementa, &mut resumo, &mut corpo]);
        docs.push((h, Some(resumo), corpo));
    }
    Ok(docs)
}

#[cfg(test)]
mod tests {
    use super::*;

    // Acórdãos reais do TAT/MS, com os nomes das partes, dos advogados e dos conselheiros e os números do processo,
    // do ALIM, da inscrição estadual, da OAB e do recurso trocados por fictícios.
    const PAGINA: &str = include_str!("../tests/fixtures/ms-tat-pagina.htm");
    const MENU: &str = include_str!("../tests/fixtures/ms-tat-menu.htm");
    // O texto do PDF da Resolução/TAT/MS nº 8/2022 (`pdftotext -layout`) até a súmula 9, e o "Art. 2º".
    const SUMULAS_TXT: &str = include_str!("../tests/fixtures/ms-tat-sumulas.txt");
    const URL: &str = "https://www.sefaz.ms.gov.br/pesquisa-de-acordaos/?post_id=17732";

    fn do_fixture(numero: &str) -> Acordao {
        let linhas = conteudo(PAGINA).unwrap();
        let (es, _) = entradas(&linhas);
        let e = es
            .iter()
            .find(|e| {
                let c = CABECALHO.captures(e.linhas[0]).unwrap();
                format!("{}/{}", c[2].parse::<u32>().unwrap(), &c[3]) == numero
            })
            .unwrap();
        acordao(e, URL).unwrap()
    }

    fn resumo(a: &Acordao) -> &str {
        a.doc.1.as_deref().unwrap()
    }

    fn primeira(a: &Acordao) -> &str {
        resumo(a).lines().next().unwrap()
    }

    #[test]
    fn o_menu_traz_os_anos_de_2020_em_diante() {
        let anos: Vec<(u32, &str)> = vec![
            (2020, "14934"),
            (2021, "14932"),
            (2022, "14930"),
            (2023, "14928"),
            (2024, "14926"),
            (2025, "14924"),
            (2026, "17732"),
        ];
        let lidos = menu(MENU).unwrap();
        assert_eq!(
            lidos
                .iter()
                .map(|(a, i)| (*a, i.as_str()))
                .collect::<Vec<_>>(),
            anos
        );
    }

    #[test]
    fn o_menu_sem_um_ano_para_a_rodada() {
        let err = menu(&MENU.replace("Acórdãos TAT 2023", "Acórdãos TAT 1999"))
            .unwrap_err()
            .to_string();
        assert!(err.contains("não traz o ano 2023"), "{err}");
        assert!(menu("<html><body></body></html>").is_err());
    }

    #[test]
    fn o_conteudo_acaba_antes_da_caixa_de_busca() {
        let linhas = conteudo(PAGINA).unwrap();
        assert_eq!(
            linhas[0],
            "REPUBLICADO NO DOE n. 12.066, de 4/2/2026, p. 26."
        );
        assert!(
            linhas
                .last()
                .unwrap()
                .starts_with("Tomaram parte no julgamento")
        );
        assert!(
            !linhas
                .iter()
                .any(|l| l.contains("Nenhum resultado") || l.contains("sefaz.ms.gov.br"))
        );
        let (es, soltas) = entradas(&linhas);
        assert_eq!(es.len(), 7);
        assert!(soltas.is_empty(), "{soltas:?}");
        assert_eq!(es[0].publicacao.len(), 2);
        assert!(conteudo("<html><body><p>nada</p></body></html>").is_err());
    }

    #[test]
    fn o_acordao_comum() {
        let a = do_fixture("1/2026");
        assert_eq!(
            (a.ano, a.numero, a.publicado),
            (2026, 1, Some((2026, 2, 4)))
        );
        let (h, _, corpo) = &a.doc;
        assert_eq!(h.titulo, "Acórdão TAT/MS nº 1/2026");
        assert!(
            h.ementa
                .starts_with("ATOS DE LANÇAMENTO E DE IMPOSIÇÃO DE MULTA."),
            "{}",
            h.ementa
        );
        assert_eq!(
            h.link,
            format!("{URL}#:~:text=AC%C3%93RD%C3%83O%20n.%20001%2F2026")
        );
        assert_eq!(
            primeira(&a),
            "Resultado: cobrança mantida (exigência fiscal procedente). Recurso voluntário; decisão de 1ª instância: \
             procedente. Votação: por unanimidade. Publicação no DOE: 30/01/2026 (republicação: 04/02/2026)."
        );
        let partes: Vec<&str> = resumo(&a).split("\n\n").collect();
        assert_eq!(partes.len(), 3);
        assert_eq!(partes[1], h.ementa);
        assert_eq!(partes[2].lines().count(), 4);
        assert!(partes[2].starts_with("Havendo no Auto de Lançamento"));
        assert!(corpo.starts_with("ACÓRDÃO n. 001/2026 – PROCESSO n. 11/000101/2022"));
        assert!(corpo.contains("\nEMENTA: ATOS DE LANÇAMENTO"));
        assert!(corpo.contains(
            "\nACÓRDÃO\nVistos, relatados e discutidos os autos do Recurso Voluntário n. 901/2023"
        ));
        assert!(corpo.ends_with("para manter inalterada a decisão singular."));
        for fora in ["PUBLICADO", "Campo Grande-MS,", "Cons. ", "Tomaram parte"] {
            assert!(!corpo.contains(fora), "{fora}");
        }
    }

    #[test]
    fn o_cabecalho_sem_o_n() {
        let a = do_fixture("594/2026");
        assert_eq!(a.doc.0.titulo, "Acórdão TAT/MS nº 594/2026");
        assert_eq!(
            a.doc.0.link,
            format!("{URL}#:~:text=AC%C3%93RD%C3%83O%20594%2F2026")
        );
        assert_eq!(
            primeira(&a),
            "Resultado: cobrança cancelada (exigência fiscal improcedente). Reexame necessário; decisão de 1ª instância: \
             improcedente. Votação: por unanimidade. Publicação no DOE: 18/12/2026."
        );
    }

    #[test]
    fn sem_o_resultado_na_manchete_o_resumo_repete_a_decisao() {
        // O pedido de esclarecimento não tem a linha "ACÓRDÃO" antes do "Vistos".
        let a = do_fixture("42/2021");
        assert_eq!(
            primeira(&a),
            "Decisão: pelo conhecimento e indeferimento do pedido de esclarecimento, nos termos do voto da conselheira \
             relatora. Pedido de esclarecimento; decisão de 2ª instância: recurso voluntário conhecido parcialmente e \
             desprovido. Votação: por unanimidade. Publicação no DOE: 05/05/2021."
        );
        assert_eq!(resumo(&a).split("\n\n").nth(2).unwrap().lines().count(), 2);
    }

    #[test]
    fn dois_resultados_na_manchete_com_o_escopo() {
        let a = do_fixture("236/2021");
        assert_eq!(
            primeira(&a),
            "Resultado: cobrança mantida na parte recorrida (exigência fiscal procedente na parte recorrida); cobrança \
             cancelada na parte reexaminada (exigência fiscal improcedente na parte reexaminada). Reexame necessário e \
             recurso voluntário; decisão de 1ª instância: procedente em parte. Votação: por unanimidade. Publicação no \
             DOE: 16/11/2021."
        );
    }

    #[test]
    fn o_ato_de_revisao() {
        let a = do_fixture("354/2026");
        assert_eq!(
            primeira(&a),
            "Resultado: cobrança mantida em parte (exigência fiscal procedente em parte). Ato de revisão submetido ao \
             TAT; ato de revisão: procedente em parte. Votação: por unanimidade. Publicação no DOE: 20/08/2026."
        );
    }

    #[test]
    fn o_cabecalho_em_duas_linhas() {
        let a = do_fixture("54/2022");
        // A linha quebra no meio dos advogados, que saem (D-TATMS-12).
        assert_eq!(
            a.doc.2.lines().next().unwrap(),
            "ACÓRDÃO n. 54/2022 – PROCESSO n. 11/000707/2019 (ALIM n. 1707-M/2019) – RECURSO VOLUNTÁRIO n. 907/2019 – \
             RECORRENTE: o contribuinte – Campo Grande-MS – DECISÃO DE 1ª INSTÂNCIA: Procedente em Parte."
        );
        assert!(
            a.doc
                .0
                .ementa
                .starts_with("PROCESSUAL. PEDIDO DE PARCELAMENTO"),
            "{}",
            a.doc.0.ementa
        );
        assert_eq!(
            primeira(&a),
            "Decisão: pelo não conhecimento do recurso voluntário, em razão da desistência tácita do litígio. Recurso \
             voluntário; decisão de 1ª instância: procedente em parte. Votação: por unanimidade. Publicação no DOE: \
             05/05/2022."
        );
    }

    #[test]
    fn sem_o_rotulo_ementa_a_manchete_e_a_linha_depois_do_cabecalho() {
        let a = do_fixture("82/2021");
        assert!(
            a.doc.0.ementa.starts_with("MULTA (ICMS). INFRAÇÃO 1"),
            "{}",
            a.doc.0.ementa
        );
        assert!(
            primeira(&a).starts_with(
                "Resultado: cobrança cancelada (exigência fiscal improcedente). Recurso"
            )
        );
        let razoes = resumo(&a).split("\n\n").nth(2).unwrap();
        assert_eq!(razoes.lines().count(), 2);
        assert!(razoes.starts_with("A decretação da improcedência"));
    }

    /// Os jeitos de o cabeçalho nomear as partes e os advogados, com nomes e números fictícios.
    #[test]
    fn o_cabecalho_diz_o_papel_e_nao_o_nome() {
        const RECURSO: &str = "ACÓRDÃO n. 1/2026 – PROCESSO n. 11/000001/2025 (ALIM n. 1-E/2025 – d) – RECURSO n. 1/2025";
        for (partes, esperado) in [
            // A empresa, a inscrição, o município e os advogados, com o travessão dentro da OAB.
            (
                "RECORRENTE: Fictícia – Comércio e Serviços Ltda. ME – I.E. n. 28.000.001-0 – Três Lagoas/MS – ADVOGADOS: \
                 Fulano de Tal (OAB/SP n. 1.001 – OAB/MS n. 1.002-A) e Beltrana d’Exemplo – Bel (OAB\\MS 1.003) e outros – \
                 DECISÃO DE 1ª INSTÂNCIA: Procedente em Parte.",
                "RECORRENTE: o contribuinte – Três Lagoas/MS – DECISÃO DE 1ª INSTÂNCIA: Procedente em Parte.",
            ),
            // A pessoa, sem a inscrição, e o ato de revisão.
            (
                "Sujeito Passivo: Fulano de Tal – I.E. Não consta. – Campo Grande – MS – ATO DE REVISÃO: Procedente.",
                "Sujeito Passivo: o contribuinte – Campo Grande – MS – ATO DE REVISÃO: Procedente.",
            ),
            (
                "SUJEITO PASSIVO: Fulano de Tal – I.E. n. 28.000.001-0, Água Clara-MS.",
                "SUJEITO PASSIVO: o contribuinte – Água Clara-MS.",
            ),
            (
                "REXAME NECESSÁRIO n. 1/2025 – CONTRIBUINTE: Fulano de Tal – Água Clara-MS.",
                "REXAME NECESSÁRIO n. 1/2025 – CONTRIBUINTE: o contribuinte – Água Clara-MS.",
            ),
            // Os dois lados no mesmo campo.
            (
                "INTERESSADOS: Fazenda Pública Estadual e Fulano de Tal, Sicrana de Tal e Beltrano de Tal – Jardim-MS – \
                 ADVOGADA: Beltrana de Tal (OAB/MS 1.001) – DECISÃO DE 1ª INSTÂNCIA: Nulo.",
                "INTERESSADOS: Fazenda Pública Estadual e o contribuinte – Jardim-MS – DECISÃO DE 1ª INSTÂNCIA: Nulo.",
            ),
            // O Estado fica como está escrito, com quem fala por ele e quem julgou.
            (
                "RECORRENTE: Fazenda Pública Estadual (Auditores Fiscais e Procuradoria – Autuantes) –RECORRIDA: Fictícia \
                 S.A. – IE n. 28.000.001-0 – Campo Grande-MS – RECORRIDO: Órgão Julgador de 2ª Instância – DECISÃO DE 2ª \
                 INSTÂNCIA: Recurso Voluntário Provido.",
                "RECORRENTE: Fazenda Pública Estadual (Auditores Fiscais e Procuradoria – Autuantes) – RECORRIDA: o \
                 contribuinte – Campo Grande-MS – RECORRIDO: Órgão Julgador de 2ª Instância – DECISÃO DE 2ª INSTÂNCIA: \
                 Recurso Voluntário Provido.",
            ),
            (
                "AGRAVANTE: Fazenda Fictícia Agropecuária Ltda. – I.E. n. 28.000.001-0 – Juti-MS – AGRAVADO: Julgador de \
                 Primeira Instância.",
                "AGRAVANTE: o contribuinte – Juti-MS – AGRAVADO: Julgador de Primeira Instância.",
            ),
            (
                "PEDIDO DE ESCLARECIMENTO (Pauta n. 1/2026 – DOE n. 1/2026, p. 8/9) – REQUERENTE: Procuradoria Geral do \
                 Estado – CAMPO GRANDE-MS – REQUERIDO: Órgão Julgador de 2ª Instância.",
                "PEDIDO DE ESCLARECIMENTO (Pauta n. 1/2026 – DOE n. 1/2026, p. 8/9) – REQUERENTE: Procuradoria Geral do \
                 Estado – CAMPO GRANDE-MS – REQUERIDO: Órgão Julgador de 2ª Instância.",
            ),
            // O corresponsável que recorre.
            (
                "SUJEITO PASSIVO: Fulano de Tal – I.E. n. 28.000.001-0 – Costa Rica-MS – ADVOGADOS: Beltrano de Tal \
                 (OAB/MS n. 1.001) e outros –CORRESPONSÁVEL/RECORRENTE: Sicrano de Tal – DECISÃO DE 1ª INSTÂNCIA: Procedente.",
                "SUJEITO PASSIVO: o contribuinte – Costa Rica-MS – CORRESPONSÁVEL/RECORRENTE: o responsável solidário – \
                 DECISÃO DE 1ª INSTÂNCIA: Procedente.",
            ),
            // Quem recorre contra o contribuinte em nome próprio não é o contribuinte.
            (
                "RECORRENTE: Fulano de Tal e Beltrano de Tal – RECORRIDA: Fictícia S.A. – I.E. n. 28.000.001-0 – Jardim-MS \
                 – DECISÃO DE 2ª INSTÂNCIA: Recurso Voluntário Provido.",
                "RECORRENTE: [NOME OMITIDO] – RECORRIDA: o contribuinte – Jardim-MS – DECISÃO DE 2ª INSTÂNCIA: Recurso \
                 Voluntário Provido.",
            ),
            // A parte sem o rótulo, o rótulo sem os dois pontos e os advogados sem o rótulo.
            (
                "Fictícia Tintas Ltda. – I.E. n. 28.000.001-0 – Campo Grande-MS – ADVOGADO(A): Fulano de Tal (OAB/MS n. 1) \
                 – RECORRIDO: Órgão Julgador de 2ª Instância.",
                "o contribuinte – Campo Grande-MS – RECORRIDO: Órgão Julgador de 2ª Instância.",
            ),
            // O nome com um travessão dentro, sem o rótulo ou com um rótulo que não se conhece.
            (
                "RECORRIDA Fulano de Tal – ME – I.E. n. 28.000.001-0 – Sonora-MS – DECISÃO DE 1ª INSTÂNCIA: Nulo.",
                "o contribuinte – Sonora-MS – DECISÃO DE 1ª INSTÂNCIA: Nulo.",
            ),
            (
                "RECORRENTE Cooperativa Fictícia – IE n. 28.000.001-0 – Campo Grande-MS – Fulano de Tal (OAB/SP n. 1.001), \
                 Beltrano de Tal (OAB/MS n. 1.002) e outros – DECISÃO DE 1ª INSTÂNCIA: Nulo.",
                "RECORRENTE: o contribuinte – Campo Grande-MS – DECISÃO DE 1ª INSTÂNCIA: Nulo.",
            ),
            // Sem o município.
            (
                "RECORRENTE: Fictícia S.A. – CNPJ\n00.000.000/0001-00 – ADVOGAGOS: Fulano de Tal (OAB/MS 1.001) e\nOutros – \
                 DECISÃO DE 1ª INSTÂNCIA: Nulo.",
                "RECORRENTE: o contribuinte – DECISÃO DE 1ª INSTÂNCIA: Nulo.",
            ),
            // O que vem no campo do advogado e não é dele.
            (
                "INTERESSADOS: Fictícia Ltda.– I.E. n. 28.000.001-0 – Dourados-MS – ADVOGADO: Fulano de Tal (OAB/PR 1.001) e \
                 Fazenda Pública Estadual – DECISÃO DE 2ª INSTÂNCIA: Reexame Necessário Desprovido.",
                "INTERESSADOS: o contribuinte – Dourados-MS – e Fazenda Pública Estadual – DECISÃO DE 2ª INSTÂNCIA: Reexame \
                 Necessário Desprovido.",
            ),
            (
                "RECORRENTE: Fulano de Tal – IE n. 28.000.001-0 – Sonora-MS – ADVOGADAS: Beltrana de Tal (OAB/MS 1.001) e \
                 outras. Recursos Voluntários Desprovidos.",
                "RECORRENTE: o contribuinte – Sonora-MS – Recursos Voluntários Desprovidos.",
            ),
        ] {
            let (novo, _) = sem_partes(&format!("{RECURSO} – {partes}")).unwrap();
            assert_eq!(novo, format!("{RECURSO} – {esperado}"));
        }
        // Os nomes que saem do cabeçalho são os que se procuram no texto.
        let (_, partes) = sem_partes(&format!(
            "{RECURSO} – Fulano de Tal – I.E. n. 28.000.001-0 – Jardim-MS – RECORRIDO: Julgador de Primeira Instância."
        ))
        .unwrap();
        assert_eq!(partes, ["Fulano de Tal", "Julgador de Primeira Instância."]);
        // Sem nenhuma parte, ou com um trecho desconhecido antes do primeiro campo, que pode ser um nome.
        for partes in [
            "",
            "IMPUGNANTE: Fulano de Tal – RECORRIDO: Julgador de Primeira Instância – ",
        ] {
            let cabecalho = format!("{RECURSO} – {partes}DECISÃO DE 1ª INSTÂNCIA: Nulo.");
            assert!(sem_partes(&cabecalho).is_none(), "{cabecalho}");
        }
    }

    #[test]
    fn o_documento_nao_nomeia_a_parte_nem_o_advogado() {
        for numero in [
            "1/2026", "594/2026", "354/2026", "42/2021", "236/2021", "82/2021", "54/2022",
        ] {
            let (h, resumo, corpo) = do_fixture(numero).doc;
            // O conselheiro que a decisão cita fica.
            let doc = format!("{} {} {corpo}", h.ementa, resumo.unwrap()).replace(
                "da Conselheira Revisora, Cons. Beltrana de Tal. Vencidos em parte o Conselheiro Relator e a Cons. \
                 Sicrana de Tal.",
                "",
            );
            for fora in ["Fictíci", " de Tal", "OAB", "I.E.", "ADVOGAD"] {
                assert!(!doc.contains(fora), "{numero}: {fora}");
            }
            assert!(corpo.contains("o contribuinte – "), "{numero}");
        }
        assert!(
            do_fixture("354/2026")
                .doc
                .2
                .ends_with("Vencidos em parte o Conselheiro Relator e a Cons. Sicrana de Tal.")
        );
    }

    #[test]
    fn no_texto_sai_a_pessoa_e_ficam_a_empresa_e_o_conselheiro() {
        let mut linhas = mini(
            1,
            2026,
            "5/1/2026",
            "A venda de Fulano de Tal Exemplo pelo sócio Nestor Exemplo Lima, CPF 111.444.777-35, no veículo de placa ABC-1234.",
        );
        linhas[1] = linhas[1].replace("Empresa Fictícia Ltda.", "Fulano de Tal Exemplo");
        linhas[2] = "EMENTA: VENDA DE FULANO DE TAL EXEMPLO E NESTOR EXEMPLO LIMA AO CNPJ 11.222.333/0001-81. RECURSO VOLUNTÁRIO DESPROVIDO.".into();
        linhas[5] = "Vistos, acordam os membros do Tribunal, por maioria, pelo desprovimento do recurso voluntário \
                     interposto por Dalva Exemplo Reis e, na parte conhecida, do recurso voluntário, interposto por Via \
                     Fictícia Transportes S.A., e dos recursos voluntários, relativos a Beltrana Exemplo Luz e Sicrano \
                     Exemplo Sá, do CNPJ 11.444.777/0001-61, nos termos do voto do Cons. Hugo Exemplo Serpa. Vencida a Cons. Cecília Exemplo Vaz."
            .into();
        let (es, _) = entradas(&linhas);
        let (h, resumo, corpo) = acordao(&es[0], URL).unwrap().doc;
        assert_eq!(
            h.ementa,
            "VENDA DE [NOME OMITIDO] E [NOME OMITIDO] AO CNPJ [CNPJ 1]. RECURSO VOLUNTÁRIO DESPROVIDO."
        );
        let razao = "A venda de [NOME OMITIDO] pelo sócio [NOME OMITIDO], CPF [CPF 1], no veículo de placa [PLACA OMITIDA].";
        let decisao = "pelo desprovimento do recurso voluntário interposto por [NOME OMITIDO] e, na parte conhecida, do \
                       recurso voluntário, interposto por Via Fictícia Transportes S.A., e dos recursos voluntários, \
                       relativos a [NOME OMITIDO] e [NOME OMITIDO], do CNPJ [CNPJ 2], nos termos do voto do Cons. Hugo Exemplo Serpa. \
                       Vencida a Cons. Cecília Exemplo Vaz.";
        let resumo = resumo.unwrap();
        assert!(
            resumo.starts_with(&format!("Decisão: {decisao} Recurso voluntário;")),
            "{resumo}"
        );
        assert!(
            resumo.ends_with(&format!("\n\n{}\n\n{razao}", h.ementa)),
            "{resumo}"
        );
        assert_eq!(
            corpo.lines().skip(1).collect::<Vec<_>>(),
            [
                format!("EMENTA: {}", h.ementa),
                razao.to_string(),
                "ACÓRDÃO".to_string(),
                format!("Vistos, acordam os membros do Tribunal, por maioria, {decisao}"),
            ]
        );
    }

    #[test]
    fn o_escopo_do_resultado_nao_acaba_no_ponto_do_cpf() {
        let mut linhas = mini(1, 2026, "5/1/2026", "A venda.");
        linhas[2] = "EMENTA: MULTA DO CPF 111.444.777-35. EXIGÊNCIA FISCAL PROCEDENTE EM RELAÇÃO AO CPF 529.982.247-25. \
                     RECURSO DESPROVIDO."
            .into();
        let (es, _) = entradas(&linhas);
        let (h, resumo, _) = acordao(&es[0], URL).unwrap().doc;
        assert_eq!(
            h.ementa,
            "MULTA DO CPF [CPF 1]. EXIGÊNCIA FISCAL PROCEDENTE EM RELAÇÃO AO CPF [CPF 2]. RECURSO DESPROVIDO."
        );
        // A marca não vai para as minúsculas, e entra na conta com as outras.
        let resumo = resumo.unwrap();
        assert!(
            resumo.starts_with(
                "Resultado: cobrança mantida em relação ao cpf [CPF 2] (exigência fiscal procedente em relação ao cpf [CPF 2])."
            ),
            "{resumo}"
        );
    }

    /// Um acórdão mínimo, com as linhas como o conversor as entrega.
    fn mini(numero: u32, ano: u32, publicado: &str, razao: &str) -> Vec<String> {
        [
            format!("PUBLICADO NO DOE n. 1, de {publicado}, p. 1."),
            format!(
                "ACÓRDÃO n. {numero}/{ano} – PROCESSO n. 11/000001/2025 – RECURSO VOLUNTÁRIO n. 1/2025 – RECORRENTE: \
                 Empresa Fictícia Ltda. – DECISÃO DE 1ª INSTÂNCIA: Procedente."
            ),
            "EMENTA: ICMS. EXIGÊNCIA FISCAL PROCEDENTE. RECURSO VOLUNTÁRIO DESPROVIDO.".into(),
            razao.into(),
            "ACÓRDÃO".into(),
            "Vistos, relatados e discutidos os autos do Recurso Voluntário n. 1/2025, acordam os membros do Tribunal, \
             por unanimidade, pelo conhecimento e desprovimento do recurso voluntário."
                .into(),
            "Campo Grande-MS, 1 de dezembro de 2025.".into(),
            "Cons. Fulano de Tal – Presidente".into(),
        ]
        .into()
    }

    fn pagina_de(ano: u32, acordaos: &[Vec<String>]) -> Pagina {
        Pagina {
            ano,
            url: format!("{PESQUISA}?post_id={ano}"),
            linhas: acordaos.concat(),
        }
    }

    fn titulos(l: &Leitura) -> Vec<&str> {
        l.docs.iter().map(|d| d.0.titulo.as_str()).collect()
    }

    #[test]
    fn a_decisao_que_continua_na_linha_seguinte() {
        let mut linhas = mini(1, 2026, "5/1/2026", "Razão.");
        linhas[5] =
            "Vistos, relatados e discutidos os autos, acordam os membros do Tribunal,".into();
        linhas.insert(
            6,
            "por maioria, pelo provimento do recurso voluntário.".into(),
        );
        let (es, _) = entradas(&linhas);
        let a = acordao(&es[0], URL).unwrap();
        assert!(a.doc.2.ends_with(
            "acordam os membros do Tribunal,\npor maioria, pelo provimento do recurso voluntário."
        ));
        assert!(primeira(&a).contains("Votação: por maioria."));
    }

    #[test]
    fn as_copias_iguais_viram_uma_e_entre_versoes_vale_a_publicacao_mais_recente() {
        let a2026 = pagina_de(
            2026,
            &[
                mini(1, 2026, "5/1/2026", "Razão."),
                mini(2, 2026, "5/1/2026", "Razão."),
                mini(2, 2026, "5/1/2026", "Razão."),
                mini(3, 2026, "5/1/2026", "Razão."),
            ],
        );
        // O 1/2026 republicado na página de outro ano, com o texto corrigido.
        let a2025 = pagina_de(
            2025,
            &[
                mini(1, 2025, "5/1/2025", "Razão."),
                mini(1, 2026, "1º/3/2026", "Razão corrigida."),
            ],
        );
        for paginas in [[&a2026, &a2025], [&a2025, &a2026]] {
            let paginas: Vec<Pagina> = paginas
                .iter()
                .map(|p| Pagina {
                    ano: p.ano,
                    url: p.url.clone(),
                    linhas: p.linhas.clone(),
                })
                .collect();
            let (l, problemas) = ler(&paginas, SUMULAS_TXT);
            assert!(problemas.is_empty(), "{problemas:?}");
            assert_eq!(l.copias, 1);
            assert_eq!(l.sumulas, 5);
            assert_eq!(
                titulos(&l)[..4],
                [
                    "Acórdão TAT/MS nº 1/2025",
                    "Acórdão TAT/MS nº 1/2026",
                    "Acórdão TAT/MS nº 2/2026",
                    "Acórdão TAT/MS nº 3/2026"
                ]
            );
            assert!(l.docs[1].1.as_deref().unwrap().contains("Razão corrigida."));
            assert_eq!(
                l.avisos,
                [
                    "Acórdão TAT/MS nº 1/2026: duas versões diferentes; fica a publicada em 01/03/2026"
                ]
            );
        }
    }

    #[test]
    fn duas_versoes_com_a_mesma_data_param_a_rodada() {
        let p = pagina_de(
            2026,
            &[
                mini(1, 2026, "5/1/2026", "Razão."),
                mini(1, 2026, "5/1/2026", "Outra razão."),
            ],
        );
        let (_, problemas) = ler(&[p], SUMULAS_TXT);
        assert_eq!(problemas.len(), 1);
        assert!(
            problemas[0].contains("mesma data de publicação"),
            "{problemas:?}"
        );
    }

    #[test]
    fn a_pagina_com_numeros_de_menos_para_a_rodada() {
        let com = |numeros: &[u32]| {
            let acordaos: Vec<Vec<String>> = numeros
                .iter()
                .map(|&n| mini(n, 2025, "5/1/2025", "Razão."))
                .collect();
            ler(&[pagina_de(2025, &acordaos)], SUMULAS_TXT).1
        };
        assert!(com(&[1, 2, 8]).is_empty());
        let problemas = com(&[1, 2, 9]);
        assert_eq!(problemas.len(), 1);
        assert!(problemas[0].contains("faltam 6"), "{problemas:?}");
    }

    #[test]
    fn so_a_pagina_do_ano_mais_novo_pode_vir_vazia() {
        let um = |ano| pagina_de(ano, &[mini(1, ano, "5/1/2025", "Razão.")]);
        let (_, problemas) = ler(&[pagina_de(2025, &[]), um(2026)], SUMULAS_TXT);
        assert_eq!(problemas.len(), 1);
        assert!(
            problemas[0].contains("não tem nenhum acórdão"),
            "{problemas:?}"
        );
        assert!(
            ler(&[um(2025), pagina_de(2026, &[])], SUMULAS_TXT)
                .1
                .is_empty()
        );
    }

    #[test]
    fn a_linha_solta_o_acordao_sem_decisao_sem_parte_e_o_tipo_desconhecido_param_a_rodada() {
        let mut solta = mini(1, 2026, "5/1/2026", "Razão.");
        solta.insert(0, "Texto de apresentação da página.".into());
        let mut sem_decisao = mini(2, 2026, "5/1/2026", "Razão.");
        sem_decisao.retain(|l| !l.starts_with("Vistos"));
        let mut sem_tipo = mini(3, 2026, "5/1/2026", "Razão.");
        sem_tipo[1] = sem_tipo[1].replace("RECURSO VOLUNTÁRIO", "CONSULTA");
        let mut sem_parte = mini(4, 2026, "5/1/2026", "Razão.");
        sem_parte[1] = sem_parte[1].replace("RECORRENTE:", "");
        let (l, problemas) = ler(
            &[pagina_de(2026, &[solta, sem_decisao, sem_tipo, sem_parte])],
            SUMULAS_TXT,
        );
        assert_eq!(problemas.len(), 4, "{problemas:?}");
        assert!(problemas[0].contains("1 linha(s) fora de um acórdão"));
        assert!(problemas[1].contains("sem a decisão"));
        assert!(problemas[2].contains("tipo de recurso não reconhecido"));
        assert!(problemas[3].contains("as partes do cabeçalho não foram reconhecidas"));
        assert_eq!(titulos(&l)[0], "Acórdão TAT/MS nº 1/2026");
        // A linha de publicação sem acórdão depois dela também sobra.
        let mut sem_acordao = mini(1, 2026, "5/1/2026", "Razão.");
        sem_acordao.push("PUBLICADO NO DOE n. 9, de 9/1/2026, p. 1.".into());
        let problemas = ler(&[pagina_de(2026, &[sem_acordao])], SUMULAS_TXT).1;
        assert!(
            problemas.len() == 1 && problemas[0].contains("1 linha(s) fora de um acórdão"),
            "{problemas:?}"
        );
    }

    #[test]
    fn o_acordao_de_antes_de_2020_fica_de_fora() {
        let p = pagina_de(
            2020,
            &[
                mini(1, 2020, "5/1/2020", "Razão."),
                mini(5, 2019, "5/1/2020", "Razão."),
            ],
        );
        let (l, problemas) = ler(&[p], SUMULAS_TXT);
        assert!(problemas.is_empty(), "{problemas:?}");
        assert_eq!(l.antigos, 1);
        assert_eq!(titulos(&l)[0], "Acórdão TAT/MS nº 1/2020");
        assert_eq!(l.docs.len(), 1 + l.sumulas);
    }

    #[test]
    fn o_tipo_do_recurso() {
        let cab = |tipo: &str| {
            format!(
                "ACÓRDÃO n. 1/2026 – PROCESSO n. 11/1/2025 – {tipo} – RECORRENTE: Empresa Fictícia Ltda."
            )
        };
        let decisao = " – DECISÃO DE 2ª INSTÂNCIA: Recurso Voluntário Desprovido.";
        for (t, esperado) in [
            ("RECURSO VOLUNTÁRIO n. 1/2025", Some("Recurso voluntário")),
            ("REEXAME NECESSÁRIO n. 1/2025", Some("Reexame necessário")),
            ("REXAME NECESSÁRIO n. 1/2025", Some("Reexame necessário")),
            (
                "REEXAME NECESSÁRIO e RECURSO VOLUNTÁRIO n. 1/2025",
                Some("Reexame necessário e recurso voluntário"),
            ),
            (
                "RECURSO: Pedido de Esclarecimento (Acórdão n. 9/2024)",
                Some("Pedido de esclarecimento"),
            ),
            ("RECURSO ESPECIAL n. 1/2025", Some("Recurso especial")),
            (
                "RECURSO: Especial n. 1/2025 (Acórdão n. 9/2024)",
                Some("Recurso especial"),
            ),
            (
                "RECURSOS ESPECIAIS n. 1/2025 e n. 2/2025",
                Some("Recurso especial"),
            ),
            (
                "ATO SUBMETIDO AO TAT: Termo de Revisão 1/2025",
                Some("Ato de revisão submetido ao TAT"),
            ),
            ("RECURSO: AGRAVO n. 1/2025", Some("Agravo")),
            // O "Recurso Voluntário" do campo da decisão não conta.
            ("CONSULTA n. 1/2025", None),
        ] {
            assert_eq!(tipo(&(cab(t) + decisao)), esperado, "{t}");
        }
    }

    #[test]
    fn o_resultado_sobre_a_cobranca() {
        for (manchete, esperado) in [
            (
                "ICMS. EXIGÊNCIA FISCAL PROCEDENTE. RECURSO VOLUNTÁRIO DESPROVIDO.",
                Some("cobrança mantida (exigência fiscal procedente)"),
            ),
            (
                "ICMS. EXIGÊNCIA FISCAL IMPROCEDENTE. REEXAME NECESSÁRIO DESPROVIDO.",
                Some("cobrança cancelada (exigência fiscal improcedente)"),
            ),
            (
                "ICMS. EXIGÊNCIA FISCAL PARCIALMENTE PROCEDENTE.",
                Some("cobrança mantida em parte (exigência fiscal parcialmente procedente)"),
            ),
            (
                "ICMS. EXIGÊNCIA FISCAL PARCIALMENTE IMPROCEDENTE.",
                Some("cobrança mantida em parte (exigência fiscal parcialmente improcedente)"),
            ),
            (
                "ICMS. EXIGÊNCIA FISCAL PROCEDENTE EM PARTE.",
                Some("cobrança mantida em parte (exigência fiscal procedente em parte)"),
            ),
            (
                "ICMS. EXIGÊNCIA FISCAL INTEGRALMENTE PROCEDENTE.",
                Some("cobrança mantida (exigência fiscal integralmente procedente)"),
            ),
            (
                "ICMS. EXIGÊNCIA FISCAL INTEGRALMENTE IMPROCEDENTE.",
                Some("cobrança cancelada (exigência fiscal integralmente improcedente)"),
            ),
            (
                "ICMS. EXIGÊNCIA FISCAL PROCEDENTE NA PARTE RECORRIDA. MULTA. EXIGÊNCIA FISCAL PROCEDENTE NA PARTE RECORRIDA.",
                Some(
                    "cobrança mantida na parte recorrida (exigência fiscal procedente na parte recorrida)",
                ),
            ),
            // O "provido" fala do recurso, não da cobrança.
            ("ICMS. RECURSO VOLUNTÁRIO PROVIDO.", None),
            (
                "EXIGÊNCIA FISCAL – LEGITIMIDADE. RECURSO VOLUNTÁRIO DESPROVIDO.",
                None,
            ),
        ] {
            assert_eq!(resultado(manchete).as_deref(), esperado, "{manchete}");
        }
    }

    #[test]
    fn a_votacao_e_a_clausula_da_decisao() {
        assert_eq!(
            votacao("acordam…, à unanimidade de votos, pelo conhecimento…"),
            "por unanimidade"
        );
        assert_eq!(
            votacao("acordam…, por maioria, pelo provimento… e, por unanimidade, …"),
            "por maioria e por unanimidade"
        );
        assert_eq!(
            votacao("acordam…, por unanimidade, pela preliminar e, por unanimidade, no mérito…"),
            "por unanimidade"
        );
        assert_eq!(
            votacao("acordam…, pelo voto de desempate do presidente, …"),
            ""
        );
        assert_eq!(
            clausula(
                "Vistos…, acordam os membros…, conforme o parecer, à unanimidade de votos, pelo desprovimento do recurso."
            ),
            "pelo desprovimento do recurso."
        );
        assert_eq!(
            clausula(
                "Vistos…, acordam os membros do Tribunal, pela conversão do julgamento em diligência."
            ),
            "acordam os membros do Tribunal, pela conversão do julgamento em diligência."
        );
    }

    #[test]
    fn a_publicacao_no_doe() {
        let (texto, ultima) = publicacao(&[
            "REPUBLICADO NO DOE n. 2, de 4/2/2026, p. 26.",
            "PUBLICADO NO DOE n. 1, de 1º/2/2026, p. 12.",
        ]);
        assert_eq!(
            texto.as_deref(),
            Some("01/02/2026 (republicação: 04/02/2026)")
        );
        assert_eq!(ultima, Some((2026, 2, 4)));
        let (texto, ultima) = publicacao(&[
            "PUBLICADO NO D.O.E. 10.102 EM 28/2/2020, PÁG. 8/9.",
            "RETIFICADO NO DOE n. 3, de 2/3/2020, p. 1.",
        ]);
        assert_eq!(
            texto.as_deref(),
            Some("28/02/2020 (retificação: 02/03/2020)")
        );
        assert_eq!(ultima, Some((2020, 3, 2)));
        assert_eq!(publicacao(&[]), (None, None));
    }

    #[test]
    fn o_fragmento_do_link() {
        assert_eq!(
            fragmento("ACÓRDÃO n. 001/2026"),
            "AC%C3%93RD%C3%83O%20n.%20001%2F2026"
        );
        assert_eq!(fragmento("a-b,c&d"), "a%2Db%2Cc%26d");
    }

    #[test]
    fn as_sumulas_vigentes() {
        let docs = ler_sumulas(SUMULAS_TXT).unwrap();
        let titulos: Vec<&str> = docs.iter().map(|d| d.0.titulo.as_str()).collect();
        assert_eq!(
            titulos,
            [
                "Súmula TAT/MS nº 1",
                "Súmula TAT/MS nº 2",
                "Súmula TAT/MS nº 3",
                "Súmula TAT/MS nº 4",
                "Súmula TAT/MS nº 7"
            ]
        );
        let (h, resumo, corpo) = &docs[4];
        assert_eq!(
            h.ementa,
            "O Tribunal Administrativo Tributário (TAT) não tem competência para apreciação de inconstitucionalidade ou \
             de ilegalidade de normas em hipóteses não contempladas pelo art. 102 da Lei n. 2.315/2001."
        );
        assert_eq!(h.link, SUMULAS);
        assert!(resumo.as_deref().unwrap().ends_with(&h.ementa));
        assert!(corpo.starts_with("7. O Tribunal Administrativo Tributário (TAT)"));
        assert!(corpo.contains("\nReferência:\nAcórdãos n. 14/2007"));
        assert!(!corpo.contains("REVOGADA"));
        let com_cpf = SUMULAS_TXT.replace("não tem competência", "não tem, no CPF 529.982.247-25,");
        let (h, resumo, corpo) = &ler_sumulas(&com_cpf).unwrap()[4];
        for campo in [&h.ementa, resumo.as_ref().unwrap(), corpo] {
            assert!(campo.contains("no CPF [CPF 1],"), "{campo}");
        }
        assert!(ler_sumulas("nada").is_err());
        assert!(ler_sumulas(&SUMULAS_TXT.replace("Referência:", "Fonte:")).is_err());
    }

    #[test]
    fn so_o_numero_seguinte_abre_uma_sumula() {
        let texto = "Art. 1º Ficam publicadas as Súmulas:\n1. Enunciado um.\nReferência:\n5. lei antiga.\n\
                     2. Enunciado dois.\nReferência: Acórdão n. 1/2020.\nArt. 2º Esta Resolução entra em vigor.";
        let docs = ler_sumulas(texto).unwrap();
        assert_eq!(docs.len(), 2);
        assert_eq!(docs[0].2, "1. Enunciado um.\nReferência:\n5. lei antiga.");
    }
}
