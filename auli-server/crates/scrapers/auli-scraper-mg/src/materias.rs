//! materias — a trilha dos acórdãos do CCMG (D-CCMG-9): a consulta "Acórdãos por Matéria" do CC/MG, páginas estáticas
//! no `www` (Windows-1252), montadas à mão desde 2010. A raiz lista 47 matérias, cada matéria os seus subtítulos, e o
//! subtítulo ou lista os acórdãos direto ou lista os tópicos, que listam os acórdãos: ~872 páginas, ~1 h 45 min por
//! rodada (estudo §5.7). Cada linha traz o link do PDF, de onde sai a identidade ([`Id::do_link`]).
//!
//! A trilha de um acórdão é `MATÉRIA > SUBTÍTULO > TÓPICO`, ou `MATÉRIA > SUBTÍTULO` quando o subtítulo lista os
//! acórdãos direto. Um acórdão em mais de um lugar (49% dos de 2020+) leva todos, na ordem da árvore, separados por
//! ` · `. A rodada grava o mapa em `acordaos-materias.json`, que o `acordaos` lê para os `.md` novos, e reescreve a
//! trilha dos `.md` em que ela mudou. Como a árvore não diz o que mudou, a rodada a percorre inteira: é o subcomando
//! `acordaos-materias`, para rodar uma vez por mês e depois o `build-packs`.
//!
//! GUARDAS — página que falha (3 tentativas) e página sem filho nem acórdão param a rodada sem gravar nada; se a
//! árvore classificou menos acórdãos de 2020+ que na rodada anterior, nada é regravado.

use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::LazyLock;

use anyhow::{Context, Result, bail};
use regex::Regex;
use scraper::{Html, Selector};
use serde::{Deserialize, Serialize};

use auli_contract::mddoc;
use auli_scraper_kit::clean;

use crate::acordaos::{self, Id};
use crate::rede::{self, Rede};

const RAIZ: &str = "https://www.fazenda.mg.gov.br/secretaria/conselho_contribuintes/acordaos/materia/materias.html";
const HOST: &str = "https://www.fazenda.mg.gov.br";
const ARQUIVO: &str = "acordaos-materias.json";
const ENTRE_NIVEIS: &str = " > ";
const ENTRE_TRILHAS: &str = " · ";
/// O que cada nível lista: a raiz, as matérias; a matéria, os subtítulos; o subtítulo, os tópicos.
const FILHOS: [&str; 3] = ["tit", "subtit", "topico"];

/// O que a rodada grava.
#[derive(Debug, Default, Serialize, Deserialize, PartialEq)]
struct Materias {
    /// Acórdãos de 2020 em diante com ao menos uma classificação.
    classificados: usize,
    /// `25293/26/1` → `MATÉRIA > SUBTÍTULO > TÓPICO · MATÉRIA > SUBTÍTULO`.
    trilhas: BTreeMap<String, String>,
}

/// As trilhas da última rodada, para os `.md` novos do `acordaos`. Sem o arquivo, nenhuma.
pub(crate) fn trilhas(data_dir: &str) -> Result<HashMap<String, String>> {
    let caminho = Path::new(data_dir).join(ARQUIVO);
    let Ok(texto) = std::fs::read_to_string(&caminho) else {
        println!(
            "ℹ️  sem {}: os acórdãos novos ficam com a trilha vazia até o `auli-scraper-mg acordaos-materias`.",
            caminho.display()
        );
        return Ok(HashMap::new());
    };
    let m: Materias =
        serde_json::from_str(&texto).with_context(|| format!("{} ilegível", caminho.display()))?;
    Ok(m.trilhas.into_iter().collect())
}

pub fn run(data_dir: &str) -> Result<()> {
    let rede = Rede::new();
    rodar(Path::new(data_dir), Path::new(acordaos::DOCS_DIR), &|url| {
        Ok(rede::cp1252(&rede.get(url)?))
    })
}

/// A rodada, com a página vindo de `buscar` (a rede no `run`, um site de mentira nos testes).
fn rodar(data_dir: &Path, docs: &Path, buscar: &dyn Fn(&str) -> Result<String>) -> Result<()> {
    let mut arvore = Arvore::default();
    arvore.percorrer(buscar, RAIZ, &[], 0)?;
    let trilhas: BTreeMap<String, String> = arvore
        .por_id
        .iter()
        .filter(|(id, _)| id.no_recorte())
        .map(|(id, t)| (id.chave(), t.join(ENTRE_TRILHAS)))
        .collect();
    let nova = Materias {
        classificados: trilhas.len(),
        trilhas,
    };
    println!(
        "🌳 Consulta por matéria: {} páginas, {} acórdãos classificados, {} de 2020 em diante ({} linhas sem a \
         identidade no link).",
        arvore.paginas,
        arvore.por_id.len(),
        nova.classificados,
        arvore.sem_identidade
    );

    let caminho = data_dir.join(ARQUIVO);
    if let Ok(texto) = std::fs::read_to_string(&caminho) {
        let antes: Materias = serde_json::from_str(&texto)
            .with_context(|| format!("{} ilegível", caminho.display()))?;
        if nova.classificados < antes.classificados {
            bail!(
                "a árvore classificou {} acórdãos de 2020+, menos que os {} da rodada anterior: nada foi regravado",
                nova.classificados,
                antes.classificados
            );
        }
    }
    auli_contract::arquivo::escrever_atomico(
        &caminho,
        &format!("{}\n", serde_json::to_string_pretty(&nova)?),
    )
    .with_context(|| format!("gravar {}", caminho.display()))?;
    let (lidos, reescritos, sem) = reescrever(docs, &nova.trilhas)?;
    println!(
        "✅ {}: {lidos} acórdão(s) na árvore, {reescritos} com a trilha reescrita, {sem} sem classificação.",
        docs.display()
    );
    Ok(())
}

#[derive(Default)]
struct Arvore {
    /// Cada acórdão com as suas trilhas, na ordem em que a árvore as mostra.
    por_id: BTreeMap<Id, Vec<String>>,
    vistas: HashSet<String>,
    paginas: usize,
    /// Linhas cujo link não dá a identidade: o padrão do nome do arquivo é de 2020+, e a árvore começa em 2010.
    sem_identidade: usize,
}

impl Arvore {
    fn percorrer(
        &mut self,
        buscar: &dyn Fn(&str) -> Result<String>,
        url: &str,
        trilha: &[String],
        nivel: usize,
    ) -> Result<()> {
        let html = buscar(url).with_context(|| format!("a página {url}"))?;
        self.paginas += 1;
        if self.paginas.is_multiple_of(50) {
            println!("  … {} páginas", self.paginas);
        }
        let pagina = ler_pagina(&html, FILHOS.get(nivel).copied())
            .with_context(|| format!("a página {url}"))?;
        if pagina.filhos.is_empty() && (pagina.linhas.is_empty() || trilha.is_empty()) {
            bail!(
                "a página {url} não lista nem {} nem acórdãos: a árvore mudou de forma",
                FILHOS.get(nivel).unwrap_or(&"filhos")
            );
        }
        let t = trilha.join(ENTRE_NIVEIS);
        for linha in pagina.linhas {
            match linha {
                Some(id) => {
                    let ts = self.por_id.entry(id).or_default();
                    if !ts.contains(&t) {
                        ts.push(t.clone());
                    }
                }
                None => self.sem_identidade += 1,
            }
        }
        for (filho, nome) in pagina.filhos {
            if self.vistas.insert(filho.clone()) {
                let mut t = trilha.to_vec();
                t.push(nome);
                self.percorrer(buscar, &filho, &t, nivel + 1)?;
            }
        }
        Ok(())
    }
}

/// O que uma página lista.
#[derive(Debug, PartialEq)]
struct Pagina {
    /// As páginas do nível de baixo (URL completa, nome), na ordem da página.
    filhos: Vec<(String, String)>,
    /// Os acórdãos das linhas da tabela, pelo PDF da 1ª coluna; `None` quando o link não dá a identidade.
    linhas: Vec<Option<Id>>,
}

static FILHO: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^/secretaria/conselho_contribuintes/acordaos/materia/(?:\d+/)*(tit|subtit|topico)\d+\.html$")
        .unwrap()
});
static A: LazyLock<Selector> = LazyLock::new(|| Selector::parse("a[href]").unwrap());
static TR: LazyLock<Selector> = LazyLock::new(|| Selector::parse("tr").unwrap());
static TD: LazyLock<Selector> = LazyLock::new(|| Selector::parse("td").unwrap());

/// Os filhos do tipo `filho` e as linhas de acórdão da área de conteúdo (do `id="conteudo"` ao rodapé do site). Na
/// linha, vale o PDF da 1ª coluna: a do acórdão da Câmara Especial que reviu a decisão é outra coluna. Erro se um
/// filho vem sem nome.
fn ler_pagina(html: &str, filho: Option<&str>) -> Result<Pagina> {
    let ini = html.find("id=\"conteudo\"").unwrap_or(0);
    let fim = html[ini..].find("<footer").map_or(html.len(), |f| ini + f);
    let doc = Html::parse_document(&html[ini..fim]);
    let mut filhos: Vec<(String, String)> = Vec::new();
    if let Some(tipo) = filho {
        for a in doc.select(&A) {
            let href = a.value().attr("href").unwrap_or_default().trim();
            if FILHO.captures(href).is_none_or(|c| &c[1] != tipo) {
                continue;
            }
            let nome = clean(&a.text().collect::<String>());
            if nome.is_empty() {
                bail!("o link {href} não tem nome");
            }
            let url = format!("{HOST}{href}");
            if !filhos.iter().any(|(u, _)| *u == url) {
                filhos.push((url, nome));
            }
        }
    }
    let mut linhas = Vec::new();
    for tr in doc.select(&TR) {
        let Some(td) = tr.select(&TD).next() else {
            continue;
        };
        let pdf = td
            .select(&A)
            .filter_map(|a| a.value().attr("href"))
            .find(|h| h.trim().to_ascii_lowercase().ends_with(".pdf"));
        if let Some(href) = pdf {
            linhas.push(Id::do_link(href.trim()).map(|(id, _)| id));
        }
    }
    Ok(Pagina { filhos, linhas })
}

/// Reescreve a `trilha` dos `.md` em que ela mudou; devolve `(lidos, reescritos, sem classificação)`. O resto do
/// documento volta como estava: o resumo e o corpo passam pelo contrato (`parse_doc` → `render_doc`).
fn reescrever(dir: &Path, trilhas: &BTreeMap<String, String>) -> Result<(usize, usize, usize)> {
    let Ok(entradas) = std::fs::read_dir(dir) else {
        return Ok((0, 0, 0));
    };
    let mut caminhos: Vec<PathBuf> = entradas
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| p.extension().is_some_and(|x| x == "md"))
        .collect();
    caminhos.sort();
    let (mut reescritos, mut sem) = (0, 0);
    for p in &caminhos {
        let texto = std::fs::read_to_string(p).with_context(|| format!("ler {}", p.display()))?;
        let (mut h, resumo, corpo) =
            mddoc::parse_doc(&texto).with_context(|| format!("{}", p.display()))?;
        let Some((id, _)) = Id::do_link(&h.link) else {
            bail!(
                "{}: o link {:?} não é de um acórdão do CCMG",
                p.display(),
                h.link
            );
        };
        let trilha = trilhas.get(&id.chave()).cloned().unwrap_or_default();
        sem += usize::from(trilha.is_empty());
        if h.trilha != trilha {
            h.trilha = trilha;
            auli_contract::arquivo::escrever_atomico(
                p,
                &mddoc::render_doc(&h, resumo.as_deref(), &corpo),
            )
            .with_context(|| format!("gravar {}", p.display()))?;
            reescritos += 1;
        }
    }
    Ok((caminhos.len(), reescritos, sem))
}

#[cfg(test)]
mod tests {
    use super::*;

    const TOPICO: &str = include_str!("../tests/fixtures/mg-materia-topico.html");
    const PASTA: &str = "/secretaria/conselho_contribuintes/acordaos/materia";
    const PDF: &str = "/export/sites/fazenda/secretaria/conselho_contribuintes/acordaos";

    fn chaves(p: &Pagina) -> Vec<Option<String>> {
        p.linhas.iter().map(|l| l.map(|id| id.chave())).collect()
    }

    #[test]
    fn o_topico_da_os_acordaos_pela_primeira_coluna() {
        let p = ler_pagina(TOPICO, Some("topico")).unwrap();
        assert!(
            p.filhos.is_empty(),
            "o menu e o rodapé do site não são filhos"
        );
        assert_eq!(
            chaves(&p),
            [
                Some("24953/25/1".into()),
                Some("5916/25/ce".into()),
                Some("21000/19/2".into()),
                None
            ],
            "o acórdão da CE da 7ª coluna não é linha; o PDF fora do padrão é contado"
        );
    }

    /// Uma página da árvore: os links e as linhas.
    fn pagina(titulo: &str, filhos: &[(&str, &str)], pdfs: &[&str]) -> String {
        let mut s = format!(
            "<html><body><a href=\"{PASTA}/tit1.html\">menu</a><div id=\"conteudo\" ><h1>{titulo}</h1><table><tbody>"
        );
        for (href, nome) in filhos {
            s.push_str(&format!("<tr><td><a href=\"{href}\">{nome}</a></td></tr>"));
        }
        if !pdfs.is_empty() {
            s.push_str("<tr><th>ACÓRDÃO</th><th>RITO</th></tr>");
        }
        for p in pdfs {
            s.push_str(&format!(
                "<tr><td class=\"al-center\"><a href=\"{PDF}/{p}\">x<br></a></td><td>S</td></tr>"
            ));
        }
        s.push_str(
            "</tbody></table></div><footer><a href=\"/x.html\">rodapé</a></footer></body></html>",
        );
        s
    }

    /// Duas matérias; a 1ª com um subtítulo de linhas direto e um de dois tópicos.
    fn site() -> HashMap<String, String> {
        let u = |p: &str| format!("{HOST}{PASTA}/{p}");
        HashMap::from([
            (
                RAIZ.to_string(),
                pagina(
                    "Acórdãos por Matéria",
                    &[
                        (&format!("{PASTA}/tit1.html"), "ALÍQUOTA DE ICMS"),
                        (&format!("{PASTA}/tit2.html"), "IPVA"),
                    ],
                    &[],
                ),
            ),
            (
                u("tit1.html"),
                pagina(
                    "ALÍQUOTA",
                    &[
                        (&format!("{PASTA}/1/subtit1.html"), "APLICAÇÃO INCORRETA"),
                        (&format!("{PASTA}/1/subtit2.html"), "DIFERENCIAL"),
                    ],
                    &[],
                ),
            ),
            (
                u("1/subtit1.html"),
                pagina(
                    "APLICAÇÃO",
                    &[],
                    &["2026/1/25293261.pdf", "2019/2/21000192.pdf"],
                ),
            ),
            (
                u("1/subtit2.html"),
                pagina(
                    "DIFERENCIAL",
                    &[
                        (&format!("{PASTA}/1/2/topico2.html"), "USO E CONSUMO"),
                        (&format!("{PASTA}/1/2/topico0.html"), "[OUTROS]"),
                    ],
                    &[],
                ),
            ),
            (
                u("1/2/topico2.html"),
                pagina("USO", &[], &["2026/1/25293261.pdf", "2026/s/609026ce.pdf"]),
            ),
            (
                u("1/2/topico0.html"),
                pagina(
                    "OUTROS",
                    &[],
                    &["2026/s/609026ce.pdf", "2026/s/609026ce.pdf"],
                ),
            ),
            (
                u("tit2.html"),
                pagina(
                    "IPVA",
                    &[(&format!("{PASTA}/2/subtit1.html"), "ISENÇÃO")],
                    &[],
                ),
            ),
            (
                u("2/subtit1.html"),
                pagina(
                    "ISENÇÃO",
                    &[],
                    &["2025/3/25243253.pdf", "2026/1/25293261.pdf"],
                ),
            ),
        ])
    }

    fn buscar(site: &HashMap<String, String>) -> impl Fn(&str) -> Result<String> + '_ {
        |url| site.get(url).cloned().with_context(|| format!("404 {url}"))
    }

    fn dirs(nome: &str) -> (PathBuf, PathBuf) {
        let base =
            std::env::temp_dir().join(format!("auli-mg-materias-{nome}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        let docs = base.join("docs");
        std::fs::create_dir_all(&docs).unwrap();
        (base, docs)
    }

    fn md(docs: &Path, link: &str, trilha: &str) -> PathBuf {
        let id = Id::do_link(link).unwrap().0;
        let mut h = mddoc::cabecalho_jurisprudencia(&id.titulo(), "ASSUNTO", link);
        h.trilha = trilha.into();
        let p = docs.join(format!("{}.md", mddoc::slug(&h.titulo)));
        std::fs::write(
            &p,
            mddoc::render_doc(
                &h,
                Some("Ementa.\nLançamento procedente."),
                "Acórdão: x\n\nSala das Sessões.",
            ),
        )
        .unwrap();
        p
    }

    #[test]
    fn a_trilha_junta_todas_as_classificacoes_na_ordem_da_arvore() {
        let (base, docs) = dirs("ordem");
        let site = site();
        rodar(&base, &docs, &buscar(&site)).unwrap();
        let m: Materias =
            serde_json::from_str(&std::fs::read_to_string(base.join(ARQUIVO)).unwrap()).unwrap();
        std::fs::remove_dir_all(&base).unwrap();
        assert_eq!(m.classificados, 3, "o /19 fica fora do mapa");
        assert_eq!(
            m.trilhas["25293/26/1"],
            "ALÍQUOTA DE ICMS > APLICAÇÃO INCORRETA · ALÍQUOTA DE ICMS > DIFERENCIAL > USO E CONSUMO · IPVA > ISENÇÃO"
        );
        assert_eq!(
            m.trilhas["6090/26/ce"],
            "ALÍQUOTA DE ICMS > DIFERENCIAL > USO E CONSUMO · ALÍQUOTA DE ICMS > DIFERENCIAL > [OUTROS]",
            "a linha repetida no mesmo tópico não repete a trilha"
        );
        assert_eq!(m.trilhas["25243/25/3"], "IPVA > ISENÇÃO");
    }

    #[test]
    fn a_rodada_reescreve_so_a_trilha_que_mudou_e_o_resto_do_md_fica() {
        let (base, docs) = dirs("reescreve");
        let b = "https://www.fazenda.mg.gov.br/secretaria/conselho_contribuintes/acordaos";
        let mudou = md(&docs, &format!("{b}/2026/s/609026ce.pdf"), "");
        let igual = md(&docs, &format!("{b}/2025/3/25243253.pdf"), "IPVA > ISENÇÃO");
        let fora = md(
            &docs,
            &format!("{b}/2026/2/24116262.pdf"),
            "ANTIGA > TRILHA",
        );
        let antes_igual = std::fs::metadata(&igual).unwrap().modified().unwrap();
        let site = site();
        rodar(&base, &docs, &buscar(&site)).unwrap();
        let ler = |p: &Path| mddoc::parse_doc(&std::fs::read_to_string(p).unwrap()).unwrap();
        let (h, resumo, corpo) = ler(&mudou);
        let (_, _, corpo_fora) = ler(&fora);
        let trilha_fora = ler(&fora).0.trilha;
        let depois_igual = std::fs::metadata(&igual).unwrap().modified().unwrap();
        std::fs::remove_dir_all(&base).unwrap();
        assert_eq!(
            h.trilha,
            "ALÍQUOTA DE ICMS > DIFERENCIAL > USO E CONSUMO · ALÍQUOTA DE ICMS > DIFERENCIAL > [OUTROS]"
        );
        assert_eq!(resumo.as_deref(), Some("Ementa.\nLançamento procedente."));
        assert_eq!(corpo, "Acórdão: x\n\nSala das Sessões.");
        assert_eq!(
            trilha_fora, "",
            "o acórdão que saiu da árvore perde a trilha"
        );
        assert_eq!(corpo_fora, "Acórdão: x\n\nSala das Sessões.");
        assert_eq!(
            antes_igual, depois_igual,
            "o .md sem mudança não é regravado"
        );
    }

    #[test]
    fn a_arvore_que_encolhe_ou_muda_de_forma_nao_regrava_nada() {
        let (base, docs) = dirs("guarda");
        let site = site();
        rodar(&base, &docs, &buscar(&site)).unwrap();
        let gravado = std::fs::read_to_string(base.join(ARQUIVO)).unwrap();

        let mut menor = site.clone();
        menor.insert(
            format!("{HOST}{PASTA}/2/subtit1.html"),
            pagina("ISENÇÃO", &[], &["2026/1/25293261.pdf"]),
        );
        let encolheu = rodar(&base, &docs, &buscar(&menor));

        let mut vazio = site.clone();
        vazio.insert(
            format!("{HOST}{PASTA}/1/2/topico0.html"),
            pagina("OUTROS", &[], &[]),
        );
        let sem_forma = rodar(&base, &docs, &buscar(&vazio));

        let mut sem_pagina = site.clone();
        sem_pagina.remove(&format!("{HOST}{PASTA}/tit2.html"));
        let falhou = rodar(&base, &docs, &buscar(&sem_pagina));

        let depois = std::fs::read_to_string(base.join(ARQUIVO)).unwrap();
        std::fs::remove_dir_all(&base).unwrap();
        assert!(format!("{:#}", encolheu.unwrap_err()).contains("menos que os 3"));
        assert!(format!("{:#}", sem_forma.unwrap_err()).contains("mudou de forma"));
        assert!(format!("{:#}", falhou.unwrap_err()).contains("404"));
        assert_eq!(gravado, depois);
    }
}
