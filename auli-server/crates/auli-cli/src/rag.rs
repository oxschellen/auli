// RAG orchestration: embed the question, retrieve from the entity's servicos + faqs
// collections (scored), narrow each set by proximity, assemble the prompt, call the LLM,
// and log the exchange. The server embeds ONLY the question here; documents were embedded
// ahead of time by `auli update`. Retrieval reads immutable `ReadStore`s — no writes, no locks.

use std::collections::BTreeSet;
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::Path;
use std::sync::Arc;
use std::time::{Duration, Instant};

use auli_anon::{Anonimizador, TEXTO_FALLBACK_ERRO};
use auli_contract::{DocumentoPack, Kind, bloco, conteudo_indisponivel};
use auli_core::corpus::{self, FAQS, SERVICES};
use auli_retrieval::{Engine, Hit};
use serde::{Deserialize, Serialize};
use tracing::{debug, error, info, trace, warn};
use uuid::Uuid;

use crate::config::config;
use crate::entities::{PROMPT_MINHAS_NOTAS, get_entity};
use crate::error::Result;
use crate::geral;
use crate::links::{self, Citavel};
use crate::llm;
use crate::triagem;
use crate::usuarios::{Nota, Usuarios};
use crate::util::run_blocking;

// Per-kind adaptive selection. `score` is a cosine DISTANCE — lower is closer. `floor` is the
// always-keep count; `band` is the max distance ABOVE the best match still admitted.
//
// Defaults preserve parity with the old fixed-take behavior: `band = ∞` keeps every retrieved
// doc up to the ceiling (`Collection::n_results`). To enable adaptive narrowing, run real
// questions, read the per-kind score arrays printed below, and lower each band to just above
// where genuine matches separate from filler.
// As de serviços/FAQs e legislação são `pub(crate)` porque as ferramentas MCP
// `consultar_servicos_faqs` e `buscar_legislacao` usam as MESMAS constantes — é o que faz a
// paridade com o chat ser automática: calibrar uma banda aqui move as duas faces junto. As da
// jurisprudência (consultas e acórdãos) seguem privadas (o MCP não passa por este caminho: `search_jurisprudencia` decide as
// dele).
pub(crate) const SVC_FLOOR: usize = 0;
pub(crate) const SVC_BAND: f32 = f32::INFINITY;
pub(crate) const FAQ_FLOOR: usize = 0;
pub(crate) const FAQ_BAND: f32 = f32::INFINITY;
const JUR_FLOOR: usize = 0;
const JUR_BAND: f32 = f32::INFINITY;
pub(crate) const LEG_FLOOR: usize = 0;
pub(crate) const LEG_BAND: f32 = f32::INFINITY;

/// Distância máxima para a nota do usuário contar como resposta à pergunta (D-USR-\*). A busca sempre
/// acha "a mais próxima", mesmo sem relação nenhuma, e uma nota fora do assunto no topo da resposta
/// custa mais que nota nenhuma.
///
/// **PROVISÓRIO, não medido.** 0,45 sai do `docs/ESTUDO-busca-hibrida.md`, sobre acórdãos: 0,55–0,58
/// é a assinatura de "não achei nada próximo", e o acerto ficou em 0,36–0,40. Calibrar com a linha
/// `nota 1` da seção ADERÊNCIA do log, que registra a distância mesmo quando a nota fica de fora.
const NOTA_DISTANCIA_MAX: f32 = 0.45;

/// Teto de letras de cada acórdão no contexto do chat, com o cabeçalho e o link. Inteiros, dez
/// acórdãos já somaram 170 mil tokens, e a janela do modelo é de 131 mil: a pergunta voltava com erro.
/// Com o teto, dez somam de 71 a 76 mil (medido no RS, em MG e em SP em 30/12/2026).
const ACORDAO_MAX_LETRAS: usize = 30_000;

/// Quanto esperar pela resposta mista. O `auli-llm` repete até três vezes uma chamada de 30 s, e o
/// navegador desiste aos 70 s: sem este teto, um LLM pendurado levaria a nota embora junto. Com os
/// 20 s da triagem antes, 40 s cabem no prazo do navegador.
const RESPOSTA_MISTA_MAX: Duration = Duration::from_secs(40);

/// O texto no lugar da resposta mista quando o LLM não respondeu. A nota aparece acima dele.
const SEM_RESPOSTA_MISTA: &str =
    "A Auli não conseguiu comparar a sua nota com o Portal agora. Tente de novo em instantes.";

// Expansão por grafo (só no tipo Consultas): quantas consultas relacionadas por co-citação de
// dispositivos anexar ao contexto, e o mínimo de dispositivos em comum para uma consulta contar
// como relacionada. Opt-in por entidade — sem `dispositivos-index.json` (do `canonizar`), nada é
// anexado e o contexto fica idêntico ao de hoje.
//
// 5 (era 3) desde 13/11/2026, a pedido do mantenedor. Cada relacionado entra com o corpo inteiro
// (no RS, ~5,6 mil caracteres na mediana e 31 mil no maior): os 2 a mais somam ~3 mil tokens à
// pergunta típica — cabe com folga na janela do modelo.
const MAX_RELACIONADOS: usize = 5;
const MIN_DISPOSITIVOS_COMUNS: usize = 2;

/// Quantas FAQs que valem hoje vão, no mínimo, junto com as do programa encerrado que a pergunta cita
/// ([`escolher_faqs`]).
const FAQS_QUE_VALEM: usize = 5;

/// Tempos por fase de uma consulta RAG, em milissegundos de relógio de parede — precisão
/// suficiente para a pergunta que este medidor responde ("onde foi o tempo?").
/// `retrieve_ms` inclui a montagem do contexto (nas consultas: a leitura dos corpos no disco) —
/// é o custo total de "ter o RAG pronto" depois do embed.
///
/// As fases NÃO somam `total_ms`: `total` cobre também o que não é cronometrado (anonimização,
/// resolução de entidade, montagem do prompt, restauração da resposta). A diferença é essa cola.
#[derive(Debug, Clone, Copy, Default)]
pub struct TemposConsulta {
    pub embed_ms: u64,
    pub retrieve_ms: u64,
    pub llm_ms: u64,
    pub total_ms: u64,
}

impl TemposConsulta {
    /// Linha humana única, usada no log de auditoria. Formato estável de propósito:
    /// `grep -h "TEMPOS" logs/*.txt` vira uma série temporal de graça.
    pub fn linha(&self) -> String {
        format!(
            "embed: {} ms · retrieve+montagem: {} ms · llm: {} ms · total: {} ms",
            self.embed_ms, self.retrieve_ms, self.llm_ms, self.total_ms
        )
    }
}

/// Which corpus a question targets. Sent by the UI as an integer `type` (see `dto::Question`).
/// The default (and any missing/unknown code) is `ServicosFaqs`, preserving the original behavior.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum QueryType {
    /// Serviços + FAQs — the default RAG path.
    ServicosFaqs,
    /// UMA coleção consultada sozinha: consultas, acórdãos ou legislação. O caminho é o
    /// mesmo (payload leve → corpo lido da árvore → bloco), e o que muda é a coleção, a banda, o
    /// rótulo do bloco e o prompt de sistema — tudo dado, nenhum código a duplicar.
    ///
    /// A variante nasceu `Jurisprudencia(Kind)`, quando as duas ideias — "coleção sozinha" e
    /// "coleção de jurisprudência" — coincidiam. A legislação as separou: ela é consultada sozinha
    /// e NÃO é jurisprudência (nada de resumo, nada de expansão por grafo). Uma variante própria
    /// duplicaria este braço inteiro para mudar duas constantes, então o que muda é o nome.
    ColecaoUnica(Kind),
    /// Todas as fontes da entidade numa resposta só (ver [`geral`]).
    Geral,
}

impl QueryType {
    /// O código de fio → `QueryType`. `None` ou valor inesperado cai em `ServicosFaqs`, então um
    /// `type` malformado degrada em vez de derrubar a requisição.
    ///
    /// Os códigos são **contrato com o frontend** e não podem ser reordenados: `2` são as consultas
    /// (os "pareceres" até 12/2026) desde a primeira versão da tab do auditor, `3` são os acórdãos, `4`
    /// é a legislação e `5` é a Geral.
    pub fn from_code(code: Option<u8>) -> Self {
        match code {
            Some(2) => QueryType::ColecaoUnica(Kind::Consultas),
            Some(3) => QueryType::ColecaoUnica(Kind::Acordaos),
            Some(4) => QueryType::ColecaoUnica(Kind::Legislacao),
            Some(5) => QueryType::Geral,
            _ => QueryType::ServicosFaqs,
        }
    }

    /// Rótulo curto para o cabeçalho do log de auditoria. Contrato de grep
    /// (`grep "tipo: consultas" logs/*.txt`). É o nome da coleção: os logs de antes do rename
    /// (12/2026) dizem `tipo: pareceres`, e quem os analisa procura pelos dois.
    pub fn label(self) -> &'static str {
        match self {
            QueryType::ServicosFaqs => "servicos+faqs",
            QueryType::ColecaoUnica(k) => k.as_str(),
            QueryType::Geral => "geral",
        }
    }
}

/// Piso e banda de UMA coleção consultada sozinha (D-LEG-10). Exaustivo de propósito: coleção nova
/// não herda banda por omissão — o `match` obriga a decidir.
///
/// Serviços e FAQs não chegam por este caminho (são consultados juntos, no outro braço), mas têm
/// bandas próprias e é a delas que respondem aqui: é a resposta honesta, e não um `unreachable!`
/// que viraria pânico se o caminho mudasse.
pub(crate) fn bandas(kind: Kind) -> (usize, f32) {
    match kind {
        Kind::Servicos => (SVC_FLOOR, SVC_BAND),
        Kind::Faqs => (FAQ_FLOOR, FAQ_BAND),
        Kind::Legislacao => (LEG_FLOOR, LEG_BAND),
        Kind::Consultas | Kind::Acordaos => (JUR_FLOOR, JUR_BAND),
    }
}

/// Retrieve + narrow one collection, delegating to the engine. The collection may be absent (an
/// entity not in the registry) — then we contribute nothing, preserving the chat's tolerant
/// semantics: never fail the question over a missing collection. The (CPU-bound) scan runs on a
/// blocking worker thread. Note the engine's score array is logged by `search_embedded` itself,
/// keyed by collection name rather than by `label`.
///
/// Devolve os `Hit` inteiros (payload **e** score): o score alimenta a seção `ADERÊNCIA` do
/// registro de auditoria (ver [`montar_aderencia`]). Antes era descartado aqui.
pub(crate) async fn retrieve(
    engine: Arc<Engine>,
    collection: String,
    label: &'static str,
    embedding: Vec<f32>,
    n_results: usize,
    floor: usize,
    band: f32,
) -> Result<Vec<Hit>> {
    run_blocking(move || {
        match engine.search_embedded(&collection, &embedding, n_results, floor, band) {
            Ok(hits) => Ok(hits),
            Err(auli_retrieval::Error::ColecaoAusente(_)) => {
                warn!("coleção '{label}' ausente para esta entidade — ignorando");
                Ok(vec![])
            }
            Err(e) => Err(e.to_string().into()),
        }
    })
    .await
}

/// Render retrieved docs into the RAG context block, one entry per doc (1-based index).
pub(crate) fn render(docs: &[String], fmt: impl Fn(usize, &str) -> String) -> String {
    docs.iter()
        .enumerate()
        .map(|(i, doc)| fmt(i + 1, doc))
        .collect()
}

// Montagem do contexto RAG — funções PURAS (sem I/O, sem Engine), extraídas do
// `exec_all_question` no G2 para que a paridade do formato tenha trava automatizada. Recebem
// documentos JÁ PRONTOS para renderizar: para a jurisprudência, os blocos já montados por
// `bloco_documento` (que é quem lê a árvore `docs/`). Ver o item 8 do G2 na TAREFA-MCP.
//
// A partir da ferramenta MCP `consultar_servicos_faqs`, `montar_rag_servicos_faqs` e `retrieve`
// são também a implementação da face MCP — é o que garante saída byte a byte igual à do chat.

/// **O invólucro único** de todo documento do contexto (D-MARC-1).
///
/// Antes havia quatro — `## servico`, `// Resultado:`, `## PARECER` e `## PARECER RELACIONADO` —,
/// um por coleção, com sintaxes que nem sequer combinavam entre si (uma delas era um comentário de
/// JavaScript). O que distingue as coleções é a **natureza da fonte**, que a LLM precisa saber para
/// citar direito; isso é DADO, não template. Então o template virou um só e a natureza virou o
/// rótulo:
///
/// ```text
/// ## documento 3: Parecer
/// ```
///
/// O template INTERNO do bloco (`## pergunta` / `## resposta` / `Link:`) não muda um byte — ele já
/// era unificado, e continua vindo pronto de quem chama.
pub(crate) fn envolver(rotulo: &str, i: usize, conteudo: &str) -> String {
    format!("\n## documento {i}: {rotulo}\n{conteudo}\n")
}

/// O marcador que divide um prompt de sistema em "antes do contexto" e "depois do contexto".
pub(crate) const MARCADOR_CONTEXTO: &str = "{{CONTEXTO}}";

/// **Monta o prompt de sistema**: prompt da entidade + contexto RAG + o delimitador `'''`.
///
/// Sem o [`MARCADOR_CONTEXTO`], é exatamente o `format!("{base}{rag}'''")` de sempre — byte a byte,
/// e é o caso de todos os prompts escritos antes da D-SF-8. Com ele, o prompt se divide na PRIMEIRA
/// ocorrência: a parte de antes abre, o contexto e o `'''` vêm no meio, e a parte de depois fecha.
///
/// Existe porque, com o contexto inteiro entre as regras e a pergunta, a regra central fica longe
/// do ponto em que o modelo redige. O que vai depois do marcador é tipicamente um lembrete curto da
/// regra que mais importa — a decisão de O QUE repetir é do prompt, não do código.
pub(crate) fn compor_system_prompt(base: &str, rag: &str) -> String {
    match base.split_once(MARCADOR_CONTEXTO) {
        Some((antes, depois)) => format!("{antes}{rag}'''{depois}"),
        None => format!("{base}{rag}'''"),
    }
}

/// O prompt com a data de hoje no lugar do [`geral::MARCADOR_HOJE`]. Prompt sem a marca não muda.
fn com_a_data(base: &str) -> String {
    let hoje = chrono::Local::now().format("%d/%m/%Y").to_string();
    base.replace(geral::MARCADOR_HOJE, &hoje)
}

/// Contexto do tipo `ServicosFaqs`: serviços numerados + FAQs numeradas, nesta ordem.
///
/// A numeração segue **por coleção** (serviços 1..n, depois FAQs 1..m), e não corrida (D-MARC-3):
/// a seção ADERÊNCIA do log rotula por coleção+índice, e a correspondência 1:1 com o bloco tem que
/// se manter. Unifica-se o template, não a contagem.
pub(crate) fn montar_rag_servicos_faqs(svc_docs: &[String], faq_docs: &[String]) -> String {
    let rag_service = render(svc_docs, |i, doc| envolver(Kind::Servicos.rotulo(), i, doc));
    let rag_faq = render(faq_docs, |i, doc| envolver(Kind::Faqs.rotulo(), i, doc));
    format!("{}\n{}", rag_service, rag_faq)
}

/// As FAQs que vão ao contexto de serviços+faqs, das [`geral::FAQS_BUSCA`] mais próximas (D-SF-11). O
/// Portal mantém no ar as FAQs de programa que já terminou, com "(encerrado)" na trilha.
///
/// - Pergunta que **não cita** o programa: só as `n_results` primeiras das que valem. Com as do
///   encerrado, "qual o número máximo de parcelas para uma dívida de ICMS?" tinha 120 como resposta, que
///   era a regra do REFAZ.
/// - Pergunta que **cita**: as `n_results` primeiras, como vierem, e o que faltar para
///   [`FAQS_QUE_VALEM`] das outras. Quem já aderiu precisa das regras dele, e quem perdeu o prazo, das
///   que valem hoje. O prompt diz ao modelo o que é "(encerrado)".
///
/// Coleção sem a marca sai como saía: as `n_results` primeiras.
pub(crate) fn escolher_faqs(hits: Vec<Hit>, pergunta: &str) -> Vec<Hit> {
    let pergunta = pergunta.to_lowercase();
    let citado = hits
        .iter()
        .filter_map(|h| geral::programa_encerrado(&h.payload))
        .filter_map(|nome| nome.split_whitespace().next().map(str::to_lowercase))
        .any(|sigla| {
            pergunta
                .split(|c: char| !c.is_alphanumeric())
                .any(|palavra| palavra == sigla)
        });
    let mut valem = 0;
    hits.into_iter()
        .enumerate()
        .filter(|(i, h)| {
            let vale = geral::programa_encerrado(&h.payload).is_none();
            valem += usize::from(vale);
            if citado {
                *i < FAQS.n_results || (vale && valem <= FAQS_QUE_VALEM)
            } else {
                vale && valem <= FAQS.n_results
            }
        })
        .map(|(_, h)| h)
        .collect()
}

/// O aviso que abre a resposta quando há FAQ de programa encerrado no contexto, o que só acontece se a
/// pergunta o cita ([`escolher_faqs`]). Quem escreve é o servidor, e não o modelo: "Ainda posso aderir ao
/// REFAZ Reconstrução?" tinha "Sim" como resposta, e mandar no prompt funcionou só em parte das vezes.
fn aviso_encerrados(faqs: &[Hit]) -> Option<String> {
    let programas: BTreeSet<String> = faqs
        .iter()
        .filter_map(|h| geral::programa_encerrado(&h.payload))
        .collect();
    if programas.is_empty() {
        return None;
    }
    let nomes = programas.into_iter().collect::<Vec<_>>().join(", ");
    Some(format!(
        "**Programa encerrado, sem novas adesões:** {nomes}. As regras valem só para quem já aderiu."
    ))
}

/// Os rótulos dos documentos de serviços+faqs, na grafia em que o prompt manda citá-los e em que a
/// triagem os devolve: `"Serviço 1".."Serviço n"`, depois `"FAQ 1".."FAQ m"` — numeração por
/// coleção, como a do bloco (D-MARC-3).
pub(crate) fn rotulos_servicos_faqs(n_svc: usize, n_faq: usize) -> Vec<String> {
    let svc = (1..=n_svc).map(|i| format!("{} {i}", Kind::Servicos.rotulo()));
    let faq = (1..=n_faq).map(|i| format!("{} {i}", Kind::Faqs.rotulo()));
    svc.chain(faq).collect()
}

/// [`montar_rag_servicos_faqs`] sem os documentos de `fora` (rótulos de [`rotulos_servicos_faqs`]),
/// **mantendo a numeração original**: o que sobra continua sendo o "Serviço 4" que a triagem
/// avaliou, e a ADERÊNCIA do log continua batendo com ele. Com `fora` vazio, sai byte a byte igual
/// ao [`montar_rag_servicos_faqs`] — há teste para isso.
pub(crate) fn montar_rag_servicos_faqs_sem(
    svc_docs: &[String],
    faq_docs: &[String],
    fora: &std::collections::BTreeSet<String>,
) -> String {
    let manter = |rotulo: &str, docs: &[String]| -> String {
        docs.iter()
            .enumerate()
            .map(|(i, d)| (i + 1, d))
            .filter(|(i, _)| !fora.contains(&format!("{rotulo} {i}")))
            .map(|(i, d)| envolver(rotulo, i, d))
            .collect()
    };
    format!(
        "{}\n{}",
        manter(Kind::Servicos.rotulo(), svc_docs),
        manter(Kind::Faqs.rotulo(), faq_docs)
    )
}

/// A resposta quando a triagem descarta TODOS os documentos (D-SF-9). Fixa, sem segunda chamada.
pub(crate) const SEM_DOCUMENTO_APLICAVEL: &str = "Nenhum dos serviços e perguntas frequentes \
recuperados do Portal trata da situação perguntada, então não há orientação a dar com base neles. \
Reformule a pergunta com mais detalhes da situação do contribuinte, ou consulte o Portal \
diretamente.";

/// Contexto do tipo `ColecaoUnica`: um bloco numerado por documento recuperado, e — quando a
/// expansão por grafo devolve algo — as consultas que citam os mesmos dispositivos, rotuladas como
/// relacionadas. Com `relacionados` vazio (default/sem grafo, SEMPRE no TARF — D-A4 — e SEMPRE na
/// legislação, que não tem grafo de dispositivos), só a primeira seção sai.
///
/// `pub(crate)` pela mesma razão do `montar_rag_servicos_faqs`: a ferramenta MCP
/// `buscar_legislacao` monta o bloco por aqui, e é isso que mantém a paridade byte a byte com o
/// tipo 4 do chat sem ninguém precisar lembrar.
///
/// Recebe o **rótulo** do documento, e não o `Kind`: ele depende da entidade ("Acórdão TAT" em SC,
/// "Parecer" nas consultas do RS — [`EntityConfig::rotulo`](crate::entities::EntityConfig::rotulo),
/// D-TAT-4, D-CON-5). Idem o `rotulo_relacionado`, o do documento que veio por **expansão de
/// grafo**, não por busca vetorial: é o mesmo documento num PAPEL — chegou por co-citação de
/// dispositivos —, e a LLM precisa saber disso para citá-lo com o peso certo ("Parecer
/// relacionado" no RS). Sem relacionados, ele não é usado.
pub(crate) fn montar_rag_colecao_unica(
    rotulo: &str,
    rotulo_relacionado: &str,
    blocos: &[String],
    relacionados: &[String],
) -> String {
    let principal = render(blocos, |i, bloco| envolver(rotulo, i, bloco));
    if relacionados.is_empty() {
        return principal;
    }
    let rel = render(relacionados, |i, bloco| {
        envolver(rotulo_relacionado, i, bloco)
    });
    format!("{principal}{rel}")
}

// ---- Seção ADERÊNCIA do registro de auditoria ----
//
// O quão perto da pergunta ficou CADA documento escolhido. Vive só no log: o bloco RAG que vai ao
// prompt do LLM não muda um byte (é o mesmo `rag` nos dois lugares, e as travas de paridade acima
// existem exatamente para isso). Serve a duas perguntas do auditor: "por que este documento
// entrou?" e "onde cortar a banda?" — daí as duas unidades na mesma linha.

/// O rótulo, na ADERÊNCIA do log, da consulta que veio pela expansão por grafo: o genérico, como o
/// das recuperadas por vetor (`consulta`), e não o da entidade ("Parecer relacionado" no RS).
const ROTULO_ADERENCIA_RELACIONADA: &str = "consulta relacionada";

/// Uma linha da seção: o rótulo do documento (mesmo índice 1-based do bloco RAG) e sua distância
/// cosseno. `None` = o documento não veio de busca vetorial (hoje só a expansão por grafo das
/// consultas relacionadas, que é por co-citação de dispositivos).
pub(crate) type Aderencia = (String, Option<f32>);

/// Rotula os scores de UMA coleção com o índice que o documento tem no bloco RAG.
pub(crate) fn aderencia(
    rotulo: &str,
    scores: impl IntoIterator<Item = Option<f32>>,
) -> Vec<Aderencia> {
    scores
        .into_iter()
        .enumerate()
        .map(|(i, s)| (format!("{rotulo} {}", i + 1), s))
        .collect()
}

/// Dados → texto da seção. `aderência = 1 − distância` (maior = mais perto), e a distância crua
/// segue ao lado porque é a unidade de `SVC_BAND`/`FAQ_BAND`/`PAR_BAND`: a calibragem se lê
/// direto daqui, sem conversão de cabeça.
pub(crate) fn montar_aderencia(itens: &[Aderencia]) -> String {
    itens
        .iter()
        .map(|(rotulo, score)| match score {
            Some(d) => format!("{rotulo} · aderência {:.3} · distância {d:.3}\n", 1.0 - d),
            None => format!("{rotulo} · por co-citação de dispositivos (sem busca vetorial)\n"),
        })
        .collect()
}

/// Remonta o bloco de UM documento a partir do payload do pack v2: lê o conteúdo da árvore `docs/`
/// e delega ao contrato para montar o bloco.
///
/// **Vale para as quatro coleções.** Antes da B4 só a jurisprudência passava por aqui — serviços e
/// FAQs traziam o bloco inteiro pré-renderizado dentro do pack, o que duplicava o texto integral de
/// cada documento (uma cópia na árvore, outra no vetor).
///
/// Degradação graciosa (D-B3): conteúdo ilegível vira [`conteudo_indisponivel`], que difere por
/// coleção — a jurisprudência serve o `resumo`, que é síntese legítima; serviços e FAQs, que não têm
/// resumo, servem um aviso. O `Link:` do bloco fica nos dois casos. Payload que não desserializa
/// (não deveria passar pelo boot, que valida a `STRATEGY_VERSION`) cai no caminho seguro de servir o
/// cru. Nunca derruba a query — o passo de rede do LLM domina, e a leitura síncrona dos k arquivos é
/// irrelevante na latência.
///
/// Lê via a função livre do motor (`auli_retrieval::ler_corpo`), e não pelo método do `Engine`, de
/// propósito: assim esta função continua testável com um diretório temporário, sem construir um
/// `Engine` (que carregaria o BGE-M3). O `Engine` só fornece a raiz — `docs_root()`.
pub(crate) fn bloco_documento(payload_json: &str, docs_root: &Path, entity_id: &str) -> String {
    let payload: DocumentoPack = match serde_json::from_str(payload_json) {
        Ok(p) => p,
        Err(e) => {
            error!("payload não desserializa ({e}) — pack incompatível passou pelo boot?");
            return payload_json.to_string();
        }
    };
    match auli_retrieval::ler_corpo(docs_root, entity_id, &payload.doc_path) {
        Ok(corpo) => bloco(&payload, &corpo),
        Err(e) => {
            error!(doc_path = %payload.doc_path, kind = %payload.kind,
                "conteúdo indisponível ({e}) — degradando");
            bloco(&payload, &conteudo_indisponivel(&payload))
        }
    }
}

/// Os blocos de contexto de uma lista de hits, na ordem. Ponto único das duas faces: o chat e a
/// ferramenta MCP `consultar_servicos_faqs` passam por aqui, e é isso que mantém a paridade byte a
/// byte entre elas sem ninguém precisar lembrar.
pub(crate) fn blocos(hits: &[Hit], docs_root: &Path, entity_id: &str) -> Vec<String> {
    hits.iter()
        .map(|h| bloco_documento(&h.payload, docs_root, entity_id))
        .collect()
}

/// Os blocos do tipo `ColecaoUnica`: os de sempre, com os acórdãos no teto de [`ACORDAO_MAX_LETRAS`].
/// As outras coleções passam sem mudar um byte.
fn blocos_colecao_unica(
    kind: Kind,
    hits: &[Hit],
    docs_root: &Path,
    entity_id: &str,
) -> Vec<String> {
    let docs = blocos(hits, docs_root, entity_id);
    if kind != Kind::Acordaos {
        return docs;
    }
    docs.iter()
        .map(|d| recortar(d, ACORDAO_MAX_LETRAS))
        .collect()
}

/// Corta um texto longo no MEIO, sem partir palavra: ficam os dois primeiros terços do teto e o
/// último terço. O começo traz o cabeçalho e a ementa; o fim, a decisão de muitos acórdãos e o link.
pub(crate) fn recortar(texto: &str, teto: usize) -> String {
    let n = texto.chars().count();
    if n <= teto {
        return texto.to_string();
    }
    let ini = teto * 2 / 3;
    let comeco: String = texto.chars().take(ini).collect();
    let fim: String = texto.chars().skip(n - (teto - ini)).collect();
    let comeco = comeco
        .rsplit_once(char::is_whitespace)
        .map_or(comeco.as_str(), |(a, _)| a);
    let fim = fim
        .split_once(char::is_whitespace)
        .map_or(fim.as_str(), |(_, b)| b);
    format!("{comeco}\n\n[… trecho omitido, íntegra no link …]\n\n{fim}")
}

/// Um documento recuperado, como a **lista de fontes** da resposta o mostra (D-SF-10).
///
/// Existe para que o analista veja SEMPRE o que a busca trouxe, independentemente do que o texto do
/// LLM decidiu citar: o núcleo do Auli é achar a informação, e o texto gerado é complemento. O
/// `rotulo` é exatamente o da citação (`"Serviço 2"`, `"FAQ 4"` — D-SF-7), para que uma bata com a
/// outra.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Fonte {
    pub rotulo: String,
    pub titulo: String,
    pub link: String,
    /// A decisão do acórdão, nas palavras do tribunal, e o número dos que têm ementa parecida: uma
    /// informação por linha. Só na consulta Geral, em que o acórdão não chega ao modelo (D-GER-3).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub detalhe: Option<String>,
    /// Veredito da triagem (`aplica` / `condicional` / `descarta` — D-SF-9). Ausente quando não
    /// houve triagem, quando ela falhou, ou quando o modelo omitiu este documento: nos três casos o
    /// documento foi à resposta sem filtro, e não há veredito a mostrar.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub triagem: Option<String>,
}

/// O que o chat devolve: o texto, a identidade do log e a lista de fontes.
#[derive(Debug, Default)]
pub struct RespostaChat {
    pub answer: String,
    pub log_id: Option<Uuid>,
    /// Só nos tipos serviços+FAQs (D-SF-10) e Geral (D-GER-10); vazia nos outros.
    pub fontes: Vec<Fonte>,
    /// A nota do usuário que responde à pergunta (D-USR-\*). Com ela, `answer` é a resposta MISTA.
    pub nota: Option<Nota>,
}

/// Quem pergunta, quando não é o usuário padrão: o acesso às notas e o código dele. Sem `Debug`, de
/// propósito — o código não pode aparecer em log nenhum.
pub struct Usuario {
    pub usuarios: Arc<Usuarios>,
    pub codigo: String,
}

/// A nota mais próxima da pergunta, com a distância. **Nunca derruba a consulta**: código
/// desconhecido, arquivo ilegível ou embedder fora viram `None`, e a resposta é a de sempre.
async fn nota_mais_proxima(
    usuario: Option<Usuario>,
    entidade: String,
    embedding: Vec<f32>,
) -> Result<Option<(Nota, f32)>> {
    let Some(Usuario { usuarios, codigo }) = usuario else {
        return Ok(None);
    };
    run_blocking(move || {
        Ok(usuarios
            .buscar(&entidade, &codigo, &embedding)
            .unwrap_or_else(|e| {
                warn!("busca em Minhas Notas ignorada: {e}");
                None
            }))
    })
    .await
}

/// A resposta do LLM. Sem `limite`, a falha sobe e vira a resposta, como sempre foi. Com ele (o teto de
/// espera e o aviso), **a falha não leva embora o que já está na mão**: a nota que a pessoa escreveu, ou
/// a lista de fontes da consulta Geral. LLM fora do ar ou pendurado vira o aviso, e a consulta segue.
async fn resposta_ou_aviso(
    limite: Option<(Duration, &str)>,
    chamada: impl Future<Output = Result<String>>,
) -> Result<String> {
    let Some((teto, aviso)) = limite else {
        return Ok(colchetes_comuns(&chamada.await?));
    };
    let falha = match tokio::time::timeout(teto, chamada).await {
        Ok(Ok(texto)) => return Ok(colchetes_comuns(&texto)),
        Ok(Err(e)) => e.to_string(),
        Err(_) => format!("excedeu o teto de {} s", teto.as_secs()),
    };
    warn!("resposta indisponível, segue o aviso: {falha}");
    Ok(aviso.to_string())
}

/// Troca `【FAQ 1】`, que é a citação de fábrica do gpt-oss, por `[FAQ 1]`, a única que a tela reconhece.
/// O modelo cerca assim também os links, e o `】` entraria no endereço.
fn colchetes_comuns(texto: &str) -> String {
    texto.replace('【', "[").replace('】', "]")
}

/// O contexto da resposta mista: a nota, num bloco com marcador PRÓPRIO, antes dos documentos
/// oficiais. Não é um `## documento` porque não é fonte oficial, e não pode entrar na numeração deles.
///
/// A nota vai como foi escrita, sem mascaramento (decisão do mantenedor, 19/12/2026).
fn contexto_com_nota(nota: &Nota, rag: &str) -> String {
    format!(
        "\n## nota do analista\n## pergunta\n{}\n\n## resposta\n{}\n{rag}",
        nota.pergunta, nota.resposta
    )
}

impl RespostaChat {
    /// Os atalhos que saem antes de qualquer gravação: só o texto, sem log e sem fontes.
    pub fn so_texto(answer: String) -> Self {
        RespostaChat {
            answer,
            ..Default::default()
        }
    }
}

/// Uma linha da lista de fontes.
///
/// Payload que não desserializa (não deveria passar pelo boot) ainda gera a linha, com título de
/// aviso e sem link: a lista tem que ter um item por documento, ou a numeração deixa de bater com a
/// citação.
pub(crate) fn fonte(rotulo: String, payload: &str) -> Fonte {
    match serde_json::from_str::<DocumentoPack>(payload) {
        Ok(p) => Fonte {
            rotulo,
            titulo: geral::titulo(&p),
            link: p.link,
            detalhe: None,
            triagem: None,
        },
        Err(_) => Fonte {
            rotulo,
            titulo: "[documento ilegível]".to_string(),
            link: String::new(),
            detalhe: None,
            triagem: None,
        },
    }
}

/// As fontes de serviços+FAQs, na ordem e com os rótulos do contexto ([`rotulos_servicos_faqs`]).
pub(crate) fn fontes_servicos_faqs(svc_payloads: &[&str], faq_payloads: &[&str]) -> Vec<Fonte> {
    let rotulos = rotulos_servicos_faqs(svc_payloads.len(), faq_payloads.len());
    rotulos
        .into_iter()
        .zip(svc_payloads.iter().chain(faq_payloads.iter()))
        .map(|(rotulo, payload)| fonte(rotulo, payload))
        .collect()
}

pub async fn exec_all_question(
    engine: Arc<Engine>,
    anonimizador: Arc<Anonimizador>,
    question: String,
    entity: Option<String>,
    query_type: QueryType,
    usuario: Option<Usuario>,
) -> Result<RespostaChat> {
    // Separa uma consulta da outra no terminal.
    println!();
    debug!("Executando consulta: {}", question);

    let t_total = Instant::now();
    let mut tempos = TemposConsulta::default();

    // Anonimiza a pergunta uma vez, fail-closed (em erro usa o placeholder fixo, nunca o texto cru).
    // O `mapping` fica em memória, no escopo da requisição, para restaurar a resposta do LLM —
    // NUNCA é persistido. O CPF, o CNPJ e a chave de nota não entram nele: a resposta traz a marca.
    let (pergunta_anon, mapping) = match anonimizador.anonimizar(&question) {
        Ok(a) => (a.texto, Some(a.mapping)),
        Err(e) => {
            warn!("anonimização falhou: {e}");
            (TEXTO_FALLBACK_ERRO.to_string(), None)
        }
    };

    // stdout: sem IP e com a pergunta anonimizada (stdout costuma ser capturado).
    info!(
        entity = entity.as_deref().unwrap_or("rs"),
        query_type = ?query_type,
        "Consulta: {}", pergunta_anon
    );

    // Resolve the target entity. Unknown entity -> return the error text as the answer.
    let cfg = match get_entity(entity.as_deref()) {
        Ok(cfg) => cfg,
        Err(e) => {
            warn!("{}", e);
            // Sem `log_id`: este atalho sai antes de qualquer gravação. O ícone do log não aparece
            // porque de fato não há registro — mesma regra dos outros retornos precoces.
            return Ok(RespostaChat::so_texto(e));
        }
    };
    info!("Entidade: {} ({})", cfg.id, cfg.name);

    // Embed the question once (off the async worker thread), reuse for both retrievals.
    let t = Instant::now();
    let embedding = {
        let e = engine.clone();
        let q = question.clone();
        run_blocking(move || e.embed(&q).map_err(|err| err.to_string().into())).await?
    };
    tempos.embed_ms = t.elapsed().as_millis() as u64;

    // Assemble the RAG context for the requested query type. The system-prompt/LLM/log tail below is
    // shared across types (the entity prompt is reused for every type).
    // NOTA: o early-return de consultas vazias está DENTRO do `match` e sai antes daqui — hoje sem
    // registro de auditoria, e continua assim (não instrumentado).
    let t = Instant::now();
    // `aderencia` acompanha `rag` em paralelo: mesmos documentos, mesma ordem — mas só o `rag` vai
    // ao prompt do LLM.
    let mut itens_aderencia: Vec<Aderencia> = Vec::new();
    // Os blocos de serviços e de FAQs em separado, guardados para a TRIAGEM (D-SF-9): ela precisa
    // remontar o contexto sem os descartados, mantendo a numeração original. `None` nos outros tipos.
    let mut blocos_sf: Option<(Vec<String>, Vec<String>)> = None;
    // A lista de fontes da resposta: serviços+faqs (D-SF-10) e Geral (D-GER-10) a preenchem.
    let mut fontes: Vec<Fonte> = Vec::new();
    // O aviso de programa encerrado (D-SF-11): só em serviços+faqs.
    let mut aviso: Option<String> = None;
    // A nota do usuário (D-USR-*): só serviços+faqs a procura.
    let mut nota: Option<Nota> = None;
    // As consultas e os acórdãos do contexto, para consertar os links que o modelo copia errado (ver
    // `links`). Vazia nas outras coleções, que não têm número que as identifique; os serviços vêm de `fontes`.
    let mut citaveis: Vec<Citavel> = Vec::new();
    let rag = match query_type {
        QueryType::ServicosFaqs => {
            let nota_fut = nota_mais_proxima(usuario, cfg.id.clone(), embedding.clone());
            // Retrieve this entity's servicos + faqs concurrently, both through the engine.
            let svc_fut = retrieve(
                engine.clone(),
                cfg.collection(SERVICES.kind),
                "svc",
                embedding.clone(),
                SERVICES.n_results,
                SVC_FLOOR,
                SVC_BAND,
            );
            let faq_fut = retrieve(
                engine.clone(),
                cfg.collection(FAQS.kind),
                "faq",
                embedding,
                geral::FAQS_BUSCA,
                FAQ_FLOOR,
                FAQ_BAND,
            );
            let (svc_hits, faq_hits, achada) = tokio::try_join!(svc_fut, faq_fut, nota_fut)?;
            let faq_hits = escolher_faqs(faq_hits, &question);
            aviso = aviso_encerrados(&faq_hits);
            info!(
                "Foram selecionados {} serviços e {} faqs",
                svc_hits.len(),
                faq_hits.len()
            );

            itens_aderencia.extend(aderencia("servico", svc_hits.iter().map(|h| Some(h.score))));
            itens_aderencia.extend(aderencia("faq", faq_hits.iter().map(|h| Some(h.score))));
            if let Some((n, distancia)) = achada {
                // A distância vai ao log mesmo quando a nota fica de fora: é a base da calibragem.
                itens_aderencia.extend(aderencia("nota", [Some(distancia)]));
                nota = (distancia <= NOTA_DISTANCIA_MAX).then_some(n);
            }
            // Pack v2: o payload é leve, então o bloco de CADA serviço e de CADA faq é montado
            // aqui, lendo a árvore. Antes eles vinham prontos de dentro do pack.
            let svc_docs = blocos(&svc_hits, engine.docs_root(), &cfg.id);
            let faq_docs = blocos(&faq_hits, engine.docs_root(), &cfg.id);
            let rag = montar_rag_servicos_faqs(&svc_docs, &faq_docs);
            blocos_sf = Some((svc_docs, faq_docs));
            fontes = fontes_servicos_faqs(
                &svc_hits
                    .iter()
                    .map(|h| h.payload.as_str())
                    .collect::<Vec<_>>(),
                &faq_hits
                    .iter()
                    .map(|h| h.payload.as_str())
                    .collect::<Vec<_>>(),
            );
            rag
        }
        QueryType::ColecaoUnica(kind) => {
            let colecao = corpus::from_kind(kind.as_str())
                .expect("todo Kind é um kind de corpus — ver o teste de cobertura");
            let (floor, band) = bandas(kind);
            let hits = retrieve(
                engine.clone(),
                cfg.collection(colecao.kind),
                "jur",
                embedding,
                colecao.n_results,
                floor,
                band,
            )
            .await?;

            // Coleção não vetorizada para esta entidade — avisa em vez de mandar o LLM responder com
            // contexto vazio (que é convite a alucinação).
            if hits.is_empty() {
                // Idem: sai antes do `log_question`, logo sem `log_id`.
                return Ok(RespostaChat::so_texto(format!(
                    "A consulta de {} ainda não está disponível para esta entidade.",
                    cfg.titulo(kind)
                )));
            }

            // Expansão por grafo: consultas que citam os MESMOS dispositivos das recuperadas — sinal
            // complementar ao do vetor (acha conexão jurídica que a similaridade textual erra).
            // **Exclusiva das consultas na v1** (D-A4): o `dispositivos-index.json` é derivado da
            // árvore de consultas, e o `bloco_por_numero` varre o pack de consultas — apontá-lo para
            // acórdãos devolveria, no melhor caso, nada; no pior, uma consulta no meio do contexto de
            // acórdãos, sem que a numeração do bloco denunciasse a troca.
            let relacionados = if kind == Kind::Consultas {
                let engine = engine.clone();
                let id = cfg.id.clone();
                let seeds: Vec<String> = hits
                    .iter()
                    .filter_map(|h| {
                        serde_json::from_str::<DocumentoPack>(&h.payload)
                            .ok()
                            .map(|p| p.titulo)
                    })
                    .collect();
                run_blocking(move || {
                    let nums = engine.consultas_relacionadas(
                        &id,
                        &seeds,
                        MAX_RELACIONADOS,
                        MIN_DISPOSITIVOS_COMUNS,
                    );
                    let blocos = nums
                        .into_iter()
                        .filter_map(|n| {
                            let bloco = engine.bloco_por_numero(&id, &n).ok().flatten()?;
                            Some((n, bloco))
                        })
                        .collect::<Vec<(String, String)>>();
                    Ok::<Vec<(String, String)>, crate::error::Error>(blocos)
                })
                .await?
            } else {
                Vec::new()
            };
            if matches!(kind, Kind::Consultas | Kind::Acordaos) {
                let dos_hits = hits
                    .iter()
                    .filter_map(|h| serde_json::from_str::<DocumentoPack>(&h.payload).ok())
                    .map(|p| (p.titulo, p.link));
                // O bloco sempre termina na linha `Link:` (ver `auli_contract::bloco`).
                let dos_relacionados = relacionados.iter().filter_map(|(numero, bloco)| {
                    let (_, link) = bloco.rsplit_once("\nLink: ")?;
                    Some((numero.clone(), link.to_string()))
                });
                citaveis = dos_hits
                    .chain(dos_relacionados)
                    .map(|(titulo, link)| Citavel { titulo, link })
                    .collect();
            }
            let relacionados: Vec<String> = relacionados.into_iter().map(|(_, b)| b).collect();

            // G3: cada doc recuperado é o payload LEVE (JSON, sem corpo). Remonta o bloco de sempre
            // lendo o corpo da árvore `docs/` da entidade (`<docs_root>/<id>/<doc_path>`). O
            // `doc_path` já traz a coleção, então o mesmo montador serve as duas.
            let docs = blocos_colecao_unica(kind, &hits, engine.docs_root(), &cfg.id);
            info!(
                "Foram selecionados {} {} (+{} relacionados por grafo)",
                docs.len(),
                kind.plural(),
                relacionados.len()
            );

            // O rótulo da ADERÊNCIA é o GENÉRICO do documento em minúsculas (`consulta`, `acórdão`),
            // e não o da entidade: o log é um só formato para os cinco estados (ver o teste que o
            // pina). Até o rename da coleção (12/2026) ele dizia `parecer`.
            itens_aderencia.extend(aderencia(
                &kind.rotulo().to_lowercase(),
                hits.iter().map(|h| Some(h.score)),
            ));
            // Os relacionados entram sem número: vieram por co-citação, não por vetor. Ficam na
            // lista mesmo assim para que a seção espelhe o bloco RAG documento a documento.
            itens_aderencia.extend(aderencia(
                ROTULO_ADERENCIA_RELACIONADA,
                relacionados.iter().map(|_| None),
            ));
            montar_rag_colecao_unica(
                &cfg.rotulo(kind),
                &cfg.rotulo_consulta_relacionada,
                &docs,
                &relacionados,
            )
        }
        QueryType::Geral => {
            // O interruptor da entidade (D-GER-9): sem prompt, não há o que redigir.
            if cfg.geral_prompt.is_none() {
                return Ok(RespostaChat::so_texto(
                    "A consulta Geral ainda não está disponível para esta entidade.".to_string(),
                ));
            }
            let achados = geral::buscar(&engine, cfg, &embedding).await?;
            let m = geral::montar(cfg, engine.docs_root(), achados);
            info!("Foram selecionadas {} fontes", m.fontes.len());
            itens_aderencia = m.aderencia;
            fontes = m.fontes;
            m.rag
        }
    };
    tempos.retrieve_ms = t.elapsed().as_millis() as u64;

    // Fronteira do LLM: com o flag ligado (default), envia a pergunta ANONIMIZADA e restaura a
    // resposta, menos o CPF, o CNPJ e a chave de nota, antes de devolvê-la ao usuário; com o flag desligado, envia a original (comportamento
    // anterior). Os documentos do RAG são conteúdo público e NÃO passam por anonimização. Vale para as
    // DUAS chamadas quando há triagem.
    let anonimizar = config().anonimizar_llm;
    let entrada_llm = if anonimizar {
        &pergunta_anon
    } else {
        &question
    };

    // `llm_ms` cobre as duas chamadas quando há triagem; o tempo só da triagem vai na seção dela.
    let t = Instant::now();

    // TRIAGEM (D-SF-9) — só serviços+faqs, só com `prompt_triagem` na entidade. Primeira chamada:
    // um veredito por documento. A segunda vê o contexto sem os descartados. Fail-open: triagem
    // que falha segue com o contexto integral, que é a resposta de uma chamada só.
    let mut rag_resposta = rag.clone();
    let mut resposta_fixa: Option<String> = None;
    let mut registro_triagem: Option<String> = None;
    if let (Some((svc, faq)), Some(prompt_triagem)) = (&blocos_sf, &cfg.triagem_prompt)
        && !(svc.is_empty() && faq.is_empty())
    {
        let rotulos = rotulos_servicos_faqs(svc.len(), faq.len());
        let t_tri = Instant::now();
        let (texto, resultado) =
            match llm::triagem(&compor_system_prompt(prompt_triagem, &rag), entrada_llm).await {
                Ok(txt) => {
                    let r = triagem::vereditos(&txt, &rotulos);
                    (txt, r)
                }
                Err(e) => (String::new(), Err(format!("a chamada falhou: {e}"))),
            };
        let ms = t_tri.elapsed().as_millis();
        registro_triagem = Some(match resultado {
            Ok(vereditos) => {
                // O veredito vai para a lista de fontes, pelo mesmo rótulo do contexto.
                for f in &mut fontes {
                    f.triagem = vereditos.get(&f.rotulo).map(|v| v.as_str().to_string());
                }
                let fora = triagem::descartados(&vereditos);
                info!(
                    "Triagem: {} de {} documentos descartados",
                    fora.len(),
                    rotulos.len()
                );
                if fora.len() == rotulos.len() {
                    // Nada trata da situação: a segunda chamada não teria o que ler. A resposta é
                    // fixa, e não um contexto vazio — que é convite a alucinação.
                    resposta_fixa = Some(SEM_DOCUMENTO_APLICAVEL.to_string());
                } else {
                    rag_resposta = montar_rag_servicos_faqs_sem(svc, faq, &fora);
                }
                let lista = fora.iter().cloned().collect::<Vec<_>>().join(", ");
                format!(
                    "tempo: {ms} ms · descartados: {} de {}{}\n{texto}",
                    fora.len(),
                    rotulos.len(),
                    if lista.is_empty() {
                        String::new()
                    } else {
                        format!(" ({lista})")
                    },
                )
            }
            Err(e) => {
                warn!("triagem ignorada, contexto integral: {e}");
                format!(
                    "tempo: {ms} ms · FALHOU ({e}) — a resposta usou o contexto integral\n{texto}"
                )
            }
        });
    }

    let resposta_llm = match resposta_fixa {
        Some(fixa) => fixa,
        None => {
            // System prompt = base prompt (per query type) + RAG context, closed with the original
            // delimiter. Com o marcador `{{CONTEXTO}}` no prompt, o que vem depois dele vai DEPOIS
            // do contexto (D-SF-8).
            let system_prompt = match (&nota, query_type) {
                // Com nota próxima, a resposta é a MISTA: outro prompt, e a nota no contexto.
                (Some(n), _) => {
                    compor_system_prompt(&PROMPT_MINHAS_NOTAS, &contexto_com_nota(n, &rag_resposta))
                }
                (None, QueryType::ServicosFaqs) => {
                    compor_system_prompt(&com_a_data(&cfg.system_prompt), &rag_resposta)
                }
                (None, QueryType::ColecaoUnica(kind)) => {
                    compor_system_prompt(cfg.prompt_de(kind), &rag_resposta)
                }
                (None, QueryType::Geral) => {
                    let base = cfg.geral_prompt.as_deref().unwrap_or_default();
                    compor_system_prompt(&com_a_data(base), &rag_resposta)
                }
            };
            trace!("System instructions with RAG: {}", system_prompt);
            let limite = match (&nota, query_type) {
                (Some(_), _) => Some((RESPOSTA_MISTA_MAX, SEM_RESPOSTA_MISTA)),
                (None, QueryType::Geral) => Some((geral::REDACAO_MAX, geral::SEM_REDACAO)),
                _ => None,
            };
            let texto = resposta_ou_aviso(limite, llm::chat(&system_prompt, entrada_llm)).await?;
            let corrigida = links::corrigir(&texto, &rag_resposta, &citaveis);
            let servicos: Vec<Citavel> = fontes
                .iter()
                .filter(|f| f.rotulo.starts_with(Kind::Servicos.rotulo()))
                .map(|f| Citavel {
                    titulo: f.titulo.clone(),
                    link: f.link.clone(),
                })
                .collect();
            let corrigida = links::corrigir_servicos(&corrigida, &servicos);
            if corrigida != texto {
                info!("resposta com link copiado errado pelo modelo: corrigido");
            }
            if query_type == QueryType::Geral {
                debug!("Resposta antes da revisão: {}", corrigida);
                geral::revisar(&corrigida, &fontes)
            } else {
                corrigida
            }
        }
    };
    tempos.llm_ms = t.elapsed().as_millis() as u64;

    // Restaura os placeholders (`[TELEFONE_1]` → valor original) antes de devolver — o usuário vê o
    // valor real, mas o LLM só viu o placeholder. O CPF, o CNPJ e a chave de nota não voltam (`[CPF omitido 1]`). Sem mapping (anonimização falhou) ou flag off: sem troca.
    let answer = match (anonimizar, &mapping) {
        (true, Some(m)) => anonimizador.restaurar(&resposta_llm, m),
        _ => resposta_llm,
    };
    let answer = match aviso {
        Some(aviso) => format!("{aviso}\n\n{answer}"),
        None => answer,
    };

    // Resposta em `debug!` (não `info!`): evita despejar a resposta crua no stdout por padrão.
    debug!("Resposta: {}", answer);

    tempos.total_ms = t_total.elapsed().as_millis() as u64;
    // Linha estruturada no tracing: campos separados para filtrar/agregar no journal.
    info!(
        entity = %cfg.id,
        tipo = query_type.label(),
        embed_ms = tempos.embed_ms,
        retrieve_ms = tempos.retrieve_ms,
        llm_ms = tempos.llm_ms,
        total_ms = tempos.total_ms,
        "tempos da consulta"
    );

    // Gravação NÃO-FATAL (D-LOG-2). Até 09/08/2026 esta linha terminava em `?`: o erro subia, e o
    // handler converte qualquer `Err` em texto de resposta — com o disco cheio, o usuário recebia
    // "Permission denied (os error 13)" no lugar da resposta, depois de o LLM já ter rodado e sido
    // pago. Perder o registro é ruim; perder a resposta que já custou é pior. Agora o erro vai ao
    // tracing e a consulta segue sem `log_id` — que é exatamente o sinal de "não há log para abrir"
    // que o frontend usa para não desenhar o ícone.
    // Com nota, o registro guarda também o bloco dela: é parte do contexto que produziu a resposta.
    let rag_do_log = match &nota {
        Some(n) => contexto_com_nota(n, &rag),
        None => rag,
    };
    let log_id = log_question(&RegistroConsulta {
        entidade: &cfg.id,
        tipo: query_type.label(),
        original: &question,
        sanitizada: &pergunta_anon,
        answer: Some(&answer),
        aderencia: &montar_aderencia(&itens_aderencia),
        triagem: registro_triagem.as_deref(),
        rag: &rag_do_log,
        tempos,
    })
    .inspect_err(|e| warn!("falha ao gravar o log da consulta: {e}"))
    .ok();

    Ok(RespostaChat {
        answer,
        log_id,
        fontes,
        nota,
    })
}

/// Uma consulta a registrar no log de auditoria — tudo que entra no arquivo, menos o carimbo de
/// hora (que é do gravador). Existe por **segurança de chamada**: cinco dos campos são `&str` e
/// trocar dois de lugar compila em silêncio, gravando a pergunta no lugar do contexto. Com o
/// struct, cada campo é nomeado no ponto de chamada e a transposição vira erro de compilação.
///
/// Ambas as faces montam este mesmo valor: o chat com `answer: Some(…)`, o MCP com `None` (não
/// chama LLM). Ver a doutrina de conteúdo em [`format_log_record`].
pub(crate) struct RegistroConsulta<'a> {
    pub entidade: &'a str,
    /// Rótulo do tipo no cabeçalho: `servicos+faqs`/`consultas` no chat, `mcp:<ferramenta>` no MCP.
    pub tipo: &'a str,
    /// Texto CRU do usuário — contém PII por decisão (ver [`format_log_record`]).
    pub original: &'a str,
    pub sanitizada: &'a str,
    /// `None` = nenhum LLM foi chamado (caminho MCP): a seção `RESPOSTA` é omitida.
    pub answer: Option<&'a str>,
    /// Seção de proximidade já montada por [`montar_aderencia`]; vazia = sem busca vetorial.
    pub aderencia: &'a str,
    /// Seção da TRIAGEM (D-SF-9): tempo, descartados e a saída crua do modelo. `None` = não houve
    /// triagem, e a seção é OMITIDA (o registro sai byte a byte como antes).
    pub triagem: Option<&'a str>,
    /// O contexto RAG recuperado — a MESMA string que foi ao prompt do LLM. Com triagem, é o que a
    /// TRIAGEM viu; a resposta viu este contexto menos os descartados que a seção TRIAGEM lista.
    pub rag: &'a str,
    pub tempos: TemposConsulta,
}

/// Monta o registro estruturado do log de auditoria: cabeçalho + seções rotuladas
/// (pergunta original, pergunta anonimizada, resposta e, por fim, o contexto RAG).
///
/// **O log em disco é DELIBERADAMENTE ÍNTEGRO: ele contém PII.** `PERGUNTA (ORIGINAL)` guarda o
/// texto cru do usuário, e `RESPOSTA` guarda a resposta já RESTAURADA (placeholders trocados de
/// volta pelos valores reais, menos os de CPF, CNPJ e chave de nota). É intencional: sem o par original/anonimizada lado a lado não há
/// como auditar o próprio anonimizador — o que ele pegou e, principalmente, o que deixou passar.
///
/// Isso **revisa** o §4 (Fase 2, "obrigatório") do plano do `auli-anon`, que mandava persistir só
/// o texto anonimizado. A contrapartida é que a proteção do log passa a ser de **acesso e
/// retenção**, não de conteúdo: `log_question` grava com 0700/0600, `logs/` está fora do git, e a
/// retenção é operada (`docs/auli_operations.md` §7). O que o `auli-anon` garante segue intacto e é
/// outra coisa: o LLM externo só vê placeholders (Fase 3) e o stdout em nível `info` só mostra a
/// pergunta anonimizada. **Quem tem leitura deste diretório tem leitura de PII** — tratar como tal
/// ao copiar, versionar ou compartilhar.
/// Pura (sem I/O) para ser testável.
///
/// O `stamp` fica de fora do [`RegistroConsulta`] porque é o único campo que a função pura NÃO
/// pode produzir: quem carimba a hora é o `log_question`, que também a usa no nome do arquivo.
fn format_log_record(stamp: &str, reg: &RegistroConsulta) -> String {
    let RegistroConsulta {
        entidade,
        tipo,
        original,
        sanitizada,
        answer,
        aderencia,
        triagem,
        rag,
        tempos,
    } = reg;
    let tempos = tempos.linha();
    // A IDENTIDADE DO ESPAÇO VETORIAL em que estas distâncias foram medidas. Sem ela, uma mudança
    // de fórmula (bump de `STRATEGY_VERSION`) exigia LEMBRAR de arquivar o log — e esquecer não dá
    // erro, dá análise silenciosamente errada, misturando distâncias de dois espaços. É a mesma
    // classe de defeito que o `docs_hashes` fecha no boot. Com o carimbo, separar eras é `grep`.
    //
    // O trio vem do `manifest::identity()`, a MESMA fonte que o manifesto usa para decidir se pack
    // e servidor combinam — três formulações de uma identidade só aparecem quando duas divergem.
    let id = auli_core::manifest::identity();
    let regua = "=".repeat(64);
    let secao = |titulo: &str| -> String {
        let base = format!("----- {titulo} ");
        let faltam = 64usize.saturating_sub(base.chars().count());
        format!("{base}{}", "-".repeat(faltam))
    };
    // `answer: None` = caminho MCP, que não chama LLM (D-MCP-5): quem redige a resposta é o
    // assistente do usuário, e ela nunca passa por este processo. A seção é OMITIDA em vez de
    // gravada vazia — vazio seria ambíguo com "o LLM devolveu string vazia". Com `Some`, o
    // registro é byte a byte o de sempre (ver `log_record_has_header_and_sections_in_order`).
    let resposta = match answer {
        Some(a) => format!("{}\n{a}\n\n", secao("RESPOSTA")),
        None => String::new(),
    };
    // Mesma disciplina do `answer`: seção vazia é OMITIDA, não gravada em branco. Vazio aqui
    // significa "esta chamada não fez busca vetorial" (só o `obter_consulta`, que vai pelo número),
    // e uma seção em branco seria lida como "buscou e não achou nada".
    let aderencia = match aderencia.is_empty() {
        false => format!(
            "{}\n{aderencia}\n",
            secao("ADERÊNCIA (proximidade da pergunta)")
        ),
        true => String::new(),
    };
    // Mesma disciplina: sem triagem, a seção não existe (nem vazia).
    let triagem = match triagem {
        Some(t) => format!("{}\n{t}\n\n", secao("TRIAGEM (primeira chamada)")),
        None => String::new(),
    };
    format!(
        "{regua}\n\
         CONSULTA · {stamp} · entidade: {entidade} · tipo: {tipo}\n\
         TEMPOS · {tempos}\n\
         EMBED · modelo: {} · dim: {} · strategy: {}\n\
         {regua}\n\n\
         {}\n{original}\n\n\
         {}\n{sanitizada}\n\n\
         {resposta}\
         {triagem}\
         {aderencia}\
         {}\n{rag}\n\
         {regua}",
        id.embed_model_id,
        id.embed_dim,
        id.strategy_version,
        secao("PERGUNTA (ORIGINAL)"),
        secao("PERGUNTA (ANONIMIZADA)"),
        secao("CONTEXTO RAG (documentos recuperados)"),
    )
}

/// Diretório de logs configurável; default `./logs` (relativo ao CWD). O `start_server.sh` aponta
/// para a raiz do repo (`$ROOT/logs`) para não depender de onde o binário é lançado.
///
/// Compartilhado com o handler de `GET /v1/log/{uuid}`, que precisa procurar no MESMO lugar onde
/// se grava — duas cópias desta linha divergiriam no dia em que a variável mudasse de nome.
pub(crate) fn log_dir() -> String {
    std::env::var("AULI_LOG_DIR").unwrap_or_else(|_| "./logs".to_string())
}

/// Subpasta mensal (`AAAA-MM`) de um log, derivada do timestamp embutido no UUID v7 (D-LOG-6).
///
/// FUNÇÃO PURA e ÚNICA: a gravação cria a pasta por ela e a rota `GET /v1/log/{uuid}` procura por
/// ela — uma fonte só, então os dois lados não podem divergir. O mês é **UTC** de propósito:
/// determinístico em qualquer ambiente (o CI roda em UTC, a máquina em −03), exatamente testável,
/// e imune a mudança de fuso do servidor entre gravar e ler. O preço é um descompasso cosmético de
/// até 3h com o prefixo LOCAL do nome do arquivo na virada do mês — não afeta lookup nem retenção.
///
/// `None` para UUID sem timestamp (não-v7): a rota nunca emitiu um, então não há o que procurar
/// (D-LOG-8).
///
/// **O que não dá para fazer** é reconstruir o nome exato e abrir direto: o prefixo humano vem de
/// `chrono::Local::now()`, um relógio DIFERENTE do embutido no UUID (dois reads separados, podem
/// divergir de segundo) e em fuso local. Daí varrer o mês — pequeno e limitado — em vez de
/// perseguir um O(1) frágil.
pub(crate) fn mes_do_log(id: Uuid) -> Option<String> {
    let ts = id.get_timestamp()?;
    let (secs, nanos) = ts.to_unix();
    let instante = chrono::DateTime::from_timestamp(secs as i64, nanos)?;
    Some(instante.format("%Y-%m").to_string())
}

/// `pub(crate)` porque a face MCP grava pelo MESMO caminho — mesmo diretório, mesmas permissões
/// (0700/0600), mesmo formato. Duplicar o gravador criaria dois lugares para acertar a doutrina de
/// §7.0 do `auli_operations.md`; `answer: None` é a única diferença (o MCP não chama LLM).
///
/// **Devolve o UUID v7 do registro** (D-LOG-1), que é a identidade do arquivo e a *capability* da
/// rota `GET /v1/log/{uuid}`: quem o possui lê aquele log, e não há como enumerar os demais. É aqui
/// que ele nasce — e não no handler do chat — porque é aqui que se sabe se a gravação deu certo, e
/// porque assim as DUAS faces ganham nome único (ver a colisão descrita abaixo).
pub(crate) fn log_question(reg: &RegistroConsulta) -> std::io::Result<Uuid> {
    let log_dir = log_dir();
    fs::create_dir_all(&log_dir)?;
    // O conteúdo é DELIBERADAMENTE íntegro (ver `format_log_record`), então a proteção é de
    // ACESSO: diretório 0700, arquivos 0600. `create_dir_all` não reaplica modo num diretório que
    // já existe, daí o `set_permissions` explícito a cada gravação — barato e idempotente, e
    // conserta sozinho um `logs/` herdado com modo frouxo.
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(&log_dir, fs::Permissions::from_mode(0o700))?;
    }
    let agora = chrono::Local::now();
    // O prefixo de data continua na frente porque é para HUMANOS: `ls` do mês segue cronológico e
    // legível. O UUID v7 vai de sufixo e desempata o que o prefixo não distingue — dois registros
    // no mesmo segundo —, porque seus 48 bits mais significativos são o timestamp em ms.
    let id = Uuid::now_v7();
    // A SUBPASTA vem do timestamp do PRÓPRIO UUID (D-LOG-6), nunca de um segundo relógio: é a
    // mesma função pura que a rota usa para procurar, então gravação e leitura não podem divergir
    // — nem a cavalo da virada de mês. (O `agora` acima segue existindo só para o prefixo humano.)
    let mes = mes_do_log(id)
        .ok_or_else(|| std::io::Error::other("UUID v7 recém-gerado sem timestamp — impossível"))?;
    let mes_dir = format!("{log_dir}/{mes}");
    fs::create_dir_all(&mes_dir)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        // O mesmo 0700 da raiz, reaplicado a cada gravação pelo mesmo motivo de lá: `create_dir_all`
        // não reaplica modo em diretório que já existe.
        fs::set_permissions(&mes_dir, fs::Permissions::from_mode(0o700))?;
    }
    let path = format!("{mes_dir}/{}_{id}.txt", agora.format("%Y-%m-%d_%H-%M-%S"));
    let stamp = agora.format("%Y-%m-%d %H:%M:%S").to_string();
    let content = format_log_record(&stamp, reg);
    let mut opts = OpenOptions::new();
    // `create_new`, não `create().append()`. Antes o nome era só o timestamp em SEGUNDOS e o
    // arquivo abria em append — duas consultas no mesmo segundo (o rate limit tem burst 2, IPs
    // distintos não competem entre si, e o MCP faz várias chamadas por conversa) gravavam no MESMO
    // arquivo, podendo intercalar sob `O_APPEND`. Com a rota `GET /v1/log/{uuid}` isso deixaria de
    // ser bagunça e viraria vazamento: o glob de um UUID devolveria a pergunta de outra pessoa,
    // com a PII dela. Aqui a unicidade vira INVARIANTE VERIFICADA — se um dia colidir, o open
    // falha, o erro é registrado e a consulta segue sem `log_id` (nunca dois registros num arquivo).
    opts.create_new(true).write(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        opts.mode(0o600); // só vale na CRIAÇÃO — e com `create_new` toda abertura é criação
    }
    let mut file = opts.open(&path)?;
    debug!("Log da consulta gravado em {}", path);
    writeln!(file, "{}", content)?;
    Ok(id)
}

#[cfg(test)]
mod tests {
    use super::{
        FAQ_BAND, FAQ_FLOOR, Hit, JUR_BAND, JUR_FLOOR, LEG_BAND, LEG_FLOOR, MARCADOR_CONTEXTO,
        QueryType, RegistroConsulta, SEM_RESPOSTA_MISTA, SVC_BAND, SVC_FLOOR, TemposConsulta, Uuid,
        aderencia, aviso_encerrados, bandas, bloco_documento, blocos_colecao_unica, com_a_data,
        compor_system_prompt, contexto_com_nota, envolver, escolher_faqs, fontes_servicos_faqs,
        format_log_record, log_question, mes_do_log, montar_aderencia, montar_rag_colecao_unica,
        montar_rag_servicos_faqs, montar_rag_servicos_faqs_sem, recortar, resposta_ou_aviso,
        rotulos_servicos_faqs,
    };
    use auli_contract::{DocumentoPack, Kind, mddoc};
    use std::path::Path;
    use std::time::Duration;

    fn payload(doc_path: &str) -> String {
        payload_de(
            Kind::Consultas,
            "PARECER Nº 1",
            "Resumo do parecer.",
            doc_path,
        )
    }

    fn payload_de(kind: Kind, titulo: &str, resumo: &str, doc_path: &str) -> String {
        serde_json::to_string(&DocumentoPack {
            kind,
            trilha: String::new(),
            titulo: titulo.into(),
            ementa: "ICMS – crédito".into(),
            resumo: resumo.into(),
            link: "http://x/1".into(),
            doc_path: doc_path.into(),
        })
        .unwrap()
    }

    /// FAQs em ordem de distância: `true` é a de programa encerrado, com a marca do Portal na trilha.
    fn faqs(marcas: &[bool]) -> Vec<Hit> {
        marcas
            .iter()
            .enumerate()
            .map(|(i, encerrada)| {
                let mut p: DocumentoPack =
                    serde_json::from_str(&payload_de(Kind::Faqs, &i.to_string(), "", "x")).unwrap();
                p.trilha = if *encerrada {
                    "Inicial | ICMS | REFAZ RECONSTRUÇÃO (encerrado)".into()
                } else {
                    "Inicial | ICMS | Parcelamentos".into()
                };
                Hit {
                    payload: serde_json::to_string(&p).unwrap(),
                    score: 0.3,
                }
            })
            .collect()
    }

    fn escolhidas(marcas: &[bool], pergunta: &str) -> Vec<usize> {
        escolher_faqs(faqs(marcas), pergunta)
            .iter()
            .map(|h| {
                let p: DocumentoPack = serde_json::from_str(&h.payload).unwrap();
                p.titulo.parse().unwrap()
            })
            .collect()
    }

    /// Caso real (30/12/2026): "Qual o número máximo de parcelas para uma dívida de ICMS?" tinha 120 como
    /// resposta, a regra do REFAZ encerrado, que ocupava 5 das 10 vagas.
    #[test]
    fn pergunta_que_nao_cita_o_programa_so_recebe_as_faqs_que_valem() {
        let mut marcas = vec![true, false, true];
        marcas.extend([false; 12]);
        let q = "Qual o número máximo de parcelas do ICMS?";
        assert_eq!(escolhidas(&marcas, q), [1, 3, 4, 5, 6, 7, 8, 9, 10, 11]);
        assert_eq!(aviso_encerrados(&escolher_faqs(faqs(&marcas), q)), None);
        // Coleção sem a marca: as dez primeiras, como sempre.
        assert_eq!(
            escolhidas(&[false; 40], "Perdi o prazo do REFAZ."),
            (0..10).collect::<Vec<_>>()
        );
    }

    #[test]
    fn pergunta_que_cita_o_programa_recebe_as_dele_e_ao_menos_cinco_das_que_valem() {
        // Dez encerradas na frente: entram as cinco seguintes que valem, e nenhuma encerrada a mais.
        let mut marcas = vec![true; 11];
        marcas.extend([false; 8]);
        let q = "Perdi o prazo do Refaz. Ainda consigo parcelar?";
        let esperado: Vec<usize> = (0..10).chain(11..16).collect();
        assert_eq!(escolhidas(&marcas, q), esperado);
        // Já há cinco que valem entre as dez: fica nas dez.
        let marcas: Vec<bool> = (0..20).map(|i| i % 2 == 0).collect();
        assert_eq!(escolhidas(&marcas, q), (0..10).collect::<Vec<_>>());
        // O nome é palavra inteira: "refazer" não é o programa.
        assert_eq!(escolhidas(&marcas, "Preciso refazer a guia?").len(), 10);
        assert!(!escolhidas(&marcas, "Preciso refazer a guia?").contains(&0));
    }

    #[test]
    fn o_aviso_de_encerrado_nomeia_o_programa_uma_vez() {
        assert_eq!(
            aviso_encerrados(&faqs(&[true, true, false])).unwrap(),
            "**Programa encerrado, sem novas adesões:** REFAZ RECONSTRUÇÃO. As regras valem só para \
             quem já aderiu."
        );
    }

    #[test]
    fn a_data_de_hoje_entra_no_lugar_da_marca_e_prompt_sem_marca_nao_muda() {
        let hoje = chrono::Local::now().format("%d/%m/%Y").to_string();
        assert_eq!(com_a_data("Hoje é {{HOJE}}."), format!("Hoje é {hoje}."));
        assert_eq!(com_a_data("### Regras\n"), "### Regras\n");
    }

    #[test]
    fn compor_system_prompt_sem_marcador_e_o_formato_de_sempre() {
        // A trava da D-SF-8: os 26 prompts sem marcador não podem mudar um byte.
        let base = "\n'''\n### Regras\n";
        let rag = "\n## documento 1: Serviço\nX\n";
        assert_eq!(compor_system_prompt(base, rag), format!("{base}{rag}'''"),);
    }

    /// D-USR-*: a nota entra com marcador próprio, antes dos documentos oficiais, e sem mexer neles —
    /// um `## documento` a mais trocaria a numeração que as citações e a lista de fontes usam.
    #[test]
    fn contexto_com_nota_nao_numera_a_nota_nem_altera_os_documentos() {
        let nota = crate::usuarios::Nota {
            id: "n1".into(),
            pergunta: "Posso reativar?".into(),
            resposta: "Sim, pelo portal.".into(),
            em: "2026-12-19".into(),
        };
        let rag = montar_rag_servicos_faqs(&["SVC".into()], &["FAQ".into()]);
        let ctx = contexto_com_nota(&nota, &rag);
        assert!(ctx.ends_with(&rag));
        assert_eq!(
            ctx.strip_suffix(rag.as_str()),
            Some(
                "\n## nota do analista\n## pergunta\nPosso reativar?\n\n## resposta\nSim, pelo portal.\n"
            )
        );
        // E o prompt da resposta mista fala destes marcadores, e deixa o contexto no lugar dele.
        let p = compor_system_prompt(&crate::entities::PROMPT_MINHAS_NOTAS, &ctx);
        assert!(p.contains("## nota do analista traz a nota"));
        assert!(!p.contains(MARCADOR_CONTEXTO));
        assert!(p.find("Posso reativar?") < p.find("Lembrete antes de responder"));
    }

    /// A nota é do usuário e já está na mão: o LLM fora do ar ou pendurado não pode escondê-la.
    #[tokio::test]
    async fn com_nota_a_falha_do_llm_vira_aviso_e_sem_nota_ela_sobe() {
        let teto = Some((Duration::from_millis(20), SEM_RESPOSTA_MISTA));
        let fora_do_ar = || async { Err("sem conexão".into()) };
        assert_eq!(
            resposta_ou_aviso(teto, fora_do_ar()).await.unwrap(),
            SEM_RESPOSTA_MISTA
        );
        assert_eq!(
            resposta_ou_aviso(teto, std::future::pending())
                .await
                .unwrap(),
            SEM_RESPOSTA_MISTA,
            "pendurado"
        );
        let mista = resposta_ou_aviso(teto, async { Ok("Confirma.".to_string()) }).await;
        assert_eq!(mista.unwrap(), "Confirma.");

        assert!(resposta_ou_aviso(None, fora_do_ar()).await.is_err());
    }

    /// Com e sem teto de tempo: toda resposta do chat sai com o colchete que a tela reconhece.
    #[tokio::test]
    async fn colchete_de_fabrica_do_modelo_vira_o_comum() {
        for limite in [None, Some((Duration::from_secs(5), SEM_RESPOSTA_MISTA))] {
            let modelo = async {
                Ok(
                    "Peça a baixa 【FAQ 1】 em 【https://x.gov.br/s?id=2】, não [CPF 1]."
                        .to_string(),
                )
            };
            assert_eq!(
                resposta_ou_aviso(limite, modelo).await.unwrap(),
                "Peça a baixa [FAQ 1] em [https://x.gov.br/s?id=2], não [CPF 1]."
            );
        }
    }

    #[test]
    fn compor_system_prompt_com_marcador_poe_o_resto_depois_do_contexto() {
        let base = format!("ANTES\n{MARCADOR_CONTEXTO}\nLEMBRETE");
        let rag = "\n## documento 1: Serviço\nX\n";
        let p = compor_system_prompt(&base, rag);
        assert_eq!(p, format!("ANTES\n{rag}'''\nLEMBRETE"));
        // O marcador em si nunca chega ao modelo.
        assert!(!p.contains(MARCADOR_CONTEXTO));
    }

    #[test]
    fn bloco_documento_le_corpo_da_arvore_e_monta_o_bloco() {
        // A raiz agora é `<docs_root>/<entity_id>/<doc_path>` (o motor resolve o `<id>`), então a
        // árvore do teste ganha o nível da entidade.
        let dir = std::env::temp_dir().join(format!("auli-rag-g3-ok-{}", std::process::id()));
        let pdir = dir.join("sc").join("docs/consultas");
        std::fs::create_dir_all(&pdir).unwrap();
        let header =
            mddoc::cabecalho_jurisprudencia("PARECER Nº 1", "ICMS – crédito", "http://x/1");
        std::fs::write(
            pdir.join("parecer-no-1.md"),
            mddoc::render_doc(&header, None, "É o corpo integral."),
        )
        .unwrap();

        let bloco = bloco_documento(&payload("docs/consultas/parecer-no-1.md"), &dir, "sc");
        // Bloco de sempre, com o corpo lido da árvore.
        assert_eq!(
            bloco,
            "## pergunta\nPARECER Nº 1\nICMS – crédito\n\n## resposta\nÉ o corpo integral.\nLink: http://x/1"
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn bloco_documento_degrada_para_o_resumo_quando_o_arquivo_falta() {
        let dir = std::env::temp_dir().join(format!("auli-rag-g3-miss-{}", std::process::id()));
        // Nada materializado: o doc_path aponta para arquivo inexistente.
        let bloco = bloco_documento(&payload("docs/consultas/parecer-no-1.md"), &dir, "sc");
        assert!(
            bloco.contains("[corpo indisponível — ver link]"),
            "bloco: {bloco}"
        );
        assert!(
            bloco.contains("Resumo do parecer."),
            "usa o resumo no lugar do corpo"
        );
        assert!(bloco.contains("Link: http://x/1"), "preserva o link");
        // Nunca propaga erro — a query segue.
    }

    /// O caminho NOVO da B4: serviços e FAQs também passam pelo `bloco_documento`, e degradam
    /// diferente da jurisprudência — eles não têm resumo para servir no lugar do corpo.
    #[test]
    fn bloco_documento_de_servico_degrada_sem_inventar_resumo() {
        let dir = std::env::temp_dir().join(format!("auli-rag-b4-svc-{}", std::process::id()));
        let p = payload_de(Kind::Servicos, "Emitir guia", "", "docs/servicos/sumiu.md");
        let bloco = bloco_documento(&p, &dir, "rs");
        assert!(
            bloco.contains("[conteúdo indisponível — ver o link oficial]"),
            "bloco: {bloco}"
        );
        assert!(
            !bloco.contains("[corpo indisponível"),
            "esse é o aviso da jurisprudência, que TEM resumo: {bloco}"
        );
        // O link sobrevive à degradação — é para onde o leitor vai.
        assert!(bloco.ends_with("Link: http://x/1"), "bloco: {bloco}");
    }

    /// A árvore de serviços é lida do MESMO jeito que a de consultas — o `doc_path` do payload é
    /// que manda. Sem este teste, um erro na montagem do caminho por coleção só apareceria em
    /// produção, como todo serviço degradado.
    #[test]
    fn bloco_documento_le_a_arvore_de_servicos() {
        let dir = std::env::temp_dir().join(format!("auli-rag-b4-svc-ok-{}", std::process::id()));
        let sdir = dir.join("rs").join("docs/servicos");
        std::fs::create_dir_all(&sdir).unwrap();
        let header = mddoc::DocHeader {
            titulo: "Emitir guia".into(),
            trilha: "Empresas | ICMS".into(),
            ementa: String::new(),
            link: "http://x/1".into(),
            orgao: Some("Receita Estadual".into()),
            resumo_info: None,
        };
        std::fs::write(
            sdir.join("emitir.md"),
            mddoc::render_doc(&header, None, "Passos para emitir."),
        )
        .unwrap();

        let p = payload_de(Kind::Servicos, "Emitir guia", "", "docs/servicos/emitir.md");
        // A trilha do bloco vem do PAYLOAD, não do `.md` — é o pack que manda no que o LLM lê.
        let mut pack: auli_contract::DocumentoPack = serde_json::from_str(&p).unwrap();
        pack.trilha = "Empresas | ICMS".into();
        pack.ementa = String::new();
        let bloco = bloco_documento(&serde_json::to_string(&pack).unwrap(), &dir, "rs");
        assert_eq!(
            bloco,
            "## pergunta\nEmpresas | ICMS\nEmitir guia\n\n## resposta\nPassos para emitir.\nLink: http://x/1"
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// Dez acórdãos longos têm que caber na janela do modelo, cada um com o começo, o fim e o link. As
    /// consultas seguem inteiras.
    #[test]
    fn acordaos_longos_sao_cortados_no_meio_e_consultas_nao() {
        let dir = std::env::temp_dir().join(format!("auli-rag-corte-{}", std::process::id()));
        let pdir = dir.join("rs").join("docs/x");
        std::fs::create_dir_all(&pdir).unwrap();
        let corpo = format!("COMEÇO {}DECISÃO POR MAIORIA", "ação ".repeat(20_000));
        let header = mddoc::cabecalho_jurisprudencia("Nº 1", "ICMS – crédito", "http://x/1");
        std::fs::write(pdir.join("a.md"), mddoc::render_doc(&header, None, &corpo)).unwrap();
        let dez = |kind| {
            let hit = || Hit {
                payload: payload_de(kind, "Nº 1", "Resumo.", "docs/x/a.md"),
                score: 0.3,
            };
            let hits: Vec<Hit> = std::iter::repeat_with(hit).take(10).collect();
            blocos_colecao_unica(kind, &hits, &dir, "rs")
        };

        let acordaos = dez(Kind::Acordaos);
        assert_eq!(acordaos.len(), 10);
        for d in &acordaos {
            assert!(d.starts_with("## pergunta\nNº 1\nICMS – crédito\n\n## resposta\nCOMEÇO "));
            assert!(d.contains("ação\n\n[… trecho omitido, íntegra no link …]\n\nação"));
            assert!(d.ends_with("DECISÃO POR MAIORIA\nLink: http://x/1"));
            assert!(d.chars().count() <= super::ACORDAO_MAX_LETRAS + 50);
        }

        let consultas = dez(Kind::Consultas);
        assert!(consultas.iter().all(|d| d.contains(&corpo)));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn recortar_nao_toca_no_texto_que_cabe() {
        assert_eq!(recortar("ação\ncurta", 10), "ação\ncurta");
    }

    #[test]
    fn bloco_documento_com_payload_invalido_nao_derruba() {
        // Pack incompatível que (hipoteticamente) passou pelo boot: não desserializa → serve cru.
        let bloco = bloco_documento("isto não é json", Path::new("/inexistente"), "sc");
        assert_eq!(bloco, "isto não é json");
    }

    // NOTA: `ler_corpo_falha_em_arquivo_inexistente` e a bateria de `select_by_proximity`
    // (empty_input, default_band, finite_band, floor_overrides_band, band_zero) migraram para o
    // `auli-retrieval` no G1, junto com o código que testam. Não foram enfraquecidos nem
    // duplicados aqui.

    #[test]
    fn query_type_label_is_stable() {
        // Contrato de grep do cabeçalho `tipo: ...` do log de auditoria. É o nome da coleção: virou
        // `consultas` no rename de 12/2026 (antes, `pareceres`), por decisão, não por acidente.
        assert_eq!(QueryType::ServicosFaqs.label(), "servicos+faqs");
        assert_eq!(
            QueryType::ColecaoUnica(Kind::Consultas).label(),
            "consultas"
        );
        assert_eq!(QueryType::ColecaoUnica(Kind::Acordaos).label(), "acordaos");
        // Contrato de grep do log: `grep "tipo: legislacao" logs/*.txt`.
        assert_eq!(
            QueryType::ColecaoUnica(Kind::Legislacao).label(),
            "legislacao"
        );
        assert_eq!(QueryType::Geral.label(), "geral");
    }

    #[test]
    fn tempos_linha_pina_o_formato() {
        // Contrato de grep, não estética: `grep -h TEMPOS logs/*.txt` depende deste formato.
        let t = TemposConsulta {
            embed_ms: 1,
            retrieve_ms: 2,
            llm_ms: 3,
            total_ms: 6,
        };
        assert_eq!(
            t.linha(),
            "embed: 1 ms · retrieve+montagem: 2 ms · llm: 3 ms · total: 6 ms"
        );
    }

    /// O log carrega a identidade do espaço vetorial que produziu aquelas distâncias, para que
    /// separar eras seja `grep` e não memória de quem arquivou a pasta na hora certa.
    #[test]
    fn o_log_carimba_a_identidade_do_espaco_vetorial() {
        let rec = format_log_record("2026-08-11 10:00:00", &registro_minimo());
        let id = auli_core::manifest::identity();

        assert!(
            rec.contains(&format!(
                "EMBED · modelo: {} · dim: {} · strategy: {}",
                id.embed_model_id, id.embed_dim, id.strategy_version
            )),
            "carimbo ausente ou fora do formato: {rec}"
        );
        // Contrato de grep, como o da linha TEMPOS: `grep -l "strategy: N" logs/*.txt` é o filtro
        // que substitui mover pasta.
        assert!(rec.contains(&format!("strategy: {}", id.strategy_version)));

        // O carimbo entra no CABEÇALHO, antes da régua — não no meio das seções.
        let i_embed = rec.find("EMBED ·").expect("linha EMBED");
        let i_regua = rec[i_embed..].find("====").map(|d| i_embed + d);
        let i_secao = rec.find("-----").expect("primeira seção");
        assert!(
            i_regua.is_some_and(|r| r < i_secao),
            "EMBED deve preceder a régua e as seções"
        );
    }

    /// Um registro mínimo, para os testes que olham só o cabeçalho.
    fn registro_minimo() -> RegistroConsulta<'static> {
        RegistroConsulta {
            entidade: "rs",
            tipo: "consultas",
            original: "p",
            sanitizada: "p",
            answer: Some("r"),
            aderencia: "",
            triagem: None,
            rag: "",
            tempos: TemposConsulta {
                embed_ms: 1,
                retrieve_ms: 1,
                llm_ms: 1,
                total_ms: 3,
            },
        }
    }

    #[test]
    fn log_record_has_header_and_sections_in_order() {
        let rec = format_log_record(
            "2026-07-16 14:23:05",
            &RegistroConsulta {
                entidade: "rs",
                tipo: "consultas",
                original: "CNPJ 11.222.333/0001-81 pode aderir?",
                sanitizada: "CNPJ [CNPJ omitido 1] pode aderir?",
                answer: Some("Sim, o CNPJ [CNPJ omitido 1] atende."),
                aderencia: "consulta 1 · aderência 0.700 · distância 0.300\n",
                triagem: None,
                rag: "## documento 1: Parecer\n...",
                tempos: TemposConsulta {
                    embed_ms: 12,
                    retrieve_ms: 3,
                    llm_ms: 950,
                    total_ms: 970,
                },
            },
        );

        // Cabeçalho com metadados (data, entidade, tipo) — sem IP.
        assert!(rec.contains("CONSULTA · 2026-07-16 14:23:05 · entidade: rs · tipo: consultas"));

        // A linha TEMPOS entra ENTRE o cabeçalho CONSULTA e a régua — posição, não só presença.
        let i_consulta = rec.find("CONSULTA · 2026-07-16").expect("linha CONSULTA");
        let i_tempos = rec.find("TEMPOS · embed: 12 ms").expect("linha TEMPOS");
        let i_regua = rec[i_consulta..]
            .find("====")
            .map(|d| i_consulta + d)
            .expect("régua após CONSULTA");
        assert!(
            i_consulta < i_tempos && i_tempos < i_regua,
            "TEMPOS deve ficar entre CONSULTA e a régua"
        );

        // As cinco seções, na ordem: original → anonimizada → resposta → aderência → contexto RAG.
        // A aderência vem ANTES do contexto de propósito: primeiro por que cada documento entrou,
        // depois o texto dele.
        let i_orig = rec.find("PERGUNTA (ORIGINAL)").expect("seção original");
        let i_anon = rec
            .find("PERGUNTA (ANONIMIZADA)")
            .expect("seção anonimizada");
        let i_resp = rec.find("RESPOSTA").expect("seção resposta");
        let i_ader = rec.find("ADERÊNCIA").expect("seção aderência");
        let i_rag = rec.find("CONTEXTO RAG").expect("seção rag");
        assert!(i_orig < i_anon && i_anon < i_resp && i_resp < i_ader && i_ader < i_rag);
        assert!(rec.contains("consulta 1 · aderência 0.700 · distância 0.300"));

        // A original mantém o PII; a anonimizada tem o placeholder; a resposta fica como veio.
        assert!(rec.contains("CNPJ 11.222.333/0001-81 pode aderir?"));
        assert!(rec.contains("CNPJ [CNPJ omitido 1] pode aderir?"));
        assert!(rec.contains("Sim, o CNPJ [CNPJ omitido 1] atende."));
    }

    /// O registro do caminho MCP: mesmo cabeçalho, mesmas seções de pergunta e de contexto — e
    /// **sem** a seção RESPOSTA, porque nenhum LLM é chamado ali (D-MCP-5). Omitir é diferente de
    /// gravar vazio: uma seção `RESPOSTA` em branco seria lida como "o modelo não respondeu".
    #[test]
    fn log_record_do_mcp_omite_a_secao_resposta() {
        let rec = format_log_record(
            "2026-08-02 19:48:01",
            &RegistroConsulta {
                entidade: "rs",
                tipo: "mcp:consultar_servicos_faqs",
                original: "como parcelar ICMS em atraso?",
                sanitizada: "como parcelar ICMS em atraso?",
                answer: None,
                aderencia: "servico 1 · aderência 0.550 · distância 0.450\n",
                triagem: None,
                rag: "\n## documento 1: Serviço\n...",
                tempos: TemposConsulta {
                    embed_ms: 14,
                    retrieve_ms: 2,
                    llm_ms: 0,
                    total_ms: 17,
                },
            },
        );

        assert!(
            !rec.contains("RESPOSTA"),
            "a seção RESPOSTA não pode existir no caminho MCP: {rec}"
        );
        // O resto do registro é o de sempre, na mesma ordem.
        let i_orig = rec.find("PERGUNTA (ORIGINAL)").expect("seção original");
        let i_anon = rec
            .find("PERGUNTA (ANONIMIZADA)")
            .expect("seção anonimizada");
        let i_rag = rec.find("CONTEXTO RAG").expect("seção rag");
        assert!(i_orig < i_anon && i_anon < i_rag);
        assert!(rec.contains("tipo: mcp:consultar_servicos_faqs"), "{rec}");
        // `llm: 0 ms` preserva o contrato de grep da linha TEMPOS (ver `tempos_linha_pina_o_formato`).
        assert!(rec.contains("llm: 0 ms"), "{rec}");
    }

    /// A seção TRIAGEM (D-SF-9) entra entre RESPOSTA e ADERÊNCIA quando existe — e só então.
    #[test]
    fn log_record_com_triagem_tem_a_secao_no_lugar_certo() {
        let rec = format_log_record(
            "2026-10-04 10:00:00",
            &RegistroConsulta {
                entidade: "rs",
                tipo: "servicos+faqs",
                original: "como pago o ICMS?",
                sanitizada: "como pago o ICMS?",
                answer: Some("Resposta."),
                aderencia: "servico 1 · aderência 0.550 · distância 0.450\n",
                triagem: Some("tempo: 900 ms · descartados: 1 de 2 (FAQ 1)\n{}"),
                rag: "\n## documento 1: Serviço\n...",
                tempos: TemposConsulta::default(),
            },
        );
        let i_resp = rec.find("----- RESPOSTA").expect("resposta");
        let i_tri = rec.find("----- TRIAGEM").expect("triagem");
        let i_ader = rec.find("----- ADERÊNCIA").expect("aderência");
        assert!(i_resp < i_tri && i_tri < i_ader, "{rec}");
        assert!(rec.contains("descartados: 1 de 2 (FAQ 1)"), "{rec}");
    }

    #[test]
    fn fontes_tem_um_item_por_documento_com_o_rotulo_da_citacao() {
        let pack = |titulo: &str, link: &str| {
            serde_json::to_string(&DocumentoPack {
                kind: Kind::Servicos,
                trilha: String::new(),
                titulo: titulo.into(),
                ementa: String::new(),
                resumo: String::new(),
                link: link.into(),
                doc_path: "docs/servicos/x.md".into(),
            })
            .unwrap()
        };
        let s1 = pack("Emitir guia", "https://s/1");
        let f1 = pack("Como pagar?", "https://f/1");
        let fontes = fontes_servicos_faqs(&[s1.as_str(), "{quebrado"], &[f1.as_str()]);
        let rotulos: Vec<_> = fontes.iter().map(|f| f.rotulo.as_str()).collect();
        assert_eq!(rotulos, ["Serviço 1", "Serviço 2", "FAQ 1"]);
        assert_eq!(fontes[0].titulo, "Emitir guia");
        assert_eq!(fontes[0].link, "https://s/1");
        // Payload ilegível não some da lista: a numeração tem que continuar batendo.
        assert_eq!(fontes[1].link, "");
        assert_eq!(fontes[2].titulo, "Como pagar?");
        assert!(fontes.iter().all(|f| f.triagem.is_none()));
    }

    #[test]
    fn rotulos_seguem_a_numeracao_por_colecao() {
        assert_eq!(
            rotulos_servicos_faqs(2, 1),
            vec!["Serviço 1", "Serviço 2", "FAQ 1"]
        );
        assert!(rotulos_servicos_faqs(0, 0).is_empty());
    }

    #[test]
    fn contexto_sem_descartados_e_byte_a_byte_o_de_sempre() {
        let svc = vec!["S1".to_string(), "S2".to_string()];
        let faq = vec!["F1".to_string()];
        assert_eq!(
            montar_rag_servicos_faqs_sem(&svc, &faq, &Default::default()),
            montar_rag_servicos_faqs(&svc, &faq),
        );
    }

    #[test]
    fn contexto_sem_descartados_mantem_a_numeracao_original() {
        let svc = vec!["S1".to_string(), "S2".to_string(), "S3".to_string()];
        let faq = vec!["F1".to_string(), "F2".to_string()];
        let fora = std::collections::BTreeSet::from(["Serviço 2".to_string(), "FAQ 1".to_string()]);
        let rag = montar_rag_servicos_faqs_sem(&svc, &faq, &fora);
        assert!(rag.contains("## documento 1: Serviço\nS1"), "{rag}");
        assert!(rag.contains("## documento 3: Serviço\nS3"), "{rag}");
        assert!(rag.contains("## documento 2: FAQ\nF2"), "{rag}");
        assert!(!rag.contains("S2") && !rag.contains("F1"), "{rag}");
    }

    #[test]
    fn aderencia_numera_como_o_bloco_rag_e_converte_a_distancia() {
        // Índice 1-based, igual ao do bloco RAG — é o que permite cruzar as duas seções do log.
        // `aderência = 1 − distância`, e a distância crua fica ao lado (unidade das bandas).
        let itens = aderencia("servico", [Some(0.25f32), Some(0.5)]);
        assert_eq!(
            montar_aderencia(&itens),
            "servico 1 · aderência 0.750 · distância 0.250\n\
             servico 2 · aderência 0.500 · distância 0.500\n"
        );
    }

    #[test]
    fn aderencia_sem_score_marca_a_origem_por_grafo() {
        // Consultas relacionadas vêm por co-citação de dispositivos, não por vetor: não têm
        // distância nenhuma, e inventar um número (0.0? 1.0?) seria mentir no registro.
        let itens = aderencia(super::ROTULO_ADERENCIA_RELACIONADA, [None]);
        assert_eq!(
            montar_aderencia(&itens),
            "consulta relacionada 1 · por co-citação de dispositivos (sem busca vetorial)\n"
        );
        // Sem documento nenhum, a seção sai vazia — e `format_log_record` a omite.
        assert_eq!(montar_aderencia(&[]), "");
    }

    #[test]
    fn log_record_omite_a_secao_aderencia_quando_nao_houve_busca() {
        // Caminho do `obter_consulta`: o documento é achado pelo número exato, sem vetor.
        let rec = format_log_record(
            "2026-08-02 19:48:01",
            &RegistroConsulta {
                entidade: "sc",
                tipo: "mcp:obter_consulta",
                original: "CONSULTA COPAT nº 0091/17",
                sanitizada: "CONSULTA COPAT nº 0091/17",
                answer: None,
                aderencia: "",
                triagem: None,
                rag: "{\"numero\":\"CONSULTA COPAT nº 0091/17\"}",
                tempos: TemposConsulta {
                    retrieve_ms: 1,
                    total_ms: 1,
                    ..Default::default()
                },
            },
        );
        assert!(!rec.contains("ADERÊNCIA"), "{rec}");
    }

    #[test]
    fn query_type_from_code_maps_2_to_consultas_and_everything_else_to_default() {
        // Os códigos são contrato com o frontend: `2` são as consultas (os "pareceres" até 12/2026)
        // desde a primeira versão da tab do auditor e não pode ser reordenado; `3` são os acórdãos;
        // `4` é a legislação.
        assert_eq!(
            QueryType::from_code(Some(2)),
            QueryType::ColecaoUnica(Kind::Consultas)
        );
        assert_eq!(
            QueryType::from_code(Some(3)),
            QueryType::ColecaoUnica(Kind::Acordaos)
        );
        assert_eq!(
            QueryType::from_code(Some(4)),
            QueryType::ColecaoUnica(Kind::Legislacao)
        );
        assert_eq!(QueryType::from_code(Some(5)), QueryType::Geral);
        assert_eq!(QueryType::from_code(Some(1)), QueryType::ServicosFaqs);
        assert_eq!(QueryType::from_code(None), QueryType::ServicosFaqs);
        // Unknown code degrades to the default rather than erroring.
        assert_eq!(QueryType::from_code(Some(9)), QueryType::ServicosFaqs);
    }

    /// Cada coleção solitária tem banda PRÓPRIA, ainda que hoje todas valham 0/∞ (a calibragem está
    /// adiada). O teste existe para o dia em que uma delas for calibrada: sem ele, ligar a banda da
    /// legislação na da consulta passaria despercebido — as duas eram iguais quando isso aconteceu.
    #[test]
    fn cada_colecao_solitaria_tem_a_propria_banda() {
        assert_eq!(bandas(Kind::Legislacao), (LEG_FLOOR, LEG_BAND));
        assert_eq!(bandas(Kind::Consultas), (JUR_FLOOR, JUR_BAND));
        assert_eq!(bandas(Kind::Acordaos), (JUR_FLOOR, JUR_BAND));
        // Servicos/faqs não chegam por este caminho, mas respondem a própria banda em vez de um
        // `unreachable!` — resposta honesta, e não um pânico esperando o caminho mudar.
        assert_eq!(bandas(Kind::Servicos), (SVC_FLOOR, SVC_BAND));
        assert_eq!(bandas(Kind::Faqs), (FAQ_FLOOR, FAQ_BAND));
    }

    /// A trava que impede o `expect` do caminho de coleção única de virar pânico em produção: todo
    /// `Kind` tem que resolver em `corpus::from_kind`.
    #[test]
    fn todo_kind_resolve_em_corpus() {
        for k in Kind::TODOS {
            let c = auli_core::corpus::from_kind(k.as_str())
                .unwrap_or_else(|e| panic!("{k} não resolve em corpus: {e}"));
            assert_eq!(c.kind, k.as_str());
        }
    }

    // ---- Trava de paridade do formato do contexto RAG (item 8 do G2) ----
    //
    // Estes testes pinam BYTE A BYTE a string que vai ao prompt do LLM e ao log de auditoria.
    // São a razão de `montar_rag_*` existir: o G2 reescreve o caminho vivo do chat e, sem eles, a
    // única verificação de paridade seria o diff manual de log. Se um destes asserts falhar num
    // refactor futuro, o contexto do RAG mudou — o que muda a resposta do modelo.
    //
    // Os literais mudaram em 2026-08, deliberadamente (TAREFA-MARCADORES, PR #129): os quatro invólucros
    // viraram `## documento {i}: {rótulo}`. As travas impedem mudança ACIDENTAL, não decidida — por
    // isso foram reescritas no mesmo commit do código, à mão, e não regeradas pela função sob teste.

    #[test]
    fn envolver_pina_o_involucro_unico() {
        // A unidade do formato: quebra de linha, marcador, índice, dois-pontos, rótulo, conteúdo,
        // quebra final. Tudo o mais é composição disto.
        assert_eq!(
            envolver("Serviço", 1, "CONTEUDO"),
            "\n## documento 1: Serviço\nCONTEUDO\n"
        );
        assert_eq!(
            envolver("Parecer relacionado", 12, "X"),
            "\n## documento 12: Parecer relacionado\nX\n"
        );
    }

    #[test]
    fn montar_rag_servicos_faqs_pina_o_formato() {
        let svc = vec!["SERVICO A".to_string(), "SERVICO B".to_string()];
        let faq = vec!["FAQ X".to_string()];
        assert_eq!(
            montar_rag_servicos_faqs(&svc, &faq),
            "\n## documento 1: Serviço\nSERVICO A\n\n## documento 2: Serviço\nSERVICO B\n\n\n## documento 1: FAQ\nFAQ X\n"
        );
    }

    #[test]
    fn montar_rag_servicos_faqs_com_listas_vazias() {
        // Caso real: entidade sem faqs. O separador `\n` entre os dois blocos permanece — é o que
        // o formato sempre produziu, e mudá-lo mudaria o prompt.
        assert_eq!(montar_rag_servicos_faqs(&[], &[]), "\n");
        assert_eq!(
            montar_rag_servicos_faqs(&["SO SERVICO".to_string()], &[]),
            "\n## documento 1: Serviço\nSO SERVICO\n\n"
        );
    }

    #[test]
    fn a_numeracao_e_por_colecao_e_nao_corrida() {
        // D-MARC-3: as FAQs recomeçam em 1 depois dos serviços. É o que mantém a correspondência
        // 1:1 com a seção ADERÊNCIA do log, que rotula por coleção+índice.
        let rag = montar_rag_servicos_faqs(&["S1".into(), "S2".into()], &["F1".into()]);
        assert!(rag.contains("## documento 2: Serviço\nS2"));
        assert!(
            rag.contains("## documento 1: FAQ\nF1"),
            "faq recomeça em 1: {rag}"
        );
    }

    #[test]
    fn montar_rag_consultas_pina_o_formato() {
        // O rótulo é o da entidade (D-CON-5): "Parecer" no RS, "Consulta COPAT" em SC; o template
        // é o mesmo.
        let blocos = vec!["BLOCO UM".to_string(), "BLOCO DOIS".to_string()];
        assert_eq!(
            montar_rag_colecao_unica("Parecer", "Parecer relacionado", &blocos, &[]),
            "\n## documento 1: Parecer\nBLOCO UM\n\n## documento 2: Parecer\nBLOCO DOIS\n"
        );
        assert_eq!(
            montar_rag_colecao_unica("Consulta COPAT", "Consulta relacionada", &blocos[..1], &[]),
            "\n## documento 1: Consulta COPAT\nBLOCO UM\n"
        );
        assert_eq!(
            montar_rag_colecao_unica(Kind::Consultas.rotulo(), "Consulta relacionada", &[], &[]),
            ""
        );
    }

    /// O bloco dos acórdãos: MESMO template, só o rótulo muda. É o que a D-MARC-1 promete — o que
    /// distingue as coleções é dado, não estrutura. O rótulo vem da entidade
    /// (`EntityConfig::rotulo`): "Acórdão TARF" no RS, "Acórdão TAT" em SC.
    #[test]
    fn montar_rag_acordaos_pina_o_formato() {
        let blocos = vec!["BLOCO UM".to_string()];
        assert_eq!(
            montar_rag_colecao_unica("Acórdão TARF", "", &blocos, &[]),
            "\n## documento 1: Acórdão TARF\nBLOCO UM\n"
        );
        // Em SC o rótulo é o do TAT (D-TAT-4); o template é o mesmo.
        assert_eq!(
            montar_rag_colecao_unica("Acórdão TAT", "", &blocos, &[]),
            "\n## documento 1: Acórdão TAT\nBLOCO UM\n"
        );
    }

    #[test]
    fn montar_rag_consultas_anexa_secao_relacionados() {
        // Com relacionados: rotulados à parte, com o rótulo de relacionado DA ENTIDADE, e numerados
        // do 1, DEPOIS dos recuperados.
        let blocos = vec!["BLOCO UM".to_string()];
        let rel = vec!["BLOCO REL".to_string()];
        assert_eq!(
            montar_rag_colecao_unica("Parecer", "Parecer relacionado", &blocos, &rel),
            "\n## documento 1: Parecer\nBLOCO UM\n\n## documento 1: Parecer relacionado\nBLOCO REL\n"
        );
    }

    // ---- Gravação: identidade e unicidade do arquivo (D-LOG-1) ----

    /// `AULI_LOG_DIR` é global do processo e os testes rodam em paralelo: uma escrita só, garantida
    /// pelo `LazyLock`. Nenhum outro teste desta crate chama o `log_question`.
    static DIR_DE_TESTE: std::sync::LazyLock<std::path::PathBuf> = std::sync::LazyLock::new(|| {
        let dir = std::env::temp_dir().join(format!("auli-rag-log-{}", Uuid::now_v7()));
        std::fs::create_dir_all(&dir).unwrap();
        unsafe { std::env::set_var("AULI_LOG_DIR", &dir) };
        dir
    });

    fn registro_de_teste() -> RegistroConsulta<'static> {
        RegistroConsulta {
            entidade: "rs",
            tipo: "consultas",
            original: "pergunta",
            sanitizada: "pergunta",
            answer: Some("resposta"),
            aderencia: "",
            triagem: None,
            rag: "contexto",
            tempos: TemposConsulta::default(),
        }
    }

    /// O UUID devolvido é o que nomeia o arquivo — é o contrato inteiro do `log_id`: o que volta ao
    /// cliente tem de abrir aquele registro, e não outro.
    #[test]
    fn log_question_devolve_o_uuid_que_nomeia_o_arquivo() {
        let dir = &*DIR_DE_TESTE;
        let id = log_question(&registro_de_teste()).unwrap();

        let achado = std::fs::read_dir(dir.join(mes_do_log(id).unwrap()))
            .unwrap()
            .flatten()
            .map(|e| e.file_name().to_string_lossy().into_owned())
            .find(|n| n.ends_with(&format!("_{id}.txt")));

        assert!(achado.is_some(), "nenhum arquivo termina em _{id}.txt");
    }

    /// **A regressão que a D-LOG-1 existe para impedir.** Antes o nome era só o timestamp em
    /// SEGUNDOS e o arquivo abria em `append`: duas consultas no mesmo segundo viravam UM arquivo
    /// com dois registros. Com a rota `GET /v1/log/{uuid}` isso serviria a pergunta — e a PII — de
    /// outra pessoa a quem pedisse o próprio log.
    ///
    /// Duas gravações em sequência imediata caem no mesmo segundo (e quase sempre no mesmo
    /// milissegundo), que é justamente o caso que colidia.
    #[test]
    fn duas_gravacoes_seguidas_nao_se_misturam_num_arquivo() {
        let dir = &*DIR_DE_TESTE;
        let a = log_question(&registro_de_teste()).unwrap();
        let b = log_question(&registro_de_teste()).unwrap();

        assert_ne!(a, b, "dois registros não podem compartilhar identidade");

        for id in [a, b] {
            let arquivo = std::fs::read_dir(dir.join(mes_do_log(id).unwrap()))
                .unwrap()
                .flatten()
                .map(|e| e.path())
                .find(|p| {
                    p.file_name()
                        .and_then(|n| n.to_str())
                        .is_some_and(|n| n.ends_with(&format!("_{id}.txt")))
                })
                .unwrap_or_else(|| panic!("arquivo de {id} não existe"));

            let conteudo = std::fs::read_to_string(&arquivo).unwrap();
            assert_eq!(
                conteudo.matches("PERGUNTA (ORIGINAL)").count(),
                1,
                "{arquivo:?} tem mais de um registro — a colisão voltou"
            );
        }
    }

    // ---- Subpasta mensal (D-LOG-6/7/8) ----

    /// D-LOG-6: o mês é derivado do timestamp DO UUID, em UTC, com instante fixo — exato em
    /// qualquer ambiente. 1788224400 = 2026-09-01T01:00:00Z: em UTC o mês é "2026-09"; em −03
    /// seria "2026-08". Verificação por mutação: trocar a derivação para horário local faz este
    /// teste morrer em qualquer máquina fora de UTC (a de desenvolvimento está em −03).
    #[test]
    fn mes_do_log_e_utc_e_deriva_do_timestamp_do_uuid() {
        let ts = uuid::Timestamp::from_unix(uuid::NoContext, 1_788_224_400, 0);
        let id = Uuid::new_v7(ts);
        assert_eq!(mes_do_log(id).as_deref(), Some("2026-09"));
    }

    /// D-LOG-8: UUID sem timestamp embutido (v4) não tem mês — e portanto não tem busca.
    #[test]
    fn mes_do_log_e_none_para_uuid_sem_timestamp() {
        assert_eq!(mes_do_log(Uuid::new_v4()), None);
    }

    /// D-LOG-6 do lado da gravação: o arquivo nasce DENTRO da subpasta que `mes_do_log` deriva do
    /// UUID devolvido — a mesma função que a rota vai usar para procurar. E a subpasta herda o
    /// 0700 da raiz: o conteúdo é deliberadamente íntegro, a proteção é de acesso.
    #[test]
    fn log_e_gravado_na_subpasta_do_mes_do_uuid() {
        let dir = &*DIR_DE_TESTE;
        let id = log_question(&registro_de_teste()).unwrap();
        let mes_dir = dir.join(mes_do_log(id).unwrap());

        let achado = std::fs::read_dir(&mes_dir)
            .unwrap()
            .flatten()
            .map(|e| e.file_name().to_string_lossy().into_owned())
            .find(|n| n.ends_with(&format!("_{id}.txt")));
        assert!(
            achado.is_some(),
            "o log de {id} não está em {}",
            mes_dir.display()
        );

        // A RAIZ não recebe mais nada: só a subpasta. É a metade "congelada" da D-LOG-7.
        let na_raiz = std::fs::read_dir(dir).unwrap().flatten().any(|e| {
            e.file_name()
                .to_string_lossy()
                .ends_with(&format!("_{id}.txt"))
        });
        assert!(!na_raiz, "a raiz plana não deveria receber log novo");

        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let modo = std::fs::metadata(&mes_dir).unwrap().permissions().mode() & 0o777;
            assert_eq!(modo, 0o700, "a subpasta do mês tem o mesmo 0700 da raiz");
        }
    }
}
