//! consultas — **Consultas Tributárias** do Setor Consultivo da SEFA-PR.
//!
//! FONTE: a infobase `CONSULTAS_PESQ` do Folio da SEFA ([`crate::folio`]), uma consulta por documento.
//! Até 12/2026 eram os PDFs anuais (`SEFADOCUMENTOS/<code>.pdf`), cortados em consultas por um marcador
//! no texto. O corte errava em ~3% do acervo: anexos de consultas antigas citadas viravam consultas
//! falsas ou tomavam o lugar das reais, e marcadores fora do padrão fundiam uma consulta na anterior.
//! Estudo e decisões D-PRC-1..4: `docs/ESTUDO-PR-Consultas-Folio.md`.
//!
//! A ÁRVORE: `SETOR CONSULTIVO / ANO: AAAA / CONSULTA Nº: NNN, de <data> / <filhos>`. O texto de uma
//! consulta é o documento de cada filho, descendo nos expansíveis. Em geral há um filho só (a
//! `SÚMULA`, com o corpo dentro), mas em 2009 o corpo virou outro filho. O documento do nó da consulta
//! repete o do 1º filho (390 de 390 medidos), por isso só é lido quando ela não tem filhos.
//!
//! RECORTE: 2007 em diante (D-PRC-2). Rótulos `(excluída)`, `INUTILIZADA`, `sem efeito`,
//! `cancelad…` ou sem número não são consultas: ficam fora e vão para o log.
//!
//! SAÍDA: `data/pr/docs/consultas/consulta-no-<n>-<ano>.md`. "Existe ⇒ pula", com uma exceção: o `.md`
//! que ainda aponta para o PDF anual é **migrado** (D-PRC-3/4). Se o corpo dele é o mesmo do Folio,
//! troca só `link` e `## corpo`, e o `## resumo` (e com ele o vetor) fica. Se é outro, o `.md` é
//! regravado do Folio sem resumo, e o `auli-collections pr sinopse` o refaz. O que sobra apontando
//! para o PDF não existe no Folio e é listado no fim, para o `auli remover`.

use std::collections::{HashMap, HashSet};
use std::path::Path;
use std::sync::LazyLock;
use std::time::Duration;

use anyhow::{Context, Result, bail};
use regex::Regex;

use auli_contract::arquivo::escrever_atomico;
use auli_contract::mddoc;
use auli_scraper_kit::pessoais::{Marcas, sem_marca_partida};
use auli_scraper_kit::{build_agent, clean};

use crate::folio::{self, Folio, Fonte, No};

const DOCS_DIR: &str = "../data/pr/docs/consultas";
pub(crate) const UA: &str =
    "AuliBot/0.1 (+https://github.com/oxschellen/auli; carlos.schellenberger@gmail.com)";
pub(crate) const COURTESY: Duration = Duration::from_millis(1000);
/// A raiz da infobase das consultas.
const RAIZ: &str = "CONSULTAS_PESQ";
/// D-PRC-2: o recorte de sempre.
const ANO_MINIMO: i32 = 2007;
/// Guarda contra sumário truncado: 2.072 em 06/12/2026.
const MIN_CONSULTAS: usize = 2000;
/// D-PRC-3: o corpo do PDF e o do Folio são "a mesma consulta" quando cada um contém ao menos esta
/// fração das palavras do outro, na ordem. Linha de título e tabelas que o `pdftotext` embaralha
/// ficam acima; truncada, fundida e trocada ficam abaixo (estudo §5).
const SEMELHANCA_MINIMA: f64 = 0.9;
/// O `link` dos `.md` que ainda vêm do PDF anual.
const LINK_DO_PDF: &str = "SEFADOCUMENTOS";

static RE_ANO: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"ANO:\s*(\d{4})").unwrap());
/// `CONSULTA Nº: 099`, `N°:`, `Nº.`, `Nº 099` e `CONSULTA: Nº 104` (estudo §2).
static RE_NUMERO: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)CONSULTA\s*:?\s+N\s*[º°o.]*\s*[º°]?\s*\.?\s*:?\s*0*(\d+)").unwrap()
});
static RE_NAO_E_CONSULTA: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)exclu[íi]d|cancelad|inutilizad|sem efeito").unwrap());

/// Uma consulta do sumário.
struct Consulta {
    ano: i32,
    numero: u32,
    no: No,
}

/// O que a rodada fez.
#[derive(Debug, Default)]
struct Contagem {
    novas: usize,
    puladas: usize,
    migradas: usize,
    regravadas: Vec<String>,
    fora_do_folio: Vec<String>,
}

pub fn run(use_cache: bool) -> Result<()> {
    let folio = Folio::new(build_agent(UA, Some(Duration::from_secs(60))), use_cache);
    let consultas = listar(&folio)?;
    println!(
        "📇 {} consultas de {ANO_MINIMO} em diante no Folio.",
        consultas.len()
    );
    if consultas.len() < MIN_CONSULTAS {
        bail!(
            "o sumário devolveu {} consultas (< MIN {MIN_CONSULTAS}); abortando para não truncar.",
            consultas.len()
        );
    }
    let dir = Path::new(DOCS_DIR);
    let c = sincronizar(&folio, &consultas, dir)?;
    println!(
        "✅ árvore {}: {} nova(s), {} migrada(s) do PDF com o resumo, {} regravada(s) sem o resumo, \
         {} já do Folio (puladas).",
        dir.display(),
        c.novas,
        c.migradas,
        c.regravadas.len(),
        c.puladas
    );
    for nome in &c.regravadas {
        println!("   ↻ regravada (o corpo do PDF era outro): {nome}");
    }
    if !c.fora_do_folio.is_empty() {
        println!(
            "⚠️  {} documento(s) ainda apontam para o PDF e não existem no Folio. Tire-os da árvore e \
             rode o `auli remover` depois do `build-packs`:",
            c.fora_do_folio.len()
        );
        for nome in &c.fora_do_folio {
            println!("   ✗ {nome}");
        }
    }
    println!("Rode `auli-collections pr sinopse` para preencher os pendentes.");
    Ok(())
}

/// As consultas do recorte, na ordem do sumário. Os anos e as listas de cada ano vêm sempre da rede.
fn listar(fonte: &impl Fonte) -> Result<Vec<Consulta>> {
    let mut out: Vec<Consulta> = Vec::new();
    let mut vistas: HashSet<(i32, u32)> = HashSet::new();
    let mut anos_vistos: HashSet<String> = HashSet::new();
    for no_ano in fonte.filhos(RAIZ, true)? {
        let Some(ano) = RE_ANO
            .captures(&no_ano.rotulo)
            .and_then(|c| c[1].parse::<i32>().ok())
        else {
            continue;
        };
        let Some(cp) = no_ano.cp.filter(|cp| anos_vistos.insert(cp.clone())) else {
            continue;
        };
        if ano < ANO_MINIMO {
            continue;
        }
        let antes = out.len();
        for no in fonte.filhos(&cp, true)? {
            match numero_da_consulta(&no.rotulo) {
                Some(numero) if no.doc.is_some() => {
                    // 100/2012 aparece duas vezes: a original e a rerratificação de 2014.
                    if vistas.insert((ano, numero)) {
                        out.push(Consulta { ano, numero, no });
                    } else {
                        println!(
                            "   ⤫ {ano}: a consulta {numero} aparece de novo, fica a 1ª: {:?}",
                            no.rotulo
                        );
                    }
                }
                _ => println!("   ⤫ {ano}: fora (não é consulta): {:?}", no.rotulo),
            }
        }
        println!("  {ano}: {} consultas", out.len() - antes);
    }
    Ok(out)
}

/// O número da consulta pelo rótulo, ou `None` quando o rótulo não é de uma consulta válida.
fn numero_da_consulta(rotulo: &str) -> Option<u32> {
    if RE_NAO_E_CONSULTA.is_match(rotulo) {
        return None;
    }
    RE_NUMERO.captures(rotulo)?[1].parse().ok()
}

/// O texto da consulta: o documento de cada filho, descendo nos expansíveis e sem repetir documento;
/// sem filhos, o do próprio nó. A 1ª linha é o rótulo (`CONSULTA Nº: 099, de 1º de dezembro de
/// 2022`), como era no PDF, uma vez só: o documento de algumas folhas já abre com ele (139/2008).
fn corpo_da_consulta(fonte: &impl Fonte, no: &No) -> Result<String> {
    fn coletar(fonte: &impl Fonte, cp: &str, partes: &mut Vec<String>) -> Result<()> {
        for filho in fonte.filhos(cp, false)? {
            if let Some(doc) = &filho.doc {
                let t = fonte.texto(doc)?;
                if !t.is_empty() && !partes.contains(&t) {
                    partes.push(t);
                }
            }
            if let Some(c) = &filho.cp {
                coletar(fonte, c, partes)?;
            }
        }
        Ok(())
    }
    let mut partes = vec![no.rotulo.clone()];
    match (&no.cp, &no.doc) {
        (Some(cp), _) => coletar(fonte, cp, &mut partes)?,
        (None, Some(doc)) => partes.push(fonte.texto(doc)?),
        (None, None) => {}
    }
    let abre_com_o_rotulo = partes
        .get(1)
        .and_then(|t| t.lines().next())
        .is_some_and(|l| l.split_whitespace().eq(no.rotulo.split_whitespace()));
    if abre_com_o_rotulo {
        partes.remove(0);
    }
    Ok(partes.join("\n"))
}

/// Grava as consultas inéditas e migra as que ainda vêm do PDF (ver o topo do módulo).
fn sincronizar(fonte: &impl Fonte, consultas: &[Consulta], dir: &Path) -> Result<Contagem> {
    std::fs::create_dir_all(dir)?;
    let mut c = Contagem::default();
    let mut no_folio: HashSet<String> = HashSet::new();
    for (i, consulta) in consultas.iter().enumerate() {
        let titulo = format!("CONSULTA Nº {}/{}", consulta.numero, consulta.ano);
        let nome = format!("{}.md", mddoc::slug(&titulo));
        no_folio.insert(nome.clone());
        let destino = dir.join(&nome);
        let existente = match std::fs::read_to_string(&destino) {
            Ok(texto) => Some(mddoc::parse_doc(&texto).with_context(|| nome.clone())?),
            Err(_) => None,
        };
        if existente
            .as_ref()
            .is_some_and(|(h, _, _)| !h.link.contains(LINK_DO_PDF))
        {
            c.puladas += 1;
            continue;
        }
        let link = folio::url(consulta.no.doc.as_deref().unwrap_or_default());
        // O número sai antes de a súmula ser cortada: ela às vezes acaba no 1º ponto, que pode ser o de um CPF.
        let mut marcas = Marcas::default();
        let mut corpo = marcas.tirar(&corpo_da_consulta(fonte, &consulta.no)?);
        let texto = match existente {
            Some((mut h, resumo, antigo)) if mesmo_conteudo(&antigo, &corpo) => {
                h.link = link;
                c.migradas += 1;
                mddoc::render_doc(&h, resumo.as_deref(), &corpo)
            }
            existente => {
                if existente.is_some() {
                    c.regravadas.push(nome.clone());
                } else {
                    c.novas += 1;
                }
                let mut h =
                    mddoc::cabecalho_jurisprudencia(&titulo, &extract_sumula(&corpo), &link);
                marcas.fechar(&mut [&mut h.ementa, &mut corpo]);
                mddoc::render_doc(&h, None, &corpo)
            }
        };
        escrever_atomico(&destino, &texto).with_context(|| nome.clone())?;
        if (i + 1) % 100 == 0 {
            println!("  … {}/{}", i + 1, consultas.len());
        }
    }
    // O que ainda aponta para o PDF e não veio do Folio.
    let mut nomes: Vec<String> = std::fs::read_dir(dir)?
        .filter_map(|e| e.ok()?.file_name().into_string().ok())
        .filter(|n| n.ends_with(".md") && !no_folio.contains(n))
        .collect();
    nomes.sort();
    for nome in nomes {
        let texto = std::fs::read_to_string(dir.join(&nome))?;
        let (h, _, _) = mddoc::parse_doc(&texto).with_context(|| nome.clone())?;
        if h.link.contains(LINK_DO_PDF) {
            c.fora_do_folio.push(nome);
        }
    }
    Ok(c)
}

/// D-PRC-3: os dois corpos são a mesma consulta (ver [`SEMELHANCA_MINIMA`]). A medida é a maior
/// subsequência comum de palavras sobre o tamanho de cada lado. Palavras em minúsculas, e cada uma
/// vira um número antes da comparação.
fn mesmo_conteudo(antigo: &str, novo: &str) -> bool {
    let mut ids: HashMap<String, u32> = HashMap::new();
    let mut palavras = |s: &str| -> Vec<u32> {
        s.to_lowercase()
            .split(|c: char| !c.is_alphanumeric())
            .filter(|w| !w.is_empty())
            .map(|w| {
                let n = ids.len() as u32;
                *ids.entry(w.to_string()).or_insert(n)
            })
            .collect()
    };
    let (a, b) = (palavras(antigo), palavras(novo));
    if a.is_empty() || b.is_empty() {
        return a.is_empty() && b.is_empty();
    }
    let comum = subsequencia_comum(&a, &b) as f64;
    comum / a.len() as f64 >= SEMELHANCA_MINIMA && comum / b.len() as f64 >= SEMELHANCA_MINIMA
}

/// O tamanho da maior subsequência comum, em duas linhas de memória.
fn subsequencia_comum(a: &[u32], b: &[u32]) -> usize {
    let mut anterior = vec![0usize; b.len() + 1];
    let mut atual = vec![0usize; b.len() + 1];
    for x in a {
        for (j, y) in b.iter().enumerate() {
            atual[j + 1] = if x == y {
                anterior[j] + 1
            } else {
                atual[j].max(anterior[j + 1])
            };
        }
        std::mem::swap(&mut anterior, &mut atual);
    }
    anterior[b.len()]
}

/// Rótulo da ementa em CAIXA ALTA no topo da consulta. Consultas recentes usam `SÚMULA:`; as antigas
/// (2007–2008) usam `ASSUNTO:`; raras usam `EMENTA:`. Casamos no INÍCIO da linha (já aparada) para não
/// pegar a palavra no meio da prosa.
fn is_ementa_label(l: &str) -> bool {
    let u = l.to_uppercase();
    u.starts_with("SÚMULA")
        || u.starts_with("SUMULA")
        || u.starts_with("ASSUNTO")
        || u.starts_with("EMENTA")
}

/// Linha de METADADO em CAIXA ALTA que segue a ementa (relator, consulente, protocolo) e NÃO faz parte
/// dela — encerra a continuação em maiúsculas para não poluir o `assunto`.
fn is_metadata_label(l: &str) -> bool {
    let u = l.to_uppercase();
    u.starts_with("RELATOR")
        || u.starts_with("CONSULENTE")
        || u.starts_with("INTERESSAD")
        || u.starts_with("PROTOCOLO")
        || u.starts_with("SID ")
        || u.starts_with("SID N")
}

/// Extrai a ementa (em CAIXA ALTA) de um bloco de consulta: do rótulo (`SÚMULA:`/`ASSUNTO:`/`EMENTA:`)
/// enquanto as linhas forem predominantemente maiúsculas; para na primeira linha de prosa (corpo).
/// Consultas antigas republicadas / canceladas não têm rótulo — nesse caso, cai na 1ª frase da narrativa.
fn extract_sumula(block: &str) -> String {
    let lines: Vec<&str> = block
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .collect();
    if let Some(s) = lines.iter().position(|l| is_ementa_label(l)) {
        let mut parts: Vec<String> = Vec::new();
        if let Some((_, rest)) = lines[s].split_once(':')
            && !rest.trim().is_empty()
        {
            parts.push(rest.trim().to_string());
        }
        for l in &lines[s + 1..] {
            if is_metadata_label(l) {
                break;
            }
            if maiuscula(l) {
                parts.push((*l).to_string());
            } else {
                break;
            }
        }
        // Remove tokens de 1 letra soltos no fim (ex.: o "A" que abre o corpo "A Consulente…").
        let mut joined = clean(&parts.join(" "));
        while joined.ends_with(|c: char| c.is_uppercase()) {
            let last = joined.rsplit(' ').next().unwrap_or("");
            if last.chars().count() == 1 {
                joined = joined[..joined.len() - last.len()].trim_end().to_string();
            } else {
                break;
            }
        }
        if !joined.is_empty() {
            return joined;
        }
    }
    fallback_first_sentence(&lines)
}

/// Ementa sintética para consultas sem rótulo: a 1ª frase da narrativa (pula o cabeçalho `CONSULTA Nº:`
/// e linhas não-descritivas — protocolo, relator, marcadores `(...)`). Junta linhas até o 1º ponto
/// final, com teto de 240 caracteres. Vazio só para stubs cancelados sem narrativa.
fn fallback_first_sentence(lines: &[&str]) -> String {
    let mut buf = String::new();
    for l in lines.iter().skip(1) {
        let t = l.trim_start_matches(['"', '(', ')', '.', ' ']);
        let u = t.to_uppercase();
        if t.is_empty()
            || u.starts_with("SID")
            || u.starts_with("PROTOCOLO")
            || u.starts_with("RESPOSTA")
            || u.starts_with("RELATOR")
            || u.starts_with("CONSULTA N")
        {
            continue;
        }
        if !buf.is_empty() {
            buf.push(' ');
        }
        buf.push_str(t);
        if buf.contains('.') || buf.chars().count() > 240 {
            break;
        }
    }
    let buf = clean(&buf);
    let cut = buf
        .char_indices()
        .find(|(_, c)| *c == '.')
        .map(|(i, _)| i + 1)
        .unwrap_or(buf.len());
    let mut s = buf[..cut].trim().to_string();
    if s.chars().count() > 240 {
        let corte: String = s.chars().take(240).collect();
        s = sem_marca_partida(corte.trim_end()).to_string();
    }
    s
}

/// Linha "de súmula": entre suas letras, menos de 15% são minúsculas (ementa em CAIXA ALTA).
fn maiuscula(l: &str) -> bool {
    let letters: Vec<char> = l.chars().filter(|c| c.is_alphabetic()).collect();
    if letters.is_empty() {
        return false;
    }
    let lower = letters.iter().filter(|c| c.is_lowercase()).count();
    (lower as f32) / (letters.len() as f32) < 0.15
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Um Folio em memória: sumário por `cp` e texto por caminho de documento. Anota os sumários
    /// pedidos.
    #[derive(Default)]
    struct FolioFalso {
        filhos: HashMap<String, Vec<No>>,
        textos: HashMap<String, String>,
        pedidos: std::cell::RefCell<Vec<String>>,
    }

    impl Fonte for FolioFalso {
        fn filhos(&self, cp: &str, _vivo: bool) -> Result<Vec<No>> {
            self.pedidos.borrow_mut().push(cp.to_string());
            Ok(self.filhos.get(cp).cloned().unwrap_or_default())
        }
        fn texto(&self, doc: &str) -> Result<String> {
            self.textos
                .get(doc)
                .cloned()
                .ok_or_else(|| anyhow::anyhow!("documento ausente: {doc}"))
        }
    }

    fn no(id: &str, expande: bool, rotulo: &str) -> No {
        No {
            cp: expande.then(|| id.to_string()),
            doc: Some(format!("/d/{id}")),
            rotulo: rotulo.to_string(),
        }
    }

    fn dir_de_teste(nome: &str) -> std::path::PathBuf {
        let d =
            std::env::temp_dir().join(format!("auli-pr-consultas-{nome}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    const CORPO_99: &str = "SÚMULA: ICMS. TRANSFERÊNCIA INTERESTADUAL. SUBSTITUIÇÃO TRIBUTÁRIA.\n\
        A consulente, optante pelo Simples Nacional, informa que comercializa materiais elétricos e \
        pretende abrir uma filial em Santa Catarina para transferir mercadorias à matriz no Paraná.\n\
        RESPOSTA\nA substituição tributária se aplica, porque a matriz é varejista.";

    #[test]
    fn o_numero_sai_de_todas_as_variantes_do_rotulo() {
        for (rotulo, n) in [
            ("CONSULTA Nº: 099, de 1º de dezembro de 2022", 99),
            ("CONSULTA N°: 12, de 3 de março de 2008", 12),
            ("CONSULTA Nº 054, de 28 de setembro de 2026.", 54),
            ("CONSULTA Nº. 031, de 8 de abril de 2014.", 31),
            ("CONSULTA: Nº 104, de 24 de julho de 2003", 104),
            ("CONSULTA Nº: 044,19 de setembro de 2024", 44),
            (
                "CONSULTA Nº: 117/2007, de  14 de abril de 2008 (RERRATIFICAÇÃO)",
                117,
            ),
            (
                "CONSULTA Nº: 139, de 11 de novembro de 2008 (Revogada pela Consulta n. 80/2009)",
                139,
            ),
        ] {
            assert_eq!(numero_da_consulta(rotulo), Some(n), "{rotulo}");
        }
        for rotulo in [
            "CONSULTA Nº: 74, de 14 de outubro de 2010 (excluída)",
            "CONSULTA Nº: 107, de 14 de agosto de 2001.(Cancelada)",
            "CONSULTA N°: 060/96 - INUTILIZADA",
            "CONSULTA Nº: 246/95 - sem efeito.",
            "CONSULTA Nº:",
        ] {
            assert_eq!(numero_da_consulta(rotulo), None, "{rotulo}");
        }
    }

    #[test]
    fn o_sumario_fica_com_o_recorte_e_tira_o_ano_repetido_e_o_que_nao_e_consulta() {
        let mut f = FolioFalso::default();
        f.filhos.insert(
            RAIZ.into(),
            vec![
                no("a2006", true, "ANO: 2006"),
                no("a2008", true, "ANO: 2008"),
                no("a2008", true, "ANO: 2008"),
            ],
        );
        f.filhos.insert(
            "a2006".into(),
            vec![no("c1", true, "CONSULTA Nº: 1, de 2 de janeiro de 2006")],
        );
        f.filhos.insert(
            "a2008".into(),
            vec![
                no("c2", true, "CONSULTA Nº: 2, de 4 de março de 2008"),
                no(
                    "c3",
                    false,
                    "CONSULTA Nº: 3, de 5 de março de 2008 (excluída)",
                ),
                no(
                    "c4",
                    true,
                    "CONSULTA Nº: 2, de 7 de outubro de 2014 (RERRATIFICAÇÃO)",
                ),
            ],
        );
        let v = listar(&f).unwrap();
        let ids: Vec<(i32, u32)> = v.iter().map(|c| (c.ano, c.numero)).collect();
        assert_eq!(ids, vec![(2008, 2)]);
        assert_eq!(v[0].no.cp.as_deref(), Some("c2"), "a repetida fica a 1ª");
        // O ano repetido é listado uma vez, e o que está fora do recorte nem é pedido.
        assert_eq!(*f.pedidos.borrow(), vec![RAIZ.to_string(), "a2008".into()]);
    }

    #[test]
    fn o_corpo_e_o_rotulo_mais_os_filhos_sem_repetir_e_a_folha_usa_o_proprio_documento() {
        let mut f = FolioFalso::default();
        // 2009: o corpo virou um filho, e o expansível repete o documento do 1º neto.
        f.filhos.insert(
            "c45".into(),
            vec![
                no("s", false, "SUMULA"),
                no("e", true, "A consulente…"),
                no("t", false, "-"),
            ],
        );
        f.filhos.insert(
            "e".into(),
            vec![
                no("e1", false, "A consulente…"),
                no("e2", false, "RESPOSTA"),
            ],
        );
        f.textos
            .insert("/d/s".into(), "SUMULA: ICMS. IMPORTAÇÃO.".into());
        f.textos
            .insert("/d/e".into(), "A consulente importa máquinas.".into());
        f.textos
            .insert("/d/e1".into(), "A consulente importa máquinas.".into());
        f.textos
            .insert("/d/e2".into(), "RESPOSTA\nA importação é tributada.".into());
        f.textos.insert("/d/t".into(), String::new());
        let c45 = no("c45", true, "CONSULTA Nº: 45, de 9 de julho de 2009");
        assert_eq!(
            corpo_da_consulta(&f, &c45).unwrap(),
            "CONSULTA Nº: 45, de 9 de julho de 2009\nSUMULA: ICMS. IMPORTAÇÃO.\n\
             A consulente importa máquinas.\nRESPOSTA\nA importação é tributada."
        );
        // Folha: o documento do próprio nó. O sumário dela devolveria a lista do pai.
        f.filhos
            .insert("c74".into(), vec![no("pai", false, "CONSULTA Nº: 1")]);
        f.textos.insert("/d/pai".into(), "LISTA DO ANO".into());
        f.textos
            .insert("/d/c74".into(), "PROTOCOLO: 10.596.517-6".into());
        let c74 = no("c74", false, "CONSULTA Nº: 74, de 14 de outubro de 2010");
        assert_eq!(
            corpo_da_consulta(&f, &c74).unwrap(),
            "CONSULTA Nº: 74, de 14 de outubro de 2010\nPROTOCOLO: 10.596.517-6"
        );
        // Folha cujo documento já abre com o rótulo (139/2008): o rótulo não se repete.
        f.textos.insert(
            "/d/c139".into(),
            "CONSULTA Nº: 139, de 11 de novembro de 2008  (Revogada pela Consulta n. 80/2009)\n\
             PROTOCOLO: 7.117.191-4"
                .into(),
        );
        let c139 = no(
            "c139",
            false,
            "CONSULTA Nº: 139, de 11 de novembro de 2008 (Revogada pela Consulta n. 80/2009)",
        );
        assert_eq!(
            corpo_da_consulta(&f, &c139)
                .unwrap()
                .matches("CONSULTA Nº")
                .count(),
            1
        );
    }

    #[test]
    fn mesmo_conteudo_aceita_outra_quebra_de_linha_e_recusa_truncada_fundida_e_trocada() {
        let pdf = "CONSULTA Nº: 099, de 1º de dezembro de 2022\nSÚMULA: ICMS. TRANSFERÊNCIA\n\
            INTERESTADUAL. SUBSTITUIÇÃO TRIBUTÁRIA.\nA consulente, optante pelo Simples Nacional, informa\n\
            que comercializa materiais elétricos e pretende abrir uma filial em Santa Catarina para\n\
            transferir mercadorias à matriz no Paraná.\nRESPOSTA\nA substituição tributária se aplica, \
            porque a matriz é varejista.";
        let folio = format!("CONSULTA Nº: 099, de 1º de dezembro de 2022\n{CORPO_99}");
        assert!(mesmo_conteudo(pdf, &folio));
        // Truncada no PDF: falta a resposta.
        let truncada = pdf.split("RESPOSTA").next().unwrap();
        assert!(!mesmo_conteudo(truncada, &folio));
        // Fundida: o PDF traz a consulta seguinte inteira no fim.
        let fundida = format!("{pdf}\n{}", CORPO_99.replace("Santa Catarina", "Goiás"));
        assert!(!mesmo_conteudo(&fundida, &folio));
        // Trocada: a consulta antiga citada no lugar da real.
        let trocada = "CONSULTA Nº: 91, de 17 de julho de 2003\nSÚMULA: ICMS. CONSTRUÇÃO CIVIL.\n\
            As empresas de construção civil não são contribuintes do imposto nas obras que executam.";
        assert!(!mesmo_conteudo(trocada, &folio));
    }

    #[test]
    fn a_migracao_preserva_o_resumo_do_mesmo_conteudo_e_regrava_o_resto() {
        let dir = dir_de_teste("migracao");
        let link_pdf = "https://www.sefanet.pr.gov.br/dados/SEFADOCUMENTOS/116202202022.pdf";
        let escreve = |nome: &str, titulo: &str, link: &str, resumo: Option<&str>, corpo: &str| {
            let mut h = mddoc::cabecalho_jurisprudencia(titulo, "EMENTA DO PDF.", link);
            if resumo.is_some() {
                h.resumo_info = Some(auli_contract::ResumoInfo {
                    modelo: "openai/gpt-oss-120b".into(),
                    prompt_versao: 1,
                    gerada_em: "2026-07-19T05:09:08Z".into(),
                });
            }
            std::fs::write(dir.join(nome), mddoc::render_doc(&h, resumo, corpo)).unwrap();
        };
        let rotulo = "CONSULTA Nº: 099, de 1º de dezembro de 2022";
        // Mesma consulta no PDF: o resumo fica.
        escreve(
            "consulta-no-99-2022.md",
            "CONSULTA Nº 99/2022",
            link_pdf,
            Some("Resumo que custou LLM."),
            &format!("{rotulo}\n{CORPO_99}"),
        );
        // Trocada no PDF: o `.md` guarda outra consulta.
        escreve(
            "consulta-no-91-2022.md",
            "CONSULTA Nº 91/2022",
            link_pdf,
            Some("Resumo da consulta errada."),
            "CONSULTA Nº: 91, de 17 de julho de 2003\nSÚMULA: ICMS. CONSTRUÇÃO CIVIL.\nOutro assunto.",
        );
        // Já migrada: não é tocada.
        escreve(
            "consulta-no-50-2022.md",
            "CONSULTA Nº 50/2022",
            &folio::url("/d/c50"),
            Some("Resumo."),
            "texto antigo",
        );
        // Falsa: não existe no Folio.
        escreve(
            "consulta-no-165-2022.md",
            "CONSULTA Nº 165/2022",
            link_pdf,
            Some("Resumo de um fragmento."),
            "CONSULTA Nº 165, de 26 de julho de 1995:",
        );

        let mut f = FolioFalso::default();
        for (id, texto) in [
            ("c99", CORPO_99),
            (
                "c91",
                "SÚMULA: ICMS. SIMPLES NACIONAL.\nA consulente pergunta.",
            ),
            ("c50", "SÚMULA: ICMS. X.\nNada."),
            (
                "c56",
                "SÚMULA: ICMS. CAFÉ CRU.\nA consulente beneficia café.",
            ),
        ] {
            f.filhos
                .insert(id.into(), vec![no(&format!("{id}s"), false, "SÚMULA")]);
            f.textos.insert(format!("/d/{id}s"), texto.into());
        }
        let consultas: Vec<Consulta> = [(99, "c99"), (91, "c91"), (50, "c50"), (56, "c56")]
            .into_iter()
            .map(|(n, id)| Consulta {
                ano: 2022,
                numero: n,
                no: no(
                    id,
                    true,
                    &format!("CONSULTA Nº: {n:03}, de 1º de dezembro de 2022"),
                ),
            })
            .collect();

        let c = sincronizar(&f, &consultas, &dir).unwrap();
        assert_eq!((c.novas, c.puladas, c.migradas), (1, 1, 1));
        assert_eq!(c.regravadas, vec!["consulta-no-91-2022.md".to_string()]);
        assert_eq!(c.fora_do_folio, vec!["consulta-no-165-2022.md".to_string()]);

        let ler = |nome: &str| {
            mddoc::parse_doc(&std::fs::read_to_string(dir.join(nome)).unwrap()).unwrap()
        };
        // Migrada: link e corpo do Folio; título, ementa e resumo (com a proveniência) ficam.
        let (h, resumo, corpo) = ler("consulta-no-99-2022.md");
        assert_eq!(h.link, folio::url("/d/c99"));
        assert_eq!(h.ementa, "EMENTA DO PDF.");
        assert!(h.resumo_info.is_some());
        assert_eq!(resumo.as_deref(), Some("Resumo que custou LLM."));
        assert_eq!(corpo.trim(), format!("{rotulo}\n{CORPO_99}"));
        // Regravada: ementa do Folio e resumo pendente.
        let (h, resumo, _) = ler("consulta-no-91-2022.md");
        assert_eq!(h.link, folio::url("/d/c91"));
        assert_eq!(h.ementa, "ICMS. SIMPLES NACIONAL.");
        assert!(h.resumo_info.is_none());
        assert_eq!(resumo, None);
        // Pulada: intacta.
        let (_, resumo, corpo) = ler("consulta-no-50-2022.md");
        assert_eq!(
            (resumo.as_deref(), corpo.trim()),
            (Some("Resumo."), "texto antigo")
        );
        // Nova: pendente, com o link da consulta.
        let (h, resumo, _) = ler("consulta-no-56-2022.md");
        assert_eq!(
            (h.titulo.as_str(), h.ementa.as_str()),
            ("CONSULTA Nº 56/2022", "ICMS. CAFÉ CRU.")
        );
        assert_eq!(resumo, None);
        // A falsa fica onde está: só é listada.
        assert!(dir.join("consulta-no-165-2022.md").exists());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn ementa_em_varias_linhas_sem_a_letra_solta_que_abre_o_corpo() {
        let block = "\
CONSULTA Nº: 01, de 25 de janeiro de 2007
SÚMULA: ICMS. CRÉDITO. PRESTAÇÃO DE SERVIÇO DE
TRANSPORTE. IMPOSSIBILIDADE DE CREDITAMENTO.
A
Consulente informa que tem atividade de comércio.";
        assert_eq!(
            extract_sumula(block),
            "ICMS. CRÉDITO. PRESTAÇÃO DE SERVIÇO DE TRANSPORTE. IMPOSSIBILIDADE DE CREDITAMENTO."
        );
    }

    #[test]
    fn ementa_sob_rotulo_assunto() {
        // Consultas antigas (2007–2008) rotulam a ementa como ASSUNTO:, não SÚMULA:.
        let block = "\
CONSULTA Nº: 11, de 12 de fevereiro de 2007
ASSUNTO: ICMS. PRAZO DE RECOLHIMENTO. CARVÃO
VEGETAL.
A consulente informa que importa carvão do Paraguai.";
        assert_eq!(
            extract_sumula(block),
            "ICMS. PRAZO DE RECOLHIMENTO. CARVÃO VEGETAL."
        );
    }

    #[test]
    fn ementa_para_antes_de_metadados() {
        // Relator/consulente/protocolo em CAIXA ALTA seguem a ementa mas NÃO fazem parte dela.
        let block = "\
CONSULTA Nº: 130, de 20 de dezembro de 2007
SÚMULA: ICMS. IMPORTAÇÃO. CÁLCULO DO CRÉDITO PRESUMIDO.
RELATORA: MAYSA CRISTINA DO PRADO
A consulente informa que importa mercadorias.";
        assert_eq!(
            extract_sumula(block),
            "ICMS. IMPORTAÇÃO. CÁLCULO DO CRÉDITO PRESUMIDO."
        );
    }

    #[test]
    fn fallback_para_consulta_sem_rotulo() {
        // Consulta antiga republicada, sem SÚMULA/ASSUNTO: usa a 1ª frase da narrativa.
        let block = "\
CONSULTA Nº: 140, de 17 de outubro de 2006
A consulente, estabelecimento que tem como atividade o comércio atacadista, importa mercadorias.
Expõe que efetua o desembaraço no Porto de Paranaguá.";
        assert_eq!(
            extract_sumula(block),
            "A consulente, estabelecimento que tem como atividade o comércio atacadista, importa mercadorias."
        );
    }

    #[test]
    fn maiuscula_distingue_sumula_de_prosa() {
        assert!(maiuscula("ICMS. CRÉDITO. IMPOSSIBILIDADE."));
        assert!(!maiuscula("O Consulente informa que adquire materiais."));
    }

    /// Sem súmula, o cabeçalho leva a 1ª frase, que acabaria no 1º ponto do CPF, ou o que couber em 240 caracteres.
    #[test]
    fn o_numero_sai_antes_do_corte_da_sumula() {
        let dir = dir_de_teste("numeros");
        let rotulo = "CONSULTA Nº: 099, de 1º de dezembro de 2022";
        let casos = [
            (
                "A consulente, de CPF 529.982.247-25 e CNPJ 11.222.333/0001-81, informa que vende. Pergunta.",
                "de CPF [CPF 1] e CNPJ [CNPJ 1], informa que vende.",
                "de CPF [CPF 1] e CNPJ [CNPJ 1], informa",
            ),
            (
                &format!(
                    "A consulente {} de CNPJ 11.222.333/0001-81 informa. Pergunta.",
                    "a".repeat(212)
                ),
                " de CNPJ",
                " de CNPJ [CNPJ 1] informa.",
            ),
            // A conta começa no cabeçalho do documento, e não no do corpo.
            (
                "Do CNPJ 11.444.777/0001-61.\nSÚMULA: ICMS. CNPJ 11.222.333/0001-81.\nO CNPJ 11.222.333/0001-81 pergunta.",
                "ICMS. CNPJ [CNPJ 1].",
                "Do CNPJ [CNPJ 2].\nSÚMULA: ICMS. CNPJ [CNPJ 1].\nO CNPJ [CNPJ 1] pergunta.",
            ),
        ];
        for (texto, ementa, no_corpo) in casos {
            let _ = std::fs::remove_file(dir.join("consulta-no-99-2022.md"));
            let fonte = FolioFalso {
                textos: HashMap::from([("/d/c99".to_string(), format!("{rotulo}\n{texto}"))]),
                ..Default::default()
            };
            let consulta = Consulta {
                numero: 99,
                ano: 2022,
                no: no("c99", false, rotulo),
            };
            sincronizar(&fonte, &[consulta], &dir).unwrap();
            let md = std::fs::read_to_string(dir.join("consulta-no-99-2022.md")).unwrap();
            let (h, _, corpo) = mddoc::parse_doc(&md).unwrap();
            assert!(h.ementa.ends_with(ementa), "{}", h.ementa);
            assert!(corpo.contains(no_corpo), "{corpo}");
            assert!(!md.contains("11.222.333"));
            assert!(!md.contains("529.982"));
        }
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
