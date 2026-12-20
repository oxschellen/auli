// Per-kind retrieval knobs for the content kinds (servicos, faqs, legislacao, consultas, acordaos).
//
// The *shape* of the data and how `text_to_embed`/`stored_repr` are derived now live in
// `auli-contract` (materialized by the scraper). This module only carries what the engine needs at
// query time: the kind name (vector-collection suffix / route param) and how many documents to
// retrieve in RAG. Nothing here affects what was embedded, so it is independent of
// `manifest::STRATEGY_VERSION`.

#[derive(Debug, Clone, Copy)]
pub struct Collection {
    // Collection kind — one vocabulary shared everywhere: the vector-collection suffix, the pack
    // file name (`<id>-servicos.json`), `EntityConfig::collection(kind)`, and the `/v1/{kind}/list`
    // route param (also the UI/registry/scraper label). See `from_kind`.
    pub kind: &'static str,
    pub n_results: usize, // how many documents to retrieve for RAG
}

// Serviços e FAQs (D-SF-3, 04/10/2026): 5 + 10, eram 10 + 20. Os documentos desta coleção são
// ALTERNATIVAS entre si — cada um vale para uma situação específica (regime geral × Simples
// Nacional, cidadão × empresa) —, e a busca densa traz justamente os irmãos. Com 30 no contexto a
// resposta fundia regras de situações excludentes. Cortar o número reduz os irmãos e o ruído, mas
// NÃO resolve sozinho (o irmão costuma estar no topo): o par é o prompt v2 (D-SF-2), que proíbe a
// síntese entre documentos. As bandas seguem ∞/piso 0 — isto é teto, não calibragem.
pub const SERVICES: Collection = Collection {
    kind: "servicos",
    n_results: 5,
};
pub const FAQS: Collection = Collection {
    kind: "faqs",
    n_results: 10,
};
// Pares P/R de legislação (D-LEG-10): mesma política dos serviços na v1 — coleção pequena e
// autorada, em que cada documento já é uma resposta curta. Como nas demais, a banda é ∞/piso 0: a
// calibragem está adiada e acumula base no log.
pub const LEGISLACAO: Collection = Collection {
    kind: "legislacao",
    n_results: 10,
};
pub const CONSULTAS: Collection = Collection {
    kind: "consultas",
    n_results: 10,
};
// Acórdãos (TARF no RS, TAT em SC — D-A3): MESMA política das consultas na v1 — mesma família de documento
// (jurisprudência), mesmo formato de payload no pack, mesmas bandas de score. Revisar só com
// evidência de uso real, não por simetria estética.
pub const ACORDAOS: Collection = Collection {
    kind: "acordaos",
    n_results: 10,
};

// All five kinds, for callers that iterate (boot-time pack loading in `packs::load_all`).
pub const ALL: [&Collection; 5] = [&SERVICES, &FAQS, &LEGISLACAO, &CONSULTAS, &ACORDAOS];

// Resolve a kind name to its Collection. `servicos` is the single vocabulary — the `/v1/{kind}/list`
// route param, the vector-collection suffix, and the UI/registry label all agree. Unknown -> Err.
pub fn from_kind(kind: &str) -> std::result::Result<&'static Collection, String> {
    match kind {
        "servicos" => Ok(&SERVICES),
        "faqs" => Ok(&FAQS),
        "legislacao" => Ok(&LEGISLACAO),
        // `pareceres` e `tarf` são os nomes antigos, aceitos durante a transição: esta função também
        // resolve o `{kind}` da rota pública `/v1/{kind}/list` (D-CON-3, D-ACO-2; os estudos
        // docs/ESTUDO-Pareceres-Rename.md e docs/ESTUDO-renomear-tarf-acordaos.md).
        "consultas" | "pareceres" => Ok(&CONSULTAS),
        "acordaos" | "tarf" => Ok(&ACORDAOS),
        _ => Err(format!(
            "Tipo de coleção desconhecido: '{}'. Tipos válidos: servicos, faqs, legislacao, consultas, acordaos.",
            kind
        )),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn from_kind_resolves_known_and_rejects_unknown() {
        // `servicos` is the one vocabulary — route param, vector-collection suffix, and UI label.
        assert_eq!(from_kind("servicos").unwrap().kind, "servicos");
        assert_eq!(from_kind("faqs").unwrap().n_results, 10);
        // The old English spelling `services` is no longer a kind.
        assert!(from_kind("services").is_err());
        // As notas gerais saíram (D-USR-*): nota agora é do usuário, e não é coleção do acervo.
        assert!(from_kind("notas").is_err());
    }

    #[test]
    fn a_rota_publica_aceita_os_nomes_antigos() {
        // D-ACO-2 e D-CON-3: `/v1/tarf/list` e `/v1/pareceres/list` seguem respondendo durante a
        // transição, com a coleção nova.
        assert_eq!(from_kind("acordaos").unwrap().kind, "acordaos");
        assert_eq!(from_kind("tarf").unwrap().kind, "acordaos");
        assert_eq!(from_kind("consultas").unwrap().kind, "consultas");
        assert_eq!(from_kind("pareceres").unwrap().kind, "consultas");
    }
}
