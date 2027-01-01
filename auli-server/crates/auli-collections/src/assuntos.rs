//! Subcomando `assuntos` — o índice geral por assunto (D-GRF-\*). **Determinístico, sem rede, sem LLM.**
//!
//! Lê o arcabouço nacional (`config/assuntos.toml`), a ficha do estado (`config/assuntos/<id>.toml`) e as
//! cinco árvores de `docs/`, e liga cada documento aos assuntos de que ele trata. A ligação sai de um de
//! três sinais, e o índice guarda qual foi:
//!
//! - `titulo`: um nome do assunto está no título, na ementa ou na trilha (fora as seções largas da ficha);
//! - `dispositivo`: o documento cita um dispositivo do assunto (com o trecho que prova). No acórdão, a
//!   citação tem de estar na ementa ou no resumo: o corpo transcreve o que as partes alegaram;
//! - `texto`: o nome, ou a citação do acórdão, só aparece no meio do texto. É o sinal fraco.
//!
//! Saída: `data/<id>/extracao/assuntos-index.json`. Os `.md` não são tocados.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use auli_contract::arquivo::escrever_atomico;
use auli_contract::config::config_dir;
use auli_contract::mddoc::{DocHeader, parse_doc, slug};
use auli_contract::{Kind, lei_da_trilha};
use serde::{Deserialize, Serialize};

use crate::citacoes::{Citacao, Normas, citacoes};
use crate::domain::entities::EntityConfig;
use crate::errors::Result;

/// `config/assuntos.toml`: o que vale para todos os estados.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Nacional {
    tributos: BTreeSet<String>,
    aspectos: BTreeSet<String>,
    #[serde(rename = "assunto")]
    assuntos: Vec<Assunto>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Assunto {
    id: String,
    nome: String,
    tributos: Vec<String>,
    aspectos: Vec<String>,
    nomes: Vec<String>,
    /// Palavras que dizem o assunto numa pergunta, mas não num documento: "certidão", "parcelar".
    #[serde(default)]
    so_na_pergunta: Vec<String>,
    #[serde(default)]
    relacionados: Vec<String>,
}

/// `config/assuntos/<id>.toml`: a ficha do estado.
#[derive(Default, Deserialize)]
#[serde(deny_unknown_fields)]
struct Ficha {
    livros: Option<String>,
    /// Seções do portal que juntam vários assuntos. O nome delas não diz de que o documento trata.
    #[serde(default)]
    secoes_largas: Vec<String>,
    #[serde(default)]
    apelidos: BTreeMap<String, String>,
    #[serde(default)]
    normas: BTreeMap<String, String>,
    #[serde(default, rename = "assunto")]
    assuntos: BTreeMap<String, Local>,
}

#[derive(Default, Deserialize)]
#[serde(deny_unknown_fields)]
struct Local {
    #[serde(default)]
    dispositivos: Vec<String>,
    #[serde(default)]
    nomes: Vec<String>,
    #[serde(default)]
    so_na_pergunta: Vec<String>,
}

#[derive(Serialize)]
struct Indice {
    assuntos: BTreeMap<String, Entrada>,
}

#[derive(Serialize)]
struct Entrada {
    nome: String,
    tributos: Vec<String>,
    aspectos: Vec<String>,
    relacionados: Vec<String>,
    dispositivos: Vec<String>,
    /// O que procurar na pergunta: os nomes e as palavras `so_na_pergunta`.
    na_pergunta: Vec<String>,
    documentos: BTreeMap<&'static str, Vec<Ligado>>,
}

#[derive(Serialize)]
struct Ligado {
    doc_path: String,
    titulo: String,
    por: Vec<&'static str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    trecho: Option<String>,
}

/// Um documento lido, com o que a ligação precisa.
struct Doc {
    kind: Kind,
    doc_path: String,
    header: DocHeader,
    cabecalho: String,
    texto: String,
    citacoes: Vec<Citacao>,
    /// As citações que só provam menção: as do corpo do acórdão.
    de_passagem: Vec<Citacao>,
}

pub fn run(entity: &EntityConfig) -> Result<()> {
    let base = Path::new(&entity.data_dir)
        .parent()
        .ok_or_else(|| format!("data_dir sem pai: {}", entity.data_dir))?;
    let config = config_dir(base.parent().unwrap_or(Path::new(".")));
    let nacional: Nacional = ler_toml(&config.join("assuntos.toml"))?;
    let ficha: Ficha = ler_toml(&config.join("assuntos").join(format!("{}.toml", entity.id)))?;
    validar(&nacional, &ficha)?;

    let normas = Normas::new(ficha.apelidos.clone(), &ficha.normas, ficha.livros.clone());
    let docs = ler_docs(base, &normas, &ficha.secoes_largas)?;
    let indice = Indice {
        assuntos: nacional
            .assuntos
            .iter()
            .map(|a| (a.id.clone(), ligar(a, ficha.assuntos.get(&a.id), &docs)))
            .collect(),
    };

    let saida = crate::extracao::extracao_dir(entity)?.join("assuntos-index.json");
    std::fs::create_dir_all(saida.parent().expect("a saída tem pasta"))?;
    escrever_atomico(&saida, &(serde_json::to_string_pretty(&indice)? + "\n"))?;
    relatar(&indice, &docs);
    for d in sem_documento(&ficha, &docs) {
        println!("⚠️  nenhum documento cita `{d}`: confira a grafia da chave na ficha");
    }
    for s in sem_trilha(&ficha, &docs) {
        println!("⚠️  nenhuma trilha tem a seção larga `{s}`: o portal pode ter mudado o nome");
    }
    println!("📄 {}", saida.display());
    Ok(())
}

fn ler_toml<T: for<'a> Deserialize<'a>>(caminho: &Path) -> Result<T> {
    let texto = std::fs::read_to_string(caminho)
        .map_err(|e| format!("não li `{}`: {e}", caminho.display()))?;
    Ok(toml::from_str(&texto).map_err(|e| format!("`{}`: {e}", caminho.display()))?)
}

/// Erro de digitação no catálogo é erro alto: em silêncio, viraria um assunto vazio.
fn validar(n: &Nacional, f: &Ficha) -> Result<()> {
    let mut ids = BTreeSet::new();
    for a in &n.assuntos {
        if !ids.insert(a.id.as_str()) {
            return Err(format!("assunto repetido: `{}`", a.id).into());
        }
        if let Some(t) = a.tributos.iter().find(|t| !n.tributos.contains(*t)) {
            return Err(format!("`{}`: tributo desconhecido `{t}`", a.id).into());
        }
        if let Some(t) = a.aspectos.iter().find(|t| !n.aspectos.contains(*t)) {
            return Err(format!("`{}`: aspecto desconhecido `{t}`", a.id).into());
        }
    }
    for a in &n.assuntos {
        if let Some(r) = a.relacionados.iter().find(|r| !ids.contains(r.as_str())) {
            return Err(format!("`{}`: relacionado inexistente `{r}`", a.id).into());
        }
    }
    if let Some(id) = f.assuntos.keys().find(|id| !ids.contains(id.as_str())) {
        return Err(
            format!("a ficha tem o assunto `{id}`, que não está no arcabouço nacional").into(),
        );
    }
    Ok(())
}

fn ler_docs(base: &Path, normas: &Normas, secoes_largas: &[String]) -> Result<Vec<Doc>> {
    let largas: BTreeSet<String> = secoes_largas.iter().map(|s| slug(s)).collect();
    let mut docs = Vec::new();
    for kind in Kind::TODOS {
        let dir = base.join("docs").join(kind.as_str());
        if !dir.exists() {
            continue;
        }
        for caminho in arquivos_md(&dir, kind.arvore_com_subpastas())? {
            let (header, resumo, corpo) = parse_doc(&std::fs::read_to_string(&caminho)?)
                .map_err(|e| format!("`{}` não parseia: {e}", caminho.display()))?;
            let resumo = resumo.unwrap_or_default();
            let (titulo, ementa) = (&header.titulo, &header.ementa);
            let (fonte, passagem) = match kind {
                // O par É sobre o dispositivo da ementa; o que o corpo cita é remissão.
                Kind::Legislacao => (format!("{}, {ementa}", lei_da_trilha(&header.trilha)), ""),
                Kind::Acordaos => (format!("{titulo}\n{ementa}\n{resumo}"), corpo.as_str()),
                _ => (format!("{titulo}\n{ementa}\n{resumo}\n{corpo}"), ""),
            };
            let secoes: Vec<&str> = header
                .trilha
                .split(" | ")
                .filter(|s| !largas.contains(&slug(s)))
                .collect();
            let relativo = caminho.strip_prefix(base).expect("a árvore mora na base");
            docs.push(Doc {
                kind,
                doc_path: relativo.to_string_lossy().replace('\\', "/"),
                cabecalho: chave_de_nome(&format!("{titulo} {ementa} {}", secoes.join(" "))),
                texto: chave_de_nome(&format!("{resumo}\n{corpo}")),
                citacoes: citacoes(&fonte, normas),
                de_passagem: citacoes(passagem, normas),
                header,
            });
        }
    }
    Ok(docs)
}

fn arquivos_md(dir: &Path, subpastas: bool) -> Result<Vec<PathBuf>> {
    let mut v = Vec::new();
    for entrada in std::fs::read_dir(dir)? {
        let caminho = entrada?.path();
        if caminho.is_dir() && subpastas {
            v.extend(arquivos_md(&caminho, false)?);
        } else if caminho.extension().is_some_and(|e| e == "md") {
            v.push(caminho);
        }
    }
    v.sort();
    Ok(v)
}

/// O texto na forma em que os nomes se comparam: `-rot-st-`. Os hífens das pontas são a fronteira de
/// palavra: `-st-` não casa dentro de `-custo-`.
fn chave_de_nome(texto: &str) -> String {
    format!("-{}-", slug(texto))
}

/// A chave é o dispositivo, ou está abaixo dele: `…:art9:incX` contém `…:incX:ala`, e não `…:incXL`.
fn dentro_de(chave: &str, dispositivo: &str) -> bool {
    chave
        .strip_prefix(dispositivo)
        .is_some_and(|r| r.is_empty() || r.starts_with(':'))
}

/// Os dispositivos da ficha que ninguém cita. Com a lei no acervo, isso é quase sempre erro de grafia.
fn sem_documento<'a>(ficha: &'a Ficha, docs: &[Doc]) -> Vec<&'a str> {
    let citado = |d: &str| {
        let mut citacoes = docs
            .iter()
            .flat_map(|doc| doc.citacoes.iter().chain(&doc.de_passagem));
        citacoes.any(|c| dentro_de(&c.chave, d))
    };
    let todos = ficha.assuntos.values().flat_map(|a| &a.dispositivos);
    todos.map(String::as_str).filter(|d| !citado(d)).collect()
}

/// As seções largas da ficha que nenhuma trilha tem. O portal renomeia, e o nome novo voltaria a contar.
fn sem_trilha<'a>(ficha: &'a Ficha, docs: &[Doc]) -> Vec<&'a str> {
    let secoes: BTreeSet<String> = docs
        .iter()
        .flat_map(|d| d.header.trilha.split(" | ").map(slug))
        .collect();
    let largas = ficha.secoes_largas.iter().map(String::as_str);
    largas.filter(|s| !secoes.contains(&slug(s))).collect()
}

fn ligar(a: &Assunto, local: Option<&Local>, docs: &[Doc]) -> Entrada {
    let vazio = Local::default();
    let local = local.unwrap_or(&vazio);
    let nomes = || a.nomes.iter().chain(&local.nomes);
    let chaves: Vec<String> = nomes().map(|n| chave_de_nome(n)).collect();
    let cita = |c: &&Citacao| local.dispositivos.iter().any(|d| dentro_de(&c.chave, d));
    let mut documentos: BTreeMap<&'static str, Vec<Ligado>> = BTreeMap::new();
    for d in docs {
        let mut citacao = d.citacoes.iter().find(cita);
        let tem = |texto: &str| chaves.iter().any(|n| texto.contains(n.as_str()));
        let mut por = Vec::new();
        if tem(&d.cabecalho) {
            por.push("titulo");
        }
        if citacao.is_some() {
            por.push("dispositivo");
        }
        if por.is_empty() {
            citacao = d.de_passagem.iter().find(cita);
            if citacao.is_some() || tem(&d.texto) {
                por.push("texto");
            }
        }
        if !por.is_empty() {
            documentos.entry(d.kind.as_str()).or_default().push(Ligado {
                doc_path: d.doc_path.clone(),
                titulo: d.header.titulo.clone(),
                por,
                trecho: citacao.map(|c| c.trecho.clone()),
            });
        }
    }
    // Primeiro quem tem dois sinais, depois um, e o sinal fraco por último. A ordem do disco desempata.
    for v in documentos.values_mut() {
        v.sort_by_key(|l| (l.por == ["texto"], std::cmp::Reverse(l.por.len())));
    }
    Entrada {
        nome: a.nome.clone(),
        tributos: a.tributos.clone(),
        aspectos: a.aspectos.clone(),
        relacionados: a.relacionados.clone(),
        dispositivos: local.dispositivos.clone(),
        na_pergunta: nomes()
            .chain(&a.so_na_pergunta)
            .chain(&local.so_na_pergunta)
            .cloned()
            .collect(),
        documentos,
    }
}

fn relatar(indice: &Indice, docs: &[Doc]) {
    for kind in Kind::TODOS {
        let do_kind: Vec<&Doc> = docs.iter().filter(|d| d.kind == kind).collect();
        let com = do_kind
            .iter()
            .filter(|d| !d.citacoes.is_empty() || !d.de_passagem.is_empty())
            .count();
        println!(
            "· {}: {} documentos, {com} com dispositivo",
            kind.as_str(),
            do_kind.len()
        );
    }
    println!(
        "{:32} {}",
        "assunto",
        Kind::TODOS.map(|k| format!("{:>12}", k.as_str())).join("")
    );
    for (id, e) in &indice.assuntos {
        let colunas = Kind::TODOS.map(|k| {
            let v = e
                .documentos
                .get(k.as_str())
                .map(Vec::as_slice)
                .unwrap_or_default();
            let fracos = v.iter().filter(|l| l.por == ["texto"]).count();
            format!("{:>12}", format!("{}+{fracos}", v.len() - fracos))
        });
        println!("{id:32} {}", colunas.join(""));
    }
    println!("(a+b: a = pelo título ou pelo dispositivo; b = só no texto)");
}

#[cfg(test)]
mod tests {
    use super::*;

    const NACIONAL: &str = r#"
        tributos = ["icms"]
        aspectos = ["restituicao"]
        [[assunto]]
        id = "rot-st"
        nome = "ROT ST"
        tributos = ["icms"]
        aspectos = ["restituicao"]
        nomes = ["ROT ST"]
    "#;
    const FICHA: &str = r#"
        livros = "ricms-rs"
        secoes_largas = ["ICMS (ROT ST, Ajuste etc.)"]
        [normas]
        "RICMS" = "ricms-rs"
        [assunto.rot-st]
        dispositivos = ["ricms-rs:lIII:art25-E", "ricms-rs:lI:art9:incX"]
    "#;

    fn doc(
        kind: &str,
        nome: &str,
        titulo: &str,
        trilha: &str,
        ementa: &str,
        corpo: &str,
    ) -> (String, String) {
        let md = format!(
            "---\ntitulo: {titulo}\ntrilha: {trilha}\nementa: {ementa}\nlink: http://x\n---\n\n## corpo\n{corpo}\n"
        );
        (format!("docs/{kind}/{nome}.md"), md)
    }

    /// Monta `config/` e `data/xx/`, roda o subcomando e devolve o índice.
    fn rodar(
        tag: &str,
        nacional: &str,
        ficha: &str,
        docs: &[(String, String)],
    ) -> Result<serde_json::Value> {
        let raiz = std::env::temp_dir().join(format!("auli_assuntos_{tag}_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&raiz);
        let base = raiz.join("data/xx");
        for (caminho, texto) in docs {
            let destino = base.join(caminho);
            std::fs::create_dir_all(destino.parent().unwrap())?;
            std::fs::write(destino, texto)?;
        }
        std::fs::create_dir_all(raiz.join("config/assuntos"))?;
        std::fs::write(raiz.join("config/assuntos.toml"), nacional)?;
        std::fs::write(raiz.join("config/assuntos/xx.toml"), ficha)?;
        let entity = EntityConfig {
            id: "xx".into(),
            name: "Teste".into(),
            system_prompt: String::new(),
            data_dir: base.join("raw").to_string_lossy().into_owned(),
        };
        run(&entity)?;
        let texto = std::fs::read_to_string(base.join("extracao/assuntos-index.json"))?;
        run(&entity)?;
        let de_novo = std::fs::read_to_string(base.join("extracao/assuntos-index.json"))?;
        assert_eq!(texto, de_novo, "a mesma árvore dá o mesmo arquivo");
        std::fs::remove_dir_all(&raiz)?;
        Ok(serde_json::from_str(&texto)?)
    }

    #[test]
    fn cada_sinal_liga_o_documento_e_diz_qual_foi() {
        let i = rodar(
            "sinais",
            NACIONAL,
            FICHA,
            &[
                doc(
                    "servicos",
                    "a",
                    "Solicitar Adesão ao ROT-ST",
                    "Empresas",
                    "",
                    "Base: RICMS, Livro III, art. 25-E.",
                ),
                doc(
                    "consultas",
                    "b",
                    "PARECER Nº 1",
                    "",
                    "Ajuste do imposto.",
                    "Vale o § 1º do art. 25-E do Livro III do RICMS.",
                ),
                doc(
                    "faqs",
                    "c",
                    "Como recolher?",
                    "ICMS (ROT ST, Ajuste etc.) | Geral",
                    "",
                    "Quem está no ROT ST não recolhe.",
                ),
                doc(
                    "faqs",
                    "f",
                    "Quando acaba?",
                    "ROT-ST | Geral",
                    "",
                    "Em 2028.",
                ),
                // O nome não casa dentro de outra palavra, e o inciso XL não é o X.
                doc(
                    "acordaos",
                    "d",
                    "ACÓRDÃO 1/20",
                    "",
                    "Rot stand.",
                    "Cita o art. 9º, XL, do Livro I do RICMS.",
                ),
                doc(
                    "acordaos",
                    "g",
                    "ACÓRDÃO 2/20",
                    "",
                    "Violação ao art. 25-E do Livro III do RICMS.",
                    "x",
                ),
                doc(
                    "acordaos",
                    "h",
                    "ACÓRDÃO 3/20",
                    "",
                    "Perícia negada.",
                    "A defesa cita o art. 25-E do Livro III do RICMS.",
                ),
                doc(
                    "legislacao/Decreto 1 — RICMS, Livro III",
                    "e",
                    "Até quando vale?",
                    "RICMS, Livro III | Título III",
                    "Art. 25-E, caput, II",
                    "Até 2028.",
                ),
            ],
        )
        .unwrap();
        let d = &i["assuntos"]["rot-st"]["documentos"];
        assert_eq!(
            d["servicos"][0]["por"],
            serde_json::json!(["titulo", "dispositivo"])
        );
        assert_eq!(d["consultas"][0]["por"], serde_json::json!(["dispositivo"]));
        assert_eq!(
            d["consultas"][0]["trecho"],
            "§ 1º do art. 25-E do Livro III do RICMS"
        );
        // A seção larga não conta; a outra conta em qualquer nível da trilha.
        let faqs = [("f", "titulo"), ("c", "texto")];
        // No corpo do acórdão, a citação é só menção, e guarda o trecho.
        let acordaos = [("g", "dispositivo"), ("h", "texto")];
        for (kind, esperado) in [("faqs", faqs), ("acordaos", acordaos)] {
            assert_eq!(d[kind].as_array().unwrap().len(), 2, "{kind}");
            for (l, (nome, por)) in d[kind].as_array().unwrap().iter().zip(esperado) {
                assert_eq!(l["doc_path"], format!("docs/{kind}/{nome}.md"));
                assert_eq!(l["por"], serde_json::json!([por]), "{nome}");
            }
        }
        assert_eq!(
            d["acordaos"][1]["trecho"],
            "art. 25-E do Livro III do RICMS"
        );
        assert_eq!(
            d["legislacao"][0]["doc_path"],
            "docs/legislacao/Decreto 1 — RICMS, Livro III/e.md"
        );
    }

    #[test]
    fn a_palavra_so_da_pergunta_nao_liga_documento() {
        let nacional = NACIONAL.replace(
            r#"nomes = ["ROT ST"]"#,
            r#"nomes = ["ROT ST"]
        so_na_pergunta = ["regime optativo"]"#,
        );
        let ficha =
            format!("{FICHA}\nnomes = [\"ROT do RS\"]\nso_na_pergunta = [\"definitividade\"]");
        let i = rodar(
            "pergunta",
            &nacional,
            &ficha,
            &[
                doc("faqs", "a", "O que é o ROT ST?", "Geral", "", "x"),
                // As duas palavras, no título e no texto, e nenhum nome.
                doc(
                    "faqs",
                    "b",
                    "Regime optativo",
                    "Definitividade",
                    "",
                    "O regime optativo dá definitividade.",
                ),
            ],
        )
        .unwrap();
        let e = &i["assuntos"]["rot-st"];
        let faqs = e["documentos"]["faqs"].as_array().unwrap();
        assert_eq!(faqs.len(), 1, "{faqs:?}");
        assert_eq!(faqs[0]["doc_path"], "docs/faqs/a.md");
        // Para a pergunta valem os nomes e as palavras, do arcabouço e da ficha.
        assert_eq!(
            e["na_pergunta"],
            serde_json::json!(["ROT ST", "ROT do RS", "regime optativo", "definitividade"])
        );
    }

    #[test]
    fn dispositivo_e_secao_que_ninguem_tem_sao_apontados() {
        let ficha: Ficha = toml::from_str(FICHA).unwrap();
        let normas = Normas::new(BTreeMap::new(), &ficha.normas, ficha.livros.clone());
        let doc = Doc {
            kind: Kind::Faqs,
            doc_path: String::new(),
            header: parse_doc("---\ntitulo: x\ntrilha: \nementa: \nlink: \n---\n\n## corpo\nx\n")
                .unwrap()
                .0,
            cabecalho: String::new(),
            texto: String::new(),
            citacoes: citacoes("art. 25-E, § 1º, do Livro III do RICMS", &normas),
            de_passagem: Vec::new(),
        };
        let docs = [doc];
        assert_eq!(sem_documento(&ficha, &docs), ["ricms-rs:lI:art9:incX"]);
        assert_eq!(sem_trilha(&ficha, &docs), ["ICMS (ROT ST, Ajuste etc.)"]);
    }

    #[test]
    fn erro_de_digitacao_no_catalogo_e_erro_alto() {
        for (tag, nacional, ficha, esperado) in [
            (
                "asp",
                NACIONAL.replace(
                    r#"aspectos = ["restituicao"]
        nomes"#,
                    r#"aspectos = ["restituisao"]
        nomes"#,
                ),
                FICHA.to_string(),
                "aspecto desconhecido",
            ),
            (
                "id",
                NACIONAL.to_string(),
                FICHA.replace("assunto.rot-st", "assunto.rot-ts"),
                "não está no arcabouço",
            ),
            (
                "campo",
                NACIONAL.replace("nomes =", "nome_s ="),
                FICHA.to_string(),
                "nome_s",
            ),
        ] {
            let e = rodar(tag, &nacional, &ficha, &[]).unwrap_err().to_string();
            assert!(e.contains(esperado), "{tag}: {e}");
        }
    }
}
