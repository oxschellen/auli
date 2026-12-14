//! consultas — as Consultas de Contribuinte respondidas pela SUTRI (Superintendência de Tributação) da SEF-MG.
//! Estudo e decisões D-MGCON-1..8: `docs/ESTUDO-MG-Consultas-Acordaos.md` (§4).
//!
//! FONTE (D-MGCON-1, D-MGCON-2) — o índice do LegisFácil (`find-all`, fonte "Consulta de Contribuinte", termo
//! "consulta"), um POST por ano, de 2020 até o 1º ano sem nenhuma consulta. O documento vem do `www` pela URL do
//! índice: o HTML exportado do Word (Windows-1252) até 2023, o PDF depois.
//!
//! IDENTIDADE (D-MGCON-3, D-MGCON-4) — (número, ano): o número do nome do arquivo (`cc<NNN>`), o ano do campo `year`.
//! Dois arquivos do mesmo número viram um documento ([`agrupar`]): a reformulação, se houver, porque a original
//! deixou de valer; senão o HTML; entre dois PDFs, o de URL mais curta. Os outros são baixados para conferir que
//! trazem a mesma consulta. Se não trazem e só um dos textos se diz reformulado ("Reformulada para…" sob o título,
//! ou "(*) Consulta reformulada…"), é a reformulação sem o nome no arquivo, e ela entra, com o seu link — na 1ª
//! rodada, 049/2022, 064/2023 e 032/2024. Senão, é falha.
//!
//! DOCUMENTO (D-MGCON-5, D-MGCON-6, D-MGCON-7) — título `Consulta de Contribuinte nº NNN/AAAA`, sem o consulente;
//! `ementa` = o parágrafo entre o cabeçalho e o "EXPOSIÇÃO:"; `## corpo` = do "CONSULTA DE CONTRIBUINTE Nº" até a
//! linha da data, sem as assinaturas nem o cabeçalho e o rodapé de página do PDF. O que vem depois das assinaturas
//! — a lista "DISPOSITIVOS INTERPRETADOS" e a nota "(*) Consulta reformulada…" — fica no fim do corpo. `link` = a URL
//! do índice. O `## resumo` é a sinopse do `auli-collections mg sinopse`.
//!
//! INCREMENTAL — o índice vai sempre à rede (a lição do SC, PR #248); a consulta que já tem `.md` nem baixa o
//! arquivo. O texto extraído fica em `cache/consultas/texto/`, por arquivo: a rodada que caiu retoma sem baixar de
//! novo. O `--usecache` lê o índice e os textos do cache, sem rede.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::LazyLock;

use anyhow::{Context, Result, bail};
use regex::Regex;
use serde::Deserialize;

use auli_contract::mddoc;
use auli_scraper_kit::docs::{self, DocParaEmitir};
use auli_scraper_kit::html::{Opcoes, html_para_texto};
use auli_scraper_kit::{cache, clean, pdf};

use crate::rede::{self, Rede};

const FIND_ALL: &str = "https://legisfacil.fazenda.mg.gov.br/api/legisfacil/find-all";
const FONTE: &str = "Consulta de Contribuinte";
const DOCS_DIR: &str = "../data/mg/docs/consultas";
/// Registros por ano na rodada anterior: o índice não encolhe.
const ESTADO: &str = "consultas-indice.json";
/// D-MGCON-2.
const ANO_MINIMO: u32 = 2020;
/// O teto da API.
const POR_PAGINA: u32 = 500;
/// Guarda contra índice capado: 1.195 consultas em 13/12/2026.
const MIN_CONSULTAS: usize = 1100;
const MAX_FALHAS_SEGUIDAS: usize = 5;
const PREFIXO_TITULO: &str = "Consulta de Contribuinte nº ";
const BASE: &str = "https://www.fazenda.mg.gov.br/";

/// Uma linha do índice.
#[derive(Debug, Clone, PartialEq)]
struct Registro {
    numero: u32,
    ano: u32,
    url: String,
}

impl Registro {
    fn arquivo(&self) -> &str {
        arquivo(&self.url)
    }
    fn reformulacao(&self) -> bool {
        self.arquivo().to_lowercase().contains("reformula")
    }
    fn pdf(&self) -> bool {
        e_pdf(&self.url)
    }
}

/// Uma consulta: o arquivo que entra e os outros do mesmo número, que a rodada confere (D-MGCON-3).
#[derive(Debug, PartialEq)]
struct Consulta {
    numero: u32,
    ano: u32,
    url: String,
    conferir: Vec<String>,
}

impl Consulta {
    fn titulo(&self) -> String {
        format!("{PREFIXO_TITULO}{:03}/{}", self.numero, self.ano)
    }
}

/// O que sai do texto de um arquivo.
#[derive(Debug, PartialEq)]
struct Lida {
    ementa: String,
    corpo: String,
    /// Da "EXPOSIÇÃO:" até antes da data, só letras e algarismos: o que dois arquivos da mesma consulta têm de ter
    /// igual, fora o cabeçalho (o PDF traz regime e CNAE, o HTML não) e a forma da linha da data.
    conferencia: String,
    /// O texto se diz reformulado ("Reformulada para…" sob o título, ou a nota "(*) Consulta reformulada…").
    reformulada: bool,
}

#[derive(Deserialize)]
struct Pagina {
    #[serde(rename = "totalPages")]
    total_paginas: u32,
    #[serde(rename = "totalItems")]
    total_itens: usize,
    documents: Vec<DocIndice>,
}

#[derive(Deserialize)]
struct DocIndice {
    url: String,
    /// Número e booleano no índice de 13/12/2026; outro tipo é erro de leitura da página.
    year: u32,
    #[serde(default)]
    category: String,
    restrict: bool,
}

#[derive(Default)]
struct Relatorio {
    pulados: usize,
    fora: Vec<(String, String)>,
    falhas: Vec<(String, String)>,
    nao_tentadas: usize,
}

pub fn run(data_dir: &str, use_cache: bool) -> Result<()> {
    let rede = (!use_cache).then(Rede::new);

    // 1) O índice, ano a ano, e as guardas antes de qualquer download.
    let (por_ano, restritos) = indice(rede.as_ref(), data_dir)?;
    conferir_estado(data_dir, &por_ano)?;
    let total: usize = por_ano.values().map(Vec::len).sum();
    let consultas = agrupar(por_ano.values().flatten().cloned().collect())?;
    println!(
        "📇 LegisFácil: {total} registros de {ANO_MINIMO}+ ({restritos} restritos, fora), {} consultas.",
        consultas.len()
    );
    if consultas.len() < MIN_CONSULTAS {
        bail!(
            "o índice trouxe {} consultas (< {MIN_CONSULTAS}): capado?",
            consultas.len()
        );
    }
    if rede.is_some() {
        gravar_estado(data_dir, &por_ano)?;
    }

    // 2) Os documentos das consultas sem `.md`.
    let dir = Path::new(DOCS_DIR);
    std::fs::create_dir_all(dir).with_context(|| format!("criar {DOCS_DIR}"))?;
    let textos = Path::new(data_dir).join("cache/consultas/texto");
    std::fs::create_dir_all(&textos).with_context(|| format!("criar {}", textos.display()))?;
    let mut r = Relatorio::default();
    let pendentes: Vec<&Consulta> = consultas
        .iter()
        .filter(|c| {
            let existe = dir
                .join(format!("{}.md", mddoc::slug(&c.titulo())))
                .exists();
            r.pulados += usize::from(existe);
            !existe
        })
        .collect();
    let mut lote: Vec<(String, String, Lida)> = Vec::new();
    let mut seguidas = 0;
    let total = pendentes.len();
    for (i, c) in pendentes.into_iter().enumerate() {
        match documento(rede.as_ref(), &textos, c) {
            Ok(Ok((lida, url))) => {
                seguidas = 0;
                lote.push((c.titulo(), url, lida));
            }
            Ok(Err(motivo)) => {
                seguidas = 0;
                r.fora.push((c.titulo(), motivo));
            }
            Err(e) => {
                r.falhas.push((c.titulo(), format!("{e:#}")));
                seguidas += 1;
                if seguidas == MAX_FALHAS_SEGUIDAS {
                    r.nao_tentadas = total - i - 1;
                    eprintln!(
                        "⚠️  {MAX_FALHAS_SEGUIDAS} consultas falharam em sequência: a rodada para aqui, e {} ficam \
                         sem tentar.",
                        r.nao_tentadas
                    );
                    break;
                }
            }
        }
        if (i + 1) % 50 == 0 {
            println!("  … {}/{total}", i + 1);
        }
    }

    // 3) Os `.md` novos, pendentes de sinopse.
    let para_emitir: Vec<DocParaEmitir<'_>> = lote
        .iter()
        .map(|(titulo, url, lida)| DocParaEmitir {
            numero: titulo,
            assunto: &lida.ementa,
            link: url,
            corpo: &lida.corpo,
        })
        .collect();
    let (criados, pulados) = docs::emitir_consultas(dir, &para_emitir)?;
    r.pulados += pulados;
    for (titulo, motivo) in &r.fora {
        eprintln!("  ⤫ {titulo}: {motivo}");
    }
    for (titulo, e) in &r.falhas {
        eprintln!("  ❌ {titulo}: {e}");
    }
    docs::relatar(dir, criados, r.pulados);
    if !r.fora.is_empty() {
        println!(
            "  {} consulta(s) fora: o documento não tem as marcas (lista acima). A próxima rodada tenta de novo.",
            r.fora.len()
        );
    }
    if !r.falhas.is_empty() {
        bail!(
            "{} consulta(s) falharam e {} ficaram sem tentar; a próxima rodada tenta só elas",
            r.falhas.len(),
            r.nao_tentadas
        );
    }
    Ok(())
}

/// Os registros do índice por ano, de [`ANO_MINIMO`] até o ano antes do 1º sem nenhum, e quantos restritos ficaram
/// fora. Ao vivo, cada página vai para o cache; com `--usecache`, sai dele.
fn indice(rede: Option<&Rede>, data_dir: &str) -> Result<(BTreeMap<u32, Vec<Registro>>, usize)> {
    let mut por_ano = BTreeMap::new();
    let mut restritos = 0;
    for ano in ANO_MINIMO..ANO_MINIMO + 100 {
        let mut docs = Vec::new();
        let mut pagina = 1;
        let total = loop {
            let chave = format!("{FIND_ALL}?ano={ano}&pagina={pagina}");
            let json = match rede {
                Some(rede) => {
                    let corpo = serde_json::json!({
                        "page": pagina, "size": POR_PAGINA, "txtSearch": "consulta",
                        "fontes": [FONTE], "anoInicio": ano, "anoFim": ano,
                    });
                    let json = rede.post_json(FIND_ALL, &corpo)?;
                    cache::write(data_dir, "consultas", &chave, &json);
                    json
                }
                None => cache::read(data_dir, "consultas", &chave).with_context(|| {
                    format!("cache miss para {chave} (modo --usecache, sem rede)")
                })?,
            };
            let p: Pagina = serde_json::from_str(&json).with_context(|| {
                format!("o índice de {ano} (página {pagina}) não é o JSON esperado")
            })?;
            docs.extend(p.documents);
            // A paginação começa em 1: a página 0 repete a 1.
            if pagina >= p.total_paginas {
                break p.total_itens;
            }
            pagina += 1;
        };
        if docs.len() != total {
            bail!(
                "o índice de {ano} anunciou {total} registros e trouxe {}",
                docs.len()
            );
        }
        if total == 0 {
            if ano == ANO_MINIMO {
                bail!("o LegisFácil não devolveu nenhuma consulta de {ANO_MINIMO}");
            }
            return Ok((por_ano, restritos));
        }
        let (registros, r) = registros(&docs, ano)?;
        restritos += r;
        por_ano.insert(ano, registros);
    }
    bail!("o índice não acabou em 100 anos")
}

static NUMERO_ARQUIVO: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)^cc(\d{1,3})(?:\D|$)").unwrap());

/// Os registros de um ano. Erro se um registro é de outra fonte ou de outro ano, ou se o número não sai do nome do
/// arquivo. O restrito fica fora e é contado.
fn registros(docs: &[DocIndice], ano: u32) -> Result<(Vec<Registro>, usize)> {
    let mut out = Vec::new();
    let mut restritos = 0;
    for d in docs {
        if d.category != FONTE {
            bail!("{}: categoria {:?}, não {FONTE:?}", d.url, d.category);
        }
        if d.year != ano {
            bail!("{}: ano {} no índice de {ano}", d.url, d.year);
        }
        if d.restrict {
            restritos += 1;
            continue;
        }
        let url = d.url.trim().to_string();
        let Some(c) = NUMERO_ARQUIVO.captures(arquivo(&url)) else {
            bail!("o número da consulta não sai do nome do arquivo: {url}");
        };
        out.push(Registro {
            numero: c[1].parse()?,
            ano,
            url,
        });
    }
    Ok((out, restritos))
}

/// O índice não encolhe: um ano da rodada anterior que sumiu ou veio com menos registros para a rodada.
fn conferir_estado(data_dir: &str, por_ano: &BTreeMap<u32, Vec<Registro>>) -> Result<()> {
    let caminho = Path::new(data_dir).join(ESTADO);
    let Ok(texto) = std::fs::read_to_string(&caminho) else {
        return Ok(());
    };
    let antes: BTreeMap<u32, usize> =
        serde_json::from_str(&texto).with_context(|| format!("{} ilegível", caminho.display()))?;
    let menores: Vec<String> = antes
        .iter()
        .filter_map(|(ano, &n)| {
            let agora = por_ano.get(ano).map_or(0, Vec::len);
            (agora < n).then(|| format!("{ano}: {n} → {agora}"))
        })
        .collect();
    if !menores.is_empty() {
        bail!(
            "o índice encolheu desde a rodada anterior ({}); confira o LegisFácil antes de rodar de novo",
            menores.join(", ")
        );
    }
    Ok(())
}

fn gravar_estado(data_dir: &str, por_ano: &BTreeMap<u32, Vec<Registro>>) -> Result<()> {
    let contagem: BTreeMap<u32, usize> = por_ano.iter().map(|(a, v)| (*a, v.len())).collect();
    let caminho = Path::new(data_dir).join(ESTADO);
    auli_contract::arquivo::escrever_atomico(
        &caminho,
        &format!("{}\n", serde_json::to_string_pretty(&contagem)?),
    )
    .with_context(|| format!("gravar {}", caminho.display()))
}

/// Um documento por (número, ano), na ordem do ano e do número (D-MGCON-3, D-MGCON-4).
fn agrupar(registros: Vec<Registro>) -> Result<Vec<Consulta>> {
    let mut grupos: BTreeMap<(u32, u32), Vec<Registro>> = BTreeMap::new();
    for r in registros {
        grupos.entry((r.ano, r.numero)).or_default().push(r);
    }
    let mut out = Vec::new();
    for ((ano, numero), mut g) in grupos {
        g.dedup_by(|a, b| a.url == b.url);
        let reformulacoes: Vec<&Registro> = g.iter().filter(|r| r.reformulacao()).collect();
        let (url, conferir) = match reformulacoes.as_slice() {
            [r] => (r.url.clone(), Vec::new()),
            [] => {
                g.sort_by_key(|r| (r.pdf(), r.url.len(), r.url.clone()));
                let mut urls = g.into_iter().map(|r| r.url);
                let url = urls.next().unwrap_or_default();
                (url, urls.collect())
            }
            _ => bail!("a consulta {numero:03}/{ano} tem mais de uma reformulação no índice"),
        };
        out.push(Consulta {
            numero,
            ano,
            url,
            conferir,
        });
    }
    Ok(out)
}

/// A consulta lida e conferida, com a URL do arquivo que entra. `Ok(Err(motivo))`: o documento não tem as marcas e
/// fica fora, listado, sem derrubar a rodada; `Err`: falha (rede, PDF ilegível, arquivos do mesmo número com textos
/// diferentes), que deixa o código de saída ≠ 0. Textos diferentes em que só um se diz reformulado não são falha: é a
/// reformulação sem o nome no arquivo, e ela substitui a original (D-MGCON-4).
fn documento(
    rede: Option<&Rede>,
    textos: &Path,
    c: &Consulta,
) -> Result<Result<(Lida, String), String>> {
    let mut lida = match ler(
        &texto(rede, textos, &c.url)?,
        e_pdf(&c.url),
        c.numero,
        c.ano,
    ) {
        Ok(l) => l,
        Err(motivo) => return Ok(Err(motivo)),
    };
    let mut url = c.url.clone();
    for outra in &c.conferir {
        let a_outra = ler(&texto(rede, textos, outra)?, e_pdf(outra), c.numero, c.ano)
            .map_err(|m| anyhow::anyhow!("{outra}: {m}"))?;
        if a_outra.ementa == lida.ementa && a_outra.conferencia == lida.conferencia {
            continue;
        }
        match (lida.reformulada, a_outra.reformulada) {
            (true, false) => {}
            (false, true) => {
                lida = a_outra;
                url = outra.clone();
            }
            _ => bail!("dois arquivos do mesmo número com textos diferentes: {url} e {outra}"),
        }
    }
    Ok(Ok((lida, url)))
}

/// O texto de um arquivo: do cache, ou baixado e guardado nele. O do PDF é o do `pdftotext -layout`; o do HTML, a
/// área de conteúdo da página já convertida.
fn texto(rede: Option<&Rede>, textos: &Path, url: &str) -> Result<String> {
    let cache: PathBuf = textos.join(format!("{}.txt", mddoc::slug(arquivo(url))));
    if let Ok(t) = std::fs::read_to_string(&cache) {
        return Ok(t);
    }
    let Some(rede) = rede else {
        bail!("{url}: sem o texto no cache (--usecache)");
    };
    let bytes = rede.get(url)?;
    let t = if e_pdf(url) {
        pdf::extrair(&bytes)?.texto
    } else {
        texto_html(&rede::cp1252(&bytes))
    };
    std::fs::write(&cache, &t).with_context(|| format!("gravar {}", cache.display()))?;
    Ok(t)
}

/// A área de conteúdo da página do OpenCms (do `id="conteudo"` ao rodapé do site) em texto, uma linha por bloco.
fn texto_html(pagina: &str) -> String {
    let ini = pagina
        .find("id=\"conteudo\"")
        .and_then(|i| pagina[i..].find('>').map(|f| i + f + 1))
        .unwrap_or(0);
    let fim = pagina[ini..]
        .find("<footer")
        .map_or(pagina.len(), |f| ini + f);
    html_para_texto(
        &pagina[ini..fim],
        Opcoes {
            base: Some(BASE),
            quebras_do_fonte: false,
        },
    )
}

static TITULO: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"^(?:\(\*\)\s*)?CONSULTA DE CONTRIBUINTE\s+(?:N\s*[º°o]?\.?\s*)?(\d{1,3})\s*/\s*(\d{4})",
    )
    .unwrap()
});
static CAMPO: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^(?:PTA|CONSULENTE|REGIME DE RECOLHIMENTO|CNAE|ORIGEM)\b[^:]{0,20}:").unwrap()
});
/// A fonte publica "XPOSIÇÃO:" em 121/2020 e 108/2023 e "ESPOSTA:" em 084/2023, sem a primeira letra (o HTML é assim).
static EXPOSICAO: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^E?XPOSIÇÃO\s*:?").unwrap());
static RESPOSTA: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^R?ESPOSTA\s*:?").unwrap());
/// "DOT/DOLT/SUTRI/SEF, 22 de janeiro de 2020." e "Divisão de Orientação Tributária/DOLT/SUTRI, 11 de junho de 2024."
/// A fonte também escreve "27 de janeiro 2020." e "de 8 de julho de 2021.".
static DATA: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)SUTRI[^,]*,\s*(?:de\s+)?\d{1,2}º?\s+de\s+[a-zç]+\s+(?:de\s+)?\d{4}\.?$")
        .unwrap()
});
/// A linha com que a consulta reformulada se identifica, quando o nome do arquivo não diz (D-MGCON-4).
static REFORMULADA: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)^(?:\(\*\)\s*)?(?:consulta\s+)?reformulada\b").unwrap());
/// O que vem depois das assinaturas e fica no corpo.
static APENSO: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)^(?:DISPOSITIVOS INTERPRETADOS|DISPOSITIVOS LEGAIS|\(\*\))").unwrap()
});
static CONSULENTE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?m)^\s*CONSULENTE\s*:\s*(.+?)\s*$").unwrap());
/// As linhas que o PDF repete no alto de cada página. A 1ª vem às vezes com "de Minas Gerais" (149/2023).
static CABECALHO_PAGINA: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"^(?:Secretaria de Estado de Fazenda(?: de Minas Gerais)?|Subsecretaria da Receita Estadual|Superintendência de Tributação|Educação Fiscal: Compromisso de cada um\. Benefício para todos\.)$",
    )
    .unwrap()
});
static RODAPE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^(?:.*\s)?(\d{1,3})/(\d{1,3})$").unwrap());

/// A ementa e o corpo (D-MGCON-6). `Err(motivo)` quando falta uma marca: o título da consulta, "EXPOSIÇÃO:",
/// "RESPOSTA:", a linha da data, ou a ementa; ou quando o título é de outra consulta.
fn ler(texto: &str, pdf: bool, numero: u32, ano: u32) -> Result<Lida, String> {
    let linhas: Vec<String> = if pdf {
        sem_cabecalho_e_rodape(texto)
    } else {
        texto.lines().map(clean).collect()
    };
    let i_exp = linhas
        .iter()
        .position(|l| EXPOSICAO.is_match(l))
        .ok_or("sem \"EXPOSIÇÃO:\"")?;
    // O título da página e o do documento repetem o número: vale o último antes da exposição.
    let i_tit = linhas[..i_exp]
        .iter()
        .rposition(|l| TITULO.is_match(l))
        .ok_or("sem o título \"CONSULTA DE CONTRIBUINTE Nº\"")?;
    let c = TITULO.captures(&linhas[i_tit]).expect("casou acima");
    if c[1].parse::<u32>().ok() != Some(numero) || c[2].parse::<u32>().ok() != Some(ano) {
        return Err(format!("o documento é a consulta {}/{}", &c[1], &c[2]));
    }
    let i_resp = i_exp
        + linhas[i_exp..]
            .iter()
            .position(|l| RESPOSTA.is_match(l))
            .ok_or("sem \"RESPOSTA:\"")?;
    let i_data = i_resp
        + linhas[i_resp..]
            .iter()
            .position(|l| DATA.is_match(l))
            .ok_or("sem a linha da data (\"…SUTRI…, <data>.\")")?;

    let ementa = ementa(&linhas[i_tit + 1..i_exp], pdf);
    if ementa.is_empty() {
        return Err("sem a ementa entre o cabeçalho e a exposição".into());
    }
    let mut corpo: Vec<&str> = linhas[i_tit..=i_data].iter().map(String::as_str).collect();
    if let Some(k) = linhas[i_data + 1..].iter().position(|l| APENSO.is_match(l)) {
        corpo.push("");
        corpo.extend(linhas[i_data + 1 + k..].iter().map(String::as_str));
    }
    Ok(Lida {
        ementa,
        corpo: sem_brancos_repetidos(&corpo),
        conferencia: so_letras(&linhas[i_exp..i_data].join(" ")),
        reformulada: linhas.iter().any(|l| REFORMULADA.is_match(l)),
    })
}

/// O parágrafo da ementa: o que vem depois do último campo do cabeçalho (PTA, CONSULENTE, REGIME, CNAE, ORIGEM). No
/// PDF, o valor de um campo pode quebrar em mais de uma linha, e a ementa vem depois de uma linha em branco.
fn ementa(regiao: &[String], pdf: bool) -> String {
    let mut ini = regiao
        .iter()
        .rposition(|l| CAMPO.is_match(l))
        .map_or(0, |i| i + 1);
    if pdf && let Some(b) = regiao[ini..].iter().position(String::is_empty) {
        ini += b;
    }
    clean(
        &regiao[ini..]
            .iter()
            .filter(|l| !l.is_empty())
            .map(String::as_str)
            .collect::<Vec<_>>()
            .join(" "),
    )
}

/// As linhas do `pdftotext -layout` sem o cabeçalho de página ([`CABECALHO_PAGINA`]) e sem o rodapé: "N/M", com ou
/// sem o consulente na frente, e o consulente na linha de cima quando vem sozinho (2023: "Gelateria Ltda." e "2/3").
/// O M tem de ser o número de páginas. As linhas em branco das pontas de cada página saem junto.
fn sem_cabecalho_e_rodape(texto: &str) -> Vec<String> {
    let consulente = CONSULENTE.captures(texto).map(|c| comparavel(&c[1]));
    let paginas: Vec<Vec<String>> = texto
        .split('\u{c}')
        .map(|p| p.lines().map(clean).collect())
        .collect();
    let n = paginas
        .iter()
        .filter(|p| p.iter().any(|l| !l.is_empty()))
        .count();
    let rodape = |l: &str| {
        RODAPE.captures(l).is_some_and(|c| {
            let (i, de) = (c[1].parse::<usize>(), c[2].parse::<usize>());
            matches!((i, de), (Ok(i), Ok(de)) if de == n && (1..=de).contains(&i))
        })
    };
    let mut out = Vec::new();
    for p in &paginas {
        let mut ini = 0;
        while ini < p.len() && (p[ini].is_empty() || CABECALHO_PAGINA.is_match(&p[ini])) {
            ini += 1;
        }
        let mut fim = p.len();
        let aparar = |fim: &mut usize| {
            while *fim > ini && p[*fim - 1].is_empty() {
                *fim -= 1;
            }
        };
        aparar(&mut fim);
        if fim > ini && rodape(&p[fim - 1]) {
            fim -= 1;
            aparar(&mut fim);
            if fim > ini && consulente.as_deref() == Some(comparavel(&p[fim - 1]).as_str()) {
                fim -= 1;
                aparar(&mut fim);
            }
        }
        out.extend(p[ini..fim].iter().cloned());
    }
    out
}

/// Para comparar o consulente do cabeçalho com o do rodapé: minúsculas, sem o ponto final.
fn comparavel(s: &str) -> String {
    clean(s).trim_end_matches('.').to_lowercase()
}

fn so_letras(s: &str) -> String {
    s.chars()
        .filter(|c| c.is_alphanumeric())
        .flat_map(char::to_lowercase)
        .collect()
}

/// As linhas juntas, com uma linha em branco no máximo entre dois trechos e nenhuma nas pontas.
fn sem_brancos_repetidos(linhas: &[&str]) -> String {
    let mut out: Vec<&str> = Vec::new();
    for l in linhas {
        if l.is_empty() && out.last().is_none_or(|u| u.is_empty()) {
            continue;
        }
        out.push(l);
    }
    while out.last().is_some_and(|u| u.is_empty()) {
        out.pop();
    }
    out.join("\n")
}

/// O nome do arquivo, sem a consulta (`?`) e o fragmento.
fn arquivo(url: &str) -> &str {
    let caminho = url.split(['?', '#']).next().unwrap_or_default();
    caminho.rsplit('/').next().unwrap_or_default()
}

fn e_pdf(url: &str) -> bool {
    arquivo(url).to_ascii_lowercase().ends_with(".pdf")
}

#[cfg(test)]
mod tests {
    use super::*;

    const FIND_ALL_JSON: &str = include_str!("../tests/fixtures/mg-consultas-find-all.json");
    const CONSULTA_HTML: &str = include_str!("../tests/fixtures/mg-consulta-html.html");
    const CONSULTA_PDF: &str = include_str!("../tests/fixtures/mg-consulta-pdf.txt");

    fn reg(numero: u32, ano: u32, url: &str) -> Registro {
        Registro {
            numero,
            ano,
            url: url.into(),
        }
    }

    #[test]
    fn o_indice_tira_numero_e_ano_e_deixa_o_restrito_fora() {
        let p: Pagina = serde_json::from_str(FIND_ALL_JSON).unwrap();
        assert_eq!((p.total_paginas, p.total_itens), (1, 4));
        let (regs, restritos) = registros(&p.documents, 2026).unwrap();
        assert_eq!(restritos, 1);
        let base =
            "https://www.fazenda.mg.gov.br/empresas/legislacao_tributaria/consultas_contribuintes";
        assert_eq!(
            regs,
            vec![
                reg(
                    20,
                    2026,
                    &format!(
                        "{base}/consultas_contribuintes/2026/cc020_2026_Empresa_Exemplo_Ltda.pdf"
                    )
                ),
                reg(7, 2026, &format!("{base}/2026/cc7-2026.pdf")),
                reg(
                    109,
                    2026,
                    &format!("{base}/2026/cc109_2026_Reformulacao_Empresa_Exemplo_Ltda.pdf")
                ),
            ]
        );
    }

    #[test]
    fn registro_de_outro_ano_de_outra_fonte_ou_sem_numero_e_erro() {
        let p: Pagina = serde_json::from_str(FIND_ALL_JSON).unwrap();
        assert!(registros(&p.documents, 2025).is_err());
        let mut outra = serde_json::from_str::<Pagina>(FIND_ALL_JSON)
            .unwrap()
            .documents;
        outra[0].category = "Acórdão".into();
        assert!(registros(&outra, 2026).is_err());
        let mut sem_numero = serde_json::from_str::<Pagina>(FIND_ALL_JSON)
            .unwrap()
            .documents;
        sem_numero[0].url = "https://www.fazenda.mg.gov.br/x/2026/Consulta.pdf".into();
        assert!(registros(&sem_numero, 2026).is_err());
    }

    #[test]
    fn o_mesmo_numero_vira_um_documento_reformulacao_html_ou_url_mais_curta() {
        let consultas = agrupar(vec![
            reg(49, 2022, "https://x/2022/cc049_2022_Empresa.pdf"),
            reg(49, 2022, "https://x/2022/cc049_2022.html"),
            reg(32, 2024, "https://x/2024/cc032_2024_Empresa.pdf"),
            reg(32, 2024, "https://x/2024/cc032_2024.pdf"),
            reg(109, 2025, "https://x/2025/cc109_2025_Empresa.pdf"),
            reg(
                109,
                2025,
                "https://x/2025/cc109_2025_Reformulacao_Empresa.pdf",
            ),
            reg(1, 2025, "https://x/2025/cc001_2025.pdf"),
        ])
        .unwrap();
        let resumo: Vec<(String, &str, usize)> = consultas
            .iter()
            .map(|c| (c.titulo(), arquivo(&c.url), c.conferir.len()))
            .collect();
        assert_eq!(
            resumo,
            vec![
                (
                    "Consulta de Contribuinte nº 049/2022".into(),
                    "cc049_2022.html",
                    1
                ),
                (
                    "Consulta de Contribuinte nº 032/2024".into(),
                    "cc032_2024.pdf",
                    1
                ),
                (
                    "Consulta de Contribuinte nº 001/2025".into(),
                    "cc001_2025.pdf",
                    0
                ),
                (
                    "Consulta de Contribuinte nº 109/2025".into(),
                    "cc109_2025_Reformulacao_Empresa.pdf",
                    0
                ),
            ]
        );
        assert!(
            agrupar(vec![
                reg(5, 2025, "https://x/cc005_2025_Reformulacao.pdf"),
                reg(5, 2025, "https://x/cc005_2025_Reformulacao_2.pdf"),
            ])
            .is_err()
        );
    }

    #[test]
    fn o_html_vira_ementa_e_corpo_do_titulo_ate_a_data_com_a_nota_do_fim() {
        let lida = ler(&texto_html(CONSULTA_HTML), false, 14, 2020).unwrap();
        assert_eq!(
            lida.ementa,
            "ICMS - SUBSTITUIÇÃO TRIBUTÁRIA - PRODUTOS DE LIMPEZA - A mercadoria não se sujeita ao regime."
        );
        assert!(
            lida.corpo.starts_with(
                "(*) CONSULTA DE CONTRIBUINTE Nº 014 /2020\nPTA Nº : 45.000000000-00\n"
            ),
            "{}",
            lida.corpo
        );
        assert!(lida.corpo.contains("\nRESPOSTA:\n"));
        assert!(
            lida.corpo.ends_with(
                "DOT/DOLT/SUTRI/SEF, 22 de janeiro de 2020.\n\n(*) Consulta reformulada para retificação de sua ementa."
            ),
            "{}",
            lida.corpo
        );
        assert!(!lida.corpo.contains("Fulano"), "as assinaturas saem");
        assert!(!lida.corpo.contains("PLATAFORMAS"), "o rodapé do site sai");
    }

    #[test]
    fn o_pdf_sai_sem_cabecalho_rodape_e_assinaturas_e_com_os_dispositivos() {
        let lida = ler(CONSULTA_PDF, true, 45, 2024).unwrap();
        assert_eq!(
            lida.ementa,
            "ICMS – DESTAQUE INDEVIDO – DENÚNCIA ESPONTÂNEA – Tendo havido destaque indevido, o contribuinte deverá \
             apresentar denúncia espontânea."
        );
        assert!(
            lida.corpo
                .starts_with("CONSULTA DE CONTRIBUINTE Nº 045/2024\n")
        );
        assert!(lida.corpo.contains(
            "CNAE PRINCIPAL : 4623-1/99 – Comércio atacadista de matérias-\nprimas agrícolas"
        ));
        for fora in [
            "Secretaria de Estado de Fazenda",
            "Educação Fiscal",
            "1/3",
            "2/3",
            "Assessor:",
            "De acordo.",
        ] {
            assert!(
                !lida.corpo.contains(fora),
                "{fora:?} ficou no corpo:\n{}",
                lida.corpo
            );
        }
        assert_eq!(
            lida.corpo.matches("Empresa Exemplo Ltda.").count(),
            1,
            "o consulente fica só no cabeçalho, não nos rodapés"
        );
        // O parágrafo que a quebra de página partiu continua na linha seguinte.
        assert!(
            lida.corpo
                .contains("valores destacados nos documentos fiscais, e que\nnão houve")
        );
        assert!(lida.corpo.ends_with(
            "Divisão de Orientação Tributária/DOLT/SUTRI, 11 de junho de 2024.\n\nDISPOSITIVOS INTERPRETADOS:\n\
             - item 122 da Parte 1 do Anexo X do RICMS/2023"
        ));
    }

    #[test]
    fn falta_de_marca_ou_titulo_de_outra_consulta_deixa_o_documento_fora() {
        assert_eq!(
            ler(CONSULTA_PDF, true, 46, 2024).unwrap_err(),
            "o documento é a consulta 045/2024"
        );
        assert!(ler(&CONSULTA_PDF.replace("RESPOSTA:", "RESP.:"), true, 45, 2024).is_err());
        assert!(ler(&CONSULTA_PDF.replace("EXPOSIÇÃO:", "EXP.:"), true, 45, 2024).is_err());
        assert!(ler(&CONSULTA_PDF.replace("/SUTRI,", "/SUT,"), true, 45, 2024).is_err());
    }

    /// As grafias da fonte que a 1ª rodada achou (14/12): o título sem "Nº" (018/2021), a data sem o "de" antes do ano
    /// (020/2020 e mais cinco) e com um "de" antes do dia (125/2021), e as marcas sem a primeira letra (121/2020,
    /// 108/2023 e 084/2023).
    #[test]
    fn as_grafias_reais_do_titulo_e_da_data_entram() {
        for texto in [
            CONSULTA_PDF.replace(
                "CONSULTA DE CONTRIBUINTE Nº 045/2024",
                "CONSULTA DE CONTRIBUINTE 045/2024",
            ),
            CONSULTA_PDF.replace("11 de junho de 2024.", "11 de junho 2024."),
            CONSULTA_PDF.replace("SUTRI, 11 de junho", "SUTRI, de 11 de junho"),
            CONSULTA_PDF.replace("EXPOSIÇÃO:", "XPOSIÇÃO:"),
            CONSULTA_PDF.replace("RESPOSTA:", "ESPOSTA:"),
        ] {
            let lida = ler(&texto, true, 45, 2024);
            assert!(lida.is_ok(), "{lida:?}");
        }
    }

    #[test]
    fn o_rodape_so_sai_com_o_total_de_paginas_certo() {
        let dois = "texto da página 1\n2/3\n\u{c}texto da página 2\n";
        assert_eq!(
            sem_cabecalho_e_rodape(dois),
            ["texto da página 1", "2/3", "texto da página 2"]
        );
        let certo = "texto da página 1\n1/2\n\u{c}texto da página 2\nFulano Ltda 2/2\n";
        assert_eq!(
            sem_cabecalho_e_rodape(certo),
            ["texto da página 1", "texto da página 2"]
        );
    }

    #[test]
    fn os_arquivos_do_mesmo_numero_tem_de_trazer_a_mesma_consulta() {
        let dir = std::env::temp_dir().join(format!("auli-mg-consultas-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let html = texto_html(CONSULTA_HTML);
        let gravar = |url: &str, t: &str| {
            std::fs::write(dir.join(format!("{}.txt", mddoc::slug(arquivo(url)))), t).unwrap();
        };
        let url = "https://x/2020/cc014_2020.html";
        gravar(url, &html);
        gravar("https://x/2020/cc014_2020_Empresa.html", &html);
        gravar(
            "https://x/2020/cc014_2020_Outra.html",
            &html.replace("comercializa produtos de limpeza", "fabrica sabão"),
        );
        let c = |outra: &str| Consulta {
            numero: 14,
            ano: 2020,
            url: url.into(),
            conferir: vec![outra.into()],
        };
        let igual = documento(None, &dir, &c("https://x/2020/cc014_2020_Empresa.html"));
        let diferente = documento(None, &dir, &c("https://x/2020/cc014_2020_Outra.html"));
        let sem_cache = documento(None, &dir, &c("https://x/2020/cc014_2020_Nada.html"));

        // A reformulação sem o nome no arquivo (049/2022, 064/2023, 032/2024): o texto é outro, e só ele se diz
        // reformulado. Ela entra, com o seu link, venha na frente ou para conferir.
        let original = html.replace(
            "(*) Consulta reformulada para retificação de sua ementa.",
            "",
        );
        let original_url = "https://x/2020/cc014_2020_Original.html";
        let reformulada_url = "https://x/2020/cc014_2020_Empresa_Ltda.html";
        gravar(original_url, &original);
        gravar(
            reformulada_url,
            &html.replace("comercializa produtos de limpeza", "fabrica sabão"),
        );
        let par = |url: &str, outra: &str| {
            documento(
                None,
                &dir,
                &Consulta {
                    numero: 14,
                    ano: 2020,
                    url: url.into(),
                    conferir: vec![outra.into()],
                },
            )
        };
        let na_frente = par(reformulada_url, original_url);
        let para_conferir = par(original_url, reformulada_url);
        std::fs::remove_dir_all(&dir).unwrap();
        assert!(igual.unwrap().is_ok());
        // As duas se dizem reformuladas: não há como escolher.
        assert!(format!("{:#}", diferente.unwrap_err()).contains("textos diferentes"));
        assert!(format!("{:#}", sem_cache.unwrap_err()).contains("--usecache"));
        for r in [na_frente, para_conferir] {
            let (lida, url) = r.unwrap().unwrap();
            assert_eq!(url, reformulada_url);
            assert!(lida.corpo.contains("fabrica sabão"));
        }
    }

    #[test]
    fn a_pagina_em_windows_1252_vira_texto() {
        assert_eq!(rede::cp1252(b"EXPOSI\xc7\xc3O: n\xe3o"), "EXPOSIÇÃO: não");
    }
}
