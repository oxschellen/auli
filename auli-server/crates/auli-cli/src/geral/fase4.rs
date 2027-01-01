//! **Fase 4 do `docs/Estudo-grafos-novos-2027.md`**: o índice por assunto melhora o que a consulta Geral
//! acha? Ferramenta de medição: só existe em `cfg(test)`, não entra no binário do servidor e só lê `data/`.
//!
//! Fica dentro do `geral` para usar a busca e os cortes de verdade, e não uma cópia deles.
//!
//! Dois passos, cada um um teste `#[ignore]`:
//!
//! 1. [`fase4_esparsos`]: o vetor esparso de cada documento, para a coluna da busca híbrida (PR #243).
//! 2. [`fase4_candidatos`]: o que cada coluna acrescenta à consulta Geral, pergunta a pergunta.
//!
//! As quatro colunas: **A**, a consulta Geral de hoje; **B**, A mais o índice por assunto, pela regra da §6;
//! **C**, A mais a busca híbrida do PR #243; **D**, o controle: A mais os seguintes da mesma busca. B, C e D
//! acrescentam a mesma quantidade, [`ACRESCENTA`] por coleção, e a D diz se bastaria aumentar a cota.
//!
//! Variáveis: `AULI_DATA_DIR`, `EMBED_CACHE_DIR`, `EMBED_THREADS`, `AULI_F4_ESPARSOS` (a pasta dos vetores do
//! passo 1), `AULI_F4_PARTE` (`0/4`, só no passo 1), `AULI_F4_PERGUNTAS` e `AULI_F4_SAIDA` (os arquivos de
//! entrada e de saída do passo 2; fora do git, porque a pergunta pode vir do log).

use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::PathBuf;

use auli_contract::mddoc::slug;
use auli_core::embed::Embedder;
use auli_core::manifest::hash_hex;
use auli_core::sparse::{EmbedderEsparso, VetorEsparso};
use serde::{Deserialize, Serialize};
use vector_store::{CollectionData, ReadStore, read_collection_file};

use super::*;
use crate::{entities, update};

const ENTIDADE: &str = "rs";

/// Quantos documentos uma coluna acrescenta por coleção, e quantos assuntos a pergunta pode ter (§6).
const ACRESCENTA: usize = 3;
const MAX_ASSUNTOS: usize = 2;
/// Sem nome na pergunta, o assunto sai dos primeiros de cada coleção, e de duas coleções ou mais (§6).
const PRIMEIROS: usize = 3;
const MIN_COLECOES: usize = 2;
/// A fusão da busca híbrida, com a profundidade que o relatório da Fase 0 dela recomenda.
const K_RRF: f64 = 60.0;
const PROF_RRF: usize = 10;

fn var(nome: &str) -> String {
    std::env::var(nome).unwrap_or_else(|_| panic!("defina {nome}"))
}

fn dir_da_entidade() -> PathBuf {
    PathBuf::from(var("AULI_DATA_DIR")).join(ENTIDADE)
}

fn arquivo_pack(kind: Kind) -> PathBuf {
    let nome = format!("{ENTIDADE}-{}.json", kind.as_str());
    dir_da_entidade().join("packs").join(nome)
}

fn threads() -> usize {
    var("EMBED_THREADS").parse().expect("EMBED_THREADS")
}

/// Passo 1. Parte `i/n`: os documentos de posição `i` módulo `n`, para rodar em processos separados.
#[test]
#[ignore = "Fase 4 do estudo do índice por assunto: precisa do acervo e do modelo"]
fn fase4_esparsos() {
    let parte = var("AULI_F4_PARTE");
    let (i, n) = parte.split_once('/').expect("AULI_F4_PARTE como 0/4");
    let (i, n): (usize, usize) = (i.parse().unwrap(), n.parse().unwrap());

    let mut textos: Vec<(String, String)> = Vec::new();
    for kind in Kind::TODOS {
        let docs = update::preparar(ENTIDADE, &dir_da_entidade().join("docs"), kind)
            .unwrap_or_else(|e| panic!("{kind:?}: {e:?}"))
            .expect("o RS tem as cinco coleções");
        let pack: CollectionData<serde::de::IgnoredAny> =
            read_collection_file(arquivo_pack(kind)).expect("pack");
        let hashes: HashMap<String, Option<String>> = pack
            .records
            .into_iter()
            .map(|r| (r.id, r.key_hash))
            .collect();
        assert_eq!(docs.len(), hashes.len(), "{kind:?}: a árvore e o pack");
        for d in docs {
            // O texto tem de ser o que a produção indexou.
            let hash = Some(hash_hex(d.text_to_embed.as_bytes()));
            assert_eq!(hashes[&d.doc_path()], hash, "{}", d.doc_path());
            textos.push((d.doc_path(), d.text_to_embed));
        }
    }
    let total = textos.len();
    let minha: Vec<(String, String)> = textos
        .into_iter()
        .enumerate()
        .filter(|(j, _)| j % n == i)
        .map(|(_, t)| t)
        .collect();
    println!("parte {parte}: {} de {total} documentos", minha.len());

    let esparso = EmbedderEsparso::new(var("EMBED_CACHE_DIR").into(), threads()).expect("modelo");
    let inicio = std::time::Instant::now();
    let mut saida: Vec<(String, VetorEsparso)> = Vec::with_capacity(minha.len());
    for bloco in minha.chunks(100) {
        let (ids, chaves): (Vec<String>, Vec<String>) = bloco.iter().cloned().unzip();
        saida.extend(
            ids.into_iter()
                .zip(esparso.embed_sparse(chaves).expect("esparso")),
        );
        println!("{} em {} s", saida.len(), inicio.elapsed().as_secs());
    }
    let arquivo = PathBuf::from(var("AULI_F4_ESPARSOS")).join(format!("esparso-{i}-de-{n}.json"));
    std::fs::write(&arquivo, serde_json::to_vec(&saida).unwrap()).expect("gravar");
    println!("✔ {}", arquivo.display());
}

/// O `assuntos-index.json`, com o que a §6 usa.
#[derive(Deserialize)]
struct Indice {
    assuntos: BTreeMap<String, Assunto>,
}

#[derive(Deserialize)]
struct Assunto {
    na_pergunta: Vec<String>,
    documentos: BTreeMap<String, Vec<Ligado>>,
}

#[derive(Deserialize)]
struct Ligado {
    doc_path: String,
    por: Vec<String>,
}

impl Assunto {
    fn fortes(&self, kind: Kind) -> HashSet<&str> {
        let ligados = self.documentos.get(kind.as_str()).into_iter().flatten();
        ligados
            .filter(|l| l.por != ["texto"])
            .map(|l| l.doc_path.as_str())
            .collect()
    }
}

/// Todos os documentos de uma coleção, do mais próximo da pergunta ao mais distante.
type Ranking = Vec<(String, f32)>;

/// Os assuntos da pergunta, e se foi o nome que os deu. O nome mais longo vem primeiro, e o que está dentro
/// de outro maior não conta: "IPVA" em "parcelamento do IPVA".
fn assuntos_da_pergunta(
    indice: &Indice,
    pergunta: &str,
    rankings: &[(Kind, Ranking)],
) -> (bool, Vec<String>) {
    let chave = |s: &str| format!("-{}-", slug(s));
    let pergunta = chave(pergunta);
    let achados: Vec<(String, &String)> = indice
        .assuntos
        .iter()
        .filter_map(|(id, a)| {
            let nomes = a.na_pergunta.iter().map(|n| chave(n));
            let maior = nomes
                .filter(|n| pergunta.contains(n.as_str()))
                .max_by_key(String::len)?;
            Some((maior, id))
        })
        .collect();
    let mut pelo_nome: Vec<&(String, &String)> = achados
        .iter()
        .filter(|(n, _)| {
            !achados
                .iter()
                .any(|(o, _)| o != n && o.contains(n.as_str()))
        })
        .collect();
    pelo_nome.sort_by_key(|(n, _)| std::cmp::Reverse(n.len()));
    if !pelo_nome.is_empty() {
        let ids = pelo_nome.iter().take(MAX_ASSUNTOS);
        return (true, ids.map(|(_, id)| id.to_string()).collect());
    }
    let mut pelas_colecoes: Vec<(usize, usize, &String)> = indice
        .assuntos
        .iter()
        .map(|(id, a)| {
            let por_colecao = rankings.iter().map(|(kind, ranking)| {
                let fortes = a.fortes(*kind);
                let primeiros = ranking.iter().take(PRIMEIROS);
                primeiros
                    .filter(|(d, _)| fortes.contains(d.as_str()))
                    .count()
            });
            let n: Vec<usize> = por_colecao.filter(|n| *n > 0).collect();
            (n.len(), n.iter().sum(), id)
        })
        .filter(|(colecoes, _, _)| *colecoes >= MIN_COLECOES)
        .collect();
    pelas_colecoes.sort_by_key(|(colecoes, docs, _)| std::cmp::Reverse((*colecoes, *docs)));
    let ids = pelas_colecoes.into_iter().take(MAX_ASSUNTOS);
    (false, ids.map(|(_, _, id)| id.clone()).collect())
}

/// Os primeiros [`ACRESCENTA`] da lista que servem e que a consulta Geral ainda não mostra.
fn acrescentar<'a>(
    lista: impl Iterator<Item = &'a str>,
    vistos: &HashSet<String>,
    serve: impl Fn(&str) -> bool,
) -> Vec<String> {
    lista
        .filter(|d| !vistos.contains(*d) && serve(d))
        .take(ACRESCENTA)
        .map(str::to_string)
        .collect()
}

/// RRF: `Σ 1 / (k + posição)` sobre as primeiras posições de cada lista. Empate pelo nome do documento.
fn fundir(denso: &[&str], esparso: &[&str]) -> Vec<String> {
    let mut pontos: BTreeMap<&str, f64> = BTreeMap::new();
    for lista in [denso, esparso] {
        for (i, d) in lista.iter().take(PROF_RRF).enumerate() {
            *pontos.entry(d).or_default() += 1.0 / (K_RRF + (i + 1) as f64);
        }
    }
    let mut v: Vec<(&str, f64)> = pontos.into_iter().collect();
    v.sort_by(|a, b| b.1.total_cmp(&a.1));
    v.into_iter().map(|(d, _)| d.to_string()).collect()
}

#[derive(Deserialize)]
struct Pergunta {
    assunto: String,
    pergunta: String,
}

#[derive(Serialize)]
struct Resultado {
    assunto: String,
    pergunta: String,
    pelo_nome: bool,
    assuntos: Vec<String>,
    /// Por coluna e por coleção, os documentos. A `a` é o que aparece hoje; as outras, só o que acrescentam.
    a: BTreeMap<&'static str, Vec<String>>,
    b: BTreeMap<&'static str, Vec<String>>,
    c: BTreeMap<&'static str, Vec<String>>,
    d: BTreeMap<&'static str, Vec<String>>,
}

fn pack(h: &Hit) -> DocumentoPack {
    serde_json::from_str(&h.payload).expect("payload do pack")
}

/// O que a consulta Geral mostra hoje, por coleção, com os cortes dela. Os acórdãos juntados a outro de
/// ementa parecida também estão na lista. Conferido contra o [`montar`] de verdade.
fn o_que_aparece(
    cfg: &EntityConfig,
    docs_root: &Path,
    achados: Achados,
) -> BTreeMap<&'static str, Vec<String>> {
    let caminhos = |hits: &[Hit]| hits.iter().map(|h| pack(h).doc_path).collect::<Vec<_>>();
    let perto = |hits: &[Hit], max: f32| -> Vec<Hit> {
        hits.iter().filter(|h| h.score <= max).cloned().collect()
    };
    let (faqs, _) = separar_encerrados(achados.faqs.clone(), n_results(Kind::Faqs));
    let acordaos = perto(&achados.acordaos, ACORDAO_DISTANCIA_MAX);
    let ementas: Vec<String> = acordaos.iter().map(|h| pack(h).ementa).collect();
    let ementas: Vec<&str> = ementas.iter().map(String::as_str).collect();
    let grupos = agrupar(&ementas, ACORDAOS_ASSUNTOS);
    let aparece = BTreeMap::from([
        ("legislacao", caminhos(&achados.legislacao)),
        (
            "consultas",
            caminhos(&perto(&achados.consultas, CONSULTA_DISTANCIA_MAX)),
        ),
        (
            "acordaos",
            grupos
                .iter()
                .flatten()
                .map(|&i| pack(&acordaos[i]).doc_path)
                .collect(),
        ),
        ("servicos", caminhos(&achados.servicos)),
        ("faqs", caminhos(&faqs)),
    ]);
    let itens: usize = aparece
        .iter()
        .map(|(k, v)| {
            if *k == "acordaos" {
                grupos.len()
            } else {
                v.len()
            }
        })
        .sum();
    let fontes = montar(cfg, docs_root, achados).fontes;
    assert_eq!(
        fontes.len(),
        itens,
        "a lista daqui não é a da consulta Geral"
    );
    aparece
}

/// Passo 2: as quatro colunas, para cada pergunta do arquivo.
#[tokio::test]
#[ignore = "Fase 4 do estudo do índice por assunto: precisa do acervo, do modelo e do passo 1"]
async fn fase4_candidatos() {
    let ler = |p: PathBuf| std::fs::read(&p).unwrap_or_else(|e| panic!("{}: {e}", p.display()));
    let perguntas: Vec<Pergunta> =
        serde_json::from_slice(&ler(var("AULI_F4_PERGUNTAS").into())).expect("perguntas");
    let indice: Indice =
        serde_json::from_slice(&ler(dir_da_entidade().join("extracao/assuntos-index.json")))
            .expect("índice");
    let mut esparsos: HashMap<String, VetorEsparso> = HashMap::new();
    for arquivo in std::fs::read_dir(var("AULI_F4_ESPARSOS")).expect("esparsos") {
        let parte: Vec<(String, VetorEsparso)> =
            serde_json::from_slice(&ler(arquivo.unwrap().path())).expect("esparso");
        esparsos.extend(parte);
    }

    let cfg = entities::get_entity(Some(ENTIDADE)).expect("registro");
    let colecoes = Kind::TODOS.map(|k| {
        let store = ReadStore::<String>::load(arquivo_pack(k)).expect("pack");
        (cfg.collection(k.as_str()), Arc::new(store))
    });
    let (cache, n): (PathBuf, usize) = (var("EMBED_CACHE_DIR").into(), threads());
    let embedder = Arc::new(Embedder::new(cache.clone(), n).expect("modelo"));
    let esparso = EmbedderEsparso::new(cache, n).expect("modelo");
    let engine = Arc::new(Engine::new(
        colecoes.into_iter().collect(),
        embedder,
        var("AULI_DATA_DIR").into(),
    ));

    let mut saida = Vec::new();
    for p in perguntas {
        let vetor = engine.embed(&p.pergunta).expect("vetor");
        let palavras = esparso
            .embed_sparse(vec![p.pergunta.clone()])
            .expect("esparso")
            .remove(0);
        let achados = buscar(&engine, cfg, &vetor).await.expect("busca");
        let a = o_que_aparece(cfg, engine.docs_root(), achados);

        // A coleção inteira em ordem, sem as FAQs de programa encerrado (D-GER-21).
        let rankings: Vec<(Kind, Ranking)> = Kind::TODOS
            .iter()
            .map(|&kind| {
                let store = engine.store(&cfg.collection(kind.as_str())).expect("store");
                let todos = store.query_scored(&vetor, store.len()).into_iter();
                let valem = todos
                    .filter(|(p, _)| kind != Kind::Faqs || programa_encerrado(p).is_none())
                    .map(|(payload, score)| (pack(&Hit { payload, score }).doc_path, score));
                (kind, valem.collect())
            })
            .collect();
        let (pelo_nome, assuntos) = assuntos_da_pergunta(&indice, &p.pergunta, &rankings);

        let (mut b, mut c, mut d) = (BTreeMap::new(), BTreeMap::new(), BTreeMap::new());
        for (kind, ranking) in &rankings {
            let k = kind.as_str();
            let vistos: HashSet<String> = a[k].iter().cloned().collect();
            let denso: Vec<&str> = ranking.iter().map(|(d, _)| d.as_str()).collect();
            let fortes: HashSet<&str> = assuntos
                .iter()
                .flat_map(|id| indice.assuntos[id].fortes(*kind))
                .collect();
            let mut pontos: Vec<(&str, f32)> = denso
                .iter()
                .map(|d| (*d, palavras.pontuar(&esparsos[*d])))
                .filter(|(_, x)| *x > 0.0)
                .collect();
            pontos.sort_by(|x, y| y.1.total_cmp(&x.1));
            let lexical: Vec<&str> = pontos.into_iter().map(|(d, _)| d).collect();
            let fundida = fundir(&denso, &lexical);
            let todos = |_: &str| true;
            b.insert(
                k,
                acrescentar(denso.iter().copied(), &vistos, |x| fortes.contains(x)),
            );
            c.insert(
                k,
                acrescentar(fundida.iter().map(String::as_str), &vistos, todos),
            );
            d.insert(k, acrescentar(denso.iter().copied(), &vistos, todos));
        }
        saida.push(Resultado {
            assunto: p.assunto,
            pergunta: p.pergunta,
            pelo_nome,
            assuntos,
            a,
            b,
            c,
            d,
        });
    }
    let arquivo = var("AULI_F4_SAIDA");
    std::fs::write(&arquivo, serde_json::to_vec_pretty(&saida).unwrap()).expect("gravar");
    println!("✔ {} perguntas em {arquivo}", saida.len());
}

/// Um índice com três assuntos. Os documentos são letras.
fn indice_de_teste() -> Indice {
    serde_json::from_str(
        r#"{"assuntos": {
            "ipva": {"na_pergunta": ["IPVA"], "documentos": {
                "servicos": [{"doc_path": "s1", "por": ["titulo"]}]}},
            "ipva-parcelado": {"na_pergunta": ["parcelamento do IPVA"], "documentos": {}},
            "st": {"na_pergunta": ["ROT ST", "ST"], "documentos": {
                "faqs": [{"doc_path": "f2", "por": ["titulo"]}, {"doc_path": "f3", "por": ["texto"]}],
                "servicos": [{"doc_path": "s2", "por": ["dispositivo"]}]}}
        }}"#,
    )
    .unwrap()
}

fn ranking(kind: Kind, docs: &[&str]) -> (Kind, Ranking) {
    (kind, docs.iter().map(|d| (d.to_string(), 0.3)).collect())
}

#[test]
fn o_nome_mais_longo_da_o_assunto() {
    let i = indice_de_teste();
    let de = |p: &str| assuntos_da_pergunta(&i, p, &[]);
    // "IPVA" está dentro de "parcelamento do IPVA": só vale o maior.
    assert_eq!(
        de("Como faço o parcelamento do IPVA?"),
        (true, vec!["ipva-parcelado".into()])
    );
    // Dois nomes separados são dois assuntos, o do mais longo primeiro.
    assert_eq!(
        de("IPVA e rot-st?"),
        (true, vec!["st".into(), "ipva".into()])
    );
    // Dentro de outra palavra não conta.
    assert_eq!(de("Qual o custo?"), (false, vec![]));
}

#[test]
fn sem_nome_o_assunto_precisa_de_duas_colecoes() {
    let i = indice_de_teste();
    let de = |r: &[(Kind, Ranking)]| assuntos_da_pergunta(&i, "E agora?", r);
    let servicos = ranking(Kind::Servicos, &["s9", "s8", "s2"]);
    assert_eq!(
        de(&[servicos.clone(), ranking(Kind::Faqs, &["f2"])]),
        (false, vec!["st".into()])
    );
    // Uma coleção só; sinal fraco; e forte, mas depois dos três primeiros.
    for faqs in [&["f9"][..], &["f3"], &["f9", "f8", "f7", "f2"]] {
        assert_eq!(
            de(&[servicos.clone(), ranking(Kind::Faqs, faqs)]),
            (false, vec![])
        );
    }
}

#[test]
fn so_acrescenta_o_que_falta_ate_o_limite() {
    let lista = ["a", "b", "c", "d", "e", "f"];
    let vistos = HashSet::from(["a".to_string()]);
    let r = acrescentar(lista.into_iter(), &vistos, |d| d != "c");
    assert_eq!(r, ["b", "d", "e"]);
}

#[test]
fn a_fusao_poe_na_frente_quem_esta_nas_duas_listas() {
    assert_eq!(fundir(&["a", "b"], &["b", "c"]), ["b", "a", "c"]);
}
