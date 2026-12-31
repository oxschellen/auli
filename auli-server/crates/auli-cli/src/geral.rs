//! A consulta **Geral** (tipo 5, D-GER-\*): uma resposta só, com todas as fontes da entidade.
//!
//! A legislação, as consultas, os serviços e as FAQs vão ao contexto do modelo. Os **acórdãos não**
//! (D-GER-3): no protótipo de 30/12/2026, com eles no contexto, o modelo contou errado o que o tribunal
//! decidiu em 7 de 8 respostas à mesma pergunta. Eles aparecem só na lista de fontes, com a ementa e a
//! decisão copiadas do acórdão, sem passar pelo modelo, que recebe apenas o número deles (ver
//! [`avisos`]).
//!
//! Aqui ficam a busca e a montagem. A chamada ao modelo e o registro no log são os de todos os tipos,
//! no `rag.rs`.

use std::collections::BTreeSet;
use std::path::Path;
use std::sync::Arc;
use std::time::Duration;

use auli_contract::{DocumentoPack, Kind};
use auli_core::corpus;
use auli_retrieval::{Engine, Hit};

use crate::entities::EntityConfig;
use crate::error::Result;
use crate::rag::{
    Aderencia, Fonte, aderencia, bandas, blocos, envolver, fonte, recortar, render, retrieve,
};

/// Distância máxima de uma consulta e de um acórdão (D-GER-6). A busca devolve sempre a cota cheia, e as
/// duas coleções não cobrem todo assunto. Calibrar com as linhas `fora da lista` da ADERÊNCIA do log.
///
/// O das consultas é mais apertado porque elas vão ao modelo, e as que não tratam do caso escondem a
/// lei: com o corte em 0,45, a pergunta sobre parcelar dívida ativa levava 10 pareceres, e a resposta só
/// achou o limite de 60 meses, que estava na legislação, em 5 de 13 vezes. Com 0,40 são 4 pareceres, e
/// achou em 13 de 13. Das consultas que as respostas de teste citaram, só uma estava além de 0,40.
const CONSULTA_DISTANCIA_MAX: f32 = 0.40;
const ACORDAO_DISTANCIA_MAX: f32 = 0.45;

/// Quantos acórdãos buscar, e quantos assuntos mostrar (D-GER-5). Os dez primeiros costumam ser a mesma
/// tese: em "transferência entre filiais", 20 acórdãos eram só 4 assuntos.
const ACORDAOS_BUSCA: usize = 20;
const ACORDAOS_ASSUNTOS: usize = 5;

/// Quantas FAQs buscar. Vão as `n_results` primeiras de programa que ainda vale (D-GER-21): as do
/// encerrado tomariam o lugar delas, e na pergunta sobre parcelar ICMS já eram metade das dez.
pub(crate) const FAQS_BUSCA: usize = 40;

/// Como o Portal marca, na trilha, as FAQs de um programa que já terminou.
const ENCERRADO: &str = "(encerrado)";

/// A partir de quanto duas ementas contam como o mesmo assunto (Jaccard das palavras).
const EMENTA_IGUAL: f32 = 0.7;

/// Teto de letras de cada consulta, com o cabeçalho e o link. No RS, 18 das 387 passam dele.
const CONSULTA_MAX_LETRAS: usize = 12_000;

/// Quanto esperar pela redação (D-GER-11): o navegador desiste aos 70 s.
pub(crate) const REDACAO_MAX: Duration = Duration::from_secs(60);

/// A marca do prompt que vira a data de hoje. Sem ela, o modelo oferece como aberto o programa que a FAQ
/// descreve no presente e que já terminou.
pub(crate) const MARCADOR_HOJE: &str = "{{HOJE}}";

/// O texto no lugar da resposta quando o modelo não respondeu. A lista de fontes segue junto.
pub(crate) const SEM_REDACAO: &str = "Não foi possível redigir a resposta agora. Os documentos \
encontrados estão na lista de fontes.";

/// O que a busca trouxe de cada coleção.
#[derive(Default)]
pub(crate) struct Achados {
    pub legislacao: Vec<Hit>,
    pub consultas: Vec<Hit>,
    pub acordaos: Vec<Hit>,
    pub servicos: Vec<Hit>,
    pub faqs: Vec<Hit>,
}

/// O contexto do modelo, a lista de fontes e as distâncias para o log.
#[derive(Debug, Default)]
pub(crate) struct Montagem {
    pub rag: String,
    pub fontes: Vec<Fonte>,
    pub aderencia: Vec<Aderencia>,
}

fn n_results(kind: Kind) -> usize {
    corpus::from_kind(kind.as_str())
        .expect("todo Kind é um kind de corpus — ver o teste de cobertura")
        .n_results
}

/// As cinco buscas, ao mesmo tempo. Coleção ausente volta vazia (ver [`retrieve`]).
pub(crate) async fn buscar(
    engine: &Arc<Engine>,
    cfg: &EntityConfig,
    embedding: &[f32],
) -> Result<Achados> {
    let uma = |kind: Kind| {
        let (floor, band) = bandas(kind);
        let n = match kind {
            Kind::Acordaos => ACORDAOS_BUSCA,
            Kind::Faqs => FAQS_BUSCA,
            _ => n_results(kind),
        };
        let (engine, embedding) = (engine.clone(), embedding.to_vec());
        let colecao = cfg.collection(kind.as_str());
        retrieve(engine, colecao, kind.as_str(), embedding, n, floor, band)
    };
    let (legislacao, consultas, acordaos, servicos, faqs) = tokio::try_join!(
        uma(Kind::Legislacao),
        uma(Kind::Consultas),
        uma(Kind::Acordaos),
        uma(Kind::Servicos),
        uma(Kind::Faqs),
    )?;
    Ok(Achados {
        legislacao,
        consultas,
        acordaos,
        servicos,
        faqs,
    })
}

/// Monta o contexto e a lista de fontes, na ordem da D-GER-7: legislação, consultas, acórdãos (estes só
/// na lista), serviços e FAQs. Os avisos da busca fecham o contexto.
pub(crate) fn montar(cfg: &EntityConfig, docs_root: &Path, achados: Achados) -> Montagem {
    let (consultas, longe): (Vec<Hit>, Vec<Hit>) = achados
        .consultas
        .into_iter()
        .partition(|h| h.score <= CONSULTA_DISTANCIA_MAX);
    let (faqs, encerrados) = separar_encerrados(achados.faqs, n_results(Kind::Faqs));

    let mut m = Montagem::default();
    m.incluir(cfg, docs_root, Kind::Legislacao, &achados.legislacao);
    m.incluir(cfg, docs_root, Kind::Consultas, &consultas);
    m.aderencia.extend(aderencia(
        "consulta fora da lista",
        longe.iter().map(|h| Some(h.score)),
    ));
    m.listar_acordaos(cfg, docs_root, &achados.acordaos);
    m.incluir(cfg, docs_root, Kind::Servicos, &achados.servicos);
    m.incluir(cfg, docs_root, Kind::Faqs, &faqs);
    if !m.rag.is_empty() {
        m.rag += &avisos(cfg, &m.fontes, &encerrados);
    }
    m
}

/// Separa as `n` FAQs mais próximas de programa que ainda vale, e o nome dos programas encerrados que
/// estariam entre as `n` primeiras. Só esses: um programa que só apareceu lá no fim da busca não é
/// assunto da pergunta.
fn separar_encerrados(hits: Vec<Hit>, n: usize) -> (Vec<Hit>, BTreeSet<String>) {
    let (mut valem, mut programas) = (Vec::new(), BTreeSet::new());
    for (i, h) in hits.into_iter().enumerate() {
        match programa_encerrado(&h.payload) {
            Some(nome) if i < n => {
                programas.insert(nome);
            }
            Some(_) => {}
            None => valem.push(h),
        }
    }
    valem.truncate(n);
    (valem, programas)
}

/// O programa encerrado de que a FAQ trata: o trecho da trilha que traz a marca, sem ela.
pub(crate) fn programa_encerrado(payload: &str) -> Option<String> {
    let p: DocumentoPack = serde_json::from_str(payload).ok()?;
    let nome = p
        .trilha
        .split(" | ")
        .find_map(|t| t.strip_suffix(ENCERRADO))?;
    Some(nome.trim().to_string())
}

/// O que a busca achou e o modelo não vê (D-GER-21). Sem isto, ele conclui do que não recebeu: disse que
/// "não há acórdão do TARF" com cinco deles na lista, sobre o próprio caso.
fn avisos(cfg: &EntityConfig, fontes: &[Fonte], encerrados: &BTreeSet<String>) -> String {
    let rotulo = cfg.rotulo(Kind::Acordaos);
    let acordaos: Vec<&str> = fontes
        .iter()
        .filter(|f| f.rotulo.starts_with(&rotulo))
        .filter_map(|f| f.titulo.split(" — ").next())
        .collect();
    let mut texto = String::from("\n## avisos da busca\n");
    texto += &if acordaos.is_empty() {
        format!("- {rotulo}: a busca não encontrou nenhum perto do assunto da pergunta.\n")
    } else {
        format!(
            "- {rotulo}: a busca encontrou {}. Eles estão na lista de fontes, com a decisão de cada um; o \
             texto deles não está aqui.\n",
            acordaos.join(", ")
        )
    };
    for programa in encerrados {
        texto += &format!("- Programa encerrado: {programa}. Os documentos dele não estão aqui.\n");
    }
    texto
}

impl Montagem {
    /// Os documentos de uma coleção, no contexto e na lista. A numeração recomeça em cada coleção, e o
    /// rótulo da lista é o do contexto, que é o que o modelo cita (`[Parecer 6]`).
    fn incluir(&mut self, cfg: &EntityConfig, docs_root: &Path, kind: Kind, hits: &[Hit]) {
        let rotulo = cfg.rotulo(kind);
        let mut docs = blocos(hits, docs_root, &cfg.id);
        if kind == Kind::Consultas {
            docs = docs
                .iter()
                .map(|d| recortar(d, CONSULTA_MAX_LETRAS))
                .collect();
        }
        self.rag += &render(&docs, |i, doc| envolver(&rotulo, i, doc));
        for (i, h) in hits.iter().enumerate() {
            self.fontes
                .push(fonte(format!("{rotulo} {}", i + 1), &h.payload));
        }
        self.aderencia.extend(aderencia(
            &kind.rotulo().to_lowercase(),
            hits.iter().map(|h| Some(h.score)),
        ));
    }

    /// Os acórdãos, só na lista: um por assunto, com a decisão do tribunal e o número dos parecidos. O
    /// contexto do log não os traz, então a ADERÊNCIA leva o número de cada um.
    fn listar_acordaos(&mut self, cfg: &EntityConfig, docs_root: &Path, hits: &[Hit]) {
        let docs: Vec<(DocumentoPack, f32)> = hits
            .iter()
            .filter_map(|h| Some((serde_json::from_str(&h.payload).ok()?, h.score)))
            .collect();
        let perto: Vec<&DocumentoPack> = docs
            .iter()
            .filter(|(_, score)| *score <= ACORDAO_DISTANCIA_MAX)
            .map(|(p, _)| p)
            .collect();
        let ementas: Vec<&str> = perto.iter().map(|p| p.ementa.as_str()).collect();
        let grupos = agrupar(&ementas, ACORDAOS_ASSUNTOS);
        for (i, grupo) in grupos.iter().enumerate() {
            let p = perto[grupo[0]];
            let mut linhas: Vec<String> =
                auli_retrieval::ler_corpo(docs_root, &cfg.id, &p.doc_path)
                    .ok()
                    .and_then(|corpo| decisao(&corpo))
                    .into_iter()
                    .collect();
            if grupo.len() > 1 {
                let numeros: Vec<&str> = grupo[1..]
                    .iter()
                    .map(|&j| perto[j].titulo.as_str())
                    .collect();
                linhas.push(format!(
                    "Com ementa parecida (resultado não conferido): {}",
                    numeros.join(", ")
                ));
            }
            self.fontes.push(Fonte {
                rotulo: format!("{} {}", cfg.rotulo(Kind::Acordaos), i + 1),
                titulo: titulo(p),
                link: p.link.clone(),
                detalhe: (!linhas.is_empty()).then(|| linhas.join("\n")),
                triagem: None,
            });
        }
        for (p, score) in &docs {
            let posicao = grupos
                .iter()
                .position(|g| perto[g[0]].doc_path == p.doc_path);
            let rotulo = match posicao {
                Some(i) => format!("acórdão {} ({})", i + 1, p.titulo),
                None => format!("acórdão fora da lista ({})", p.titulo),
            };
            self.aderencia.push((rotulo, Some(*score)));
        }
    }
}

/// O que o servidor conserta no texto do modelo antes de devolvê-lo.
pub(crate) fn revisar(resposta: &str, fontes: &[Fonte]) -> String {
    podar(&acertar_citacoes(resposta, fontes), fontes)
}

/// Põe as citações na grafia da lista de fontes, a única que a tela reconhece. São dois deslizes do
/// modelo: `【Legislação 1】`, que é a citação de fábrica do gpt-oss, e `[Parecer 26355]`, com o número do
/// parecer no lugar da posição dele na lista.
fn acertar_citacoes(resposta: &str, fontes: &[Fonte]) -> String {
    let mut resposta = resposta.replace('【', "[").replace('】', "]");
    for f in fontes {
        let Some((fonte, _)) = f.rotulo.rsplit_once(' ') else {
            continue;
        };
        // "PARECER Nº 26355 — Ementa…"
        let nome = f.titulo.split(" — ").next().unwrap_or_default();
        let numero = nome.rsplit(' ').next().unwrap_or_default();
        let e_numero = numero.len() > 2 && numero.chars().all(|c| c.is_ascii_digit());
        if !e_numero {
            continue;
        }
        for espaco in ESPACOS {
            let errada = format!("[{fonte}{espaco}{numero}]");
            resposta = resposta.replace(&errada, &format!("[{}]", f.rotulo));
        }
    }
    resposta
}

/// Os espaços que o modelo põe entre o rótulo e o número: o comum e os dois que não quebram a linha.
const ESPACOS: [char; 3] = [' ', '\u{a0}', '\u{202f}'];

/// O texto cita esta fonte? "Parecer 2" não vale por "Parecer 25091".
fn cita(texto: &str, fonte: &Fonte) -> bool {
    let texto = texto.replace(ESPACOS, " ");
    texto
        .match_indices(&fonte.rotulo)
        .any(|(i, rotulo)| !texto[i + rotulo.len()..].starts_with(|c: char| c.is_ascii_digit()))
}

/// Tira da resposta completa os dois blocos que o modelo escreve mesmo sem documento (D-GER-19): "Como a
/// Receita interpreta" sem parecer, serviço ou FAQ citado ("não há parecer sobre o caso") e "Como fazer"
/// sem serviço nem FAQ. O prompt já manda pular os dois, e ele não obedece sempre: em 30/12/2026, em 8 de
/// 18 respostas o "Como fazer" não tinha fonte, e trazia passos que documento nenhum manda dar, como
/// "apresentar a nota retroativa".
///
/// O bloco fica ou sai INTEIRO, e os outros dois não são tocados. Tirar linha por linha o que não tem
/// citação foi testado e descartado: levou embora que a adesão a um programa tinha terminado, que uma
/// data ainda depende do STF e, numa resposta, a regra toda. Título escrito de outro jeito não é
/// reconhecido, e o texto fica como veio.
fn podar(resposta: &str, fontes: &[Fonte]) -> String {
    let e = |f: &Fonte, kind: Kind| f.rotulo.starts_with(kind.rotulo());
    let interpreta = |f: &Fonte| !e(f, Kind::Legislacao);
    let ensina = |f: &Fonte| e(f, Kind::Servicos) || e(f, Kind::Faqs);
    partir_em_blocos(resposta)
        .into_iter()
        .filter(|bloco| {
            let tem =
                |serve: &dyn Fn(&Fonte) -> bool| fontes.iter().any(|f| serve(f) && cita(bloco, f));
            if bloco.starts_with(COMO_A_RECEITA_INTERPRETA) {
                tem(&interpreta)
            } else if bloco.starts_with(COMO_FAZER) {
                tem(&ensina)
            } else {
                true
            }
        })
        .collect::<String>()
        .trim_end()
        .to_string()
}

/// Os títulos da resposta, na grafia do prompt.
const COMO_A_RECEITA_INTERPRETA: &str = "**Como a Receita interpreta**";
const COMO_FAZER: &str = "**Como fazer**";
const TITULOS: [&str; 5] = [
    "**Resposta completa**",
    "**O que diz a lei**",
    COMO_A_RECEITA_INTERPRETA,
    COMO_FAZER,
    "**Pontos de atenção**",
];

/// Parte a resposta nos títulos. Nenhuma letra se perde: juntos, os blocos são a resposta.
fn partir_em_blocos(resposta: &str) -> Vec<String> {
    let mut blocos = vec![String::new()];
    for linha in resposta.split_inclusive('\n') {
        if TITULOS.iter().any(|t| linha.starts_with(t)) {
            blocos.push(String::new());
        }
        blocos.last_mut().expect("nunca vazio").push_str(linha);
    }
    blocos
}

/// O título de um documento na lista de fontes. O de um par de legislação é a pergunta, sem dizer de que
/// lei, e o de uma consulta ou de um acórdão é só o número: a norma e o dispositivo vêm antes, e a ementa,
/// depois. Serviços e FAQs se explicam sozinhos.
pub(crate) fn titulo(p: &DocumentoPack) -> String {
    match p.kind {
        Kind::Legislacao => {
            let norma = p.trilha.split(" | ").next().unwrap_or_default();
            format!("{norma} · {} · {}", p.ementa, p.titulo)
        }
        Kind::Consultas | Kind::Acordaos => format!("{} — {}", p.titulo, p.ementa),
        Kind::Servicos | Kind::Faqs => p.titulo.clone(),
    }
}

/// A decisão do tribunal, nas palavras dele: o parágrafo que começa em "ACORDAM". `None` quando o
/// acórdão não tem esse parágrafo: a lista fica sem a decisão, e ninguém a deduz.
///
/// É sempre o PRIMEIRO: os outros são a decisão recorrida ou esclarecida, transcrita (conferido nos
/// 4.746 acórdãos do RS em 30/12/2026; 3 não têm o parágrafo).
fn decisao(corpo: &str) -> Option<String> {
    let inicio = corpo.find("ACORDAM")?;
    let paragrafo = corpo[inicio..].split("\n\n").next()?;
    Some(paragrafo.split_whitespace().collect::<Vec<_>>().join(" "))
}

/// As palavras de 4 letras ou mais de uma ementa, em minúsculas.
fn palavras(ementa: &str) -> BTreeSet<String> {
    ementa
        .to_lowercase()
        .split(|c: char| !c.is_alphanumeric())
        .filter(|p| p.chars().count() >= 4)
        .map(str::to_string)
        .collect()
}

/// Junta as ementas quase iguais, na ordem de chegada, que é a da distância. Cada grupo é uma lista de
/// posições, e a primeira é a que aparece. Depois de `max` grupos não abre outro, mas segue juntando os
/// repetidos aos que já existem.
fn agrupar(ementas: &[&str], max: usize) -> Vec<Vec<usize>> {
    let mut grupos: Vec<(BTreeSet<String>, Vec<usize>)> = Vec::new();
    for (i, ementa) in ementas.iter().enumerate() {
        let p = palavras(ementa);
        let igual = grupos.iter().position(|(g, _)| {
            let uniao = g.union(&p).count();
            uniao > 0 && g.intersection(&p).count() as f32 / uniao as f32 >= EMENTA_IGUAL
        });
        match igual {
            Some(k) => grupos[k].1.push(i),
            None if grupos.len() < max => grupos.push((p, vec![i])),
            None => {}
        }
    }
    grupos.into_iter().map(|(_, itens)| itens).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use auli_contract::mddoc;

    fn cfg() -> EntityConfig {
        EntityConfig {
            id: "rs".into(),
            name: "SEFAZ-RS".into(),
            system_prompt: String::new(),
            consultas_prompt: String::new(),
            rotulo_consulta: "Parecer".into(),
            rotulo_consulta_relacionada: String::new(),
            acordaos_prompt: String::new(),
            tribunal: "TARF".into(),
            legislacao_prompt: String::new(),
            triagem_prompt: None,
            geral_prompt: None,
        }
    }

    fn hit(kind: Kind, titulo: &str, ementa: &str, score: f32) -> Hit {
        let slug = titulo.replace([' ', '/'], "-");
        let payload = serde_json::to_string(&DocumentoPack {
            kind,
            trilha: "Lei 6.537-1973 | Capítulo II | Art. 11".into(),
            titulo: titulo.into(),
            ementa: ementa.into(),
            resumo: "Síntese.".into(),
            link: format!("https://x/{slug}"),
            doc_path: format!("docs/{}/{slug}.md", kind.as_str()),
        })
        .unwrap();
        Hit { payload, score }
    }

    fn achados() -> Achados {
        Achados {
            legislacao: vec![hit(Kind::Legislacao, "Qual a multa?", "Art. 11, II", 0.30)],
            consultas: vec![
                hit(
                    Kind::Consultas,
                    "PARECER Nº 1",
                    "Transferência de filial",
                    0.40,
                ),
                hit(Kind::Consultas, "PARECER Nº 2", "Assunto sem relação", 0.41),
            ],
            acordaos: vec![
                hit(
                    Kind::Acordaos,
                    "ACÓRDÃO 153/25",
                    "ICMS. GLOSA DE CRÉDITOS",
                    0.28,
                ),
                hit(
                    Kind::Acordaos,
                    "ACÓRDÃO 200/25",
                    "Icms. Glosa de créditos.",
                    0.29,
                ),
                hit(
                    Kind::Acordaos,
                    "ACÓRDÃO 300/24",
                    "ITCD. DOAÇÃO DE COTAS",
                    0.45,
                ),
                hit(
                    Kind::Acordaos,
                    "ACÓRDÃO 400/24",
                    "IPVA. ISENÇÃO DE TÁXI",
                    0.46,
                ),
            ],
            servicos: vec![hit(Kind::Servicos, "Opção Convênio 109/24", "", 0.33)],
            faqs: vec![hit(Kind::Faqs, "Como optar?", "", 0.34)],
        }
    }

    /// A trava do desenho: o que o modelo cita (`[Parecer 1]`) tem que existir na lista de fontes com o
    /// mesmo nome, e do acórdão só o número pode chegar ao contexto dele.
    #[test]
    fn os_rotulos_da_lista_sao_os_do_contexto_e_os_acordaos_ficam_fora_dele() {
        let m = montar(&cfg(), Path::new("/nao-existe"), achados());
        let rotulos: Vec<&str> = m.fontes.iter().map(|f| f.rotulo.as_str()).collect();
        assert_eq!(
            rotulos,
            [
                "Legislação 1",
                "Parecer 1",
                "Acórdão TARF 1",
                "Acórdão TARF 2",
                "Serviço 1",
                "FAQ 1"
            ]
        );
        let do_contexto: Vec<String> = m
            .rag
            .lines()
            .filter_map(|l| l.strip_prefix("## documento "))
            .map(|l| {
                let (n, rotulo) = l.split_once(": ").unwrap();
                format!("{rotulo} {n}")
            })
            .collect();
        assert_eq!(
            do_contexto,
            ["Legislação 1", "Parecer 1", "Serviço 1", "FAQ 1"]
        );
        assert!(!m.rag.contains("GLOSA"), "{}", m.rag);
        assert!(!m.rag.contains("DOAÇÃO"), "{}", m.rag);
    }

    /// O documento no limite ainda entra; o que passa dele sai do contexto e da lista, e a distância vai
    /// ao log, que é de onde o corte vai ser calibrado.
    #[test]
    fn o_que_fica_longe_so_aparece_no_log() {
        let m = montar(&cfg(), Path::new("/nao-existe"), achados());
        assert!(m.rag.contains("PARECER Nº 1") && !m.rag.contains("PARECER Nº 2"));
        assert!(!m.fontes.iter().any(|f| f.titulo.contains("400/24")));
        let log: Vec<(&str, f32)> = m
            .aderencia
            .iter()
            .map(|(r, s)| (r.as_str(), s.unwrap()))
            .collect();
        assert_eq!(
            log,
            [
                ("legislação 1", 0.30),
                ("consulta 1", 0.40),
                ("consulta fora da lista 1", 0.41),
                ("acórdão 1 (ACÓRDÃO 153/25)", 0.28),
                ("acórdão fora da lista (ACÓRDÃO 200/25)", 0.29),
                ("acórdão 2 (ACÓRDÃO 300/24)", 0.45),
                ("acórdão fora da lista (ACÓRDÃO 400/24)", 0.46),
                ("serviço 1", 0.33),
                ("faq 1", 0.34),
            ]
        );
    }

    #[test]
    fn a_lista_diz_a_norma_a_ementa_e_a_decisao_do_tribunal() {
        let dir = std::env::temp_dir().join(format!("auli-geral-{}", std::process::id()));
        let pasta = dir.join("rs/docs/acordaos");
        std::fs::create_dir_all(&pasta).unwrap();
        let cabecalho = mddoc::cabecalho_jurisprudencia("ACÓRDÃO 153/25", "ICMS.", "https://x/1");
        std::fs::write(
            pasta.join("ACÓRDÃO-153-25.md"),
            mddoc::render_doc(
                &cabecalho,
                Some("Síntese."),
                "EMENTA\n\nACORDAM os membros do Pleno, por MAIORIA,\nem dar provimento parcial.\n\nPorto Alegre.",
            ),
        )
        .unwrap();
        let m = montar(&cfg(), &dir, achados());
        std::fs::remove_dir_all(&dir).ok();
        let f = |rotulo: &str| m.fontes.iter().find(|f| f.rotulo == rotulo).unwrap();
        assert_eq!(
            f("Legislação 1").titulo,
            "Lei 6.537-1973 · Art. 11, II · Qual a multa?"
        );
        assert_eq!(
            f("Parecer 1").titulo,
            "PARECER Nº 1 — Transferência de filial"
        );
        assert_eq!(f("Serviço 1").titulo, "Opção Convênio 109/24");
        let acordao = f("Acórdão TARF 1");
        assert_eq!(acordao.titulo, "ACÓRDÃO 153/25 — ICMS. GLOSA DE CRÉDITOS");
        assert_eq!(
            acordao.detalhe.as_deref().unwrap(),
            "ACORDAM os membros do Pleno, por MAIORIA, em dar provimento parcial.\n\
             Com ementa parecida (resultado não conferido): ACÓRDÃO 200/25"
        );
        // Corpo ilegível: a linha segue, sem decisão nenhuma no lugar.
        assert_eq!(f("Acórdão TARF 2").detalhe, None);
        assert_eq!(f("Parecer 1").detalhe, None);
    }

    /// Uma FAQ na trilha do Portal, com a marca de encerrado ou sem ela.
    fn faq(titulo: &str, assunto: &str) -> Hit {
        let mut h = hit(Kind::Faqs, titulo, "", 0.3);
        let mut p: DocumentoPack = serde_json::from_str(&h.payload).unwrap();
        p.trilha = format!("Inicial | 1. ICMS | {assunto}");
        h.payload = serde_json::to_string(&p).unwrap();
        h
    }

    /// Caso real (30/12/2026): "Ainda posso aderir ao REFAZ Reconstrução?" tinha "Sim" como resposta, com
    /// dez FAQs de um programa encerrado no contexto.
    #[test]
    fn a_faq_de_programa_encerrado_sai_e_a_seguinte_toma_o_lugar() {
        let mut faqs = vec![
            faq("Quantas parcelas?", "REFAZ (encerrado)"),
            faq("Pode cancelar?", "REFAZ (encerrado)"),
        ];
        faqs.extend((1..=9).map(|i| faq(&format!("Vale {i}"), "Parcelamento")));
        // Longe demais para ir ao aviso, e perto o bastante para tomar a última vaga.
        faqs.push(faq("Longe", "TRANSAÇÃO (encerrado)"));
        faqs.push(faq("Vale 10", "Parcelamento"));
        faqs.push(faq("Vale 11", "Parcelamento"));
        let m = montar(
            &cfg(),
            Path::new("/nao-existe"),
            Achados {
                faqs,
                ..Default::default()
            },
        );
        let titulos: Vec<&str> = m.fontes.iter().map(|f| f.titulo.as_str()).collect();
        let esperado: Vec<String> = (1..=10).map(|i| format!("Vale {i}")).collect();
        assert_eq!(titulos, esperado);
        assert_eq!(m.fontes[0].rotulo, "FAQ 1");
        // Só o nome do programa vai ao modelo, uma vez, e só o dos que disputavam uma das dez vagas.
        assert_eq!(m.rag.matches("REFAZ").count(), 1, "{}", m.rag);
        assert!(m.rag.contains("- Programa encerrado: REFAZ. "));
        assert!(!m.rag.contains("TRANSAÇÃO"));
    }

    #[test]
    fn os_avisos_dizem_os_acordaos_da_lista_ou_que_nao_ha() {
        let avisos = |a: Achados| {
            let m = montar(&cfg(), Path::new("/nao-existe"), a);
            let (_, avisos) = m.rag.split_once("## avisos da busca\n").unwrap();
            avisos.to_string()
        };
        assert_eq!(
            avisos(achados()),
            "- Acórdão TARF: a busca encontrou ACÓRDÃO 153/25, ACÓRDÃO 300/24. Eles estão na lista de \
             fontes, com a decisão de cada um; o texto deles não está aqui.\n"
        );
        let sem = Achados {
            acordaos: vec![],
            ..achados()
        };
        assert_eq!(
            avisos(sem),
            "- Acórdão TARF: a busca não encontrou nenhum perto do assunto da pergunta.\n"
        );
    }

    #[test]
    fn colecao_ausente_nao_derruba_as_outras() {
        let so_servicos = Achados {
            servicos: achados().servicos,
            ..Default::default()
        };
        let m = montar(&cfg(), Path::new("/nao-existe"), so_servicos);
        assert_eq!(m.fontes.len(), 1);
        assert!(m.rag.contains("## documento 1: Serviço"));
        let nada = montar(&cfg(), Path::new("/nao-existe"), Achados::default());
        assert!(nada.rag.is_empty() && nada.fontes.is_empty());
    }

    #[test]
    fn decisao_e_o_primeiro_paragrafo_e_nao_a_decisao_transcrita_depois() {
        let corpo = "Vistos, ACORDAM os membros,\npor UNANIMIDADE, em não conhecer.\n\nParticiparam.\n\n\
                     ACORDAM os membros em negar provimento.";
        assert_eq!(
            decisao(corpo).unwrap(),
            "ACORDAM os membros, por UNANIMIDADE, em não conhecer."
        );
        assert_eq!(decisao("Sem decisão no texto."), None);
    }

    #[test]
    fn agrupar_junta_os_parecidos_e_respeita_o_teto() {
        let a = "ICMS. GLOSA DE CRÉDITOS FISCAIS. TRANSFERÊNCIAS INTERESTADUAIS";
        let b = "Icms. Glosa de créditos fiscais. Transferências interestaduais.";
        let c = "ITCD. DOAÇÃO DE COTAS. BASE DE CÁLCULO.";
        let d = "IPVA. ISENÇÃO. TÁXI.";
        assert_eq!(agrupar(&[a, b, c, a], 5), vec![vec![0, 1, 3], vec![2]]);
        assert_eq!(agrupar(&[a, c, d, b], 2), vec![vec![0, 3], vec![1]]);
        assert!(agrupar(&[], 5).is_empty());
    }

    fn fontes(rotulos: &[&str]) -> Vec<Fonte> {
        let vazio = |r: &&str| fonte(r.to_string(), "{}");
        rotulos.iter().map(vazio).collect()
    }

    /// Os casos reais que pediram a poda (30/12/2026), e os que pediram que ela parasse aí: a lei sem
    /// citação e o ponto de atenção sem citação ficam.
    #[test]
    fn podar_tira_so_os_dois_blocos_sem_documento() {
        let f = fontes(&["Legislação 1", "Parecer 2", "Serviço 2", "FAQ 4"]);
        let partes = |interpreta: &str, fazer: &str| {
            format!(
                "**Resposta simplificada**\nS [Legislação 1].\n\n**Resposta completa**\n\n\
                 **O que diz a lei**\n- Suspensão por 180 dias.\n\n{interpreta}{fazer}\
                 **Pontos de atenção**\n- A data ainda depende do STF."
            )
        };
        let com_fonte = [
            "**Como a Receita interpreta**\n- O Parecer 25091 confirma [Parecer\u{202f}2].\n\n",
            "**Como fazer**\n- A adesão foi até 13/12/2024.\n- Em 60 meses [Serviço\u{a0}2].\n\n",
        ];
        let sem_fonte = [
            "**Como a Receita interpreta**\nNenhum parecer trata do caso; vale a lei [Legislação 1].\n\n",
            "**Como fazer**\n- Apresente a nota retroativa [Legislação 1].\n\n",
        ];
        let certa = partes(com_fonte[0], com_fonte[1]);
        assert_eq!(revisar(&certa, &f), certa);
        assert_eq!(
            revisar(&partes(sem_fonte[0], sem_fonte[1]), &f),
            partes("", "")
        );
        assert_eq!(
            revisar(&partes(sem_fonte[0], com_fonte[1]), &f),
            partes("", com_fonte[1])
        );
    }

    #[test]
    fn citacao_pelo_numero_do_parecer_vira_a_posicao_na_lista() {
        let mut f = fontes(&["Parecer 2", "Parecer 12", "Legislação 1"]);
        f[0].titulo = "PARECER Nº 26355 — Art. 18 da Lei 8820".into();
        f[1].titulo = "Parecer nº 12119".into();
        f[2].titulo = "O que mudou em 2027".into();
        assert_eq!(
            acertar_citacoes(
                "O Parecer 26355 diz [Parecer\u{202f}26355] [Parecer 12119] 【Legislação 1】 [Parecer 99999].",
                &f
            ),
            "O Parecer 26355 diz [Parecer 2] [Parecer 12] [Legislação 1] [Parecer 99999]."
        );
        assert!(cita("x [Parecer\u{a0}2].", &f[0]));
        assert!(
            !cita("x [Parecer 25091].", &f[0]),
            "número que começa igual"
        );
    }
}
