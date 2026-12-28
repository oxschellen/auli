//! consultas — as Soluções de Consulta e as Declarações de Ineficácia da COTRI (Coordenação de Tributação) da Secretaria
//! de Estado de Economia do Distrito Federal. Estudo e decisões D-DFCON-1..11: `docs/ESTUDO-DF-Consultas.md`.
//!
//! FONTE (D-DFCON-4) — a API em JSON da página "Informações Tributárias" da Receita (`ww1.receita.fazenda.df.gov.br`): um
//! POST por tipo e ano devolve a lista com o texto completo de cada documento, exportado do Word. É outro servidor que o
//! dos serviços e dos acórdãos, e aceita o `ureq`. O 503 é passageiro, mas já durou mais de um minuto: a espera entre as
//! tentativas cresce.
//!
//! RECORTE (D-DFCON-1..3) — o ano do número, de 2020 em diante, nos tipos 24 (solução) e 23 (ineficácia). As declarações de
//! inadmissibilidade, que recusam a consulta sem responder, ficam de fora.
//!
//! IDENTIDADE (D-DFCON-5) — (tipo, número, ano) da API. O tipo tem de ser o do título no texto: em 25/12/2026, 5
//! registros traziam o texto de outro documento, e ficam de fora com aviso. O número do título que não confere só avisa
//! (a ineficácia 4/2023 se intitula 04/2022).
//!
//! DOCUMENTO (D-DFCON-6..10) — título `Solução de Consulta COTRI nº 24/2026` ou `Declaração de Ineficácia COTRI nº 3/2024`;
//! `ementa` = o que fica entre as linhas do alto e o "Relatório"; `trilha` = o primeiro tributo da ementa; `link` = a
//! página do documento no site; `## corpo` = a publicação no DODF, o aviso de revogação ou de recurso que vem no alto, o
//! parecer (do "Relatório" até antes do "À consideração"), a decisão do coordenador e a observação da Receita. O nome e o
//! cargo de quem assina e as frases de praxe saem; a inscrição no CF/DF e o número de processo viram "(...)"; o CPF e o
//! CNPJ, `[CPF 1]` e `[CNPJ 1]` ([`Marcas`]); o nome de pessoa e a placa de veículo saem pelo kit (D-TARFDF-9). O `## resumo` é a sinopse do `auli-collections df
//! sinopse`.
//!
//! INCREMENTAL — as listas vão sempre à rede, inteiras, e o texto vem com elas; só se lê e se grava o documento que ainda
//! não tem `.md`.
//!
//! GUARDAS — antes de gravar, param a rodada: a lista que não é uma lista, a que bate no teto da API (200 linhas, que
//! ela corta sem avisar), a que traz outro tipo ou ano e a vazia de um ano fechado. O documento que o leitor não
//! reconhece e o número que a lista repete vão para uma lista, com o motivo.

use std::collections::HashSet;
use std::path::Path;
use std::sync::LazyLock;
use std::thread::sleep;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use anyhow::{Context, Result, bail};
use regex::{Captures, Regex};
use serde_json::{Value, json};

use auli_contract::mddoc::{self, DocHeader};
use auli_scraper_kit::html::{Opcoes, html_para_texto};
use auli_scraper_kit::http::{GetOpts, post_json};
use auli_scraper_kit::pessoais::{Marcas, pessoas_do_texto, sem_dados_pessoais};
use auli_scraper_kit::{cache, clean, docs};

const API: &str = "https://ww1.receita.fazenda.df.gov.br/WPI/api/informacoes-tributarias/informacoes-tributarias-consulta";
const PAGINA: &str = "https://ww1.receita.fazenda.df.gov.br/informacoes-tributarias/visualizar-informacoes-tributarias";
const DOCS_DIR: &str = "../data/df/docs/consultas";
const CACHE: &str = "consultas";
const ANO_MINIMO: u32 = 2020;
/// Os tipos da API que entram e o nome no título.
const TIPOS: [(u32, &str); 2] = [
    (24, "Solução de Consulta"),
    (23, "Declaração de Ineficácia"),
];
/// A API corta a resposta aqui, sem avisar.
const TETO: usize = 200;
/// Antes de cada pedido (D-FROTA-ROBOTS).
const CORTESIA: Duration = Duration::from_secs(1);

/// Um documento da lista.
#[derive(Debug, PartialEq)]
struct Registro {
    tipo: u32,
    numero: u32,
    ano: u32,
    /// `dd/mm/aaaa`; vale quando o texto não traz a linha da publicação.
    publicacao: String,
    html: String,
    observacao: String,
}

impl Registro {
    fn titulo(&self) -> String {
        let nome = TIPOS
            .iter()
            .find(|(t, _)| *t == self.tipo)
            .map_or("", |(_, n)| n);
        format!("{nome} COTRI nº {}/{}", self.numero, self.ano)
    }

    /// O endereço que o próprio site monta quando o leitor copia o link (D-DFCON-10).
    fn link(&self) -> String {
        format!(
            "{PAGINA}?CodigoTipo={}&Numero={}&Ano={}",
            self.tipo, self.numero, self.ano
        )
    }
}

#[derive(Debug, PartialEq)]
struct Lido {
    /// O número e o ano do título no texto, só para conferir.
    numero: u32,
    ano: u32,
    ementa: String,
    /// Vazia quando a ementa não cita nenhum tributo conhecido.
    trilha: String,
    corpo: String,
}

pub fn run(data_dir: &str, use_cache: bool) -> Result<()> {
    let agente = (!use_cache)
        .then(|| auli_scraper_kit::build_agent(crate::UA, Some(Duration::from_secs(60))));

    // 1) Todas as listas, antes de gravar qualquer documento.
    let corrente = ano_corrente();
    let mut registros = Vec::new();
    for (tipo, nome) in TIPOS {
        let antes = registros.len();
        for ano in ANO_MINIMO..=corrente {
            registros.extend(lista(agente.as_ref(), data_dir, tipo, ano, corrente)?);
        }
        println!(
            "📇 {nome}: {} de {ANO_MINIMO} a {corrente}.",
            registros.len() - antes
        );
    }

    // 2) Os que ainda não estão na árvore.
    let dir = Path::new(DOCS_DIR);
    std::fs::create_dir_all(dir).with_context(|| format!("criar {DOCS_DIR}"))?;
    let mut fora: Vec<String> = repetidos(&registros)
        .iter()
        .map(|t| format!("{t}: o número vem mais de uma vez na lista, e só um documento entra"))
        .collect();
    let total = registros.len();
    registros.retain(|r| {
        !dir.join(format!("{}.md", mddoc::slug(&r.titulo())))
            .exists()
    });
    let pulados = total - registros.len();
    let mut lote: Vec<(DocHeader, String)> = Vec::new();
    for r in &registros {
        let l = match ler(r) {
            Ok(l) => l,
            Err(motivo) => {
                fora.push(format!("{}: {motivo}", r.titulo()));
                continue;
            }
        };
        if (l.numero, l.ano) != (r.numero, r.ano) {
            println!(
                "  ↪️  {}: o título no texto diz {}/{}; vale o da API.",
                r.titulo(),
                l.numero,
                l.ano
            );
        }
        if l.trilha.is_empty() {
            println!(
                "  ⚠️  {}: a ementa não cita nenhum tributo conhecido; trilha vazia.",
                r.titulo()
            );
        }
        let mut h = mddoc::cabecalho_jurisprudencia(&r.titulo(), &l.ementa, &r.link());
        h.trilha = l.trilha;
        lote.push((h, l.corpo));
    }

    // 3) Os `.md` novos, pendentes de sinopse.
    let (criados, _) = mddoc::escrever_lote_se_ausente(dir, &lote)?;
    for f in &fora {
        eprintln!("  ⤫ {f}");
    }
    docs::relatar(dir, criados, pulados);
    if !fora.is_empty() {
        println!(
            "  {} documento(s) fora (lista acima). A próxima rodada os relê: se a Receita corrigir, entram.",
            fora.len()
        );
    }
    Ok(())
}

/// Os títulos que a lista repete: disputariam o mesmo arquivo, e o segundo documento sumiria sem aviso.
fn repetidos(registros: &[Registro]) -> Vec<String> {
    let mut vistos = HashSet::new();
    registros
        .iter()
        .map(Registro::titulo)
        .filter(|t| !vistos.insert(t.clone()))
        .collect()
}

/// O ano corrente (UTC), pela duração média do ano: perto da virada pode errar por horas, e aí a lista do ano que começa
/// vem vazia, que é aceita, ou entra na rodada seguinte.
fn ano_corrente() -> u32 {
    let segundos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_secs());
    1970 + (segundos / 31_556_952) as u32
}

// ───────────────────────────── a lista ─────────────────────────────

/// A lista de um tipo e ano: da rede ou, no `--usecache`, do cache. Só vai para o cache depois de conferida.
fn lista(
    agente: Option<&ureq::Agent>,
    data_dir: &str,
    tipo: u32,
    ano: u32,
    corrente: u32,
) -> Result<Vec<Registro>> {
    let chave = format!("{API}?CodigoTipo={tipo}&Ano={ano}");
    let Some(agente) = agente else {
        let texto = cache::read(data_dir, CACHE, &chave)
            .with_context(|| format!("cache miss para {chave} (modo --usecache, sem rede)"))?;
        return registros(&texto, tipo, ano, corrente).with_context(|| chave);
    };
    sleep(CORTESIA);
    let texto = post_json(
        agente,
        API,
        &[],
        &json!({"CodigoTipo": tipo, "Ano": ano.to_string(), "OpcaoPesquisa": "Documento"}),
        &GetOpts {
            log_prefix: "DF consultas",
            attempts: 5,
            base_delay: Duration::from_secs(5),
            ..Default::default()
        },
    )?;
    let lidos = registros(&texto, tipo, ano, corrente).with_context(|| chave.clone())?;
    cache::write(data_dir, CACHE, &chave, &texto);
    Ok(lidos)
}

fn registros(texto: &str, tipo: u32, ano: u32, corrente: u32) -> Result<Vec<Registro>> {
    let linhas: Vec<Value> =
        serde_json::from_str(texto).context("a resposta não é uma lista em JSON")?;
    if linhas.len() >= TETO {
        bail!(
            "a lista tem {} linhas, o teto da API: pode estar cortada",
            linhas.len()
        );
    }
    if linhas.is_empty() && ano < corrente {
        bail!("nenhum documento num ano já fechado");
    }
    linhas
        .iter()
        .map(|v| {
            let numero = |campo: &str| {
                v[campo]
                    .as_u64()
                    .and_then(|n| u32::try_from(n).ok())
                    .with_context(|| format!("documento sem o campo {campo}"))
            };
            let texto = |campo: &str| v[campo].as_str().unwrap_or_default().to_string();
            let r = Registro {
                tipo: numero("CodigoTipo")?,
                numero: numero("Numero")?,
                ano: numero("Ano")?,
                publicacao: texto("DataPublicacao"),
                html: texto("DescricaoDocumento"),
                observacao: clean(&texto("Observacao")),
            };
            if (r.tipo, r.ano) != (tipo, ano) {
                bail!(
                    "a lista do tipo {tipo} de {ano} traz o tipo {} de {}",
                    r.tipo,
                    r.ano
                );
            }
            Ok(r)
        })
        .collect()
}

// ───────────────────────────── o HTML ─────────────────────────────

/// O `<head>` do Word, os comentários condicionais `<![if …]>` e os links. O texto do link fica e o endereço sai: são
/// 1.220 nos 297 documentos de 25/12/2026, quase todos âncoras de lei, páginas internas do SEI e caminhos do computador
/// de quem escreveu.
static SOBRAS: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?is)<head\b.*?</head>|<!\[[^>]*>|</?a\b[^>]*>").unwrap());
static TACHADO: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?is)<(?:s|strike|del)\b[^>]*>(.*?)</(?:s|strike|del)>").unwrap()
});
static TAG: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"<[^>]*>|&nbsp;").unwrap());
static CELULA: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?is)(<t[dh]\b[^>]*>)(.*?)(</t[dh]>)").unwrap());
static BLOCO: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)</?(?:p|div|br|h[1-6])\b[^>]*>").unwrap());
static ENTRE_CELULAS: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)</t[dh]>\s*<t[dh]\b[^>]*>").unwrap());

/// As linhas do texto. Cada linha de tabela vira uma, com as células separadas por ` | `.
fn linhas(html: &str) -> Vec<String> {
    let s = SOBRAS.replace_all(html, "");
    // As aspas curvas e os travessões vêm como U+0080 a U+009F, os números deles no Windows-1252. Escritos como entidade
    // numérica (`&#147;`), a decodificação do HTML os lê assim.
    let mut t = String::with_capacity(s.len());
    for c in s.chars() {
        if ('\u{80}'..='\u{9f}').contains(&c) {
            t.push_str(&format!("&#{};", c as u32));
        } else {
            t.push(c);
        }
    }
    // O trecho tachado é a redação revogada da lei transcrita: sem a marca, seria lido como vigente. O sinal solto
    // (`§ 1<s>º</s>`) fica como está.
    let t = TACHADO.replace_all(&t, |c: &Captures| {
        if TAG
            .replace_all(&c[1], "")
            .chars()
            .filter(|c| c.is_alphabetic())
            .count()
            > 2
        {
            format!("[tachado: {}]", &c[1])
        } else {
            c[1].to_string()
        }
    });
    let t = CELULA.replace_all(&t, |c: &Captures| {
        format!("{}{}{}", &c[1], BLOCO.replace_all(&c[2], " "), &c[3])
    });
    let t = ENTRE_CELULAS.replace_all(&t, " | ");
    html_para_texto(&t, Opcoes::default())
        .lines()
        .map(|l| clean(&l.replace('\u{ad}', "")))
        .filter(|l| !l.chars().all(|c| c == '|' || c == ' '))
        .collect()
}

// ───────────────────────────── o texto ─────────────────────────────

/// "SOLUÇÃO DE CONSULTA Nº 17/2020", "Declaração de Ineficácia de Consulta nº: 03 /2024", "Solução de Consulta n.º 5/2022".
/// A linha tem de acabar no número: um "revogada" depois dele deixa o documento de fora em vez de sumir.
static TITULO: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"(?i)^(solu[çc][ãa]o|declara[çc][ãa]o)\s+de\s+(consulta|inefic[áa]cia|inadmissibilidade)(?:\s+de\s+consulta)?\s+n[\s.º°o:]*(\d{1,4})\s*/\s*(\d{4})\W*$",
    )
    .unwrap()
});
static PUBLICACAO: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)^(?:(?:re)?publ?ica|p[áa]gina\s+\d).*(?:DODF|Di[áa]rio\s+Oficial)").unwrap()
});
/// "REVOGADA PELA SC 10/2023, …" e "RECURSO VOLUNTÁRIO (vide final desta Solução de Consulta)": vão para o corpo.
static AVISO: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)^(?:revogad|recurso\s+volunt)").unwrap());
/// As linhas do alto que não vão a lugar nenhum: o processo, a base legal da consulta, a nota da republicação e o tributo
/// e o assunto que 4 ineficácias de 2026 repetem antes da ementa.
static DESCARTE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"(?i)^(?:processos?\b.*\d{4}|\(de\s+acordo\s+com\s+lei\b|\(por\s+erro\s+no\s+original|(?:tributo|assunto)\s*:)",
    )
    .unwrap()
});
static ROTULO_EMENTA: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)^ementa\s*:\s*").unwrap());
/// "I – Relatório", "RELATÓRIO", "1. RELATÓRIO", "I. NOTAS PRELIMINARES E RELATÓRIO".
static RELATORIO: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)^[I1\s.–—-]*(?:notas\s+preliminares\s+e\s+)?relat[óo]rio\W*$").unwrap()
});
static APROVO: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)^aprovo\s+o\s+parecer\b").unwrap());
/// "À consideração de V.S.ª.", "31. À consideração superior.", "É o parecer que se submete à consideração superior.": o
/// auditor entrega o parecer (285 dos 297).
static CONSIDERACAO: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"(?i)^(?:\d+\.\s*)?(?:é\s+o\s+parecer\b.{0,30})?à\s+(?:(?:sua|douta)\s+)?consideração\s+(?:de\s+V|superior|do\s+coord)",
    )
    .unwrap()
});
/// As outras linhas do fecho: a data, o "De acordo" e o encaminhamento da gerente.
static FECHO: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"(?i)^(?:\d+\.\s*)?(?:(?:ao\s+coordenador|à\s+coordenadora)\s+de\s+tributa|encaminh(?:o|amos|e-se)\b|de\s+acordo\W*$|bras[íi]lia\b.{0,10}\b\d{1,2}\s*[ºo°]?\s+de\s+\p{L}+\s+de\s+\d{4}\W*$)",
    )
    .unwrap()
});
/// A distância máxima entre duas linhas do fecho: no meio ficam o nome, o cargo e a matrícula de quem assina.
const VAO_DO_FECHO: usize = 6;
static CARGO: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)^auditora?\s*[-–]?\s*fiscal\s+da\s+receita\b").unwrap());
/// As frases de praxe depois da decisão do coordenador.
static PRAXE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"(?i)^(?:a\s+presente\s+(?:decisão|solução|declaração)|saliente|esclareço|alerte-se|encaminhe-se|publique|bras[íi]lia\b)",
    )
    .unwrap()
});
static TRIBUTO: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"\b(ICMS|ISSQN|ISS|ITBI|ITCD|IPTU|IPVA|TLP|(?i:Simples Nacional))\b").unwrap()
});
/// A inscrição no CF/DF com pontuação, o processo (SEI e antigo) e o protocolo de atendimento.
static NUMEROS: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"\b(?:\d{2}\.\d{3}\.\d{3}/\d{3}-\d{2}|\d{5}[-.]\d{8}/\d{4}-\d{2}|\d{4}-\d{6}/\d{4}|\d{8}-\d{5,6})\b")
        .unwrap()
});
/// A inscrição só com os algarismos, e o processo judicial de quem consultou, que aparece como mandado de segurança.
/// O número dos julgados citados fica.
static NUMERO_COM_ROTULO: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"(?i)((?:CF/DF|mandado\s+de\s+segurança).{0,40}?)\b(?:\d{13}|\d{7}-\d{2}\.\d{4}\.\d\.\d{2}\.\d{4})\b",
    )
    .unwrap()
});

fn ler(r: &Registro) -> Result<Lido, String> {
    let ls = linhas(&r.html);
    let rel = ls
        .iter()
        .position(|l| RELATORIO.is_match(l))
        .ok_or("sem a linha \"Relatório\"")?;
    let (alto, resto) = ls.split_at(rel);

    let titulo = alto
        .iter()
        .find_map(|l| TITULO.captures(l))
        .ok_or("sem o título antes do \"Relatório\"")?;
    let tipo = match titulo[2].to_lowercase().as_str() {
        "consulta" => 24,
        t if t.starts_with("inefic") => 23,
        _ => 22,
    };
    if tipo != r.tipo {
        return Err(format!("o texto é de outro documento: \"{}\"", &titulo[0]));
    }

    let mut publicacao = String::new();
    let mut avisos = Vec::new();
    let mut ementa: Vec<&str> = Vec::new();
    for l in alto {
        if PUBLICACAO.is_match(l) {
            publicacao = l.clone();
        } else if l.starts_with('º') {
            // "PUBLICADO NO DODF N" e "º 38, DE 26/02/2021, …" em parágrafos separados.
            publicacao.push_str(l);
        } else if AVISO.is_match(l) {
            avisos.push(l.clone());
        } else if !TITULO.is_match(l) && !DESCARTE.is_match(l) {
            ementa.push(l);
        }
    }
    let ementa = ROTULO_EMENTA.replace(&ementa.join(" "), "").into_owned();
    if ementa.is_empty() {
        return Err("sem a ementa antes do \"Relatório\"".to_string());
    }
    if publicacao.is_empty() {
        publicacao = format!("Publicado no DODF de {}", r.publicacao);
    }

    let aprovo = resto
        .iter()
        .position(|l| APROVO.is_match(l))
        .ok_or("sem o \"Aprovo o Parecer\" do coordenador")?;
    let fim =
        fim_do_parecer(&resto[..aprovo]).ok_or("sem o fecho do parecer antes do \"Aprovo\"")?;
    if resto[..fim].iter().any(|l| CARGO.is_match(l)) {
        return Err("a assinatura do auditor ficou no corpo".to_string());
    }
    let decisao = resto[aprovo..]
        .iter()
        .take_while(|l| !PRAXE.is_match(l))
        .cloned();

    let mut corpo = vec![publicacao];
    corpo.extend(avisos);
    corpo.extend(resto[..fim].iter().cloned());
    corpo.extend(decisao);
    if !r.observacao.is_empty() {
        corpo.push(format!("Observação da Receita: {}", r.observacao));
    }
    let corpo = corpo.join("\n");
    // Quem o parecer apresenta sai também da ementa.
    let nomes = pessoas_do_texto(&corpo);
    let trilha = TRIBUTO
        .captures(&ementa)
        .map_or(String::new(), |c| match &c[1] {
            "ISSQN" => "ISS".to_string(),
            t if t.len() > 5 => "Simples Nacional".to_string(),
            t => t.to_string(),
        });
    let [mut ementa, mut corpo] =
        [&ementa, &corpo].map(|t| sem_dados_pessoais(&sem_numeros(t), &nomes));
    Marcas::default().fechar(&mut [&mut ementa, &mut corpo]);
    Ok(Lido {
        numero: titulo[3].parse().unwrap_or(0),
        ano: titulo[4].parse().unwrap_or(0),
        trilha,
        ementa,
        corpo,
    })
}

/// Onde o parecer acaba: no "À consideração" ou, sem ele, no começo do último grupo de linhas do fecho. O último, porque a
/// mesma frase aparece no meio do parecer, em norma transcrita ("Brasília, 16 de dezembro de 2019.").
fn fim_do_parecer(ls: &[String]) -> Option<usize> {
    if let Some(i) = ls.iter().position(|l| CONSIDERACAO.is_match(l)) {
        return Some(i);
    }
    let mut fecho = (0..ls.len()).rev().filter(|&i| FECHO.is_match(&ls[i]));
    let mut fim = fecho.next()?;
    for i in fecho {
        if fim - i > VAO_DO_FECHO {
            break;
        }
        fim = i;
    }
    Some(fim)
}

/// O número que identifica quem consultou vira "(...)" (D-DFCON-9).
fn sem_numeros(s: &str) -> String {
    let s = NUMEROS.replace_all(s, "(...)");
    NUMERO_COM_ROTULO.replace_all(&s, "${1}(...)").into_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Uma lista com um documento, no HTML do Word que a API devolve, encurtado e com nomes e números trocados.
    const LISTA: &str = include_str!("../tests/fixtures/df-consultas-lista.json");

    /// Um registro com uma linha de texto por parágrafo.
    fn registro(tipo: u32, numero: u32, ano: u32, linhas: &[&str]) -> Registro {
        Registro {
            tipo,
            numero,
            ano,
            publicacao: "20/01/2020".to_string(),
            html: linhas
                .iter()
                .map(|l| format!("<p>{l}</p>"))
                .collect::<String>(),
            observacao: String::new(),
        }
    }

    const FIM: [&str; 3] = [
        "À consideração superior;",
        "Fulano de Tal",
        "Aprovo o Parecer supra e assim decido.",
    ];

    /// O documento mais curto que o leitor aceita, com `alto` no lugar das linhas antes do "Relatório".
    fn com_alto(tipo: u32, alto: &[&str]) -> Result<Lido, String> {
        let ls = [alto, &["I – Relatório", "1. Pergunta."], &FIM].concat();
        ler(&registro(tipo, 3, 2020, &ls))
    }

    /// Idem, com `resto` depois do "Relatório".
    fn com_resto(resto: &[&str]) -> Result<Lido, String> {
        let alto = [
            "Solução de Consulta nº 3/2020",
            "ICMS. Ementa.",
            "Relatório",
        ];
        ler(&registro(24, 3, 2020, &[&alto, resto].concat()))
    }

    #[test]
    fn o_documento_da_api_vira_ementa_trilha_e_corpo() {
        let rs = registros(LISTA, 24, 2023, 2026).unwrap();
        assert_eq!(rs.len(), 1);
        assert_eq!(rs[0].titulo(), "Solução de Consulta COTRI nº 10/2023");
        assert_eq!(
            rs[0].link(),
            "https://ww1.receita.fazenda.df.gov.br/informacoes-tributarias/visualizar-informacoes-tributarias\
             ?CodigoTipo=24&Numero=10&Ano=2023"
        );
        let l = ler(&rs[0]).unwrap();
        assert_eq!((l.numero, l.ano), (10, 2023));
        assert_eq!(l.trilha, "ISS");
        assert_eq!(
            l.ementa,
            "ISSQN. Substituição Tributária. Incorporação imobiliária. Interpretação dos arts. 8° e 9° do Decreto n° \
             25.508/2005"
        );
        assert_eq!(
            l.corpo.lines().collect::<Vec<_>>(),
            vec![
                "PUBLICADO NO DODF Nº 133, DE 17/07/2023, PG 50 E 51.",
                "I – Relatório",
                "1. Pessoa jurídica de direito privado formula consulta sobre o “regime” do art. 8º do RISS, no \
                 processo SEI nº (...).",
                "II – Análise",
                "2. A lei dispunha que o imposto é devido no local da prestação [tachado: ou no exterior]; § 1º A \
                 retenção é do tomador.",
                "ITEM | DESCRIÇÃO",
                "1.0 | Obra de construção civil",
                "III – Resposta",
                "3. A consulente deve reter o imposto.",
                "Aprovo o Parecer supra e assim decido, nos termos da Ordem de Serviço SUREC nº 1, de 10 de janeiro \
                 de 2018.",
                "Determino a revogação da Solução de Consulta n° 09/2023.",
            ]
        );
    }

    #[test]
    fn a_lista_que_nao_confere_para_a_rodada() {
        let erro = |texto: &str, tipo, ano| {
            format!("{:#}", registros(texto, tipo, ano, 2026).unwrap_err())
        };
        assert!(erro("<html>Service Unavailable</html>", 24, 2023).contains("não é uma lista"));
        assert!(erro(LISTA, 23, 2023).contains("traz o tipo 24 de 2023"));
        assert!(erro(LISTA, 24, 2022).contains("traz o tipo 24 de 2023"));
        assert!(erro(&LISTA.replace("\"Numero\"", "\"N\""), 24, 2023).contains("campo Numero"));
        let linha = LISTA.trim().trim_matches(['[', ']']);
        let cheia = |n: usize| format!("[{}]", vec![linha; n].join(","));
        assert!(erro(&cheia(200), 24, 2023).contains("teto da API"));
        assert_eq!(registros(&cheia(199), 24, 2023, 2026).unwrap().len(), 199);
        // A API responde `[]` ao ano sem documentos: só o ano corrente pode estar assim.
        assert!(erro("[]", 24, 2025).contains("ano já fechado"));
        assert!(registros("[]", 24, 2026, 2026).unwrap().is_empty());
    }

    #[test]
    fn o_numero_repetido_na_lista_e_dito() {
        let r = |tipo, numero| registro(tipo, numero, 2020, &[]);
        assert!(repetidos(&[r(24, 3), r(23, 3), r(24, 4)]).is_empty());
        assert_eq!(
            repetidos(&[r(24, 3), r(23, 3), r(24, 3)]),
            ["Solução de Consulta COTRI nº 3/2020"]
        );
    }

    #[test]
    fn o_texto_de_outro_tipo_fica_de_fora() {
        let erro = com_alto(
            23,
            &[
                "Declaração de Inadmissibilidade de Consulta nº 3/2020",
                "ICMS. X.",
            ],
        )
        .unwrap_err();
        assert!(erro.contains("outro documento"), "{erro}");
        assert!(com_alto(24, &["DECLARAÇÃO DE INEFICÁCIA Nº 3/2020", "ICMS. X."]).is_err());
        assert!(com_alto(23, &["DECLARAÇÃO DE INEFICÁCIA Nº 3/2020", "ICMS. X."]).is_ok());
        assert_eq!(
            registro(23, 3, 2024, &[]).titulo(),
            "Declaração de Ineficácia COTRI nº 3/2024"
        );
    }

    #[test]
    fn o_titulo_nas_formas_da_fonte() {
        for (titulo, esperado) in [
            ("SOLUÇÃO DE CONSULTA Nº 17/2020", (17, 2020)),
            ("SOLUÇAO DE CONSULTA Nº 02/2021", (2, 2021)),
            ("Solução de Consulta n.º 5 /2022", (5, 2022)),
            ("SOLUÇÃO DE CONSULTA Nº: 4/ 2020", (4, 2020)),
        ] {
            let l = com_alto(24, &[titulo, "ICMS. X."]).unwrap();
            assert_eq!((l.numero, l.ano), esperado, "{titulo}");
            assert_eq!(l.ementa, "ICMS. X.", "{titulo}");
        }
        // O aviso na linha do título não some: o documento fica de fora.
        let revogada = "SOLUÇÃO DE CONSULTA Nº 9/2023 – REVOGADA PELA SC 10/2023";
        assert!(com_alto(24, &[revogada, "ICMS. X."]).is_err());
    }

    #[test]
    fn as_linhas_do_alto_vao_cada_uma_para_o_seu_lugar() {
        let l = com_alto(
            24,
            &[
                "PUBLICADA NO DODF Nº 120, DE 28/06/2023, PG 3 E 4.",
                "REVOGADA PELA SC 10/2023, PUBLICADO NO DODF Nº 133, DE 17/07/2023, PG 50 E 51.",
                "SOLUÇÃO DE CONSULTA Nº 9/2023",
                "(De acordo com Lei Ordinária distrital nº 4.567/2011)",
                "PROCESSO-SEI Nº: 00000-00000000/2023-00",
                "Tributo: ICMS",
                "Assunto: Crédito fiscal",
                "Ementa: ICMS. Pão francês.",
                "“Pão congelado” é tributado.",
            ],
        )
        .unwrap();
        assert_eq!(l.ementa, "ICMS. Pão francês. “Pão congelado” é tributado.");
        assert!(l.corpo.starts_with(
            "PUBLICADA NO DODF Nº 120, DE 28/06/2023, PG 3 E 4.\nREVOGADA PELA SC 10/2023, PUBLICADO NO DODF Nº 133, \
             DE 17/07/2023, PG 50 E 51.\nI – Relatório\n1. Pergunta.\nAprovo"
        ));
    }

    #[test]
    fn a_publicacao_nas_formas_da_fonte() {
        let primeira = |linhas: &[&str]| {
            let alto = [&["Solução de Consulta nº 3/2020", "ICMS. X."], linhas].concat();
            let l = com_alto(24, &alto).unwrap();
            assert_eq!(l.ementa, "ICMS. X.");
            l.corpo.lines().next().unwrap().to_string()
        };
        // A linha partida em dois parágrafos.
        assert_eq!(
            primeira(&[
                "PUBLICADO NO DODF N",
                "&nbsp;º 38, DE 26/02/2021, PG 5 E 6."
            ]),
            "PUBLICADO NO DODF Nº 38, DE 26/02/2021, PG 5 E 6."
        );
        for linha in [
            "PUBICADO NO DODF Nº 9, DE 12/01/2024, PG 7.",
            "PÁGINA 1 Diário Oficial do Distrito Federal Nº 52, quarta-feira, 18 de março de 2020",
            "REPUBLICADO NO DODF Nº 80, DE 26/04/2024, PG 10, 11 E 12.",
        ] {
            assert_eq!(primeira(&[linha, "(por erro no original)"]), linha);
        }
        // Sem a linha no texto, vale a data da API.
        assert_eq!(primeira(&[]), "Publicado no DODF de 20/01/2020");
    }

    #[test]
    fn a_trilha_e_o_primeiro_tributo_da_ementa() {
        for (ementa, trilha) in [
            ("ISSQN e ICMS. Portaria nº 1/2024.", "ISS"),
            ("Alíquota do ICMS. Optante do Simples Nacional.", "ICMS"),
            ("SIMPLES NACIONAL. ICMS.", "Simples Nacional"),
            (
                "ITCD. Doação no processo SEI nº 00000-00000000/2020-00.",
                "ITCD",
            ),
            ("Comissão. Emissão de documento.", ""),
        ] {
            let l = com_alto(24, &["Solução de Consulta nº 3/2020", ementa]).unwrap();
            assert_eq!(l.trilha, trilha, "{ementa}");
            assert_eq!(l.ementa, sem_numeros(ementa));
        }
    }

    #[test]
    fn o_relatorio_nas_formas_da_fonte() {
        for linha in [
            "I – Relatório",
            "I— RELATÓRIO",
            "RELATÓRIO",
            "1. RELATÓRIO",
            "I. NOTAS PRELIMINARES E RELATÓRIO",
        ] {
            assert!(RELATORIO.is_match(linha), "{linha}");
        }
        assert!(!RELATORIO.is_match("Em resumo, é o relatório."));
    }

    #[test]
    fn o_parecer_acaba_no_a_consideracao_mesmo_com_notas_depois_da_assinatura() {
        // As notas de rodapé ficam entre a assinatura e o "De acordo" (as soluções 8, 9 e 19/2024).
        for linha in [
            "À consideração de V.S.ª.",
            "31. À consideração superior.",
            "À douta consideração do Coordenador de Tributação.",
            "É o parecer que se submete à consideração superior.",
        ] {
            let mut resto = vec!["1. Pergunta.", "2. Resposta.", linha, "Fulano de Tal"];
            resto.push("Auditor- Fiscal da Receita do Distrito Federal");
            resto.extend(["1 - STF, RE 1"; 9]);
            resto.extend([
                "De acordo.",
                "Beltrana de Tal",
                "Aprovo o Parecer supra e assim decido.",
            ]);
            assert!(
                com_resto(&resto).unwrap().corpo.ends_with(
                    "Relatório\n1. Pergunta.\n2. Resposta.\nAprovo o Parecer supra e assim decido."
                ),
                "{linha}"
            );
        }
    }

    #[test]
    fn sem_o_a_consideracao_vale_o_ultimo_grupo_de_linhas_do_fecho() {
        let l = com_resto(&[
            "“Convênio de 1975.",
            "Brasília, DF, 10 de dezembro de 1975.",
            "2. a",
            "3. b",
            "4. c",
            "5. d",
            "6. e",
            "7. Resposta.",
            "Brasília-DF, 28 de outubro de 2025.",
            "Fulano de Tal",
            "Assessor",
            "Matr. 0-0",
            "De acordo.",
            "Encaminhamos à análise desta Coordenação o Parecer supra.",
            "Brasília, 1º de novembro de 2025",
            "Beltrana de Tal",
            "Aprovo o Parecer supra e assim decido.",
        ])
        .unwrap();
        assert!(
            l.corpo.contains("10 de dezembro de 1975.\n2. a"),
            "{}",
            l.corpo
        );
        assert!(
            l.corpo
                .ends_with("7. Resposta.\nAprovo o Parecer supra e assim decido."),
            "{}",
            l.corpo
        );
    }

    #[test]
    fn a_assinatura_que_sobra_no_corpo_deixa_o_documento_de_fora() {
        let erro = com_resto(&[
            "1. Resposta.",
            "Fulano de Tal",
            "Auditor-Fiscal da Receita do Distrito Federal",
            "De acordo.",
            "Aprovo o Parecer supra e assim decido.",
        ])
        .unwrap_err();
        assert!(erro.contains("assinatura"), "{erro}");
    }

    #[test]
    fn a_decisao_leva_os_itens_e_deixa_as_frases_de_praxe() {
        let mut resto = vec!["1. Pergunta.", "À consideração superior."];
        resto.extend([
            "Aprovo o parecer supra e decido pelo conhecimento parcial:",
            "I – deixar de conhecer da alínea \"b\"; e",
            "II – responder às demais.",
        ]);
        for praxe in [
            "A presente decisão será publicada no DODF.",
            "Saliente-se que, independentemente de comunicação formal, as respostas poderão ser modificadas.",
            "Esclareço que a Consulente poderá recorrer.",
            "Alerte-se não caber recurso.",
            "Encaminhe-se para publicação.",
            "Brasília-DF, 25 de agosto de 2026.",
        ] {
            let l = com_resto(&[&resto[..], &[praxe, "Sicrano de Tal"]].concat()).unwrap();
            assert!(
                l.corpo.ends_with(
                    "1. Pergunta.\nAprovo o parecer supra e decido pelo conhecimento parcial:\nI – deixar de conhecer \
                     da alínea \"b\"; e\nII – responder às demais."
                ),
                "{praxe}"
            );
        }
    }

    #[test]
    fn a_observacao_da_receita_vai_no_fim_do_corpo() {
        let mut r = registro(
            24,
            4,
            2020,
            &[
                &["Solução de Consulta nº 4/2020", "ICMS. X.", "Relatório"],
                &FIM[..],
            ]
            .concat(),
        );
        r.observacao = "Houve recurso voluntário.".to_string();
        assert!(ler(&r).unwrap().corpo.ends_with(
            "Aprovo o Parecer supra e assim decido.\nObservação da Receita: Houve recurso voluntário."
        ));
    }

    #[test]
    fn os_numeros_de_quem_consultou_viram_reticencias() {
        for (antes, depois) in [
            (
                "A Empresa Fictícia, CF/DF nº 00.000.000/000-00, vem",
                "A Empresa Fictícia, CF/DF nº (...), vem",
            ),
            (
                "Processo SEI nº 00000-00000000/2020-00.",
                "Processo SEI nº (...).",
            ),
            ("fiscal nº. 0000-000000/2020", "fiscal nº. (...)"),
            ("(Protocolo nº: 20200101-000000)", "(Protocolo nº: (...))"),
            ("Protocolo: 20200101-00000", "Protocolo: (...)"),
            (
                "a Inscrição CF/DF 0000000000000.",
                "a Inscrição CF/DF (...).",
            ),
            (
                "MANDADO DE SEGURANÇA (120) Nº 0000000-00.2020.0.00.0000 / 1ª Vara",
                "MANDADO DE SEGURANÇA (120) Nº (...) / 1ª Vara",
            ),
        ] {
            assert_eq!(sem_numeros(antes), depois);
        }
        // O julgado citado, a norma e o código do produto ficam.
        for s in [
            "Apelação Cível 0000000-00.2020.0.00.0000, do TJDFT",
            "Decreto nº 33.269/2011, NCM 3004.90.99 e CEST 17.077.01",
        ] {
            assert_eq!(sem_numeros(s), s);
        }
    }

    #[test]
    fn o_nome_de_pessoa_a_placa_o_cpf_e_o_cnpj_saem_da_ementa_e_do_corpo() {
        let l = ler(&registro(
            24,
            3,
            2020,
            &[
                &[
                    "Solução de Consulta nº 3/2020",
                    "ITCD. Doação de Fulano Exemplo de Tal à Fictícia Comércio Ltda, CNPJ 11.222.333/0001-81.",
                    "Relatório",
                    "1. A filial (11.444.777/0001-61) da Fictícia Comércio Ltda (11.222.333/0001-81), por seu sócio Fulano Exemplo de Tal, CPF nº 111.222.333-44, pergunta \
                     sobre o veículo de placa ABC-1D23.",
                    "2. O Ministro Beltrano Modelo de Tal já decidiu assim.",
                ],
                &FIM[..],
            ]
            .concat(),
        ))
        .unwrap();
        assert_eq!(
            l.ementa,
            "ITCD. Doação de [NOME OMITIDO] à Fictícia Comércio Ltda, CNPJ [CNPJ 1]."
        );
        assert!(
            l.corpo.contains(
                "1. A filial ([CNPJ 2]) da Fictícia Comércio Ltda ([CNPJ 1]), por seu sócio [NOME OMITIDO], CPF nº [CPF 1], pergunta sobre o \
                 veículo de placa [PLACA OMITIDA].\n2. O Ministro Beltrano Modelo de Tal já decidiu assim."
            ),
            "{}",
            l.corpo
        );
    }

    #[test]
    fn o_documento_fora_do_modelo_diz_o_que_falta() {
        let erro = |ls: &[&str]| ler(&registro(24, 3, 2020, ls)).unwrap_err();
        let t = "Solução de Consulta nº 3/2020";
        let a = "Aprovo o Parecer supra.";
        assert!(erro(&[]).contains("Relatório"));
        assert!(erro(&["ICMS. X.", "Relatório", a]).contains("título"));
        assert!(erro(&[t, "Relatório", "1.", FIM[0], a]).contains("ementa"));
        assert!(erro(&[t, "ICMS. X.", "Relatório", "1.", FIM[0]]).contains("Aprovo"));
        assert!(erro(&[t, "ICMS. X.", "Relatório", "1.", a]).contains("fecho"));
    }

    #[test]
    fn a_tabela_vira_uma_linha_por_linha_e_nao_perde_a_de_dentro() {
        assert_eq!(
            linhas(
                "<table><tr><td><p>4</p></td><td><p>Conforme a tabela:</p><table><tr><td>ITEM</td><td>CEST</td></tr>\
                 <tr><td>1.0</td><td></td></tr></table></td></tr></table>"
            ),
            vec!["4 | Conforme a tabela:", "ITEM | CEST", "1.0 |"]
        );
    }
}
