// Types for interaction with the Web UI
use derive_more::Display;
use serde::{Deserialize, Serialize};

// Struct for input Questions
#[derive(Debug, Display, Serialize, Deserialize)]
#[display("question: {}", question)]
pub struct Question {
    pub question: String,
    // Target entity (state) id. Missing/empty -> default entity ("rs").
    #[serde(default)]
    pub entity: Option<String>,
    // Query type sent by the UI: 1 = Serviços+FAQs (default), 2 = Consultas, 3 = Acórdãos TARF,
    // 4 = Legislação, 5 = Geral (all sources). Missing/unknown -> default (see
    // `QueryType::from_code`). `type` is a Rust keyword, hence the rename.
    #[serde(default, rename = "type")]
    pub query_type: Option<u8>,
    // O código do usuário (D-USR-*), para a busca em Minhas Notas. Ausente = usuário padrão. Nunca
    // vai ao log nem ao stdout: ele ligaria as perguntas registradas a um caderno.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub codigo: Option<String>,
}

// Corpos das rotas de Minhas Notas (D-USR-*). Sem `Debug`, de propósito: carregam o código.
#[derive(Deserialize)]
pub struct CodigoReq {
    pub codigo: String,
    #[serde(default)]
    pub entity: Option<String>,
}

#[derive(Deserialize)]
pub struct SalvarNotaReq {
    pub codigo: String,
    #[serde(default)]
    pub entity: Option<String>,
    /// Ausente = nota nova.
    #[serde(default)]
    pub id: Option<String>,
    pub pergunta: String,
    pub resposta: String,
}

#[derive(Deserialize)]
pub struct ApagarNotaReq {
    pub codigo: String,
    #[serde(default)]
    pub entity: Option<String>,
    pub id: String,
}

// Query string for GET data-management routes, e.g. `?entity=rs`.
#[derive(Debug, Deserialize)]
pub struct EntityQuery {
    #[serde(default)]
    pub entity: Option<String>,
}

// Struct for output of Answers
#[derive(Debug, Display, Serialize, Deserialize)]
#[display("question: {}\nanswer: {}", question, answer)]
pub struct Answer {
    pub question: String,
    pub answer: String,
    /// Identidade do registro de auditoria desta resposta (D-LOG-2), e ao mesmo tempo a
    /// *capability* que abre `GET /v1/log/{uuid}` — só volta a quem perguntou, e não há rota que
    /// liste ou conte logs.
    ///
    /// **Ausente quando a gravação falhou**, e é assim que o frontend sabe não desenhar o ícone:
    /// não existe log para abrir. Campo novo e opcional ⇒ cliente antigo não quebra; `Option<T>`
    /// no serde já aceita a chave ausente na desserialização. `skip_serializing_if` para o JSON
    /// sair sem a chave em vez de com `null`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub log_id: Option<String>,
    /// A lista de fontes recuperadas: nos tipos serviços+FAQs (D-SF-10) e Geral (D-GER-10). Vazia ⇒ a chave não
    /// sai, e o cliente antigo, que não a conhece, não vê diferença nenhuma.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub fontes: Vec<crate::rag::Fonte>,
    /// A nota do usuário que respondeu a esta pergunta (D-USR-*), como ele a escreveu. A tela a mostra
    /// ANTES do `answer`, que neste caso é a resposta mista. Ausente = sem nota próxima.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub nota: Option<crate::usuarios::Nota>,
}

/// Corpo do POST /v1/retrieve. `kind` usa o vocabulário único de `corpus::from_kind`.
#[derive(Debug, Deserialize)]
pub struct RetrieveRequest {
    pub question: String,
    #[serde(default)]
    pub entity: Option<String>,
    /// "servicos" | "faqs" | "legislacao" | "consultas" | "acordaos". Ausente ⇒
    /// "consultas" (o caso do auditor). Os nomes antigos "pareceres" e "tarf" seguem aceitos até
    /// o prazo dos apelidos, com o `aviso` na resposta.
    #[serde(default)]
    pub kind: Option<String>,
    /// Teto de resultados. Ausente ⇒ o `n_results` do kind; sempre limitado a MAX_TOP_K.
    #[serde(default)]
    pub top_k: Option<usize>,
}

/// Um hit genérico (servicos/faqs/legislacao): o texto indexado + a distância cosseno.
#[derive(Debug, Serialize)]
pub struct RetrieveHit {
    pub score: f32,
    pub texto: String,
}

/// Resposta. Os DOIS vetores SEMPRE serializam, mesmo vazios: array vazio no vetor do kind pedido
/// significa "zero resultados" — distinguível de erro ou de kind trocado, o que um
/// `skip_serializing_if` apagaria (o cliente receberia um objeto sem array nenhum).
/// Jurisprudência (`consultas`, `acordaos`) → vetor `jurisprudencia` (estruturado, SEM corpo); demais
/// kinds → vetor `hits`. O vetor se chamava `pareceres` até o rename da coleção, e saiu sem apelido
/// (decisão do user, 12/12/2026): quem lia `pareceres` passa a ler `jurisprudencia`.
#[derive(Debug, Serialize)]
pub struct RetrieveResponse {
    pub entity: String,
    pub kind: String,
    pub hits: Vec<RetrieveHit>,
    pub jurisprudencia: Vec<auli_retrieval::JurisprudenciaHit>,
    /// O aviso de transição de quem pediu `kind: "tarf"` ou `kind: "pareceres"`, os nomes antigos
    /// ([`auli_contract::kind::aviso_apelido`], D-ACO-2, D-CON-3). AUSENTE nas demais: ao contrário dos
    /// vetores, aqui a ausência é a resposta de sempre, byte a byte, para quem usa o nome novo.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub aviso: Option<String>,
}

#[cfg(test)]
mod tests {
    use super::{Answer, Question, RetrieveHit, RetrieveRequest, RetrieveResponse};
    use crate::rag::Fonte;

    #[test]
    fn retrieve_request_sem_kind_e_top_k_desserializa_com_none() {
        let r: RetrieveRequest = serde_json::from_str(r#"{"question":"x"}"#).unwrap();
        assert_eq!(r.question, "x");
        assert_eq!(r.entity, None);
        assert_eq!(r.kind, None);
        assert_eq!(r.top_k, None);
    }

    #[test]
    fn retrieve_response_serializa_os_dois_vetores_mesmo_vazios() {
        // O contrato do item 5 da revisão: zero resultados ≠ ausência de campo. Um cliente precisa
        // conseguir distinguir "busquei e não achei" de "kind trocado" / "erro".
        let vazia = RetrieveResponse {
            entity: "sc".into(),
            kind: "consultas".into(),
            hits: vec![],
            jurisprudencia: vec![],
            aviso: None,
        };
        let json = serde_json::to_value(&vazia).unwrap();
        assert_eq!(json["hits"], serde_json::json!([]));
        assert_eq!(json["jurisprudencia"], serde_json::json!([]));
        // O nome de antes do rename não sai nem como cópia (decisão do user, 12/12/2026).
        assert!(json.get("pareceres").is_none(), "{json}");
    }

    #[test]
    fn retrieve_response_so_leva_aviso_quando_ha_aviso() {
        // D-ACO-2: quem pede `kind: "acordaos"` recebe o objeto de sempre, sem campo novo; quem
        // pede `tarf` recebe o aviso da troca num campo próprio.
        let resposta = |aviso| RetrieveResponse {
            entity: "rs".into(),
            kind: "acordaos".into(),
            hits: vec![],
            jurisprudencia: vec![],
            aviso,
        };
        let sem = serde_json::to_value(resposta(None)).unwrap();
        assert!(sem.get("aviso").is_none(), "{sem}");
        let com = serde_json::to_value(resposta(Some("AVISO: x".into()))).unwrap();
        assert_eq!(com["aviso"], "AVISO: x");
    }

    #[test]
    fn retrieve_response_de_kind_generico_carrega_hits() {
        let r = RetrieveResponse {
            entity: "rs".into(),
            kind: "servicos".into(),
            hits: vec![RetrieveHit {
                score: 0.25,
                texto: "SERVICO".into(),
            }],
            jurisprudencia: vec![],
            aviso: None,
        };
        let json = serde_json::to_value(&r).unwrap();
        assert_eq!(json["hits"][0]["texto"], "SERVICO");
        assert_eq!(json["hits"][0]["score"], 0.25);
        assert_eq!(json["jurisprudencia"], serde_json::json!([]));
    }

    #[test]
    fn jurisprudencia_hit_omite_corpo_e_score_ausentes() {
        // Contrato do /v1/retrieve: a busca devolve metadados, NUNCA o corpo (que é o que
        // `obter_consulta`/MCP servem sob demanda).
        let r = RetrieveResponse {
            entity: "sc".into(),
            kind: "consultas".into(),
            hits: vec![],
            jurisprudencia: vec![auli_retrieval::decode_jurisprudencia(
                // Payload do pack v2. Os nomes de campo aqui são os do PACK (`titulo`/`ementa`);
                // os do JSON de saída, conferidos abaixo, são os do FIO (`numero`/`assunto`) — e é
                // essa tradução, num lugar só, que este teste guarda.
                &serde_json::json!({
                    "kind": "consultas", "trilha": "", "titulo": "PARECER Nº 1",
                    "ementa": "ICMS", "resumo": "R.",
                    "link": "http://x/1", "doc_path": "docs/consultas/p1.md"
                })
                .to_string(),
                // 0.25 é exatamente representável em binário; um 0.1 sairia como
                // 0.10000000149011612 no JSON (o score é f32 e widening para f64 expõe o ruído).
                Some(0.25),
            )],
            aviso: None,
        };
        let json = serde_json::to_value(&r).unwrap();
        assert_eq!(json["jurisprudencia"][0]["numero"], "PARECER Nº 1");
        assert_eq!(json["jurisprudencia"][0]["assunto"], "ICMS");
        assert_eq!(json["jurisprudencia"][0]["score"], 0.25);
        assert!(
            json["jurisprudencia"][0].get("corpo").is_none(),
            "corpo nunca vai na busca"
        );
    }

    #[test]
    fn question_reads_the_type_field() {
        let q: Question =
            serde_json::from_str(r#"{"question":"x","entity":"rs","type":2}"#).unwrap();
        assert_eq!(q.query_type, Some(2));
    }

    #[test]
    fn question_without_type_or_entity_defaults_to_none() {
        let q: Question = serde_json::from_str(r#"{"question":"x"}"#).unwrap();
        assert_eq!(q.query_type, None);
        assert_eq!(q.entity, None);
    }

    /// O contrato de fio da D-SF-10: sem fontes, a chave não sai (cliente antigo e os tipos 2–4
    /// não veem diferença); sem veredito, a chave `triagem` também não.
    #[test]
    fn fontes_e_triagem_so_aparecem_quando_existem() {
        let mut a = Answer {
            question: "q".into(),
            answer: "r".into(),
            log_id: None,
            fontes: vec![],
            nota: None,
        };
        let json = serde_json::to_value(&a).unwrap();
        assert!(json.get("fontes").is_none(), "{json}");
        assert!(json.get("nota").is_none(), "{json}");

        a.fontes = vec![
            Fonte {
                rotulo: "Serviço 1".into(),
                titulo: "Emitir guia".into(),
                link: "https://s/1".into(),
                detalhe: None,
                triagem: None,
            },
            Fonte {
                rotulo: "FAQ 1".into(),
                titulo: "Como pagar?".into(),
                link: "https://f/1".into(),
                detalhe: Some("ACORDAM em negar provimento.".into()),
                triagem: Some("descarta".into()),
            },
        ];
        let json = serde_json::to_value(&a).unwrap();
        let f = json["fontes"].as_array().unwrap();
        assert_eq!(f[0]["rotulo"], "Serviço 1");
        assert!(f[0].get("triagem").is_none(), "{json}");
        assert!(f[0].get("detalhe").is_none(), "{json}");
        assert_eq!(f[1]["triagem"], "descarta");
        assert_eq!(f[1]["detalhe"], "ACORDAM em negar provimento.");
    }
}
