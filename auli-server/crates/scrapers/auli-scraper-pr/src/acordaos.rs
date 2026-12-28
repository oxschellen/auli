//! acordaos — Acórdãos do **CCRF** (Conselho de Contribuintes e Recursos Fiscais), a segunda instância
//! administrativa do PR (irmão do TARF do RS e do TAT de SC). Estudo: `docs/ESTUDO-PR-CCRF.md`.
//!
//! FONTE — a infobase Folio `ACORDAOS_PESQ` ([`crate::folio`]), um acórdão por documento (D-CCRF-1).
//! A árvore é `ACÓRDÃOS DO CCRF / <colegiado> / <ano> / [PAF | e-PAF] / <acórdão>`; a divisão em
//! séries começa entre 2023 e 2025, conforme o colegiado. Os sumários vêm sempre da rede, o documento
//! vem do cache.
//!
//! RECORTE — anos de **2020 em diante** (D-CCRF-2). Só a 1ª e a 2ª Câmara e o Pleno têm esses anos
//! (D-CCRF-3): a 3ª e a 4ª acabaram antes, e "Acórdãos outros" é de 1999.
//!
//! IDENTIDADE — (colegiado, série, número, ano), lida do **rótulo**, não da pasta (D-CCRF-5):
//! `Acórdão.........: 6/2025 1ª CÂMARA` ou `Acórdão: EPAF-0062/2025 – 1ª Câmara`. O título sai dela
//! (`ACÓRDÃO 6/2025 1ª CÂMARA`, `ACÓRDÃO EPAF-0062/2025 1ª CÂMARA`), e o nome do arquivo, do título.
//! O mesmo acórdão em dois nós (o 14/2024 da 2ª Câmara) fica com o 1º.
//!
//! DOCUMENTO (estudo §5) — o cabeçalho `Rótulo.....: valor` até a 1ª linha em branco, a ementa, o
//! dispositivo (`Vistos, relatados…`, que falta em quase todo e-PAF) e as assinaturas, que saem. O
//! `## resumo` é a ementa inteira e o `ementa` do cabeçalho é o 1º parágrafo dela (D-CCRF-6): não há
//! passo de LLM. A série PAF de 2024 em diante vem em largura fixa; ver [`paragrafos`]. Dois
//! documentos trazem outro acórdão colado, sem nó próprio, que vira um `.md` à parte (estudo §10,
//! [`ler_acordao`]).
//!
//! SAÍDA — `data/pr/docs/acordaos/<slug>.md`, a coleção `acordaos` com o tribunal da entidade
//! (D-CCRF-4). "Existe ⇒ pula": o documento de quem já está na árvore nem é lido.

use std::collections::{HashMap, HashSet};
use std::path::Path;
use std::sync::LazyLock;
use std::time::Duration;

use anyhow::{Context, Result, anyhow, bail};
use regex::Regex;

use auli_contract::mddoc::{self, DocHeader};
use auli_scraper_kit::build_agent;
use auli_scraper_kit::html::{Opcoes, html_para_texto};
use auli_scraper_kit::pessoais::Marcas;

use crate::consultas::UA;
use crate::folio::{self, Folio, Fonte, No};

const DOCS_DIR: &str = "../data/pr/docs/acordaos";
/// A raiz da infobase dos acórdãos.
const RAIZ: &str = "ACORDAOS_PESQ";
/// D-CCRF-2.
const ANO_MINIMO: u32 = 2020;
/// Guarda contra sumário truncado: 2.592 em 06/12/2026.
const MIN_ACORDAOS: usize = 2400;
/// Documentos por escrita na árvore.
const LOTE: usize = 200;

/// `Acórdão.........: 6/2025 1ª CÂMARA`, `… PLENO`, `Acórdão: EPAF-0062/2025 – 1ª Câmara` (o separador
/// pode ser `-`, `–` ou faltar) e `Acordão`, sem acento (estudo §4).
static RE_ROTULO: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"(?i)^ac[óo]rd[ãa]o[\s.]*:\s*(epaf-)?0*(\d+)/(\d{4})\s*[-–]?\s*(?:(\d)\s*[ªºa°]\s*c[âa]mara|(pleno))",
    )
    .unwrap()
});
/// Um campo do cabeçalho: o rótulo, os pontos de preenchimento e os dois-pontos.
static RE_CAMPO: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^([^:]{1,40}?)[\s.]*:\s*(.*)$").unwrap());
/// Um papel nas assinaturas, nas formas que aparecem no acervo: `Presidente`, `Relator`, `Relatora`,
/// `Conselheiro(a) designado(a)` e o `Relato` do erro de digitação.
static RE_PAPEL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^(?:Presidente|Relatora?|Relato|Conselheiro\(a\)|designado\(a\))$").unwrap()
});
/// A linha que abre uma tese numerada: `1. `, `2) `, `I - `, `IV. `.
static RE_TESE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^(?:\d{1,2}\s*[.)-]|[IVXL]{1,6}\s*[.)–-])\s").unwrap());
static RE_BR: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)<br\s*/?>").unwrap());
static RE_TAG: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"<[^>]*>").unwrap());
static RE_ENTIDADE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"&[#a-zA-Z0-9]+;").unwrap());

/// O acórdão como o rótulo o identifica (D-CCRF-5).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
struct Identidade {
    /// `1ª CÂMARA`, `2ª CÂMARA` ou `PLENO`.
    colegiado: String,
    epaf: bool,
    numero: u32,
    ano: u32,
}

impl Identidade {
    /// O `titulo` do `.md`, de onde sai o nome do arquivo.
    fn titulo(&self) -> String {
        if self.epaf {
            format!(
                "ACÓRDÃO EPAF-{:04}/{} {}",
                self.numero, self.ano, self.colegiado
            )
        } else {
            format!("ACÓRDÃO {}/{} {}", self.numero, self.ano, self.colegiado)
        }
    }
}

/// O que o documento traz, já sem as assinaturas.
#[derive(Debug, PartialEq)]
struct Acordao {
    /// Os campos `Rótulo: valor`, sem os pontos de preenchimento.
    cabecalho: Vec<String>,
    /// Os parágrafos da ementa. O 1º é o assunto.
    ementa: Vec<String>,
    /// `Vistos, relatados e discutidos…`, quando há.
    dispositivo: Option<String>,
}

/// Uma linha do documento, entre dois `<BR />`.
struct Linha {
    texto: String,
    /// A largura no fonte, com cada entidade (`&nbsp;`) contando um caractere.
    largura: usize,
    /// Começa com o recuo da largura fixa.
    recuada: bool,
}

pub fn run(use_cache: bool) -> Result<()> {
    let folio = Folio::new(build_agent(UA, Some(Duration::from_secs(60))), use_cache);
    let acordaos = listar(&folio)?;
    println!(
        "📇 {} acórdãos de {ANO_MINIMO} em diante no Folio.",
        acordaos.len()
    );
    if acordaos.len() < MIN_ACORDAOS {
        bail!(
            "o sumário devolveu {} acórdãos (< MIN {MIN_ACORDAOS}); abortando para não truncar.",
            acordaos.len()
        );
    }

    let dir = Path::new(DOCS_DIR);
    std::fs::create_dir_all(dir).with_context(|| format!("criar {DOCS_DIR}"))?;
    // Quem tem nó próprio, mais os acórdãos colados que já entraram.
    let mut listados: HashSet<Identidade> = acordaos.iter().map(|(id, _)| id.clone()).collect();
    let (mut criados, mut pulados, mut falhas, mut apensos) = (0usize, 0usize, 0usize, 0usize);
    let mut lote: Vec<(DocHeader, Option<String>, String)> = Vec::new();
    let total = acordaos.len();
    for (i, (id, no)) in acordaos.iter().enumerate() {
        let titulo = id.titulo();
        if dir.join(format!("{}.md", mddoc::slug(&titulo))).exists() {
            pulados += 1;
        } else {
            // `listar` só devolve folha com documento.
            let doc = no.doc.as_deref().unwrap_or_default();
            let link = folio::url(doc);
            match folio.html(doc).and_then(|h| ler_acordao(&h)) {
                Ok(pedacos) => {
                    for (apenso, a) in pedacos {
                        let Some(rotulo) = apenso else {
                            lote.push(documento(&titulo, &no.rotulo, &link, &a));
                            continue;
                        };
                        // Outro acórdão dentro deste documento: entra com o link do hospedeiro,
                        // a não ser que tenha nó próprio ou já tenha entrado.
                        match identidade(&rotulo) {
                            Some(outro) if listados.insert(outro.clone()) => {
                                println!(
                                    "   ⊕ {} vem dentro do documento do {titulo}",
                                    outro.titulo()
                                );
                                lote.push(documento(&outro.titulo(), &rotulo, &link, &a));
                                apensos += 1;
                            }
                            _ => println!(
                                "   ⤫ o documento do {titulo} repete {rotulo:?}, que já está na lista"
                            ),
                        }
                    }
                }
                Err(e) => {
                    eprintln!("⚠️  {titulo}: {e:#}");
                    falhas += 1;
                }
            }
        }
        if lote.len() >= LOTE || i + 1 == total {
            let (c, p) = mddoc::escrever_lote_se_ausente_com_resumo(dir, &lote)?;
            criados += c;
            pulados += p;
            lote.clear();
        }
        if (i + 1) % 200 == 0 {
            println!("  … {}/{total}", i + 1);
        }
    }
    println!(
        "✅ árvore {}: {criados} novo(s), {pulados} já existente(s) (pulados), {falhas} documento(s) \
         ilegível(is). {apensos} acórdão(s) sem nó próprio, achados dentro do documento de outro.",
        dir.display()
    );
    Ok(())
}

/// Os acórdãos do recorte, na ordem do sumário: colegiado → ano → (série) → acórdão. Rótulo sem
/// identidade e acórdão repetido ficam fora e vão para o log.
fn listar(fonte: &impl Fonte) -> Result<Vec<(Identidade, No)>> {
    let mut out = Vec::new();
    let mut vistos: HashSet<Identidade> = HashSet::new();
    for colegiado in fonte.filhos(RAIZ, true)? {
        let Some(cp) = &colegiado.cp else { continue };
        for no_ano in fonte.filhos(cp, true)? {
            let no_recorte = no_ano
                .rotulo
                .trim()
                .parse::<u32>()
                .is_ok_and(|ano| ano >= ANO_MINIMO);
            let (true, Some(cp)) = (no_recorte, &no_ano.cp) else {
                continue;
            };
            let antes = out.len();
            for no in folhas(fonte, cp)? {
                match identidade(&no.rotulo) {
                    Some(id) if vistos.insert(id.clone()) => out.push((id, no)),
                    Some(id) => println!(
                        "   ⤫ {} aparece de novo, fica o 1º: {:?}",
                        id.titulo(),
                        no.doc
                    ),
                    None => println!("   ⤫ rótulo sem identidade, fora: {:?}", no.rotulo),
                }
            }
            println!(
                "  {} {}: {} acórdãos",
                colegiado.rotulo,
                no_ano.rotulo,
                out.len() - antes
            );
        }
    }
    Ok(out)
}

/// Os documentos abaixo de `cp`, descendo nas séries (PAF, e-PAF).
fn folhas(fonte: &impl Fonte, cp: &str) -> Result<Vec<No>> {
    let mut out = Vec::new();
    for no in fonte.filhos(cp, true)? {
        match (&no.cp, &no.doc) {
            (Some(c), _) => out.extend(folhas(fonte, c)?),
            (None, Some(_)) => out.push(no),
            (None, None) => {}
        }
    }
    Ok(out)
}

fn identidade(rotulo: &str) -> Option<Identidade> {
    let c = RE_ROTULO.captures(rotulo.trim())?;
    let colegiado = match c.get(4) {
        Some(n) => format!("{}ª CÂMARA", n.as_str()),
        None => "PLENO".to_string(),
    };
    Some(Identidade {
        colegiado,
        epaf: c.get(1).is_some(),
        numero: c[2].parse().ok()?,
        ano: c[3].parse().ok()?,
    })
}

/// `Rótulo.....: valor` → `Rótulo: valor`. O que não é campo volta como veio.
fn campo(linha: &str) -> String {
    match RE_CAMPO.captures(linha) {
        Some(c) => format!("{}: {}", c[1].trim(), c[2].trim()),
        None => linha.to_string(),
    }
}

/// Lê o documento do Folio: o que vem depois do título (a tabela após a trilha) até o formulário do
/// contador de ocorrências, uma linha por `<BR />`. Às vezes vem, colado depois das assinaturas, outro
/// acórdão inteiro (o 138/2021 no documento do 133/2021): o rótulo dele, numa linha fora do cabeçalho,
/// corta o documento. O 1º pedaço é o do próprio nó; cada outro vem com a linha do seu rótulo.
fn ler_acordao(html: &str) -> Result<Vec<(Option<String>, Acordao)>> {
    let inicio = html
        .find(r##"<body bgcolor="#ffffff">"##)
        .and_then(|b| html[b..].find("<hr>").map(|h| b + h))
        .and_then(|h| html[h..].find("</TABLE>").map(|t| h + t + "</TABLE>".len()))
        .ok_or_else(|| anyhow!("documento do Folio sem a trilha e o título"))?;
    let fim = html[inicio..]
        .find(r#"<FORM NAME="LPHitCountForm">"#)
        .map_or(html.len(), |f| inicio + f);
    let linhas: Vec<Linha> = RE_BR
        .split(&html[inicio..fim])
        .map(|bruta| {
            let bruta = bruta.trim_matches(['\r', '\n']);
            Linha {
                texto: html_para_texto(bruta, Opcoes::default()),
                largura: largura(bruta),
                recuada: bruta.starts_with("&nbsp;&nbsp;&nbsp;&nbsp;"),
            }
        })
        .collect();

    // Dentro do cabeçalho o rótulo pode se repetir (o EPAF-0052/2024): ali não corta.
    let (_, branca) = cabecalho(&linhas)?;
    let cortes: Vec<usize> = (branca..linhas.len())
        .filter(|&i| RE_ROTULO.is_match(&linhas[i].texto))
        .collect();
    let mut pedacos = vec![(
        None,
        acordao(&linhas[..cortes.first().copied().unwrap_or(linhas.len())])?,
    )];
    for (k, &c) in cortes.iter().enumerate() {
        let rotulo = linhas[c].texto.clone();
        let ate = cortes.get(k + 1).copied().unwrap_or(linhas.len());
        let a =
            acordao(&linhas[c + 1..ate]).with_context(|| format!("o acórdão colado {rotulo:?}"))?;
        pedacos.push((Some(rotulo), a));
    }
    Ok(pedacos)
}

/// Onde o cabeçalho começa (a 1ª linha com texto) e acaba (a 1ª linha em branco depois dela). Sem a
/// linha em branco, tudo é cabeçalho e falta a ementa.
fn cabecalho(linhas: &[Linha]) -> Result<(usize, usize)> {
    let comeco = linhas
        .iter()
        .position(|l| !l.texto.is_empty())
        .ok_or_else(|| anyhow!("documento vazio"))?;
    let branca = linhas[comeco..]
        .iter()
        .position(|l| l.texto.is_empty())
        .map_or(linhas.len(), |b| comeco + b);
    Ok((comeco, branca))
}

/// Um acórdão: o cabeçalho, a ementa e o dispositivo. Linha do cabeçalho sem rótulo continua o campo
/// anterior (o nome do autuado que quebrou).
fn acordao(linhas: &[Linha]) -> Result<Acordao> {
    let (comeco, branca) = cabecalho(linhas)?;
    let mut campos: Vec<String> = Vec::new();
    for l in &linhas[comeco..branca] {
        match campos.last_mut() {
            Some(anterior) if !RE_CAMPO.is_match(&l.texto) => {
                anterior.push(' ');
                anterior.push_str(&l.texto);
            }
            _ => campos.push(campo(&l.texto)),
        }
    }

    let mut resto = paragrafos(sem_assinaturas(&linhas[branca..]));
    let dispositivo = resto
        .iter()
        .position(|p| p.to_lowercase().starts_with("vistos"))
        .map(|v| resto.split_off(v).join("\n"));
    if resto.is_empty() {
        bail!("sem ementa");
    }
    Ok(Acordao {
        cabecalho: campos,
        ementa: resto,
        dispositivo,
    })
}

/// A largura de uma linha no fonte: sem as tags, e cada entidade (`&nbsp;`) conta um caractere.
fn largura(bruta: &str) -> usize {
    RE_ENTIDADE
        .replace_all(&RE_TAG.replace_all(bruta, ""), "x")
        .chars()
        .count()
}

/// Tira as assinaturas do fim: as últimas linhas feitas só de nomes em caixa alta e de papéis
/// (`Presidente`, `Relator`…), com os papéis numa linha própria ou na dos nomes, e mais a régua `____`
/// e as linhas em branco. Só saem se houver um papel entre elas: um fecho em caixa alta sem papel é
/// texto.
fn sem_assinaturas(linhas: &[Linha]) -> &[Linha] {
    let assinatura = |l: &Linha| {
        l.texto
            .split_whitespace()
            .all(|p| RE_PAPEL.is_match(p) || !p.chars().any(char::is_lowercase))
    };
    let fim = linhas
        .iter()
        .rposition(|l| !assinatura(l))
        .map_or(0, |i| i + 1);
    let tem_papel = linhas[fim..]
        .iter()
        .any(|l| l.texto.split_whitespace().any(|p| RE_PAPEL.is_match(p)));
    if tem_papel { &linhas[..fim] } else { linhas }
}

/// As linhas viram parágrafos. Fora da largura fixa, cada linha já é um parágrafo. Na largura fixa
/// (a série PAF de 2024 em diante), cada linha recuada é justificada com `&nbsp;` até a mesma
/// largura, e a última linha do parágrafo fica mais curta. Daí a regra: a linha se junta à anterior
/// quando a anterior é recuada e cheia (largura ≥ a mais comum entre as recuadas), a não ser que abra
/// uma tese numerada. A linha em branco sempre separa. Um parágrafo cuja última linha também saiu
/// cheia se junta ao seguinte, o que não perde texto.
fn paragrafos(linhas: &[Linha]) -> Vec<String> {
    let mut contagem: HashMap<usize, usize> = HashMap::new();
    for l in linhas.iter().filter(|l| l.recuada) {
        *contagem.entry(l.largura).or_default() += 1;
    }
    let cheia = contagem
        .into_iter()
        .max_by_key(|&(largura, n)| (n, largura))
        .map(|(largura, _)| largura);
    let mut out: Vec<String> = Vec::new();
    let mut continua = false;
    for l in linhas {
        if l.texto.is_empty() {
            continua = false;
            continue;
        }
        match out.last_mut() {
            Some(anterior) if continua && !RE_TESE.is_match(&l.texto) => {
                anterior.push(' ');
                anterior.push_str(&l.texto);
            }
            _ => out.push(l.texto.clone()),
        }
        continua = l.recuada && cheia.is_some_and(|c| l.largura >= c);
    }
    out
}

/// O `.md` de um acórdão (D-CCRF-6): o `ementa` do cabeçalho é o 1º parágrafo da ementa, o
/// `## resumo` é a ementa inteira, e o `## corpo` é rótulo + cabeçalho + ementa + dispositivo. O CPF e o CNPJ viram
/// marca ([`Marcas`]).
fn documento(
    titulo: &str,
    rotulo: &str,
    link: &str,
    a: &Acordao,
) -> (DocHeader, Option<String>, String) {
    let mut corpo = vec![campo(rotulo)];
    corpo.extend(a.cabecalho.iter().cloned());
    corpo.push(String::new());
    corpo.extend(a.ementa.iter().cloned());
    if let Some(d) = &a.dispositivo {
        corpo.push(String::new());
        corpo.push(d.clone());
    }
    let mut h = mddoc::cabecalho_jurisprudencia(titulo, &a.ementa[0], link);
    let (mut resumo, mut corpo) = (a.ementa.join("\n"), corpo.join("\n"));
    Marcas::default().fechar(&mut [&mut h.ementa, &mut resumo, &mut corpo]);
    (h, Some(resumo), corpo)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// O documento como o Folio serve: o JavaScript do visualizador, a trilha, a tabela do título e o
    /// corpo com um `<BR />` por linha.
    fn doc(rotulo: &str, corpo: &str) -> String {
        format!(
            "<html><head><script>function x(){{ parent.frames['toc']; }}</script></head>\n\
             <body bgcolor=\"#ffffff\">\n<font><b> ACÓRDÃOS DO CCRF/1ª CÂMARA/2020/</b></font>\n<hr>\n\
             <TABLE BORDER=0><TR><TD><P ALIGN=JUSTIFY><FONT FACE='Verdana'><B>{rotulo}</B></FONT></TD></TR>\n\
             </TABLE>\n{corpo}\n<FORM NAME=\"LPHitCountForm\">\n<INPUT TYPE=HIDDEN NAME=\"LPHitCount\" \
             VALUE=\"0\">\n</FORM>\n</body></html>"
        )
    }

    /// O documento que traz só o acórdão do próprio nó.
    fn um(html: &str) -> Acordao {
        let mut pedacos = ler_acordao(html).unwrap();
        assert_eq!(pedacos.len(), 1, "um acórdão só");
        let (rotulo, a) = pedacos.remove(0);
        assert_eq!(rotulo, None);
        a
    }

    /// 97/2020 da 1ª Câmara, encurtado: um parágrafo por linha, dispositivo e assinaturas sem a régua.
    const PAF_2020: &str = "\nP.A.F...........: 6623209-3<BR />\r\n\
        Recorrente......: OUROFORM FORMUL&Aacute;RIOS LTDA.&nbsp;&nbsp;&nbsp; <BR />\r\n\
        Num. D.O.E......: 10728<BR />\r\n<BR />\r\n\
        ICMS&nbsp; -&nbsp; Deixar&nbsp; de&nbsp; pagar&nbsp; o&nbsp; imposto. Infra&ccedil;&atilde;o&nbsp;&nbsp; caracterizada.<BR />\r\n<BR />\r\n\
        I&nbsp; -&nbsp; Inexistentes&nbsp; quaisquer&nbsp; v&iacute;cios no lan&ccedil;amento.<BR />\r\n\
        II&nbsp; -&nbsp; O diferimento n&atilde;o se aplica.<BR />\r\n\
        Recurso ordin&aacute;rio n&atilde;o provido por maioria.<BR />\r\n<BR />\r\n\
        Vistos, relatados e discutidos estes autos, acordam os Conselheiros da 1&ordf; C&acirc;mara do CCRF.<BR />\r\n<BR />\r\n\
        ROBERTO ZANINELLI COVELO TIZON&nbsp;&nbsp;&nbsp; ROBERTO ZANINELLI COVELO TIZON<BR />\r\n\
        Presidente&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp; Relator\r\n";

    /// EPAF-0001/2023 da 1ª Câmara, encurtado: o nome do autuado quebra a linha do cabeçalho, e não há
    /// dispositivo nem assinaturas.
    const EPAF_2023: &str = "\nP.A.F.: 8000736-1<BR />\r\n\
        Data da Sess&atilde;o.: 10/11/2023<BR />\r\n\
        Autuado.............: AGRICER DISTRIBUIDORA E COMERCIAL DE<BR />\r\n\
        PRODUTOS ALIMENT LTDA/ JOSE BRUNO<BR />\r\n\
        Relator(a)..........: CICERO ANTONIO EICH<BR />\r\n<BR />\r\n\
        ICMS - Tributo recolhido a menor. Solidariedade afastada.<BR />\r\n<BR />\r\n\
        N&atilde;o conhecido o recurso interposto pela pessoa jur&iacute;dica.<BR />\r\n<BR />\r\n\
        Recurso ordin&aacute;rio interposto pelo segundo autuado (solid&aacute;rio) conhecido.<BR />\r\n";

    /// 27/2026 da 2ª Câmara, encurtado: largura fixa de 75 com o recuo, as linhas cheias
    /// justificadas com `&nbsp;`. Como no real, uma linha saiu com 76, a tese 2 vem colada na 1, os
    /// fechos "rejeitada." e "unânimes." saíram cheios, e as assinaturas têm a régua.
    fn paf_2026() -> String {
        let recuo = "&nbsp;&nbsp;&nbsp;&nbsp; ";
        let curta = |t: &str| format!("{recuo}{t}");
        let larga = |t: &str, n: usize| {
            let mut l = curta(t);
            while largura(&l) < n {
                l.push_str("&nbsp;");
            }
            l
        };
        let cheia = |t: &str| larga(t, 75);
        [
            "P.A.F.................: 6637502-1".to_string(),
            "Autuado.............: PETROLEO BRASILEIRO S/A - PETROBRAS".into(),
            "Num. D.O.E......: 12231".into(),
            " ".into(),
            cheia("ICMS&nbsp; - Deixar de emitir documento fiscal. Nulidade por cerceamento de"),
            cheia("defesa.&nbsp; Inocorr&ecirc;ncia. Opera&ccedil;&otilde;es tributadas n&atilde;o"),
            curta("configurada."),
            "".into(),
            cheia("1.&nbsp; A&nbsp; alega&ccedil;&atilde;o&nbsp; de&nbsp; nulidade n&atilde;o prospera"),
            curta("ato."),
            cheia("2.&nbsp; A&nbsp; an&aacute;lise de constitucionalidade de leis cogentes e"),
            larga(
                "ao contribuinte, se for o caso, buscar a tutela jurisdicional cab&iacute;vel.",
                76,
            ),
            cheia("3. Incumbe ao sujeito passivo o &ocirc;nus da prova"),
            curta("a exig&ecirc;ncia fiscal."),
            cheia("Preliminar de nulidade por cerceamento de defesa, rejeitada."),
            cheia("Decis&otilde;es un&acirc;nimes."),
            "".into(),
            cheia("Vistos, relatados e discutidos estes autos, acordam os Conselheiros do"),
            curta("mantendo-se os demais termos do lan&ccedil;amento fiscal."),
            "".into(),
            curta("______________________________&nbsp;&nbsp; ______________________________"),
            curta("ROBERTO ZANINELLI COVELO TIZON&nbsp;&nbsp;&nbsp; SOLANGE APARECIDA LEAL PADILHA"),
            curta("&nbsp;&nbsp;&nbsp; Presidente&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp; Relator&nbsp;&nbsp; "),
        ]
        .join("<BR />\r\n")
    }

    #[test]
    fn a_identidade_sai_de_todos_os_formatos_de_rotulo() {
        for (rotulo, titulo, slug) in [
            (
                "Acórdão.........: 97/2020 1ª CÂMARA",
                "ACÓRDÃO 97/2020 1ª CÂMARA",
                "acordao-97-2020-1a-camara",
            ),
            (
                "Acórdão............: 27/2026 2ª CÂMARA",
                "ACÓRDÃO 27/2026 2ª CÂMARA",
                "acordao-27-2026-2a-camara",
            ),
            (
                "Acórdão.........: 40/2020 PLENO",
                "ACÓRDÃO 40/2020 PLENO",
                "acordao-40-2020-pleno",
            ),
            (
                "Acórdão: EPAF-0001/2023 – 1ª Câmara",
                "ACÓRDÃO EPAF-0001/2023 1ª CÂMARA",
                "acordao-epaf-0001-2023-1a-camara",
            ),
            (
                "Acórdão: EPAF-0045/2024 - 1ª Câmara",
                "ACÓRDÃO EPAF-0045/2024 1ª CÂMARA",
                "acordao-epaf-0045-2024-1a-camara",
            ),
            (
                "Acórdão: EPAF-0062/2025  2ª Câmara",
                "ACÓRDÃO EPAF-0062/2025 2ª CÂMARA",
                "acordao-epaf-0062-2025-2a-camara",
            ),
            (
                "Acórdão: EPAF-0337/2026 - Pleno",
                "ACÓRDÃO EPAF-0337/2026 PLENO",
                "acordao-epaf-0337-2026-pleno",
            ),
            (
                "Acordão.........: 6/2025 1ª CÂMARA",
                "ACÓRDÃO 6/2025 1ª CÂMARA",
                "acordao-6-2025-1a-camara",
            ),
        ] {
            let id = identidade(rotulo).unwrap_or_else(|| panic!("sem identidade: {rotulo}"));
            assert_eq!(id.titulo(), titulo, "{rotulo}");
            assert_eq!(mddoc::slug(&id.titulo()), slug, "{rotulo}");
        }
        assert_eq!(
            identidade("ACORDAO CCRF/PR N. 0005/00 1A.CAMARA"),
            None,
            "o formato de 1999"
        );
        // PAF e e-PAF com o mesmo número são acórdãos diferentes.
        assert_ne!(
            identidade("Acórdão.........: 6/2025 1ª CÂMARA"),
            identidade("Acórdão: EPAF-0006/2025 - 1ª Câmara")
        );
    }

    /// Um Folio em memória: o sumário por `cp`.
    #[derive(Default)]
    struct SumarioFalso(HashMap<String, Vec<No>>);

    impl Fonte for SumarioFalso {
        fn filhos(&self, cp: &str, _vivo: bool) -> Result<Vec<No>> {
            Ok(self.0.get(cp).cloned().unwrap_or_default())
        }
        fn texto(&self, _doc: &str) -> Result<String> {
            unreachable!("a listagem não lê documento")
        }
    }

    fn pasta(id: &str, rotulo: &str) -> No {
        No {
            cp: Some(id.to_string()),
            doc: Some(format!("/d/{id}")),
            rotulo: rotulo.to_string(),
        }
    }

    fn folha(id: &str, rotulo: &str) -> No {
        No {
            cp: None,
            doc: Some(format!("/d/{id}")),
            rotulo: rotulo.to_string(),
        }
    }

    #[test]
    fn a_listagem_desce_nas_series_fica_com_o_recorte_e_tira_o_repetido() {
        let mut f = SumarioFalso::default();
        f.0.insert(
            RAIZ.into(),
            vec![
                folha("leg", "LEGISLAÇÃO TRIBUTÁRIA"),
                pasta("c1", "1ª CÂMARA"),
                pasta("c2", "2ª CÂMARA"),
            ],
        );
        f.0.insert(
            "c1".into(),
            vec![pasta("c1-2019", "2019"), pasta("c1-2025", "2025")],
        );
        f.0.insert(
            "c1-2019".into(),
            vec![folha("a", "Acórdão.........: 9/2019 1ª CÂMARA")],
        );
        f.0.insert(
            "c1-2025".into(),
            vec![pasta("paf", "PAF"), pasta("epaf", "e-PAF")],
        );
        f.0.insert(
            "paf".into(),
            vec![folha("b", "Acórdão.........: 6/2025 1ª CÂMARA")],
        );
        f.0.insert(
            "epaf".into(),
            vec![
                folha("c", "Acórdão: EPAF-0062/2025 - 1ª Câmara"),
                folha("x", "Sem número"),
            ],
        );
        f.0.insert("c2".into(), vec![pasta("c2-2024", "2024")]);
        f.0.insert(
            "c2-2024".into(),
            vec![
                folha("d", "Acórdão.........: 14/2024 2ª CÂMARA"),
                folha("e", "Acórdão.........: 14/2024 2ª CÂMARA"),
            ],
        );
        let v = listar(&f).unwrap();
        let pares: Vec<(String, String)> = v
            .iter()
            .map(|(id, no)| (id.titulo(), no.doc.clone().unwrap()))
            .collect();
        assert_eq!(
            pares,
            [
                ("ACÓRDÃO 6/2025 1ª CÂMARA", "/d/b"),
                ("ACÓRDÃO EPAF-0062/2025 1ª CÂMARA", "/d/c"),
                ("ACÓRDÃO 14/2024 2ª CÂMARA", "/d/d"),
            ]
            .map(|(t, d)| (t.to_string(), d.to_string()))
        );
    }

    #[test]
    fn o_documento_de_um_paragrafo_por_linha_separa_cabecalho_ementa_e_dispositivo() {
        let a = um(&doc("Acórdão.........: 97/2020 1ª CÂMARA", PAF_2020));
        assert_eq!(
            a.cabecalho,
            [
                "P.A.F: 6623209-3",
                "Recorrente: OUROFORM FORMULÁRIOS LTDA.",
                "Num. D.O.E: 10728"
            ]
        );
        assert_eq!(
            a.ementa,
            [
                "ICMS - Deixar de pagar o imposto. Infração caracterizada.",
                "I - Inexistentes quaisquer vícios no lançamento.",
                "II - O diferimento não se aplica.",
                "Recurso ordinário não provido por maioria.",
            ]
        );
        assert_eq!(
            a.dispositivo.as_deref(),
            Some(
                "Vistos, relatados e discutidos estes autos, acordam os Conselheiros da 1ª Câmara do CCRF."
            ),
            "sem as assinaturas"
        );
    }

    #[test]
    fn o_campo_quebrado_continua_e_o_e_paf_vem_sem_dispositivo() {
        let a = um(&doc("Acórdão: EPAF-0001/2023 – 1ª Câmara", EPAF_2023));
        assert_eq!(
            a.cabecalho,
            [
                "P.A.F: 8000736-1",
                "Data da Sessão: 10/11/2023",
                "Autuado: AGRICER DISTRIBUIDORA E COMERCIAL DE PRODUTOS ALIMENT LTDA/ JOSE BRUNO",
                "Relator(a): CICERO ANTONIO EICH",
            ]
        );
        assert_eq!(a.ementa.len(), 3);
        assert_eq!(
            a.ementa[2],
            "Recurso ordinário interposto pelo segundo autuado (solidário) conhecido."
        );
        assert_eq!(a.dispositivo, None);
    }

    #[test]
    fn a_largura_fixa_vira_paragrafos_e_as_assinaturas_saem() {
        let a = um(&doc("Acórdão............: 27/2026 2ª CÂMARA", &paf_2026()));
        assert_eq!(a.cabecalho.len(), 3);
        assert_eq!(
            a.ementa,
            [
                "ICMS - Deixar de emitir documento fiscal. Nulidade por cerceamento de defesa. \
                 Inocorrência. Operações tributadas não configurada.",
                "1. A alegação de nulidade não prospera ato.",
                "2. A análise de constitucionalidade de leis cogentes e ao contribuinte, se for o \
                 caso, buscar a tutela jurisdicional cabível.",
                "3. Incumbe ao sujeito passivo o ônus da prova a exigência fiscal.",
                "Preliminar de nulidade por cerceamento de defesa, rejeitada. Decisões unânimes.",
            ]
        );
        assert_eq!(
            a.dispositivo.as_deref(),
            Some(
                "Vistos, relatados e discutidos estes autos, acordam os Conselheiros do mantendo-se \
                 os demais termos do lançamento fiscal."
            )
        );
    }

    #[test]
    fn so_a_linha_recuada_e_cheia_se_junta_a_seguinte() {
        let linha = |texto: &str, largura, recuada| Linha {
            texto: texto.into(),
            largura,
            recuada,
        };
        // Um parágrafo comum longo, de largura igual à cheia, não puxa o seguinte.
        let linhas = [
            linha("A.", 75, false),
            linha("B.", 10, false),
            linha("C", 75, true),
            linha("D.", 10, true),
        ];
        assert_eq!(paragrafos(&linhas), ["A.", "B.", "C D."]);
    }

    /// O 138/2021, que não tem nó próprio, colado depois das assinaturas do 133/2021 (encurtados).
    const COLADO_138: &str = "Ac&oacute;rd&atilde;o.........: 138/2021 1&ordf; C&Acirc;MARA<BR />\r\n\
        P.A.F...........: 6630323-3<BR />\r\n\
        Num. D.O.E......: 10944<BR />\r\n<BR />\r\n\
        ICMS&nbsp; &ndash;&nbsp; Transportar&nbsp; mercadoria sem nota fiscal. Medida improcedente.<BR />\r\n<BR />\r\n\
        Recurso ordin&aacute;rio provido por unanimidade.<BR />\r\n<BR />\r\n\
        Vistos, relatados e discutidos estes autos, acordam os Conselheiros da 1&ordf; C&acirc;mara.<BR />\r\n<BR />\r\n\
        ROBERTO ZANINELLI COVELO TIZON&nbsp;&nbsp;&nbsp; C&Iacute;CERO ANT&Ocirc;NIO EICH<BR />\r\n\
        Presidente&nbsp;&nbsp;&nbsp;&nbsp; Relator\r\n";

    #[test]
    fn o_acordao_colado_depois_das_assinaturas_vira_outro_pedaco() {
        // Dois colados, para ver que cada pedaço acaba onde o seguinte começa.
        let colado_139 = COLADO_138.replace("138/2021", "139/2021");
        let corpo = format!(
            "{}<BR />\r\n{}<BR />\r\n{colado_139}",
            PAF_2020.trim_end(),
            COLADO_138.trim_end()
        );
        let pedacos = ler_acordao(&doc("Acórdão.........: 97/2020 1ª CÂMARA", &corpo)).unwrap();
        assert_eq!(pedacos.len(), 3);
        assert_eq!(pedacos[1].1, pedacos[2].1);
        assert_eq!(
            pedacos[2].0.as_deref(),
            Some("Acórdão.........: 139/2021 1ª CÂMARA")
        );
        let (rotulo, a) = &pedacos[0];
        assert_eq!(*rotulo, None);
        assert_eq!(
            a,
            &um(&doc("Acórdão.........: 97/2020 1ª CÂMARA", PAF_2020)),
            "o hospedeiro fica como se viesse só"
        );
        let (rotulo, a) = &pedacos[1];
        assert_eq!(
            rotulo.as_deref(),
            Some("Acórdão.........: 138/2021 1ª CÂMARA")
        );
        assert_eq!(a.cabecalho, ["P.A.F: 6630323-3", "Num. D.O.E: 10944"]);
        assert_eq!(
            a.ementa,
            [
                "ICMS – Transportar mercadoria sem nota fiscal. Medida improcedente.",
                "Recurso ordinário provido por unanimidade.",
            ]
        );
        assert_eq!(
            a.dispositivo.as_deref(),
            Some(
                "Vistos, relatados e discutidos estes autos, acordam os Conselheiros da 1ª Câmara."
            )
        );

        // O colado sem ementa derruba o documento, com o rótulo dele no erro.
        let corpo = format!(
            "{}<BR />\r\nAcórdão.........: 138/2021 1ª CÂMARA<BR />\r\nP.A.F...: 1",
            PAF_2020.trim_end()
        );
        let erro = ler_acordao(&doc("x", &corpo)).unwrap_err();
        assert!(format!("{erro:#}").contains("138/2021"), "{erro:#}");
    }

    #[test]
    fn o_rotulo_repetido_no_cabecalho_nao_corta() {
        let corpo = "Ac&oacute;rd&atilde;o: EPAF-0052/2024 - 1&ordf; C&acirc;mara<BR />\r\n\
            P.A.F.: 8000736-1<BR />\r\n<BR />\r\nICMS - Tributo recolhido a menor.<BR />\r\n";
        let a = um(&doc("Acórdão: EPAF-0052/2024 - 1ª Câmara", corpo));
        assert_eq!(
            a.cabecalho,
            ["Acórdão: EPAF-0052/2024 - 1ª Câmara", "P.A.F: 8000736-1"]
        );
        assert_eq!(a.ementa, ["ICMS - Tributo recolhido a menor."]);
    }

    #[test]
    fn as_assinaturas_saem_em_todos_os_arranjos_e_o_fecho_sem_papel_fica() {
        let assinaturas = "ROBERTO ZANINELLI COVELO TIZON&nbsp;&nbsp;&nbsp; ROBERTO ZANINELLI COVELO TIZON<BR />\r\n\
            Presidente&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp; Relator\r\n";
        for arranjo in [
            // Erros de digitação na linha de papéis (321/2023 e 63/2025 da 1ª Câmara).
            "ROBERTO ZANINELLI COVELO TIZON<BR />\r\nPresidente&nbsp;&nbsp; ' Relator",
            "ROBERTO ZANINELLI COVELO TIZON<BR />\r\nPresidente&nbsp;&nbsp;&nbsp; Relato",
            // A relatora.
            "ROBERTO ZANINELLI COVELO TIZON<BR />\r\nPresidente&nbsp;&nbsp;&nbsp; Relatora",
            // O voto vencido do relator (482/2022 da 1ª Câmara), com a régua.
            "______________________________&nbsp;&nbsp; ______________________________<BR />\r\n\
             ROBERTO ZANINELLI COVELO TIZON&nbsp;&nbsp; GILBERTO CALIXTO<BR />\r\n\
             Presidente&nbsp;&nbsp;&nbsp;&nbsp; Conselheiro(a) designado(a)",
            // Nomes e papéis na mesma linha (104/2023 da 1ª Câmara).
            "ROBERTO ZANINELLI COVELO TIZON &nbsp; &nbsp;PAULO CEZAR PEREIRA GRUBER Presidente &nbsp; &nbsp; Relator ",
            // Um nome por linha, com o papel embaixo (47/2023 da 1ª Câmara).
            "CARLOS EDUARDO MAKOUL GASPERIN <BR />\r\nRelator <BR />\r\n&nbsp;<BR />\r\n\
             ROBERTO ZANINELLI COVELO TIZON <BR />\r\nPresidente",
        ] {
            let corpo = PAF_2020.replace(assinaturas, arranjo);
            let a = um(&doc("Acórdão.........: 97/2020 1ª CÂMARA", &corpo));
            assert_eq!(
                a.dispositivo.as_deref(),
                Some(
                    "Vistos, relatados e discutidos estes autos, acordam os Conselheiros da 1ª Câmara do CCRF."
                ),
                "{arranjo}"
            );
        }
        // Sem papel, o fecho em caixa alta é texto; e "Presidentes Relatores" não é papel.
        for fecho in ["DECISÃO UNÂNIME.", "Presidentes Relatores"] {
            let corpo = PAF_2020.replace(assinaturas, fecho);
            let a = um(&doc("Acórdão.........: 97/2020 1ª CÂMARA", &corpo));
            assert!(a.dispositivo.unwrap().ends_with(fecho), "{fecho}");
        }
    }

    #[test]
    fn o_documento_sem_cabecalho_fechado_ou_sem_ementa_e_erro() {
        assert!(ler_acordao("<html><body>sem trilha</body></html>").is_err());
        assert!(ler_acordao(&doc("x", "P.A.F...: 1<BR />\r\nNum. D.O.E...: 2")).is_err());
        assert!(ler_acordao(&doc("x", "P.A.F...: 1<BR />\r\n<BR />\r\nVistos, acordam.")).is_err());
    }

    #[test]
    fn o_md_tem_o_assunto_no_cabecalho_a_ementa_no_resumo_e_tudo_no_corpo() {
        let rotulo = "Acórdão.........: 97/2020 1ª CÂMARA";
        let a = um(&doc(rotulo, PAF_2020));
        let (h, resumo, corpo) = documento("ACÓRDÃO 97/2020 1ª CÂMARA", rotulo, "https://x/d", &a);
        assert_eq!(
            h.ementa,
            "ICMS - Deixar de pagar o imposto. Infração caracterizada."
        );
        assert_eq!((h.link.as_str(), h.trilha.as_str()), ("https://x/d", ""));
        assert!(h.resumo_info.is_none(), "o resumo não vem de LLM");
        assert_eq!(resumo.as_deref(), Some(a.ementa.join("\n").as_str()));
        assert!(corpo.starts_with("Acórdão: 97/2020 1ª CÂMARA\nP.A.F: 6623209-3\n"));
        assert!(corpo.ends_with("\n\nVistos, relatados e discutidos estes autos, acordam os Conselheiros da 1ª Câmara do CCRF."));
        assert!(!corpo.contains("Presidente"));
    }

    #[test]
    fn o_numero_vira_marca_no_cabecalho_no_resumo_e_no_corpo() {
        let rotulo = "Acórdão.........: 97/2020 1ª CÂMARA";
        let html = PAF_2020
            .replacen("ICMS&nbsp;", "ICMS do CNPJ 11.222.333/0001-81&nbsp;", 1)
            .replacen("LTDA.", "LTDA, CPF 529.982.247-25", 1)
            .replacen(
                "n&atilde;o se aplica",
                "ao CPF 111.444.777-35 e ao CNPJ 11.222.333/0001-81",
                1,
            );
        let a = um(&doc(rotulo, &html));
        let (h, resumo, corpo) = documento("ACÓRDÃO 97/2020 1ª CÂMARA", rotulo, "https://x/d", &a);
        assert!(
            h.ementa.starts_with("ICMS do CNPJ [CNPJ 1] - "),
            "{}",
            h.ementa
        );
        // A conta segue a ordem de leitura: o resumo vem antes do cabeçalho do corpo.
        let resumo = resumo.unwrap();
        assert!(
            resumo.contains("diferimento ao CPF [CPF 1] e ao CNPJ [CNPJ 1]."),
            "{resumo}"
        );
        assert!(corpo.contains("LTDA, CPF [CPF 2]\n"), "{corpo}");
        assert!(
            corpo.contains("diferimento ao CPF [CPF 1] e ao CNPJ [CNPJ 1]."),
            "{corpo}"
        );
    }
}
