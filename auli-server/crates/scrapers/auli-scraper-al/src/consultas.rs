//! consultas — as soluções de consulta da SEFAZ de Alagoas: o parecer da Gerência de Tributação (GTR) que responde à
//! consulta fiscal. Estudo e decisões D-ALCON-1..11: `docs/ESTUDO-AL-Consultas-Acordaos.md`.
//!
//! FONTE (D-ALCON-2) — a API do GCS, o sistema de legislação da SEFAZ-AL (`gcs2.sefaz.al.gov.br`): um POST por página
//! da lista (10 por página, da mais nova para a mais velha, até vir uma vazia) e um GET por consulta, que devolve o PDF
//! em base64, lido pelo [`auli_scraper_kit::pdf`]. A 7/2022 vem em HTML e a 6/2022 só tem a ementa (D-ALCON-6).
//!
//! RECORTE (D-ALCON-1) — publicadas de 2020 em diante: 165 em 25/12/2026, contadas as internas (de outro setor da SEFAZ).
//!
//! IDENTIDADE (D-ALCON-3) — o número e o ano da publicação na lista. O nome do arquivo corrige dois erros dela: a
//! "Consulta 011" que a lista chama de 622, e a "SURE N.º 292-25" publicada em 01/01/2026. O texto não serve: o número
//! vem apagado em 140 de 163 ("PARECER GTR Nº XXXX"). Duas consultas da lista com o mesmo número e ano param a rodada
//! antes de gravar.
//!
//! DOCUMENTO (D-ALCON-4..8 e 11) — título `Solução de Consulta nº 349/2026`; `ementa` = a do PDF, achada pela da lista,
//! que vem cortada em 40; `## corpo` = do fim da ementa até a data ou a primeira assinatura, com as linhas do PDF juntas
//! em parágrafos e as notas de rodapé que vêm depois das assinaturas; sem o cabeçalho, sem a moldura de cada página e
//! sem quem assina. A inscrição estadual vira "XXXX", e também o nome da empresa que ficou aberto na linha
//! "INTERESSADO:"; o CPF e o CNPJ, `[CPF 1]` e `[CNPJ 1]` ([`Marcas`]); o nome de pessoa e a placa saem pela regra do
//! [`auli_scraper_kit::pessoais`]. O aviso "PARECER NULO
//! CONFORME…", do alto do PDF, abre a ementa e o corpo. `link` = a página do portal, que baixa o PDF. A consulta que
//! outra declara nula sem que o PDF dela o diga (a 280/2026) leva o mesmo aviso. O `## resumo` é a sinopse do
//! `auli-collections al sinopse`.
//!
//! INCREMENTAL — a lista vai sempre inteira à rede; a consulta cujo link já está num `.md` nem baixa. O texto de cada
//! PDF fica em `cache/consultas/` (o texto e o nome do arquivo, não o PDF); a que veio sem texto é pedida outra vez. O
//! `--usecache` lê tudo do cache, sem rede.

use std::collections::{HashMap, HashSet};
use std::path::Path;
use std::sync::LazyLock;
use std::thread::sleep;
use std::time::Duration;

use anyhow::{Context, Result, bail};
use base64::Engine;
use regex::Regex;
use serde_json::{Value, json};

use auli_contract::mddoc::{self, DocHeader};
use auli_scraper_kit::html::{Opcoes, html_para_texto};
use auli_scraper_kit::http::{GetOpts, get_string, post_json};
use auli_scraper_kit::pessoais::{Marcas, pessoas, pessoas_do_texto, sem_dados_pessoais};
use auli_scraper_kit::{cache, clean, docs, pdf};

const API: &str = "https://gcs2.sefaz.al.gov.br/sfz-gcs-api/api";
const PAGINA: &str = "https://gcs2.sefaz.al.gov.br/#/documentos/visualizar-documento";
const DOCS_DIR: &str = "../data/al/docs/consultas";
/// Antes de cada pedido (D-FROTA-ROBOTS).
const CORTESIA: Duration = Duration::from_secs(1);
const MAX_FALHAS_SEGUIDAS: usize = 5;
/// O maior JSON de documento tem 3,2 MB (o PDF em base64).
const LIMITE_BYTES: u64 = 50 * 1024 * 1024;
/// A única consulta de que o portal só publica a ementa (D-ALCON-6).
const SO_A_EMENTA: (u32, u32) = (6, 2022);
/// O que pode sair do fim do parecer sem suspeita: a data, as assinaturas e os despachos vão até ~1.060 caracteres.
const MAX_DEPOIS_DO_FIM: usize = 2000;

/// Uma consulta da lista.
#[derive(Debug, Clone, PartialEq)]
struct Item {
    numero: u32,
    ano: u32,
    mes: u32,
    ementa: String,
    chave: String,
}

impl Item {
    fn url(&self) -> String {
        // A API espera a chave codificada duas vezes.
        format!(
            "{API}/documentos/visualizarDocumento?acess=1&key={}",
            codificar(&codificar(&self.chave))
        )
    }

    fn link(&self) -> String {
        format!("{PAGINA}?acess=1&key={}", codificar(&self.chave))
    }
}

/// O que a API devolve por consulta, e o que vai para o cache.
#[derive(Debug, PartialEq)]
struct Documento {
    /// O nome do arquivo, que só serve para o número: um deles traz o nome da empresa (D-ALCON-7).
    nome: String,
    /// `None`: o portal só publica a ementa.
    texto: Option<String>,
}

#[derive(Debug, PartialEq)]
struct Lido {
    ementa: String,
    corpo: String,
}

fn titulo((numero, ano): (u32, u32)) -> String {
    format!("Solução de Consulta nº {numero}/{ano}")
}

pub fn run(data_dir: &str, use_cache: bool) -> Result<()> {
    let agente = (!use_cache).then(|| {
        auli_scraper_kit::build_agent(crate::al::USER_AGENT, Some(Duration::from_secs(60)))
    });

    // 1) A lista inteira, antes de baixar qualquer consulta.
    let itens = listar(agente.as_ref(), data_dir)?;
    println!("📇 Lista: {} consultas de 2020 em diante.", itens.len());

    // 2) As que ainda não estão na árvore, pelo link: o número da lista pode não ser o do título.
    let dir = Path::new(DOCS_DIR);
    std::fs::create_dir_all(dir).with_context(|| format!("criar {DOCS_DIR}"))?;
    let na_arvore = titulos_por_link(dir)?;
    let pendentes: Vec<&Item> = itens
        .iter()
        .filter(|i| !na_arvore.contains_key(&i.link()))
        .collect();
    let pulados = itens.len() - pendentes.len();
    let mut fora: Vec<(String, String)> = Vec::new();
    let mut falhas: Vec<(String, String)> = Vec::new();
    let mut nao_tentados = 0;
    let mut lidos: Vec<(&Item, String, Lido)> = Vec::new();
    // O título de cada consulta pelo número do parecer da GTR, que só o nome do arquivo traz.
    let mut pareceres: HashMap<(u32, u32), String> = HashMap::new();
    let mut seguidas = 0;
    for (n, item) in pendentes.iter().enumerate() {
        let da_lista = titulo((item.numero, item.ano));
        match obter(agente.as_ref(), data_dir, item) {
            Ok(d) => {
                seguidas = 0;
                let (id, aviso) = identidade(item, &d.nome);
                if let Some(aviso) = aviso {
                    println!("  ↪️  {da_lista}: {aviso}");
                }
                if let Some(p) = parecer_do_nome(&d.nome) {
                    pareceres.insert(p, titulo(id));
                }
                match ler(id, &d, &item.ementa) {
                    Ok(l) => lidos.push((item, titulo(id), l)),
                    Err(motivo) => fora.push((titulo(id), motivo)),
                }
            }
            Err(erro) => {
                falhas.push((da_lista, format!("{erro:#}")));
                seguidas += 1;
                if seguidas == MAX_FALHAS_SEGUIDAS {
                    nao_tentados = pendentes.len() - n - 1;
                    eprintln!(
                        "⚠️  {MAX_FALHAS_SEGUIDAS} consultas falharam em sequência: a rodada para aqui, e \
                         {nao_tentados} ficam sem tentar."
                    );
                    break;
                }
            }
        }
    }

    // 3) Duas consultas da lista com o mesmo número e ano param a rodada antes de gravar.
    let da_arvore = itens.iter().filter_map(|i| {
        let link = i.link();
        na_arvore.get(&link).map(|t| (t.clone(), link))
    });
    let novas = lidos.iter().map(|(i, t, _)| (t.clone(), i.link()));
    let repetidos = repetidos(da_arvore.chain(novas));
    if !repetidos.is_empty() {
        bail!(
            "o mesmo número em mais de uma consulta da lista; nada foi gravado:\n{}",
            repetidos.join("\n")
        );
    }
    // O título que está na árvore por um link que saiu da lista é a mesma consulta, publicada outra vez.
    for (_, t, _) in &lidos {
        if dir.join(format!("{}.md", mddoc::slug(t))).exists() {
            println!("  ↪️  {t}: já está na árvore com outro link, que saiu da lista; o .md fica.");
        }
    }

    for aviso in avisar_nulos(&mut lidos, &pareceres) {
        println!("  ↪️  {aviso}");
    }

    // 4) Os `.md` novos, pendentes de sinopse.
    let lote: Vec<(DocHeader, String)> = lidos
        .into_iter()
        .map(|(i, t, l)| {
            (
                mddoc::cabecalho_jurisprudencia(&t, &l.ementa, &i.link()),
                l.corpo,
            )
        })
        .collect();
    let (criados, ja_havia) = mddoc::escrever_lote_se_ausente(dir, &lote)?;
    for (rotulo, motivo) in &fora {
        eprintln!("  ⤫ {rotulo}: {motivo}");
    }
    for (rotulo, erro) in &falhas {
        eprintln!("  ❌ {rotulo}: {erro}");
    }
    docs::relatar(dir, criados, pulados + ja_havia);
    if !fora.is_empty() {
        println!(
            "  {} consulta(s) fora (lista acima). A próxima rodada as relê do cache.",
            fora.len()
        );
    }
    if !falhas.is_empty() {
        bail!(
            "{} consulta(s) falharam e {nao_tentados} ficaram sem tentar; a próxima rodada tenta só elas",
            falhas.len()
        );
    }
    Ok(())
}

// ───────────────────────────── rede ─────────────────────────────

/// 1 s antes de cada pedido e 3 tentativas, com 5 s e 10 s entre elas.
fn opcoes() -> GetOpts<'static> {
    GetOpts {
        log_prefix: "AL consultas",
        base_delay: Duration::from_secs(5),
        limite_bytes: Some(LIMITE_BYTES),
        ..Default::default()
    }
}

/// As consultas de 2020 em diante, página por página, até vir uma vazia. Sempre da rede, fora do `--usecache`.
fn listar(agente: Option<&ureq::Agent>, data_dir: &str) -> Result<Vec<Item>> {
    let filtro = json!({
        "especieLegislativa": "TIP114",
        "codigoCategoria": "CAT001",
        "periodoInicial": "2020-01-01T00:00:00.000-0300",
        "periodoFinal": "2099-12-31T00:00:00.000-0300",
    });
    let mut itens = Vec::new();
    for pagina in 1.. {
        let url = format!("{API}/administrativo/documento/consultar?pagina={pagina}");
        let (da_pagina, corpo) = match agente {
            None => (ler_pagina(&do_cache(data_dir, &url)?)?, None),
            Some(agente) => {
                sleep(CORTESIA);
                let corpo = post_json(agente, &url, &[], &filtro, &opcoes())?;
                (
                    ler_pagina(&corpo).with_context(|| format!("página {pagina} da lista"))?,
                    Some(corpo),
                )
            }
        };
        if let Some(corpo) = corpo {
            cache::write(data_dir, "consultas", &url, &corpo);
        }
        if da_pagina.is_empty() {
            break;
        }
        itens.extend(da_pagina);
    }
    if itens.is_empty() {
        bail!("a lista de consultas veio vazia");
    }
    // Uma publicação no meio da leitura empurra a lista, e a página seguinte repete a última consulta desta. A ordem é
    // firme (a data e, no mesmo dia, o número: 29 empates em 29), e por isso a repetição só vem de uma lista que mudou.
    let lidas = itens.len();
    let mut vistas = HashSet::new();
    itens.retain(|i| vistas.insert(i.chave.clone()));
    if itens.len() < lidas {
        eprintln!(
            "⚠️  {} consulta(s) repetida(s) na lista, que mudou durante a leitura: rode outra vez, porque outra pode \
             ter ficado de fora.",
            lidas - itens.len()
        );
    }
    Ok(itens)
}

fn do_cache(data_dir: &str, url: &str) -> Result<String> {
    cache::read(data_dir, "consultas", url)
        .with_context(|| format!("cache miss para {url} (modo --usecache, sem rede)"))
}

/// O documento da consulta: do cache ou da rede.
fn obter(agente: Option<&ureq::Agent>, data_dir: &str, item: &Item) -> Result<Documento> {
    let url = item.url();
    if let Some(d) = guardado(data_dir, &url, agente.is_some()) {
        return Ok(d);
    }
    let Some(agente) = agente else {
        bail!("cache miss para {url} (modo --usecache, sem rede)");
    };
    sleep(CORTESIA);
    let d = documento(&get_string(agente, &url, &opcoes())?)?;
    let guardar = json!({ "nome": d.nome, "texto": d.texto });
    cache::write(data_dir, "consultas", &url, &guardar.to_string());
    Ok(d)
}

/// O que uma rodada anterior guardou. Com rede, só serve o que tem texto: o portal pode ter posto o arquivo depois. O
/// guardado pela metade, de uma rodada interrompida, não é JSON e também é pedido outra vez.
fn guardado(data_dir: &str, url: &str, com_rede: bool) -> Option<Documento> {
    let v: Value = serde_json::from_str(&cache::read(data_dir, "consultas", url)?).ok()?;
    let texto = v["texto"].as_str().map(str::to_string);
    let tem_texto = texto.as_deref().is_some_and(|t| !t.trim().is_empty());
    (tem_texto || !com_rede).then(|| Documento {
        nome: texto_de(&v, "nome"),
        texto,
    })
}

/// A chave com o que não é letra nem número codificado: `+`, `/` e `=`, e o `%` da segunda vez.
fn codificar(chave: &str) -> String {
    let mut s = String::new();
    for b in chave.bytes() {
        if b.is_ascii_alphanumeric() || b"-._~".contains(&b) {
            s.push(b as char);
        } else {
            s.push_str(&format!("%{b:02X}"));
        }
    }
    s
}

// ───────────────────────────── a API ─────────────────────────────

fn texto_de(v: &Value, campo: &str) -> String {
    v[campo].as_str().unwrap_or_default().trim().to_string()
}

fn ler_pagina(corpo: &str) -> Result<Vec<Item>> {
    let v: Value = serde_json::from_str(corpo).context("a lista não é JSON")?;
    v["documentos"]
        .as_array()
        .context("a lista não tem `documentos`")?
        .iter()
        .map(|d| {
            let data = texto_de(d, "dataPublicacao");
            let parte = |i: usize| data.split('-').nth(i).and_then(|p| p.parse::<u32>().ok());
            let (Some(numero), Some(ano), Some(mes), Some(chave)) = (
                d["numeroDocumento"].as_u64(),
                parte(0),
                parte(1),
                d["link"]["key"].as_str().filter(|k| !k.is_empty()),
            ) else {
                bail!("consulta sem número, data ou chave na lista: {data:?}");
            };
            Ok(Item {
                numero: u32::try_from(numero)?,
                ano,
                mes,
                ementa: clean(&texto_de(d, "textoEmenta")),
                chave: chave.to_string(),
            })
        })
        .collect()
}

/// A resposta da API: o PDF em base64, ou o parecer em HTML, ou nenhum dos dois.
fn documento(corpo: &str) -> Result<Documento> {
    let v: Value = serde_json::from_str(corpo).context("a resposta não é JSON")?;
    if let Some(b64) = v["arquivo"]["base64"].as_str() {
        let bytes = base64::engine::general_purpose::STANDARD
            .decode(b64.trim())
            .context("o base64 do arquivo")?;
        return Ok(Documento {
            nome: texto_de(&v["arquivo"], "nomeArquivo"),
            texto: Some(pdf::extrair(&bytes)?.texto),
        });
    }
    let partes = v["documento"]["listaParticaoDocumento"]
        .as_array()
        .context("a resposta não tem arquivo nem documento")?;
    // Cada parágrafo do HTML é uma linha: a linha em branco impede o `paragrafos` de juntar duas.
    let texto = partes
        .iter()
        .map(|p| html_para_texto(&texto_de(p, "textoConteudo"), Opcoes::default()))
        .collect::<Vec<_>>()
        .join("\n")
        .replace('\n', "\n\n");
    Ok(Documento {
        nome: String::new(),
        texto: Some(texto).filter(|t| !t.trim().is_empty()),
    })
}

/// O número e o ano (D-ALCON-3), e o aviso quando o nome do arquivo diz outra coisa.
fn identidade(item: &Item, nome: &str) -> ((u32, u32), Option<String>) {
    /// "Consulta 011 PAR 622-22 …", até 2024: o número é a ordem de publicação no ano.
    static ORDEM: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"(?i)^Consulta\s+0*(\d{1,4})\b").unwrap());
    /// "EMENTA SURE N.º 292-25 PAR 405-25 …", desde 30/12/2024.
    static SURE: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"(?i)^EMENTA\s+SURE\s+N\.?\s*[º°o]\s*0*(\d{1,4})-(\d{2})\b").unwrap()
    });
    let n = |s: &str| s.parse::<u32>().unwrap_or(0);
    let da_lista = (item.numero, item.ano);
    let (id, no_nome) = if let Some(c) = ORDEM.captures(nome) {
        let id = (n(&c[1]), item.ano);
        (id, id)
    } else if let Some(c) = SURE.captures(nome) {
        let no_nome = (n(&c[1]), 2000 + n(&c[2]));
        // Só em janeiro o ano anterior é a homologação de dezembro; em abril de 2025, três "-24" são erro do nome.
        let virada = item.mes == 1 && no_nome == (item.numero, item.ano - 1);
        (if virada { no_nome } else { da_lista }, no_nome)
    } else {
        (da_lista, da_lista)
    };
    let aviso = (no_nome != da_lista).then(|| {
        format!(
            "o nome do arquivo diz {}/{}; fica {}/{}",
            no_nome.0, no_nome.1, id.0, id.1
        )
    });
    (id, aviso)
}

/// O número e o ano do parecer da GTR no nome do arquivo: "EMENTA SURE N.º 280-26 PAR 219-26 …", "Consulta 012 PAR 225-2021 …".
fn parecer_do_nome(nome: &str) -> Option<(u32, u32)> {
    static PARECER: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"\bPAR\s+(\d{1,4})-(?:20)?(\d{2})\b").unwrap());
    let c = PARECER.captures(nome)?;
    Some((c[1].parse().ok()?, 2000 + c[2].parse::<u32>().ok()?))
}

/// O aviso de nulidade na consulta que outra anula sem que o PDF dela o diga: a ementa da 296/2026 é da "NULIDADE DO
/// PARECER GTR N.º 219/2026", que é o da 280/2026 (D-ALCON-11). Devolve o que dizer na rodada.
fn avisar_nulos(
    lidos: &mut [(&Item, String, Lido)],
    pareceres: &HashMap<(u32, u32), String>,
) -> Vec<String> {
    static NULIDADE: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"(?i)\bnulidade\s+do\s+parecer\s+GTR\s+n[.\sº°o]*(\d{1,4})/(\d{4})\b").unwrap()
    });
    let anulam: Vec<(String, (u32, u32))> = lidos
        .iter()
        .filter_map(|(_, t, l)| {
            let c = NULIDADE.captures(&l.ementa)?;
            Some((t.clone(), (c[1].parse().ok()?, c[2].parse().ok()?)))
        })
        .collect();
    let mut out = Vec::new();
    for (quem, parecer) in anulam {
        let anulada = pareceres.get(&parecer);
        let Some((_, t, l)) = lidos.iter_mut().find(|(_, t, _)| Some(t) == anulada) else {
            out.push(format!(
                "{quem}: anula o Parecer GTR nº {}/{}, que não está entre as consultas novas; se ele já tem .md, está \
                 sem o aviso",
                parecer.0, parecer.1
            ));
            continue;
        };
        if ANULADO.is_match(&l.ementa) {
            continue;
        }
        let numero = quem.rsplit(' ').next().unwrap_or_default();
        let aviso = format!("PARECER NULO CONFORME SOLUÇÃO DE CONSULTA N.º {numero}.");
        l.ementa = format!("{aviso} {}", l.ementa);
        l.corpo = format!("{aviso}\n\n{}", l.corpo);
        out.push(format!("{t}: anulada pela {quem}; leva o aviso"));
    }
    out
}

/// O título de cada `.md` da árvore, pelo link.
fn titulos_por_link(dir: &Path) -> Result<HashMap<String, String>> {
    let mut out = HashMap::new();
    for entrada in std::fs::read_dir(dir)? {
        let caminho = entrada?.path();
        if caminho.extension().is_none_or(|e| e != "md") {
            continue;
        }
        let (h, _, _) = mddoc::parse_doc(&std::fs::read_to_string(&caminho)?)
            .with_context(|| format!("{} ilegível", caminho.display()))?;
        out.insert(h.link, h.titulo);
    }
    Ok(out)
}

/// Os títulos com mais de um link, um por linha.
fn repetidos(consultas: impl Iterator<Item = (String, String)>) -> Vec<String> {
    let mut por_titulo: HashMap<String, Vec<String>> = HashMap::new();
    for (titulo, link) in consultas {
        por_titulo.entry(titulo).or_default().push(link);
    }
    let mut out: Vec<String> = por_titulo
        .into_iter()
        .filter(|(_, links)| links.len() > 1)
        .map(|(titulo, links)| format!("  {titulo}: {}", links.join(" e ")))
        .collect();
    out.sort();
    out
}

// ───────────────────────────── o parecer ─────────────────────────────

/// Uma linha do `pdftotext -layout`. O recuo e o fim são colunas da linha original.
#[derive(Debug, Clone, Default)]
struct Linha {
    texto: String,
    recuo: usize,
    fim: usize,
    /// Tem um vão de 3 espaços ou mais no meio: linha de tabela, ou justificada demais.
    vao: bool,
}

impl Linha {
    fn nova(l: &str) -> Linha {
        let util = l.trim_end();
        Linha {
            texto: clean(util).replace('ﬁ', "fi").replace('ﬂ', "fl"),
            recuo: util.chars().take_while(|c| c.is_whitespace()).count(),
            fim: util.chars().count(),
            vao: util.trim_start().contains("   "),
        }
    }

    fn vazia(&self) -> bool {
        self.texto.is_empty()
    }

    fn fecha(&self) -> bool {
        self.texto.ends_with(['.', ';', ':', '?', '!'])
    }
}

/// Uma linha do cabeçalho: o número do parecer (que em 2 vem depois da ementa), o processo, o interessado…
static CABECALHO: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"(?i)^(?:(?:PARECER|DESPACHO)\b.{0,25}?\bN\s*[.º°o]+\s*:?\s*\S+(?:\s+PROCESSO\b.*)?$|(?:PROCESSO|INTERESSAD[OA]|CONTRIBUINTE|CONSULENTE|C[NP]*[FJ]|CACEAL|INSCRI[ÇC][ÃA]O ESTADUAL|ENDERE[ÇC]O|ASSUNTO)\b[^:]{0,20}:)",
    )
    .unwrap()
});
/// "EMENTA:", que em 3 a própria lista repete.
static ROTULO: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)^EMENTA\b[\s:.–-]*").unwrap());
static NUMERO_DO_PARECER: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)^(?:PARECER|DESPACHO)\b.{0,25}?\bN\s*[.º°o]").unwrap());
/// O aviso que a SEFAZ põe no alto do PDF quando outra consulta anula o parecer (a 5/2026).
static ANULADO: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)^PARECER\s+(?:NULO|ANULADO|REVOGADO|REFORMADO|SUBSTITU[ÍI]DO|CANCELADO)\b")
        .unwrap()
});
/// "Maceió/AL, na data da assinatura.", "Gerência de Tributação, Maceió (AL), 2 de fevereiro de 2022." e a data que
/// quebra na linha seguinte ("em Maceió/AL, 8 de fevereiro" / "de 2021.").
static DATA: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"(?i)^(?:ger[êe]ncia\b.{0,30}?)?\bmacei[óo]\b.{0,60}?(?:\bdata\b|\d{4}|xx|\d{1,2}[º°]?\s+de\s+\p{L}+(?:\s+de)?$)|^ger[êe]ncia\s+de\s+tributa[çc][ãa]o,\s+em\s+macei[óo]\.?$",
    )
    .unwrap()
});
static ASSINATURA: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"^(?:(?:De acordo|DE ACORDO)\s*(?:[:.,]|$)|(?i:documento\s+assinado\s+eletronicamente)|_{8,}|Aprovo o parecer)",
    )
    .unwrap()
});
/// O cargo de quem assina, sozinho na linha, para os que não têm data nem "De acordo" antes do primeiro nome.
static CARGO: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"(?i)^(?:auditora?\s+fiscal(?:\s+d[ae]\s+[\p{L} ]{3,45})?|AFRE\b.{0,25}|chefe\s+de\s+an[áa]lises?\b.{0,25}|gerente\s+de\s+tributa[çc][ãa]o.{0,25})$",
    )
    .unwrap()
});
static NOME: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^\p{Lu}[\p{L}.']+(?:\s+[\p{L}.']+){1,6}$").unwrap());
/// O que o SEI e o editor deixam depois das notas; o "Criado por" traz o CPF do servidor (a 12/2021).
static RODAPE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)^(?:documento\s+assinado\s+eletronicamente|criado\s+por\s+\d)").unwrap()
});
/// A primeira nota de rodapé depois das assinaturas: "[1] Art. 204…" e, em 2, "1 Lei Complementar…".
static NOTA: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^(?:\[\d+\]|1\s+\p{Lu})").unwrap());

fn ler(id: (u32, u32), d: &Documento, ementa_da_lista: &str) -> Result<Lido, String> {
    let Some(texto) = &d.texto else {
        // Noutra consulta, o arquivo pode ainda não ter subido.
        if id != SO_A_EMENTA {
            return Err("o portal só traz a ementa, sem o parecer".into());
        }
        return Ok(Lido {
            ementa: ementa_da_lista.to_string(),
            corpo: ementa_da_lista.to_string(),
        });
    };
    let ementa_da_lista = &ROTULO.replace(ementa_da_lista, "");
    let ls = linhas(texto);
    if ls.iter().all(Linha::vazia) {
        return Err("o PDF não tem texto".into());
    }

    // A ementa, e onde o corpo começa. Sem ela no texto (em 3 a lista traz outra redação, e na 12/2022 ela é parte de uma
    // frase do relatório), vale a da lista, e o corpo começa depois do cabeçalho.
    let (ementa, alto, mut inicio) = match ementa_no_texto(&ls, ementa_da_lista) {
        Some((ementa, primeira, ultima)) => (ementa, primeira, ultima + 1),
        None => {
            let n = ls
                .iter()
                .position(|l| NUMERO_DO_PARECER.is_match(&l.texto))
                .ok_or("sem a ementa nem a linha do número do parecer")?;
            (ementa_da_lista.to_string(), n, n)
        }
    };
    while ls
        .get(inicio)
        .is_some_and(|l| l.vazia() || CABECALHO.is_match(&l.texto))
    {
        inicio += 1;
    }
    let (fim, assinatura) = fim(&ls, inicio).ok_or("sem a data nem as assinaturas no fim")?;

    let nota = (assinatura..ls.len()).find(|&i| NOTA.is_match(&ls[i].texto));
    let sai: usize = ls[fim..nota.unwrap_or(ls.len())]
        .iter()
        .map(|l| l.texto.chars().count())
        .sum();
    if sai > MAX_DEPOIS_DO_FIM {
        return Err(format!(
            "{sai} caracteres depois das assinaturas: o corpo pode ter sido cortado antes do fim"
        ));
    }

    let mut corpo = paragrafos(&ls[inicio..fim]);
    if let Some(n) = nota {
        let fim = (n..ls.len())
            .find(|&i| RODAPE.is_match(&ls[i].texto))
            .unwrap_or(ls.len());
        corpo.push_str("\n\n");
        corpo.push_str(&paragrafos(&ls[n..fim]));
    }
    if corpo.chars().count() < 300 {
        return Err("o corpo recortado tem menos de 300 caracteres".into());
    }
    let mut ementa = ementa;
    if let Some(i) = ls[..alto].iter().position(|l| ANULADO.is_match(&l.texto)) {
        let fim = (i..alto).find(|&j| ls[j].vazia()).unwrap_or(alto);
        let aviso = junto(&ls[i..fim], &palavras(&ls));
        ementa = format!("{aviso} {ementa}");
        corpo = format!("{aviso}\n\n{corpo}");
    }
    let empresa = empresa_aberta(&ls[..inicio]);
    // "FICTÍCIA GERAÇÃO E TRANSMISSÃO S.A.": o kit partiria no "e" o nome da empresa, e a metade passaria por pessoa.
    let mut nomes = match empresa {
        Some(_) => Vec::new(),
        None => pessoas_abertas(&ls[..inicio]),
    };
    nomes.extend(pessoas_do_texto(&sem_fundo(&corpo)));
    let mut marcas = Marcas::default();
    let mut limpo = |t: &str| {
        let t = sem_dados_pessoais(&sem_fundo(t), &nomes).replace(MARCA_DO_FUNDO, "");
        mascarar(&marcas.tirar(&t), empresa.as_deref())
    };
    let [mut ementa, mut corpo] = [&ementa, &corpo].map(|t| limpo(t));
    marcas.fechar(&mut [&mut ementa, &mut corpo]);
    Ok(Lido { ementa, corpo })
}

/// As linhas do parecer, sem a moldura: a linha que, com os algarismos trocados, está em todas as páginas sai do alto e
/// do pé de cada uma (7 têm o cabeçalho da SEFAZ, o número da página ou o nome do auditor em todas). A virada de página
/// só é linha em branco quando a frase acabou.
fn linhas(texto: &str) -> Vec<Linha> {
    let chave = |l: &Linha| -> String {
        l.texto
            .chars()
            .map(|c| if c.is_ascii_digit() { '9' } else { c })
            .collect()
    };
    let paginas: Vec<Vec<Linha>> = texto
        .split('\u{c}')
        .filter(|p| !p.trim().is_empty())
        .map(|p| p.lines().map(Linha::nova).collect())
        .collect();
    let mut em_todas: HashSet<String> = HashSet::new();
    if paginas.len() >= 3 {
        em_todas = paginas[0].iter().map(chave).collect();
        for p in &paginas[1..] {
            let desta: HashSet<String> = p.iter().map(chave).collect();
            em_todas.retain(|c| desta.contains(c));
        }
    }
    let sai = |l: &Linha| l.vazia() || em_todas.contains(&chave(l));
    let mut out: Vec<Linha> = Vec::new();
    for p in &paginas {
        let Some(ini) = p.iter().position(|l| !sai(l)) else {
            continue;
        };
        let fim = p.iter().rposition(|l| !sai(l)).unwrap_or(ini);
        if let Some(ultima) = out.last()
            && (ultima.fecha()
                || (p[ini].recuo > ultima.recuo + RECUO_DE_PARAGRAFO
                    && !p[ini].texto.starts_with(char::is_lowercase)))
        {
            out.push(Linha::default());
        }
        out.extend_from_slice(&p[ini..=fim]);
    }
    out
}

/// A ementa do PDF, com a primeira e a última linha dela. Acha a da lista comparando só letras e números (a lista troca
/// traço e aspas por "¿"); quando o miolo difere, pelos 40 primeiros e os 40 últimos. A da lista vem cortada em 40 ("…"
/// ou "(...)"): aí a ementa vai até o fim do parágrafo. `None` também quando ela está no meio de uma frase do relatório
/// (a 12/2022).
fn ementa_no_texto(ls: &[Linha], da_lista: &str) -> Option<(String, usize, usize)> {
    const PONTA: usize = 40;
    let junta = |s: &str| -> Vec<char> {
        s.chars()
            .filter(|c| c.is_alphanumeric())
            .flat_map(char::to_lowercase)
            .collect()
    };
    let mut texto: Vec<char> = Vec::new();
    // A linha e a posição, nela, de cada caractere de `texto`.
    let mut onde: Vec<(usize, usize)> = Vec::new();
    for (i, l) in ls.iter().enumerate() {
        for (j, c) in l.texto.char_indices() {
            for c in junta(c.encode_utf8(&mut [0; 4])) {
                texto.push(c);
                onde.push((i, j));
            }
        }
    }
    let achar = |alvo: &[char], desde: usize| {
        texto[desde..]
            .windows(alvo.len())
            .position(|w| w == alvo)
            .map(|p| p + desde)
    };
    let procurada = junta(da_lista);
    if procurada.is_empty() {
        return None;
    }
    let (ini, fim) = match achar(&procurada, 0) {
        Some(p) => (p, p + procurada.len() - 1),
        None if procurada.len() > 2 * PONTA => {
            let ini = achar(&procurada[..PONTA], 0)?;
            let fim = achar(&procurada[procurada.len() - PONTA..], ini)? + PONTA - 1;
            if (fim + 1 - ini).abs_diff(procurada.len()) >= 120 {
                return None;
            }
            (ini, fim)
        }
        None => return None,
    };
    let (primeira, coluna) = onde[ini];
    let (antes, dela) = ls[primeira].texto.split_at(coluna);
    let rotulo = ROTULO.find(antes).map(|m| m.end());
    if rotulo.is_none()
        && (antes.contains(char::is_alphabetic) || dela.starts_with(char::is_lowercase))
    {
        return None;
    }
    let (mut ultima, coluna) = onde[fim];
    let cortada = da_lista.trim_end_matches(')').ends_with("...") || da_lista.ends_with('…');
    let resto = &ls[ultima].texto[coluna..];
    if cortada || resto.contains(' ') {
        while ls.get(ultima + 1).is_some_and(|l| !l.vazia()) {
            ultima += 1;
        }
    }
    let mut trecho = ls[primeira..=ultima].to_vec();
    trecho[0].texto = trecho[0].texto[rotulo.unwrap_or(0)..].to_string();
    Some((junto(&trecho, &palavras(ls)), primeira, ultima))
}

/// Onde o corpo acaba e onde as assinaturas começam. A primeira marca de assinatura, ou o nome antes do primeiro cargo;
/// e a data, se vem até 8 linhas antes.
fn fim(ls: &[Linha], inicio: usize) -> Option<(usize, usize)> {
    let uteis: Vec<usize> = (inicio..ls.len()).filter(|&i| !ls[i].vazia()).collect();
    let marca = uteis.iter().enumerate().find_map(|(k, &i)| {
        if ASSINATURA.is_match(&ls[i].texto) {
            return Some(k);
        }
        let nome = k.checked_sub(1)?;
        (CARGO.is_match(&ls[i].texto) && NOME.is_match(&ls[uteis[nome]].texto)).then_some(nome)
    })?;
    let data = (marca.saturating_sub(8)..marca)
        .rev()
        .find(|&k| DATA.is_match(&ls[uteis[k]].texto));
    let mut fim = data.unwrap_or(marca);
    // "Gerência de Tributação", sozinha na linha de cima da data.
    while fim > 0
        && ls[uteis[fim - 1]].texto.trim_end_matches([',', '.']) == "Gerência de Tributação"
    {
        fim -= 1;
    }
    Some((uteis[fim], uteis[marca]))
}

/// O nome da empresa que ficou aberto na linha "INTERESSADO:" (a 7/2022). O setor da SEFAZ, nas internas, não é empresa.
fn empresa_aberta(cabecalho: &[Linha]) -> Option<String> {
    static INTERESSADO: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"(?i)^INTERESSAD[OA]\s*:\s*(.+\b(?:S\s?[./]\s?A|LTDA|EIRELI|EPP|ME))\.?$")
            .unwrap()
    });
    cabecalho
        .iter()
        .find_map(|l| INTERESSADO.captures(&l.texto).map(|c| c[1].to_string()))
}

/// A pessoa que ficou aberta na linha "INTERESSADO:", que nas internas traz o setor da SEFAZ.
fn pessoas_abertas(cabecalho: &[Linha]) -> Vec<Regex> {
    static INTERESSADO: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"(?i)^INTERESSAD[OA]\s*:\s*(.+)$").unwrap());
    static SETOR: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"(?i)\b(?:SEFAZ|SURE|superintend|ger[êe]nci|diretori|chefi|(?:sub)?setor|coordena|assessori|n[úu]cleo|corregedori|comiss|grupo|gabinete|departamento|se[çc][ãa]o)")
            .unwrap()
    });
    let valores = cabecalho.iter().filter_map(|l| {
        let valor = INTERESSADO.captures(&l.texto)?.get(1)?.as_str();
        (!SETOR.is_match(valor)).then_some(valor)
    });
    pessoas(valores)
}

/// Um caractere sem largura, que não existe no texto e parte a sequência de palavras que o kit leria como nome.
const MARCA_DO_FUNDO: char = '\u{200b}';

/// "Tem como donatário o FUNDO DE ARRENDAMENTO RESIDENCIAL" (a 23/2024): o kit tomaria o fundo público por uma pessoa e o
/// tiraria do texto todo. A marca depois de "fundo" o impede, e sai em seguida.
fn sem_fundo(texto: &str) -> String {
    static FUNDO: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)\bfundos?\b").unwrap());
    FUNDO
        .replace_all(texto, format!("${{0}}{MARCA_DO_FUNDO}"))
        .into_owned()
}

/// A inscrição estadual e a empresa do cabeçalho viram "XXXX", a marca do próprio portal (D-ALCON-7).
fn mascarar(texto: &str, empresa: Option<&str>) -> String {
    static INSCRICAO: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"(?i)\b((?:CACEAL|inscri[çc][ãa]o\s+estadual)\s*(?:n\s*[.º°o]+)?\s*:?\s*)\d[\d. ‐‑–-]{6,}\d\b")
            .unwrap()
    });
    let t = INSCRICAO.replace_all(texto, "${1}XXXX");
    match empresa {
        // "… S.A., atuando": o ponto da sigla vai junto.
        Some(nome) => t.replace(&format!("{nome}."), "XXXX").replace(nome, "XXXX"),
        None => t.into_owned(),
    }
}

const RECUO_DE_PARAGRAFO: usize = 3;
/// A folga na conta de caber mais uma palavra na linha: a fonte é proporcional, e a coluna do `-layout`, aproximada.
const FOLGA: usize = 10;

/// As linhas do PDF juntas em parágrafos. A linha em branco separa; dentro do bloco, a linha nova só continua a anterior
/// quando esta foi até a margem, e nenhuma das duas é de tabela nem a nova é um item. A que começa em minúscula no meio
/// de uma frase continua sempre.
fn paragrafos(ls: &[Linha]) -> String {
    static ITEM: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(
            r"^(?:\(?(?:[a-z]{1,2}|[ivxl]{3,4})\)|[IVXL]+\s*[-–—.)]|\d{1,3}(?:\.\d{1,2})*\s?[-–.)]+(?:\s|\p{L}|$)|\[\d+\]|[-–•]|§|(?:Art\.|Parágrafo|Quesito|Pergunta|Resposta|RESPOSTA|R:))",
        )
        .unwrap()
    });
    let palavras = palavras(ls);
    let mut out = String::new();
    let mut anterior: Option<&Linha> = None;
    for bloco in ls.split(Linha::vazia).filter(|b| !b.is_empty()) {
        let margem = bloco.iter().map(|l| l.fim).max().unwrap_or(0);
        for (i, l) in bloco.iter().enumerate() {
            let item = ITEM.is_match(&l.texto);
            if let Some(a) = anterior {
                let palavra = l.texto.split(' ').next().unwrap_or("").chars().count();
                if l.texto.starts_with(char::is_lowercase) && !item && !a.fecha() {
                    emendar(&mut out, &l.texto, &palavras);
                } else if i == 0 {
                    out.push_str("\n\n");
                } else if item
                    || a.vao
                    || l.vao
                    || a.fim + 1 + palavra + FOLGA <= margem
                    || (a.fecha() && l.recuo > a.recuo + RECUO_DE_PARAGRAFO)
                {
                    out.push('\n');
                } else {
                    out.push(' ');
                }
            }
            out.push_str(&l.texto);
            anterior = Some(l);
        }
    }
    out
}

/// As palavras do texto, em minúsculas; a composta ("argilo-arenoso") é uma só.
fn palavras(ls: &[Linha]) -> HashSet<String> {
    ls.iter()
        .flat_map(|l| l.texto.split(|c: char| !c.is_alphanumeric() && c != '-'))
        .map(str::to_lowercase)
        .collect()
}

/// O espaço antes da linha que continua a frase, menos quando a anterior acaba em hífen: "matérias-" / "primas" fica com
/// ele, e "enquadramen-" / "to" o perde, se a palavra inteira aparece noutro ponto do texto, e a composta, não ("NF-" /
/// "e").
fn emendar(out: &mut String, proxima: &str, palavras: &HashSet<String>) {
    let Some(antes) = out
        .strip_suffix('-')
        .filter(|s| s.ends_with(char::is_alphanumeric))
    else {
        out.push(' ');
        return;
    };
    let limite = |c: char| !c.is_alphanumeric();
    let inicio = antes.rsplit(limite).next().unwrap_or_default();
    let resto = proxima.split(limite).next().unwrap_or_default();
    let ha = |ligacao: &str| palavras.contains(&format!("{inicio}{ligacao}{resto}").to_lowercase());
    if ha("") && !ha("-") {
        out.pop();
    }
}

/// As linhas numa só.
fn junto(ls: &[Linha], palavras: &HashSet<String>) -> String {
    let mut out = String::new();
    for l in ls.iter().filter(|l| !l.vazia()) {
        if !out.is_empty() {
            emendar(&mut out, &l.texto, palavras);
        }
        out.push_str(&l.texto);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Trechos dos pareceres do portal, com números, nomes e empresas trocados por fictícios.
    const ALTO: &str = "                          ESTADO DE ALAGOAS
                 SECRETARIA DE ESTADO DA FAZENDA
                      Gerência de Tributação

PROCESSO N.º SEI: XXXXXXXXXX
INTERESSADA: XXXXXXXXXXXXXXXXXX
CNPJ: XXXXXXXXXXXX

PARECER GTR N.º XXXXXX

";
    const EMENTA: &str =
        "                  EMENTA: CONSULTA FISCAL. ICMS – DIFERIMENTO. 1. Aquisição
                  interestadual de “energia”. 2. Impossibilidade.

";
    const RELATO: &str = "I – DO RELATÓRIO

Trata-se de Consulta Fiscal sobre a aplicação da legislação tributária estadual, na qual a
Interessada busca resposta sobre o alcance do diferimento do ICMS previsto no Decreto nº
38.394/2000, no que tange às aquisições interestaduais de energia elétrica destinadas ao seu
processo industrial, de acordo com a petição.

É o relatório. Resposta: o diferimento restringe-se às aquisições internas, por força da
interpretação literal do art. 111 do Código Tributário Nacional.

";
    const FECHO: &str = "É como penso. À consideração superior.

Gerência de Tributação
Maceió/AL, na data da assinatura.
____________________________
Fulano de Tal Exemplo
Auditor Fiscal da Receita Estadual

De acordo:
Aprovo o parecer exarado e encaminho os autos.

Beltrana Modelo
Gerente de Tributação
";
    const DA_LISTA: &str = "CONSULTA FISCAL. ICMS ¿ DIFERIMENTO. 1. Aquisição interestadual de ¿energia¿. 2. Impossibilidade.";

    const ID: (u32, u32) = (999, 2026);

    fn pdf(texto: &str) -> Documento {
        Documento {
            nome: String::new(),
            texto: Some(texto.to_string()),
        }
    }

    fn lido(texto: &str, da_lista: &str) -> Lido {
        ler(ID, &pdf(texto), da_lista).unwrap()
    }

    #[test]
    fn o_parecer_comum_sai_sem_cabecalho_nem_assinaturas() {
        let l = lido(&format!("{ALTO}{EMENTA}{RELATO}{FECHO}"), DA_LISTA);
        assert_eq!(
            l.ementa,
            "CONSULTA FISCAL. ICMS – DIFERIMENTO. 1. Aquisição interestadual de “energia”. 2. Impossibilidade."
        );
        assert!(
            l.corpo
                .starts_with("I – DO RELATÓRIO\n\nTrata-se de Consulta"),
            "{}",
            l.corpo
        );
        assert!(
            l.corpo
                .ends_with("Nacional.\n\nÉ como penso. À consideração superior."),
            "{}",
            l.corpo
        );
    }

    #[test]
    fn a_ementa_cortada_na_lista_vai_ate_o_fim_do_paragrafo_do_pdf() {
        for marca in ["...", ",(...)", "…"] {
            let l = lido(
                &format!("{ALTO}{EMENTA}{RELATO}{FECHO}"),
                &format!("CONSULTA FISCAL. ICMS ¿ DIFERIMENTO. 1. Aquisição{marca}"),
            );
            assert!(
                l.ementa.ends_with("“energia”. 2. Impossibilidade."),
                "{marca}: {}",
                l.ementa
            );
            assert!(l.corpo.starts_with("I – DO RELATÓRIO"));
        }
    }

    #[test]
    fn a_ementa_continua_na_pagina_seguinte_mesmo_com_outro_recuo() {
        let partida =
            "EMENTA: CONSULTA FISCAL. ICMS – DIFERIMENTO. 1. Aquisição que não se confunde
\u{c}                         com a do processo indus-
trial.

";
        let l = lido(
            &format!("{ALTO}{partida}{RELATO}{FECHO}"),
            "CONSULTA FISCAL. ICMS ¿ DIFERIMENTO. 1. Aqui...",
        );
        assert!(
            l.ementa
                .ends_with("não se confunde com a do processo industrial."),
            "{}",
            l.ementa
        );
    }

    #[test]
    fn a_ementa_inteira_acaba_na_linha_dela_mesmo_sem_linha_em_branco() {
        // A 13/2021: o corpo vem colado, e a primeira linha dele tem "INTERESSADO:".
        let colada = "EMENTA: Consulta Fiscal. A ação fiscal é procedente.
1. INTERESSADO: Setor de Exemplo da SEFAZ.
";
        let l = lido(
            &format!("{ALTO}{colada}{RELATO}{FECHO}"),
            "Consulta Fiscal. A ação fiscal é procedente.",
        );
        assert_eq!(l.ementa, "Consulta Fiscal. A ação fiscal é procedente.");
        assert!(
            l.corpo.starts_with("1. INTERESSADO: Setor de Exemplo"),
            "{}",
            l.corpo
        );
    }

    #[test]
    fn a_ementa_com_o_miolo_diferente_e_achada_pelas_pontas() {
        let pdf = "EMENTA: ICMS – CONSULTA FISCAL. Questionamento quanto à obrigação do § 5⁰ do atacadista \
                   credenciado de reter o imposto devido.\n\n";
        let l = lido(
            &format!("{ALTO}{pdf}{RELATO}{FECHO}"),
            "ICMS ¿ CONSULTA FISCAL. Questionamento quanto à obrigação do § 5¿ do atacadista credenciado de \
             reter o imposto devido.",
        );
        assert!(l.ementa.contains("§ 5⁰ do atacadista"), "{}", l.ementa);
    }

    #[test]
    fn a_ementa_no_meio_da_frase_do_relatorio_nao_corta_a_frase() {
        // A 12/2022, e a mesma frase com a quebra de linha antes da ementa.
        for ementa in ["\nesclarecimentos", " Esclarecimentos"] {
            let corrido = format!(
                "Tratam os autos de Consulta Fiscal apresentada pela empresa XXXX, que vem solicitar{ementa} sobre operações com autopeças.\n\n"
            );
            let l = lido(
                &format!("{ALTO}{corrido}{RELATO}{FECHO}"),
                "Esclarecimentos sobre operações com autopeças.",
            );
            assert_eq!(l.ementa, "Esclarecimentos sobre operações com autopeças.");
            assert!(
                l.corpo.starts_with("Tratam os autos de Consulta Fiscal"),
                "{}",
                l.corpo
            );
        }
    }

    #[test]
    fn sem_a_ementa_no_texto_o_corpo_comeca_depois_do_cabecalho() {
        // As 5/2021 e 4/2020, de um formulário antigo.
        let alto = "       GOVERNO DO ESTADO           SECRETARIA DE ESTADO
PARECER GET Nº: xxxxx      PROCESSO SF Nº: xxxxxxxxxxxx
INTERESSADO: xxxxxxxxxxxxxxxxxxxxxxxx
CONTRIBUINTE: (x) Pessoa Jurídica ( ) Pessoa Natural
CPF: xxxxxxxxxxxx             CACEAL: N/A
ENDEREÇO: xxxxxxxxxxxxxxxxxxxxxxxxxx
DOCUMENTAÇÃO APRESENTADA:
(x) Requerimento assinado

";
        let l = lido(&format!("{alto}{RELATO}{FECHO}"), "EMENTA: Outra redação.");
        assert_eq!(l.ementa, "Outra redação.");
        assert!(
            l.corpo
                .starts_with("DOCUMENTAÇÃO APRESENTADA:\n(x) Requerimento"),
            "{}",
            l.corpo
        );
        assert_eq!(
            ler(ID, &pdf(&format!("{RELATO}{FECHO}")), "Outra redação."),
            Err("sem a ementa nem a linha do número do parecer".to_string())
        );
    }

    #[test]
    fn o_numero_do_parecer_depois_da_ementa_sai() {
        let l = lido(
            &format!("{ALTO}{EMENTA}PARECER GTR nº38/2025\n\n{RELATO}{FECHO}"),
            DA_LISTA,
        );
        assert!(l.corpo.starts_with("I – DO RELATÓRIO"), "{}", l.corpo);
    }

    #[test]
    fn o_aviso_de_nulidade_abre_a_ementa_e_o_corpo() {
        // A 5/2026.
        let aviso = "   PARECER NULO CONFORME SOLUÇÃO DE CONSULTA N.º 999/2026,
   PUBLICADA NO DOEAL EM 01/02/2026.

";
        let l = lido(&format!("{aviso}{ALTO}{EMENTA}{RELATO}{FECHO}"), DA_LISTA);
        let junto = "PARECER NULO CONFORME SOLUÇÃO DE CONSULTA N.º 999/2026, PUBLICADA NO DOEAL EM 01/02/2026.";
        assert!(
            l.ementa.starts_with(&format!("{junto} CONSULTA FISCAL.")),
            "{}",
            l.ementa
        );
        assert!(
            l.corpo.starts_with(&format!("{junto}\n\nI – DO RELATÓRIO")),
            "{}",
            l.corpo
        );
    }

    #[test]
    fn o_fim_sem_data_e_o_nome_antes_do_primeiro_cargo() {
        // As 349/2026 e 177/2026: nem data nem "De acordo" antes de quem assina.
        let fecho = "É o entendimento, à superior consideração.

Fulano de Tal Exemplo
Auditor Fiscal

De acordo. Aprovo o entendimento.
";
        let l = lido(&format!("{ALTO}{EMENTA}{RELATO}{fecho}"), DA_LISTA);
        assert!(l.corpo.ends_with("à superior consideração."), "{}", l.corpo);
    }

    #[test]
    fn a_data_quebrada_em_duas_linhas_tambem_fecha_o_corpo() {
        // As 5/2021 e 4/2020.
        let fecho = "É o parecer.

     Gerência de Tributação, em Maceió/AL, 8 de fevereiro
de 2021.


                Fulano de Tal Exemplo
                     Gerente de Tributação
";
        let l = lido(&format!("{ALTO}{EMENTA}{RELATO}{fecho}"), DA_LISTA);
        assert!(l.corpo.ends_with("É o parecer."), "{}", l.corpo);
    }

    #[test]
    fn a_linha_que_comeca_com_de_acordo_em_minuscula_ou_sem_ponto_nao_fecha_o_corpo() {
        let meio = "O pedido não está
de acordo.

De acordo com o art. 58 da Lei nº 6.771/2006, a consulta não suspende o prazo do imposto.

";
        let l = lido(&format!("{ALTO}{EMENTA}{meio}{RELATO}{FECHO}"), DA_LISTA);
        assert!(
            l.corpo.contains("Código Tributário Nacional"),
            "{}",
            l.corpo
        );
    }

    #[test]
    fn sem_fim_sem_texto_ou_curto_demais_vai_para_a_lista() {
        assert_eq!(
            ler(ID, &pdf(&format!("{ALTO}{EMENTA}{RELATO}")), DA_LISTA),
            Err("sem a data nem as assinaturas no fim".to_string())
        );
        assert_eq!(
            ler(ID, &pdf(" \n\u{c}"), DA_LISTA),
            Err("o PDF não tem texto".to_string())
        );
        assert_eq!(
            ler(ID, &pdf(&format!("{ALTO}{EMENTA}{FECHO}")), DA_LISTA),
            Err("o corpo recortado tem menos de 300 caracteres".to_string())
        );
    }

    #[test]
    fn o_corpo_cortado_no_meio_por_uma_falsa_assinatura_vai_para_a_lista() {
        // Uma linha que quebra antes de "documento assinado eletronicamente": o resto do parecer sairia sem aviso.
        let meio = "A nota fiscal eletrônica é o
documento assinado eletronicamente pelo emitente, na forma do Ajuste SINIEF.

";
        let resto = RELATO.repeat(4);
        assert_eq!(
            ler(
                ID,
                &pdf(&format!(
                    "{ALTO}{EMENTA}{RELATO}{meio}{resto}{FECHO}[1] Art. 204.\n"
                )),
                DA_LISTA
            ),
            Err(
                "2276 caracteres depois das assinaturas: o corpo pode ter sido cortado antes do fim"
                    .to_string()
            )
        );
    }

    #[test]
    fn as_notas_depois_das_assinaturas_voltam_sem_o_rodape_do_sei() {
        for nota in [
            "[1] Art. 204. A consulta será escrita.",
            "1 Lei Complementar nº 194/2022:",
        ] {
            let l = lido(
                &format!(
                    "{ALTO}{EMENTA}{RELATO}{FECHO}{nota}
(grifou-se)

   Documento assinado eletronicamente por Fulano de Tal Exemplo, Auditor Fiscal
Criado por 00000000191, versão 31 por 00000000191 em 19/08/2021 10:59:32.
"
                ),
                DA_LISTA,
            );
            assert!(
                l.corpo
                    .ends_with(&format!("superior.\n\n{nota} (grifou-se)")),
                "{}",
                l.corpo
            );
        }
        let l = lido(
            &format!(
                "{ALTO}{EMENTA}{RELATO}{FECHO}[1] Art. 204.\nCriado por 00000000191, versão 3."
            ),
            DA_LISTA,
        );
        assert!(l.corpo.ends_with("[1] Art. 204."), "{}", l.corpo);
    }

    #[test]
    fn a_moldura_de_cada_pagina_sai_e_a_frase_atravessa_a_pagina() {
        let pagina = |n: u32, miolo: &str| {
            format!(
                "   ESTADO DE ALAGOAS\n\n{miolo}\n\n{n} Processo nº XXXX – Consulta Fiscal\n  Fulano de Tal – AFRE VIII\n\u{c}"
            )
        };
        let ls = linhas(&format!(
            "{}{}{}",
            pagina(1, "O regime de substituição"),
            pagina(2, "tributária não se aplica."),
            pagina(3, "É o parecer.")
        ));
        assert_eq!(
            paragrafos(&ls),
            "O regime de substituição tributária não se aplica.\n\nÉ o parecer."
        );
        // Com duas páginas, a linha repetida pode ser do texto.
        assert_eq!(
            paragrafos(&linhas("(...)\nUm.\n\u{c}(...)\nDois.")),
            "(...) Um.\n\n(...) Dois."
        );
    }

    #[test]
    fn a_inscricao_vira_xxxx_e_as_normas_ficam() {
        assert_eq!(
            mascarar(
                "inscrita com a Inscrição Estadual n.º 24000000-0, (CACEAL n.º 240000000); Decreto n.º 25.370/2013, \
                 CACEAL, item 21 e inscrição estadual, conforme § 9º",
                None
            ),
            "inscrita com a Inscrição Estadual n.º XXXX, (CACEAL n.º XXXX); Decreto n.º 25.370/2013, CACEAL, item 21 \
             e inscrição estadual, conforme § 9º"
        );
        // O número do item seguinte não faz parte da inscrição.
        assert_eq!(
            mascarar("CACEAL n.º 240000000\n\n2. Assim", None),
            "CACEAL n.º XXXX\n\n2. Assim"
        );
    }

    /// Os portais escrevem alguns CNPJ com o hífen U+2010.
    #[test]
    fn o_cpf_e_o_cnpj_ganham_a_mesma_marca_na_ementa_e_no_corpo() {
        let ementa = "EMENTA: CONSULTA FISCAL. Isenção para o CNPJ 11.222.333/0001‐81.\n\n";
        // A filial vem antes, e a conta é uma só. A regra da inscrição não leva um pedaço do CNPJ.
        let meio = "1. A filial, inscrição estadual nº 11.444.777/0001-61, a consulente, CNPJ n.º 11.222.333/0001- 81, e o \
                    sócio, CPF 529.982.247-25, perguntam.\n\n";
        let l = lido(
            &format!("{ALTO}{ementa}{meio}{RELATO}{FECHO}"),
            "CONSULTA FISCAL. Isenção para...",
        );
        assert_eq!(l.ementa, "CONSULTA FISCAL. Isenção para o CNPJ [CNPJ 1].");
        assert!(
            l.corpo.contains(
                "nº [CNPJ 2], a consulente, CNPJ n.º [CNPJ 1], e o sócio, CPF [CPF 1], perguntam."
            ),
            "{}",
            l.corpo
        );
    }

    #[test]
    fn o_nome_de_pessoa_e_a_placa_saem_e_o_setor_o_fundo_e_o_servidor_ficam() {
        let meio = "1. Fulano de Tal Modelo consulta a Superintendência de Exemplo sobre o veículo de placa ABC1D23, do \
                    sócio Beltrano Exemplo da Silva.

2. Consta como donatário o FUNDO DE EXEMPLO RESIDENCIAL, segundo a Auditora Fiscal Sicrana Exemplo de Souza.

";
        let com = |interessado: &str| {
            let alto = ALTO.replace("XXXXXXXXXXXXXXXXXX\nCNPJ", &format!("{interessado}\nCNPJ"));
            let ementa = "EMENTA: CONSULTA FISCAL. Isenção para FULANO DE TAL MODELO e Beltrano Exemplo da Silva.\n\n";
            lido(
                &format!("{alto}{ementa}{meio}{RELATO}{FECHO}"),
                "CONSULTA FISCAL. Isenção para...",
            )
        };
        let l = com("FULANO DE TAL MODELO");
        assert_eq!(
            l.ementa,
            "CONSULTA FISCAL. Isenção para [NOME OMITIDO] e [NOME OMITIDO]."
        );
        assert!(
            l.corpo.starts_with(
                "1. [NOME OMITIDO] consulta a Superintendência de Exemplo sobre o veículo de placa [PLACA OMITIDA], do \
                 sócio [NOME OMITIDO].\n\n2. Consta como donatário o FUNDO DE EXEMPLO RESIDENCIAL, segundo a Auditora Fiscal \
                 Sicrana Exemplo de Souza.\n\nI – DO"
            ),
            "{}",
            l.corpo
        );
        // Nas internas, quem pergunta é um setor da SEFAZ.
        let l = com("Superintendência de Exemplo");
        assert!(
            l.corpo
                .starts_with("1. Fulano de Tal Modelo consulta a Superintendência de Exemplo"),
            "{}",
            l.corpo
        );
    }

    #[test]
    fn a_empresa_aberta_no_cabecalho_sai_do_texto_todo_e_o_setor_da_sefaz_fica() {
        // A 7/2022, em HTML.
        let html = |interessado: &str| {
            let corpo = "A consulta trata da alíquota do ICMS nas operações com energia elétrica. "
                .repeat(6);
            let v = json!({ "arquivo": null, "documento": { "listaParticaoDocumento": [{ "textoConteudo": format!(
                "<p><strong>INTERESSADO: {interessado}</strong></p><p>PARECER GTR N&ordm; 999/2022</p>\
                 <p>EMENTA: ICMS &ndash; CONSULTA FISCAL.</p><p>1. Consulta de {interessado}, deste Estado.</p>\
                 <p>{corpo}</p><p>Macei&oacute; (AL), 25 de agosto de 2022.</p><p>FULANO DE TAL</p>\
                 <p>Auditor Fiscal da Receita Estadual</p>") }] } });
            ler(
                ID,
                &documento(&v.to_string()).unwrap(),
                "ICMS ¿ CONSULTA FISCAL.",
            )
            .unwrap()
        };
        let l = html("FICTÍCIA GERAÇÃO E TRANSMISSÃO S.A.");
        assert_eq!(l.ementa, "ICMS – CONSULTA FISCAL.");
        assert!(
            l.corpo
                .starts_with("1. Consulta de XXXX, deste Estado.\n\nA consulta trata"),
            "{}",
            l.corpo
        );
        assert!(l.corpo.ends_with("energia elétrica."), "{}", l.corpo);
        assert!(
            html("Setor de Exemplo da SEFAZ")
                .corpo
                .starts_with("1. Consulta de Setor de Exemplo da SEFAZ,")
        );
    }

    #[test]
    fn a_consulta_so_com_a_ementa_a_repete_no_corpo_e_a_resposta_estranha_e_erro() {
        // A 6/2022.
        let d = documento(r#"{"arquivo":null,"documento":{"listaParticaoDocumento":[]}}"#).unwrap();
        assert_eq!(d.texto, None);
        let l = ler(SO_A_EMENTA, &d, "ICMS. Fatos genéricos.").unwrap();
        assert_eq!(
            (l.ementa.as_str(), l.corpo.as_str()),
            ("ICMS. Fatos genéricos.", "ICMS. Fatos genéricos.")
        );
        // Noutra consulta, o arquivo pode ainda não ter subido.
        assert_eq!(
            ler(ID, &d, "ICMS. Fatos genéricos."),
            Err("o portal só traz a ementa, sem o parecer".to_string())
        );
        assert!(documento(r#"{"arquivo":null,"documento":null}"#).is_err());
        assert!(documento(r#"{"arquivo":{"base64":"PGh0bWw+","nomeArquivo":"x.pdf"}}"#).is_err());
        assert!(documento("<html>").is_err());
    }

    #[test]
    fn o_nome_do_arquivo_corrige_o_numero_e_o_ano_de_janeiro() {
        let item = |numero, ano, mes| Item {
            numero,
            ano,
            mes,
            ementa: String::new(),
            chave: String::new(),
        };
        let id = |i: Item, nome: &str| identidade(&i, nome);
        assert_eq!(
            id(
                item(349, 2026, 12),
                "EMENTA SURE N.º 349-26 PAR 1-26 - X.pdf"
            ),
            ((349, 2026), None)
        );
        assert_eq!(id(item(7, 2022, 8), ""), ((7, 2022), None));
        assert_eq!(
            id(item(622, 2022, 10), "Consulta 011 PAR 622-22 - X.pdf").0,
            (11, 2022)
        );
        assert_eq!(
            id(
                item(292, 2026, 1),
                "EMENTA SURE N.º 292-25 PAR 405-25 - X.pdf"
            )
            .0,
            (292, 2025)
        );
        // Em abril de 2025, no meio da sequência de 2025: erro do nome.
        let (fica, aviso) = id(
            item(78, 2025, 4),
            "EMENTA SURE N.º 78-24 PAR 118-25 - X.pdf",
        );
        assert_eq!(fica, (78, 2025));
        assert_eq!(
            aviso.as_deref(),
            Some("o nome do arquivo diz 78/2024; fica 78/2025")
        );
    }

    #[test]
    fn a_consulta_que_outra_anula_leva_o_aviso_que_o_pdf_dela_nao_traz() {
        let nome = "EMENTA SURE N.º 280-26 PAR 219-26 - CONSULTA FISCAL - X.pdf";
        assert_eq!(parecer_do_nome(nome), Some((219, 2026)));
        let antigo = "Consulta 012 PAR 025-2021 X.pdf";
        assert_eq!(parecer_do_nome(antigo), Some((25, 2021)));
        assert_eq!(parecer_do_nome("Consulta 013 PAR S-N - X.pdf"), None);

        let item = Item {
            numero: 0,
            ano: 0,
            mes: 0,
            ementa: String::new(),
            chave: String::new(),
        };
        let lida = |id, ementa: &str| {
            let l = Lido {
                ementa: ementa.into(),
                corpo: "I – DO RELATÓRIO".into(),
            };
            (&item, titulo(id), l)
        };
        let ja_avisada = "PARECER NULO CONFORME SOLUÇÃO DE CONSULTA N.º 960/2026, DE X. ICMS.";
        let mut lidos = vec![
            lida((980, 2026), "ICMS. 1. Diferimento."),
            lida((905, 2026), ja_avisada),
            lida(
                (996, 2026),
                "CONSULTA. NULIDADE DO PARECER GTR N.º 919/2026. ICMS.",
            ),
            lida((960, 2026), "NULIDADE DO PARECER GTR Nº 954/2025."),
            lida((970, 2026), "Nulidade do Parecer GTR n.º 1/2019."),
            lida((971, 2026), "ICMS. Confirma o Parecer GTR n.º 918/2026."),
        ];
        let pareceres = HashMap::from([
            ((918, 2026), titulo((971, 2026))),
            ((919, 2026), titulo((980, 2026))),
            ((954, 2025), titulo((905, 2026))),
        ]);
        let ditos = avisar_nulos(&mut lidos, &pareceres);

        let aviso = "PARECER NULO CONFORME SOLUÇÃO DE CONSULTA N.º 996/2026.";
        assert_eq!(lidos[0].2.ementa, format!("{aviso} ICMS. 1. Diferimento."));
        assert_eq!(lidos[0].2.corpo, format!("{aviso}\n\nI – DO RELATÓRIO"));
        assert_eq!(lidos[1].2.ementa, ja_avisada);
        assert!(
            lidos[2..]
                .iter()
                .all(|(_, _, l)| l.corpo == "I – DO RELATÓRIO")
        );
        assert_eq!(ditos.len(), 2, "{ditos:?}");
        assert!(ditos[1].contains("Parecer GTR nº 1/2019"), "{ditos:?}");
    }

    #[test]
    fn a_pagina_da_lista_da_os_campos_e_a_chave_codificada() {
        let pagina = r#"{"documentos":[{"numeroDocumento":349,"dataPublicacao":"2026-12-22",
            "textoEmenta":" 1 Consulta  Fiscal. ","link":{"acess":"1","key":"Aa+b/9zZ0="}}]}"#;
        let itens = ler_pagina(pagina).unwrap();
        assert_eq!(
            (itens[0].numero, itens[0].ano, itens[0].mes),
            (349, 2026, 12)
        );
        assert_eq!(itens[0].ementa, "1 Consulta Fiscal.");
        assert!(
            itens[0]
                .link()
                .ends_with("visualizar-documento?acess=1&key=Aa%2Bb%2F9zZ0%3D")
        );
        assert!(
            itens[0]
                .url()
                .ends_with("visualizarDocumento?acess=1&key=Aa%252Bb%252F9zZ0%253D")
        );
        assert_eq!(ler_pagina(r#"{"documentos":[]}"#).unwrap(), vec![]);
        assert!(ler_pagina(r#"{"erro":"x"}"#).is_err());
        assert!(ler_pagina(&pagina.replace("Aa+b/9zZ0=", "")).is_err());
    }

    #[test]
    fn a_lista_que_andou_durante_a_leitura_nao_repete_a_consulta() {
        let dir = std::env::temp_dir().join(format!("al-lista-{}", std::process::id()));
        let dir_str = dir.to_str().unwrap();
        let paginas: [&[&str]; 3] = [&["a", "b"], &["b", "c"], &[]];
        for (n, chaves) in paginas.iter().enumerate() {
            let documentos: Vec<Value> = chaves
                .iter()
                .map(|c| json!({ "numeroDocumento": 1, "dataPublicacao": "2026-12-22", "link": { "key": c } }))
                .collect();
            let url = format!("{API}/administrativo/documento/consultar?pagina={}", n + 1);
            let pagina = json!({ "documentos": documentos }).to_string();
            cache::write(dir_str, "consultas", &url, &pagina);
        }
        let itens = listar(None, dir_str);
        std::fs::remove_dir_all(&dir).unwrap();
        let chaves: Vec<String> = itens.unwrap().into_iter().map(|i| i.chave).collect();
        assert_eq!(chaves, ["a", "b", "c"]);
    }

    #[test]
    fn a_resposta_sem_texto_ou_pela_metade_e_pedida_outra_vez() {
        let dir = std::env::temp_dir().join(format!("al-guardado-{}", std::process::id()));
        let dir_str = dir.to_str().unwrap();
        let com = |json: &str, com_rede| {
            cache::write(dir_str, "consultas", "u", json);
            guardado(dir_str, "u", com_rede)
        };
        let nome = |d: Option<Documento>| d.map(|d| d.nome);
        let x = || Some("x.pdf".to_string());
        assert_eq!(nome(com(r#"{"nome":"x.pdf","texto":"Um."}"#, true)), x());
        assert_eq!(nome(com(r#"{"nome":"x.pdf","texto":null}"#, true)), None);
        assert_eq!(nome(com(r#"{"nome":"x.pdf","texto":" \n"}"#, true)), None);
        assert_eq!(nome(com(r#"{"nome":"x.pdf","texto":null}"#, false)), x());
        assert_eq!(nome(com(r#"{"nome":"x.pdf","tex"#, false)), None);
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn o_mesmo_titulo_com_dois_links_e_repetido() {
        let c = |t: &str, l: &str| (t.to_string(), l.to_string());
        assert_eq!(
            repetidos(
                [
                    c("nº 8/2024", "a"),
                    c("nº 9/2024", "b"),
                    c("nº 8/2024", "c")
                ]
                .into_iter()
            ),
            vec!["  nº 8/2024: a e c"]
        );
    }

    #[test]
    fn as_linhas_do_pdf_viram_paragrafos() {
        let ls: Vec<Linha> =
            "Conforme o Decreto n.º 90.309 e o enquadramento, os produtos do Decreto n.º
25.370/2013 têm o enquadramen-
to como matérias-
primas da indústria, nestes termos:
a) os produtos classificados na posição citada no pedido da interessada;
b) os demais.
Título curto
A frase seguinte começa outra linha, porque a de cima não foi até a margem do texto.

Incidem os encargos legais, que são a atualização monetária e os juros de
mora) devidos no caso, contados do prazo legal previsto de 12
(doze) meses, com a NF-
e do produto argilo-
arenoso, não o argiloarenoso, mas o argilo-arenoso da NFe e da NF-e.

NCM         Descrição
1806        Chocolate"
                .lines()
                .map(Linha::nova)
                .collect();
        assert_eq!(
            paragrafos(&ls),
            "Conforme o Decreto n.º 90.309 e o enquadramento, os produtos do Decreto n.º 25.370/2013 têm o \
             enquadramento como matérias-primas da indústria, nestes termos:\na) os produtos classificados na \
             posição citada no pedido da interessada;\nb) os demais.\nTítulo curto\nA frase seguinte começa \
             outra linha, porque a de cima não foi até a margem do texto.\n\nIncidem os encargos legais, que são \
             a atualização monetária e os juros de mora) devidos no caso, contados do prazo legal previsto de 12 (doze) meses, com a NF-e do produto \
             argilo-arenoso, não o argiloarenoso, mas o argilo-arenoso da NFe e da NF-e.\n\n\
             NCM Descrição\n1806 Chocolate"
        );
    }
}
