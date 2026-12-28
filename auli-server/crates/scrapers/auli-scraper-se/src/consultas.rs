//! consultas — os pareceres da Gerência de Tributação Estadual da SEFAZ-SE. Estudo e decisões D-SECON-1..10:
//! `docs/ESTUDO-SE-Consultas-Acordaos.md`.
//!
//! FONTE (D-SECON-2) — a biblioteca "Pareceres Tributários" do SharePoint da SEFAZ, lida pelo [`crate::biblioteca`]: a
//! lista inteira, da rede, em toda rodada, e um PDF por parecer, pedido uma vez (o cache guarda o texto). O PDF cujo nome
//! traz um ano anterior a 2020 não é pedido.
//!
//! RECORTE (D-SECON-1) — o ano do número, de 2020 em diante: consultivos, deliberativos e normativos.
//!
//! IDENTIDADE (D-SECON-3, D-SECON-5) — (espécie, número, ano) do título no PDF ("PARECER CONSULTIVO SEFAZ/SE Nº 013/2026"):
//! há um Consultivo e um Normativo nº 1/2026. O título é `Parecer Consultivo SEFAZ/SE nº 13/2026`.
//!
//! O MESMO PARECER EM DOIS ASSUNTOS (D-SECON-4, D-SECON-8, D-SECON-9) — é um documento só, com os assuntos (as pastas) na
//! `trilha`. O texto e o `link` são os da cópia que não mostra o requerente; no empate, os da de ID maior.
//!
//! DOCUMENTO (D-SECON-6) — `ementa` = a coluna estreita do alto, sem o bloco do processo; `## corpo` = do relatório até a
//! data; o `## resumo` é a sinopse do `auli-collections se sinopse`. Saem o timbre e o rodapé de cada página, o texto do
//! certificado digital e as assinaturas. A palavra partida no fim da linha volta a ser uma ([`sem_hifens`]).
//!
//! ANONIMATO (D-SECON-7) — a SEFAZ esconde o consulente com "[...]"; a inscrição estadual, o e-mail particular e o
//! número da OAB que escaparam ganham a mesma marca; o CPF e o CNPJ, `[CPF 1]` e `[CNPJ 1]` ([`Marcas`]); e o nome de
//! pessoa vira "[NOME OMITIDO]" ([`auli_scraper_kit::pessoais`]). O nome de empresa solto no texto não se acha por regra: a rodada lista os trechos dos
//! pareceres novos, para o mantenedor conferir.
//!
//! GUARDAS — param a rodada sem gravar nada: a página da lista sem linhas ou fora de ordem, a lista com menos de
//! [`MIN_ARQUIVOS`] pareceres e cinco PDFs seguidos que não baixam. O PDF que não se lê fica de fora, com o motivo.

use std::cmp::Reverse;
use std::collections::{BTreeMap, BTreeSet, HashSet};
use std::path::Path;
use std::sync::LazyLock;
use std::time::Duration;

use anyhow::{Context, Result, bail};
use regex::Regex;

use auli_contract::mddoc::{self, DocHeader};
use auli_scraper_kit::pessoais::{Marcas, NOME_OMITIDO, sem_dados_pessoais};
use auli_scraper_kit::{build_agent, clean, docs};

use crate::biblioteca::{self, Arquivo, mostrar, textos};

/// O endereço é assim mesmo, sem o "á".
const BIBLIOTECA: &str = "/Pareceres%20Tributrios";
const DOCS_DIR: &str = "../data/se/docs/consultas";
const CACHE: &str = "consultas";
const ANO_MINIMO: u32 = 2020;
/// Guarda contra lista truncada: 141 arquivos de 2020 em diante, ou sem ano no nome, em 25/12/2026.
const MIN_ARQUIVOS: usize = 135;
/// A marca com que a SEFAZ esconde o consulente.
const MARCA: &str = "[...]";
const SEPARADOR_TRILHA: &str = " · ";

pub fn run(data_dir: &str, use_cache: bool) -> Result<()> {
    let agente = (!use_cache).then(|| build_agent(crate::UA, Some(Duration::from_secs(120))));
    let lista = match agente.as_ref() {
        Some(agente) => biblioteca::listar(agente, BIBLIOTECA, |_| false)?,
        None => biblioteca::lista_do_cache(data_dir, CACHE)?,
    };
    let total = lista.len();
    let arquivos: Vec<Arquivo> = lista.iter().filter(|a| do_recorte(a)).cloned().collect();
    println!(
        "📇 Lista de pareceres: {total} arquivos, {} de {ANO_MINIMO} em diante ou sem o ano no nome.",
        arquivos.len()
    );
    if arquivos.len() < MIN_ARQUIVOS {
        bail!(
            "a lista de pareceres traz {} arquivos do recorte (< {MIN_ARQUIVOS}): veio truncada, ou falta a lista no cache?",
            arquivos.len()
        );
    }
    if agente.is_some() {
        biblioteca::guardar_lista(data_dir, CACHE, &lista);
    }

    let (textos, falhas) = textos(&arquivos, |url| {
        biblioteca::texto_do_pdf(agente.as_ref(), data_dir, CACHE, url)
    })?;
    let vocabulario = vocabulario(textos.iter().map(|(_, t)| t.as_str()));
    let mut lidos: Vec<(&Arquivo, Parecer)> = Vec::new();
    let mut fora: Vec<(String, String)> = Vec::new();
    for (a, texto) in &textos {
        match ler(texto, &vocabulario) {
            Ok(p) if p.chave.ano < ANO_MINIMO => fora.push((
                a.caminho.clone(),
                format!("é o {}, de antes de {ANO_MINIMO}", p.chave.titulo()),
            )),
            Ok(p) => lidos.push((a, p)),
            Err(e) => fora.push((a.caminho.clone(), format!("{e:#}"))),
        }
    }
    mostrar("⤫ ", &fora);

    let n = lidos.len();
    let docs = documentos(lidos);
    println!("📚 {n} PDFs lidos → {} pareceres.", docs.len());
    let dir = Path::new(DOCS_DIR);
    std::fs::create_dir_all(dir).with_context(|| format!("criar {DOCS_DIR}"))?;
    for (h, corpo) in &docs {
        if !dir.join(format!("{}.md", mddoc::slug(&h.titulo))).exists() {
            for trecho in nomes_de_empresa(corpo) {
                println!("🔎 {}: \"{trecho}\" — é o consulente?", h.titulo);
            }
        }
    }
    let (criados, pulados) = mddoc::escrever_lote_se_ausente(dir, &docs)?;
    docs::relatar(dir, criados, pulados);
    if !falhas.is_empty() {
        mostrar("❌", &falhas);
        bail!(
            "{} PDF(s) não baixaram; a próxima rodada tenta só eles",
            falhas.len()
        );
    }
    Ok(())
}

/// O nome do arquivo não traz um ano anterior a [`ANO_MINIMO`] ("par0016-26.pdf", "par0009-2026.pdf", "parecer331-017.pdf";
/// o "parecer-174.pdf" não traz ano nenhum, e o texto decide).
fn do_recorte(a: &Arquivo) -> bool {
    static ANO: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"\d-(?:20|0)?(\d{2})\b[^/]*\.pdf$").unwrap());
    ANO.captures(a.nome())
        .and_then(|c| c[1].parse::<u32>().ok())
        .is_none_or(|ano| 2000 + ano >= ANO_MINIMO)
}

// ───────────────────────────── o PDF ─────────────────────────────

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Especie {
    Consultivo,
    Deliberativo,
    Normativo,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
struct Chave {
    ano: u32,
    especie: Especie,
    numero: u32,
}

impl Chave {
    fn titulo(&self) -> String {
        format!(
            "Parecer {:?} SEFAZ/SE nº {}/{}",
            self.especie, self.numero, self.ano
        )
    }
}

#[derive(Debug, PartialEq)]
struct Parecer {
    chave: Chave,
    ementa: String,
    corpo: String,
    /// O PDF traz o bloco "REQUERENTE: … CNPJ: … ENDEREÇO: …".
    mostra_requerente: bool,
}

/// "PARECER CONSULTIVO SEFAZ/SE Nº 013/2026", "PARECER CONSULTIVO/SE Nº 0058/2025", "PARECER CONSULTIVO Nº 0016/2026".
static TITULO: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^PARECER (CONSULTIVO|DELIBERATIVO|NORMATIVO)\s*(?:SEFAZ)?(?:/SE)?\s*N\s?[º°o.]*\s*0*(\d+)\s*/\s*(\d{4})$")
        .unwrap()
});
static RELATORIO: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^(?:I\s*[-–.]\s*)?(?:DO\s+RELAT[ÓO]RIO|RELAT[ÓO]RIO|DOS\s+FATOS)\s*:?$").unwrap()
});
static DATA: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)^Aracaju\b.{0,8}?\d{1,2}[º°]?\s+de\s+\p{L}+\s+de\s+\d{4}").unwrap()
});
/// O rótulo de uma linha do bloco do processo, entre o título e a ementa.
static BLOCO: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"^(?:PROCESSO|PROTOCOLO|COMUNICA[ÇC][ÃA]O INTERNA|REQUERENTE|CNPJ|CACESE|INSCRI[ÇC][ÃA]O ESTADUAL|ENDERE[ÇC]O)\b.*[:º°\d]",
    )
    .unwrap()
});
static REQUERENTE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^(?:REQUERENTE|CNPJ|ENDERE[ÇC]O)\b").unwrap());
static EMENTA: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^EMENTA\s*:?\s*").unwrap());

/// Uma linha do PDF: a coluna em que começa e o texto, com os espaços colapsados.
#[derive(Debug, Clone, PartialEq)]
struct Linha {
    coluna: usize,
    texto: String,
}

/// Lê o texto de um PDF. Erro, com o motivo, se falta o título, a ementa, o relatório ou a data.
fn ler(texto_do_pdf: &str, vocabulario: &HashSet<String>) -> Result<Parecer> {
    let chave = texto_do_pdf
        .lines()
        .find_map(|l| chave(&clean(l)))
        .context("sem o título \"PARECER … Nº n/aaaa\"")?;
    let ls = linhas(texto_do_pdf);

    // O bloco do processo fica na margem do texto; a ementa, numa coluna estreita à direita.
    let bloco = match ls.first() {
        Some(p) if BLOCO.is_match(&p.texto) => ls
            .iter()
            .position(|l| l.coluna > p.coluna + 10)
            .unwrap_or(ls.len()),
        _ => 0,
    };
    let mostra_requerente = ls[..bloco].iter().any(|l| REQUERENTE.is_match(&l.texto));
    let ls = &ls[bloco..];
    let fim = ls
        .iter()
        .rposition(|l| DATA.is_match(&l.texto))
        .context("sem a data (\"Aracaju, …\")")?;
    // No parecer sem o título do relatório, ele começa na 1ª linha que volta à margem do texto.
    let inicio = ls[..fim]
        .iter()
        .position(|l| RELATORIO.is_match(&l.texto))
        .or_else(|| ls[..fim].iter().position(|l| l.coluna + 10 < ls[0].coluna))
        .context("sem o relatório")?;
    let ementa = sem_hifens(&ls[..inicio], vocabulario).join(" ");
    let ementa = EMENTA.replace(&ementa, "").into_owned();
    if ementa.is_empty() {
        bail!("sem a ementa");
    }
    let corpo = sem_hifens(&ls[inicio..=fim], vocabulario).join("\n");
    let mut marcas = Marcas::default();
    let [mut ementa, mut corpo] = [&ementa, &corpo].map(|t| esconder(&marcas.tirar(t)));
    marcas.fechar(&mut [&mut ementa, &mut corpo]);
    Ok(Parecer {
        chave,
        ementa,
        corpo,
        mostra_requerente,
    })
}

fn chave(linha: &str) -> Option<Chave> {
    let c = TITULO.captures(linha)?;
    Some(Chave {
        ano: c[3].parse().ok()?,
        especie: match &c[1] {
            "CONSULTIVO" => Especie::Consultivo,
            "DELIBERATIVO" => Especie::Deliberativo,
            _ => Especie::Normativo,
        },
        numero: c[2].parse().ok()?,
    })
}

/// As linhas do PDF sem o timbre e o título do alto e sem o rodapé de cada página, até a página "Protocolo de
/// Assinatura(s)". As linhas vazias saem: no espaço 1,5 elas vêm entre todas.
fn linhas(texto: &str) -> Vec<Linha> {
    /// O título vem até a 10ª linha da página, depois do timbre, que varia.
    const ALTO: usize = 10;
    /// O timbre da página em que o título não está no alto (5 de 1.045).
    static TIMBRE: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(
            r"^(?:SECRETARIA DE ESTADO DA FAZENDA|SUBSECRETARIA D[AE] RECEITA ESTADUAL|(?:SUB)?GER[ÊE]NCIA|SUPERINTEND[ÊE]NCIA|GOVERNO DO ESTADO|SERGIPE$)",
        )
        .unwrap()
    });
    /// O número da página ("4", "4/9", "Página 4 de 9") e o endereço da SEFAZ.
    static RODAPE: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"^(?:\d{1,3}|\d{1,2}/\d{1,2}|P[áa]gina \d+ de \d+|Centro Administrativo Augusto Franco.*)$")
            .unwrap()
    });
    let mut out = Vec::new();
    for (n, pagina) in texto.split('\u{c}').enumerate() {
        let mut ls: Vec<Linha> = Vec::new();
        for l in pagina.lines() {
            let texto = clean(l);
            // Daqui para baixo só vem o código do certificado.
            if texto.starts_with("Documento assinado com certificado digital") {
                break;
            }
            // O texto vertical da margem direita, que cai em qualquer altura.
            if !texto.is_empty() && !texto.starts_with("Este documento foi assinado digitalmente") {
                let coluna = l.chars().take_while(|c| c.is_whitespace()).count();
                ls.push(Linha { coluna, texto });
            }
        }
        if ls
            .first()
            .is_some_and(|l| l.texto.starts_with("Protocolo de Assinatura"))
        {
            break;
        }
        while ls.last().is_some_and(|l| RODAPE.is_match(&l.texto)) {
            ls.pop();
        }
        let ini = ls
            .iter()
            .take(ALTO)
            .position(|l| TITULO.is_match(&l.texto))
            .map(|i| i + 1)
            .or_else(|| ls.iter().position(|l| !TIMBRE.is_match(&l.texto)))
            .unwrap_or(ls.len());
        // O número da página e o título que o poppler pôs no meio do texto (o 3/2025 e o 50/2025).
        let solto = |l: &Linha| {
            l.coluna > 60 && l.texto.parse::<usize>().is_ok_and(|x| x <= n + 1)
                || TITULO.is_match(&l.texto)
        };
        out.extend(ls.drain(ini..).filter(|l| !solto(l)));
    }
    out
}

// ───────────────────────────── a palavra partida ─────────────────────────────

/// As palavras de todos os pareceres da rodada, em minúsculas; das compostas, os pares ("cana-de", "de-açúcar").
fn vocabulario<'a>(textos: impl Iterator<Item = &'a str>) -> HashSet<String> {
    static PALAVRA: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\p{L}+(?:-\p{L}+)*").unwrap());
    let mut out = HashSet::new();
    for m in textos.flat_map(|t| PALAVRA.find_iter(t)) {
        let palavra = m.as_str().to_lowercase();
        let partes: Vec<&str> = palavra.split('-').collect();
        if partes.len() == 1 {
            out.insert(palavra);
        } else {
            out.extend(partes.windows(2).map(|par| par.join("-")));
        }
    }
    out
}

/// As linhas sem a palavra partida no fim: a metade de baixo sobe ("sepa-" / "ração do" → "separação" / "do"); junta
/// também a que o PDF já traz partida no meio da linha ("apre- sentar"). O hífen fica quando é da palavra: ver
/// [`e_composta`].
fn sem_hifens(linhas: &[Linha], vocabulario: &HashSet<String>) -> Vec<String> {
    static NO_MEIO: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"\b(\p{Lu}?\p{Ll}+|\p{Lu}{2,})- (\p{Ll}+|\p{Lu}{2,})\b").unwrap()
    });
    let mut out: Vec<String> = Vec::with_capacity(linhas.len());
    for l in linhas {
        let partida = out.last_mut().filter(|u| {
            u.strip_suffix('-')
                .is_some_and(|u| u.ends_with(char::is_alphanumeric))
        });
        let Some(anterior) = partida else {
            out.push(l.texto.clone());
            continue;
        };
        let (metade, resto) = l.texto.split_once(' ').unwrap_or((&l.texto, ""));
        if !e_composta(anterior.trim_end_matches('-'), metade, vocabulario) {
            anterior.pop();
        }
        anterior.push_str(metade);
        if !resto.is_empty() {
            out.push(resto.to_string());
        }
    }
    let minuscula = |s: &str| s.ends_with(char::is_lowercase);
    out.iter()
        .map(|l| {
            NO_MEIO
                .replace_all(l, |c: &regex::Captures| {
                    let (a, b) = (&c[1], &c[2]);
                    if minuscula(a) != minuscula(b) {
                        // "IV- comerciante": o hífen é do item.
                        c[0].to_string()
                    } else if e_composta(a, b, vocabulario) {
                        format!("{a}-{b}")
                    } else {
                        format!("{a}{b}")
                    }
                })
                .into_owned()
        })
        .collect()
}

/// O hífen entre o fim de `antes` e o começo de `depois` é da palavra: há um número ("art. 616-" / "A"), ou a palavra junta
/// não aparece em parecer nenhum e a composta aparece ("e-" / "commerce") ou acaba num pronome ("conclui-" / "se").
fn e_composta(antes: &str, depois: &str, vocabulario: &HashSet<String>) -> bool {
    const PRONOMES: [&str; 12] = [
        "se", "o", "a", "os", "as", "lo", "la", "los", "las", "lhe", "lhes", "me",
    ];
    let letras = |c: char| !c.is_alphabetic();
    let a = antes
        .rsplit(letras)
        .next()
        .unwrap_or_default()
        .to_lowercase();
    let d = depois
        .split(letras)
        .next()
        .unwrap_or_default()
        .to_lowercase();
    if a.is_empty() || d.is_empty() {
        return true;
    }
    !vocabulario.contains(&format!("{a}{d}"))
        && (vocabulario.contains(&format!("{a}-{d}")) || PRONOMES.contains(&d.as_str()))
}

// ───────────────────────────── o anonimato ─────────────────────────────

/// O texto com [`MARCA`] no que a SEFAZ deixou escapar, e [`NOME_OMITIDO`] no nome de pessoa (D-SECON-7).
fn esconder(texto: &str) -> String {
    /// A inscrição no CACESE começa sempre por 27.
    static INSCRICAO: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"\b27\.\d{3}\.\d{3}-\d\b").unwrap());
    /// "OAB/SE sob o n° 1.234".
    static OAB: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"(\bOAB\b[^\d\n(\[]{0,20})\d[\d.]*\d\b").unwrap());
    /// O nome de uma palavra só ("o Senhor Fulano"), que o kit deixa.
    static SENHOR: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(
            r"\b((?i:Nossa)\s+)?([Ss]enhora?\s+)(\p{Lu}\p{L}+)(?:\s+(?:d[aeo]s?\s+)?\p{Lu}\p{L}*)*",
        )
        .unwrap()
    });
    const CARGOS: [&str; 10] = [
        "Superintendente",
        "Secretário",
        "Secretária",
        "Secretaria",
        "Subsecretário",
        "Gerente",
        "Auditor",
        "Auditora",
        "Prefeito",
        "Contribuinte",
    ];
    let t = sem_dados_pessoais(texto, &[]);
    let t = OAB.replace_all(&t, format!("${{1}}{MARCA}"));
    let t = sem_email(&t, MARCA);
    let t = INSCRICAO.replace_all(&t, MARCA);
    SENHOR
        .replace_all(&t, |c: &regex::Captures| {
            if c.get(1).is_some() || CARGOS.contains(&&c[3]) {
                c[0].to_string()
            } else {
                format!("{}{NOME_OMITIDO}", &c[2])
            }
        })
        .into_owned()
}

/// O texto com `marca` no lugar dos e-mails; o do Estado fica.
pub fn sem_email(texto: &str, marca: &str) -> String {
    /// O ponto que acaba a frase não é do e-mail.
    static EMAIL: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"[\w.+-]+@[\w-]+(?:\.[\w-]+)+").unwrap());
    EMAIL
        .replace_all(texto, |c: &regex::Captures| {
            if c[0].ends_with(".gov.br") {
                c[0].to_string()
            } else {
                marca.to_string()
            }
        })
        .into_owned()
}

/// Os nomes de empresa que ficaram no texto: as palavras com maiúscula antes de "LTDA", "S/A", "S.A." ou "EIRELI"
/// (D-SECON-7). O nome escondido ("[...] LTDA", "............ S/A") não tem nenhuma.
fn nomes_de_empresa(corpo: &str) -> BTreeSet<String> {
    static EMPRESA: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(
            r"(?:\p{Lu}[\p{L}&]*,?\s+(?:(?:d[aeo]s?|e|&|–|-)\s+)?)+(?:LTDA|Ltda|EIRELI|Eireli|S/A|S\.\s?A)\b",
        )
        .unwrap()
    });
    EMPRESA
        .find_iter(corpo)
        .map(|m| clean(m.as_str()))
        .collect()
}

// ───────────────────────────── um documento por parecer ─────────────────────────────

/// Os documentos, um por chave (D-SECON-4): fica a cópia que não mostra o requerente e, no empate, a de ID maior. A
/// `trilha` junta os assuntos de todas.
fn documentos(lidos: Vec<(&Arquivo, Parecer)>) -> Vec<(DocHeader, String)> {
    let mut por_chave: BTreeMap<Chave, Vec<(&Arquivo, Parecer)>> = BTreeMap::new();
    for (a, p) in lidos {
        por_chave.entry(p.chave).or_default().push((a, p));
    }
    por_chave
        .into_iter()
        .map(|(chave, copias)| {
            let assuntos: BTreeSet<&str> = copias.iter().map(|(a, _)| assunto(a)).collect();
            let trilha = assuntos
                .into_iter()
                .collect::<Vec<_>>()
                .join(SEPARADOR_TRILHA);
            let (a, p) = copias
                .into_iter()
                .min_by_key(|(a, p)| (p.mostra_requerente, Reverse(a.id)))
                .expect("toda chave tem uma cópia");
            let mut h = mddoc::cabecalho_jurisprudencia(&chave.titulo(), &p.ementa, &a.url());
            h.trilha = trilha;
            (h, p.corpo)
        })
        .collect()
}

/// A pasta do arquivo: "Crédito fiscal", "Pareceres Normativos".
fn assunto(a: &Arquivo) -> &str {
    a.caminho.rsplit('/').nth(1).unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Um parecer de 3 páginas com o bloco do requerente, os rodapés e as palavras partidas, com os nomes e os números
    /// trocados.
    const PDF: &str = include_str!("../tests/fixtures/se-parecer.txt");

    fn parecer(pdf: &str) -> Result<Parecer> {
        ler(pdf, &vocabulario([PDF].into_iter()))
    }

    fn arquivo(id: u32, caminho: &str) -> Arquivo {
        Arquivo {
            id,
            caminho: format!("/Pareceres Tributrios/{caminho}"),
            numero: String::new(),
            criado: None,
        }
    }

    #[test]
    fn o_parecer_vai_do_relatorio_a_data_sem_timbre_rodape_e_assinatura() {
        let p = parecer(&PDF.replace("E-COMMERCE –", "CNPJ 11.444.777/0001-61 –")).unwrap();
        assert_eq!(p.chave.titulo(), "Parecer Consultivo SEFAZ/SE nº 13/2026");
        assert_eq!(
            p.ementa,
            "ICMS – CNPJ [CNPJ 1] – TRANSFERÊNCIA INTERNA – NÃO INCIDÊNCIA – O estabelecimento de e-commerce não destaca o \
             imposto."
        );
        assert_eq!(
            p.corpo,
            "RELATÓRIO\n\
             A sociedade empresária [...], inscrita no CNPJ sob o nº [CNPJ 2]\n\
             e no CACESE sob o nº [...], por meio do seu sócio, o Senhor [NOME OMITIDO], CPF [CPF 1], com sede em Nossa Senhora das \
             Dores/SE, apresentou\n\
             consulta no Processo nº 16000.79.000001/2026-19, com a transferência\n\
             de mercadorias. A consulente FICTÍCIA COMÉRCIO S/A pede resposta\n\
             sobre o art. 616-A\n\
             do RICMS/SE e a interna,\n\
             e conclui-se\n\
             o relatório, sobre e-commerce e a operação interna.\n\
             FUNDAMENTAÇÃO\n\
             IV- vendedor não é a pessoa física.\n\
             CONCLUSÃO\n\
             Não incide o ICMS. É o parecer.\n\
             Aracaju, 16 de junho de 2026."
        );
        assert!(p.mostra_requerente);
    }

    #[test]
    fn o_numero_da_oab_nao_leva_o_comeco_do_cpf() {
        let p = parecer(&PDF.replace("É o parecer.", "Da OAB, CPF 529.982.247-25.")).unwrap();
        assert!(p.corpo.contains("Da OAB, CPF [CPF 2].\n"), "{}", p.corpo);
    }

    #[test]
    fn o_titulo_traz_a_especie_e_muda_de_forma() {
        let t = |linha: &str| chave(linha).map(|c| c.titulo());
        for (linha, titulo) in [
            (
                "PARECER CONSULTIVO/SE Nº 0058/2025",
                "Parecer Consultivo SEFAZ/SE nº 58/2025",
            ),
            (
                "PARECER CONSULTIVO Nº 0016/2026",
                "Parecer Consultivo SEFAZ/SE nº 16/2026",
            ),
            (
                "PARECER NORMATIVO SEFAZ/SE Nº 0001/2026",
                "Parecer Normativo SEFAZ/SE nº 1/2026",
            ),
            (
                "PARECER DELIBERATIVO SEFAZ/SE Nº 40/2024",
                "Parecer Deliberativo SEFAZ/SE nº 40/2024",
            ),
        ] {
            assert_eq!(t(linha).as_deref(), Some(titulo));
        }
        assert_eq!(t("conforme o PARECER CONSULTIVO SEFAZ/SE Nº 1/2024"), None);
        assert_eq!(
            t("PARECER CONSULTIVO SEFAZ/SE Nº 1/2024, que decidiu"),
            None
        );
    }

    #[test]
    fn sem_o_titulo_do_relatorio_ele_comeca_quando_o_texto_volta_a_margem() {
        let p = parecer(&PDF.replace("                    RELATÓRIO\n", "")).unwrap();
        assert!(p.ementa.ends_with("não destaca o imposto."));
        assert!(p.corpo.starts_with("A sociedade empresária [...]"));
        let fatos = parecer(&PDF.replace("RELATÓRIO", "I – DOS FATOS")).unwrap();
        assert!(fatos.corpo.starts_with("I – DOS FATOS\nA sociedade"));
    }

    #[test]
    fn o_pdf_sem_titulo_ou_sem_data_nao_se_le() {
        let erro = |pdf: String| parecer(&pdf).unwrap_err().to_string();
        assert!(erro(PDF.replace("PARECER CONSULTIVO", "OFÍCIO")).contains("sem o título"));
        assert!(erro(PDF.replace("Aracaju, 16", "Em 16")).contains("sem a data"));
    }

    #[test]
    fn o_que_escapou_do_anonimato_ganha_a_marca_e_o_resto_fica() {
        assert_eq!(esconder("(CACESE nº 27.000.001-5)"), "(CACESE nº [...])");
        // O algarismo de uma marca não é o número da OAB.
        assert_eq!(
            esconder("na OAB/SE nº 1.234, na OAB e no CPF [CPF 12]"),
            "na OAB/SE nº [...], na OAB e no CPF [CPF 12]"
        );
        assert_eq!(
            esconder("a Senhora Beltrana\nMaria dos Santos, sócia"),
            "a Senhora [NOME OMITIDO], sócia"
        );
        assert_eq!(
            esconder("o Senhor Sicrano (...) e a senhora Beltrana"),
            "o Senhor [NOME OMITIDO] (...) e a senhora [NOME OMITIDO]"
        );
        assert_eq!(
            esconder(
                "o Advogado Sicrano Exemplo\nde Tal, OAB/SE sob o n° 1.234, por fulano.tal@exemplo.com.br."
            ),
            "o Advogado [NOME OMITIDO], OAB/SE sob o n° [...], por [...]."
        );
        for fica in [
            "o Senhor Secretário de Estado",
            "o Senhor Secretaria de Estado da Educação",
            "o canal setor@exemplo.se.gov.br,",
            "Nossa Senhora Aparecida",
            "o Senhor [...] pediu",
            "Processo nº 16000.79.000001/2026-19",
            "Lei nº 7.651/2013, art. 27.000",
        ] {
            assert_eq!(esconder(fica), fica);
        }
    }

    #[test]
    fn o_nome_de_empresa_solto_e_listado_e_o_escondido_nao() {
        let nomes = |t: &str| nomes_de_empresa(t).into_iter().collect::<Vec<_>>();
        assert_eq!(
            nomes(
                "a empresa Fictícia Indústria\nde Alimentos LTDA, e a FICTÍCIA DATA S.A., de novo a FICTÍCIA DATA S.A."
            ),
            ["FICTÍCIA DATA S.A", "Fictícia Indústria de Alimentos LTDA"]
        );
        assert!(nomes("a [...] LTDA, a ............ S/A e a (.....) Ltda.").is_empty());
    }

    #[test]
    fn a_palavra_partida_se_junta_e_a_composta_guarda_o_hifen() {
        let v = vocabulario(
            ["a base do matéria-prima cana-de-açúcar interna".to_string()]
                .iter()
                .map(|s| s.as_str()),
        );
        for (antes, depois, composta) in [
            ("ba", "se", false),
            ("conclui", "se", true),
            ("matéria", "prima", true),
            ("cana", "de-açúcar", true),
            ("sepa", "ração", false),
            ("art. 616", "A", true),
            ("nº 1412", "6/01", true),
            ("INTER", "NA,", false),
        ] {
            assert_eq!(e_composta(antes, depois, &v), composta, "{antes}-{depois}");
        }
    }

    #[test]
    fn o_mesmo_parecer_em_dois_assuntos_fica_com_a_copia_que_esconde_o_requerente() {
        let mostra = parecer(PDF).unwrap();
        let esconde = || Parecer {
            mostra_requerente: false,
            ..parecer(PDF).unwrap()
        };
        let (a, b, c) = (
            arquivo(30, "Consultas por assunto/PSDI/par0013-26.pdf"),
            arquivo(10, "Consultas por assunto/Crédito fiscal/par0013-26.pdf"),
            arquivo(20, "Consultas por assunto/Crédito fiscal/par13-26.pdf"),
        );
        let normativo = Parecer {
            chave: Chave {
                especie: Especie::Normativo,
                ..mostra.chave
            },
            ..esconde()
        };
        let n = arquivo(40, "Pareceres Normativos/pn13-26.pdf");
        let docs = documentos(vec![
            (&a, mostra),
            (&b, esconde()),
            (&c, esconde()),
            (&n, normativo),
        ]);
        assert_eq!(docs.len(), 2);
        assert_eq!(docs[0].0.trilha, "Crédito fiscal · PSDI");
        assert!(
            docs[0]
                .0
                .link
                .ends_with("/Cr%C3%A9dito%20fiscal/par13-26.pdf")
        );
        assert_eq!(docs[1].0.titulo, "Parecer Normativo SEFAZ/SE nº 13/2026");
        assert_eq!(docs[1].0.trilha, "Pareceres Normativos");
    }

    #[test]
    fn o_recorte_pelo_nome_so_dispensa_o_que_traz_um_ano_antigo() {
        let r = |nome: &str| do_recorte(&arquivo(1, nome));
        for fica in [
            "par0016-26.pdf",
            "par0009-2026.pdf",
            "parecer-174.pdf",
            "p 1-20 (2).pdf",
        ] {
            assert!(r(fica), "{fica}");
        }
        for sai in [
            "parecer436-17 (2).pdf",
            "parecer331-017.pdf",
            "parecer103-2013.pdf",
            "p1-19.pdf",
        ] {
            assert!(!r(sai), "{sai}");
        }
    }
}
