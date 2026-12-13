//! [`Kind`] — **o enum único das coleções de documentos** (D-A1).
//!
//! Antes desta struct, o nome de uma coleção era uma string literal repetida em oito lugares: o
//! caminho da árvore no `auli update`, o sufixo do pack, as consts do MCP, o rótulo do bloco RAG, o
//! título do README do bundle, o argumento da CLI do índice. Errar uma delas produz o pior tipo de
//! defeito — o que compila, roda e só aparece na tela do usuário (um `docs/tarf` lido para dentro do
//! pack de pareceres, um README chamando "tarf" de "tarf").
//!
//! O que este enum é: as coleções que têm **árvore `docs/<kind>/` e struct de contrato**. Não é a
//! tabela de parâmetros de recuperação (`auli_core::corpus`, que também carrega `notas` — um kind de
//! rota sem fonte nem árvore) nem o vocabulário de rótulos do log. É o degrau que o
//! `docs/auli_code.md` §3.13 descreve: coleção nova = uma variante aqui, e o `match` exaustivo aponta
//! cada ponto a preencher.

/// Uma coleção de documentos do Auli.
///
/// `Copy` porque é um discriminante: passa por valor em toda parte, e nenhum chamador precisa
/// clonar. A ordem das variantes é a de **exibição** (atendimento primeiro — serviços, faqs e
/// legislação —, jurisprudência depois) — é a ordem em que o `auli update` vetoriza e em que
/// [`Kind::TODOS`] lista.
///
/// A serialização usa o MESMO texto do [`Kind::as_str`] — o vocabulário é um só, e um JSON com
/// `"kind":"Acordaos"` seria um segundo nome para a mesma coisa.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Kind {
    Servicos,
    Faqs,
    Legislacao,
    /// As consultas tributárias respondidas — "Pareceres" no RS, "Respostas à Consulta Tributária"
    /// em SP, COPAT em SC. Chamava-se `pareceres` até 12/2026 (docs/ESTUDO-Pareceres-Rename.md); o
    /// nome antigo só vale como apelido na borda pública ([`Kind::parse_publico`]).
    Consultas,
    /// Os acórdãos de tribunal administrativo — o TARF no RS, o TAT em SC. Chamava-se `tarf` até
    /// 05/12/2026 (docs/ESTUDO-renomear-tarf-acordaos.md); o nome antigo só vale como apelido na
    /// borda pública ([`Kind::parse_publico`]).
    Acordaos,
}

impl Kind {
    /// Todas as coleções, na ordem de exibição. Existe para que quem itera não redigite a lista —
    /// acrescentar uma variante acima a inclui em todos os laços de uma vez.
    pub const TODOS: [Kind; 5] = [
        Kind::Servicos,
        Kind::Faqs,
        Kind::Legislacao,
        Kind::Consultas,
        Kind::Acordaos,
    ];

    /// O nome da coleção. **É o mesmo string em todos os papéis**, de propósito: o subdiretório da
    /// árvore (`docs/<kind>/`), o sufixo da coleção vetorial (`<id>-<kind>`), o nome do pack, o
    /// parâmetro da rota `/v1/{kind}/list`, o rótulo do `registry.toml` e o argumento da CLI.
    ///
    /// Essa unificação é doutrina antiga do projeto (ver `corpus::Collection::kind`).
    ///
    /// `const fn` para que consts de outros crates possam ser definidas a partir dela — é o que
    /// permite o MCP declarar `const KIND: &str = Kind::Consultas.as_str()` em vez de repetir o
    /// literal.
    pub const fn as_str(self) -> &'static str {
        match self {
            Kind::Servicos => "servicos",
            Kind::Faqs => "faqs",
            Kind::Legislacao => "legislacao",
            Kind::Consultas => "consultas",
            Kind::Acordaos => "acordaos",
        }
    }

    /// Como UM documento desta coleção é rotulado no bloco de contexto RAG
    /// (`## documento {i}: {rotulo}` — D-MARC-2). Singular: rotula um documento, não a coleção.
    pub fn rotulo(self) -> &'static str {
        match self {
            Kind::Servicos => "Serviço",
            Kind::Faqs => "FAQ",
            Kind::Legislacao => "Legislação",
            // O genérico: cada entidade declara o seu ("Parecer" no RS, "Consulta COPAT" em SC), e
            // quem o põe é o `EntityConfig::rotulo` do servidor (D-CON-5).
            Kind::Consultas => "Consulta",
            // Sem o tribunal: ele é da entidade ("Acórdão TARF" no RS, "Acórdão TAT" em SC), e quem o
            // põe é o `EntityConfig::rotulo` do servidor.
            Kind::Acordaos => "Acórdão",
        }
    }

    /// Como os documentos são chamados no plural, para relatórios e contagens ("372 consultas",
    /// "3800 acórdãos"). Não é derivável do [`Kind::rotulo`] em português.
    pub fn plural(self) -> &'static str {
        match self {
            Kind::Servicos => "serviços",
            Kind::Faqs => "perguntas frequentes",
            Kind::Legislacao => "perguntas de legislação",
            Kind::Consultas => "consultas",
            Kind::Acordaos => "acórdãos",
        }
    }

    /// Título de exibição da coleção — o que vai no README da pasta do bundle e nos cabeçalhos.
    /// Difere do [`Kind::rotulo`] porque ali se nomeia um documento e aqui, o acervo inteiro.
    pub fn titulo(self) -> &'static str {
        match self {
            Kind::Servicos => "Serviços",
            Kind::Faqs => "Perguntas Frequentes",
            Kind::Legislacao => "Legislação",
            // O nome que o usuário lê no menu e na aba (D-CON-5): "consulta", sozinho, já é a
            // pergunta feita ao chat.
            Kind::Consultas => "Consultas Formais",
            Kind::Acordaos => "Acórdãos",
        }
    }

    /// Verdadeiro para as coleções de **jurisprudência** — as que prometem uma seção `## resumo` em
    /// cada `.md` e cujo `text_to_embed` fica cego sem ela (D-FMT-7).
    ///
    /// É também o teste de "é jurisprudência?" usado pelo subcomando `indice`, que só deriva índice
    /// leve para estas. Serviços, faqs e legislação nunca têm `## resumo`, e isso é estado normal
    /// deles — nas três o documento inteiro já é a resposta.
    pub fn exige_resumo(self) -> bool {
        match self {
            Kind::Consultas | Kind::Acordaos => true,
            Kind::Servicos | Kind::Faqs | Kind::Legislacao => false,
        }
    }

    /// O pack desta coleção é atualizado **incrementalmente** (só o que mudou é re-vetorizado), ou
    /// reescrito por inteiro a cada rodada? (D-INC-8)
    ///
    /// A política acompanha a doutrina de árvore que a coleção já segue, e por isso mora aqui e não
    /// numa flag de operação: entidade nova herda a política certa pela coleção, sem ninguém para
    /// errar o parâmetro.
    ///
    /// | família | árvore | remoção/pack |
    /// | --- | --- | --- |
    /// | jurisprudência (`consultas`, `acordaos`) | append-only | **incremental** |
    /// | mutáveis/curadas (`servicos`, `faqs`, `legislacao`) | delete + rebuild | **reset + total, sempre** |
    ///
    /// Serviços e faqs são rescrapeados e reconstruídos por inteiro a cada rodada: são poucos
    /// registros, mudam muito no portal, e detectar com segurança o que foi RETIRADO de lá é
    /// complexo. Reconstruir do zero é mais simples e mais seguro que diferenciar — a mesma razão
    /// pela qual a árvore delas já é delete + rebuild. Legislação chega pelo outro lado e à mesma
    /// política (D-LEG-5): é coleção pequena e AUTORADA fora do app, regerada em lote por lei.
    ///
    /// **O que esta flag NÃO decide** (D-REU-1): o reaproveitamento de vetor por `key_hash`, que
    /// vale para todas as coleções e responde só à identidade de embedding. Aqui mora a política
    /// de REMOÇÃO — `reset` nas mutáveis, órfãos com portão humano na jurisprudência — e nada
    /// além dela.
    pub fn pack_incremental(self) -> bool {
        match self {
            Kind::Consultas | Kind::Acordaos => true,
            Kind::Servicos | Kind::Faqs | Kind::Legislacao => false,
        }
    }

    /// A árvore desta coleção tem **um nível de subpastas** (`docs/<kind>/<subpasta>/*.md`), ou é
    /// plana? (D-LEG-3)
    ///
    /// Verdadeiro só para [`Kind::Legislacao`], onde a subpasta é uma lei: o acervo de uma entidade
    /// tem N leis, e uma árvore plana misturaria os pares P/R de todas elas num diretório só.
    ///
    /// Mora aqui, e não numa flag de operação, pelo mesmo motivo do [`Kind::pack_incremental`]: é
    /// política da COLEÇÃO. Quem lê a árvore pergunta ao `Kind` e acerta sem parâmetro para errar;
    /// as demais continuam planas e a leitura delas não muda em nada.
    pub fn arvore_com_subpastas(self) -> bool {
        match self {
            Kind::Legislacao => true,
            Kind::Servicos | Kind::Faqs | Kind::Consultas | Kind::Acordaos => false,
        }
    }

    /// `None` para nome desconhecido — o chamador erra alto em vez de adivinhar a coleção.
    pub fn parse(s: &str) -> Option<Self> {
        Kind::TODOS.into_iter().find(|k| k.as_str() == s)
    }

    /// O [`Kind::parse`] da **borda pública** — o `colecao` do MCP e a rota `/v1/{kind}/list` —, que
    /// aceita também os nomes antigos de [`APELIDOS`], para não quebrar quem já os usa (D-ACO-2,
    /// D-CON-3). Por dentro, só vale o nome novo: a CLI, o registry e a árvore usam o `parse`.
    pub fn parse_publico(s: &str) -> Option<Self> {
        match APELIDOS.iter().find(|(antigo, _)| *antigo == s) {
            Some(&(_, kind)) => Some(kind),
            None => Kind::parse(s),
        }
    }
}

/// Os nomes antigos de coleção, cada um com a coleção que ele nomeia hoje. Aceitos só na borda
/// pública ([`Kind::parse_publico`]) até [`PRAZO_APELIDOS`], e saem num PR próprio depois dele:
/// `tarf` → `acordaos` (05/12/2026, D-ACO-2, docs/ESTUDO-renomear-tarf-acordaos.md) e `pareceres` →
/// `consultas` (12/2026, D-CON-3, docs/ESTUDO-Pareceres-Rename.md).
pub const APELIDOS: [(&str, Kind); 2] = [("tarf", Kind::Acordaos), ("pareceres", Kind::Consultas)];

/// Até quando os [`APELIDOS`] seguem aceitos, em convivência com os nomes novos — um prazo só para
/// os dois (D-ACO-2, decidida em 06/12/2026; D-CON-3, em 12/12/2026). A aba MCP da UI
/// (`McpList.tsx`) e os manuais anunciam a MESMA data.
pub const PRAZO_APELIDOS: &str = "31/03/2027";

/// O aviso de transição para quem chamou a borda pública com um nome antigo — o `colecao` do MCP, o
/// `{kind}` da rota `/v1/{kind}/list`, o `kind` do `/v1/retrieve`. `None` para qualquer outro nome.
/// Quem lê a resposta é, em geral, uma IA: o texto diz o que trocar e até quando, para ela agir ou
/// repassar ao usuário.
pub fn aviso_apelido(nome: &str) -> Option<String> {
    let &(antigo, kind) = APELIDOS.iter().find(|(antigo, _)| *antigo == nome)?;
    let novo = kind.as_str();
    Some(format!(
        "AVISO: a coleção \"{antigo}\" agora se chama \"{novo}\". O nome antigo segue aceito, \
         com o mesmo resultado, até {PRAZO_APELIDOS}; depois dessa data, será recusado. \
         Troque \"{antigo}\" por \"{novo}\" nas suas chamadas e, se for o caso, nas instruções \
         ou na configuração do seu assistente."
    ))
}

impl std::fmt::Display for Kind {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn todos_cobre_as_cinco_e_o_parse_e_inverso_do_as_str() {
        assert_eq!(Kind::TODOS.len(), 5);
        for k in Kind::TODOS {
            assert_eq!(Kind::parse(k.as_str()), Some(k), "{k}");
        }
    }

    #[test]
    fn serializa_com_o_mesmo_texto_do_as_str() {
        // Um segundo nome para a mesma coisa (`"Acordaos"` vs `"acordaos"`) daria dois vocabulários.
        for k in Kind::TODOS {
            let json = serde_json::to_string(&k).unwrap();
            assert_eq!(json, format!("\"{}\"", k.as_str()), "{k}");
            assert_eq!(serde_json::from_str::<Kind>(&json).unwrap(), k);
        }
    }

    #[test]
    fn nome_desconhecido_e_none() {
        // O ponto do `parse`: nome errado não vira coleção nenhuma. `tarf` e `pareceres` são os nomes
        // antigos dos acórdãos e das consultas — por dentro eles não valem mais —, e `services` é a
        // grafia inglesa que saiu do vocabulário.
        for nome in [
            "tarf",
            "pareceres",
            "acordao",
            "services",
            "notas",
            "TARF",
            "",
            " acordaos",
        ] {
            assert_eq!(Kind::parse(nome), None, "{nome:?}");
        }
    }

    #[test]
    fn a_borda_publica_aceita_os_nomes_antigos() {
        // D-ACO-2 e D-CON-3: o MCP e a rota seguem entendendo `tarf` e `pareceres` na transição.
        assert_eq!(Kind::parse_publico("tarf"), Some(Kind::Acordaos));
        assert_eq!(Kind::parse_publico("acordaos"), Some(Kind::Acordaos));
        assert_eq!(Kind::parse_publico("pareceres"), Some(Kind::Consultas));
        assert_eq!(Kind::parse_publico("consultas"), Some(Kind::Consultas));
        // O apelido é só ele: nada de caixa diferente nem espaço.
        assert_eq!(Kind::parse_publico("TARF"), None);
        assert_eq!(Kind::parse_publico("Pareceres"), None);
        assert_eq!(Kind::parse_publico("tat"), None);
        assert_eq!(Kind::parse_publico("parecer"), None);
    }

    #[test]
    fn so_os_apelidos_recebem_o_aviso_de_transicao() {
        // D-ACO-2 (06/12/2026) e D-CON-3 (12/12/2026): quem usa um nome antigo é avisado da troca
        // e do prazo, em toda borda — cada um com o SEU nome novo.
        for (antigo, novo) in [("tarf", "acordaos"), ("pareceres", "consultas")] {
            let aviso = aviso_apelido(antigo).expect("o apelido leva aviso");
            assert!(aviso.starts_with("AVISO:"), "{aviso}");
            assert!(
                aviso.contains(&format!("\"{antigo}\" agora se chama \"{novo}\"")),
                "ensina o nome novo: {aviso}"
            );
            assert!(aviso.contains(PRAZO_APELIDOS), "dá o prazo: {aviso}");
        }
        // Quem já usa o nome novo, ou qualquer outro, não é incomodado.
        for sem_aviso in ["acordaos", "consultas", "TARF", "Pareceres", ""] {
            assert_eq!(aviso_apelido(sem_aviso), None, "{sem_aviso:?}");
        }
    }

    #[test]
    fn os_nomes_sao_distintos_entre_si() {
        // Duas variantes com o mesmo `as_str` fariam o `parse` devolver sempre a primeira, e uma
        // coleção leria a árvore da outra em silêncio.
        let mut nomes: Vec<&str> = Kind::TODOS.iter().map(|k| k.as_str()).collect();
        nomes.sort_unstable();
        nomes.dedup();
        assert_eq!(nomes.len(), 5);
    }

    #[test]
    fn so_a_jurisprudencia_exige_resumo() {
        assert!(Kind::Consultas.exige_resumo());
        assert!(Kind::Acordaos.exige_resumo());
        assert!(!Kind::Servicos.exige_resumo());
        assert!(!Kind::Faqs.exige_resumo());
        assert!(!Kind::Legislacao.exige_resumo());
    }

    #[test]
    fn so_a_legislacao_tem_arvore_com_subpastas() {
        // A regressão que isto pega é a pior das duas direções: leitura recursiva ligada numa
        // coleção plana varre o que não é dela; desligada na legislação, a árvore inteira some.
        assert!(Kind::Legislacao.arvore_com_subpastas());
        for k in Kind::TODOS {
            if k != Kind::Legislacao {
                assert!(!k.arvore_com_subpastas(), "{k}");
            }
        }
    }

    #[test]
    fn a_familia_curada_reconstroi_o_pack_por_inteiro() {
        // Legislação entra na família de servicos/faqs (D-LEG-5), não na da jurisprudência: pack
        // incremental sobre uma coleção autorada guardaria vetor de par P/R que já não existe.
        assert!(!Kind::Legislacao.pack_incremental());
        assert!(Kind::Consultas.pack_incremental());
        assert!(Kind::Acordaos.pack_incremental());
    }

    #[test]
    fn rotulo_e_titulo_nao_caem_no_nome_cru() {
        // A regressão que isto pega: variante nova entrando sem passar pelos `match` de texto, e o
        // README saindo com "acordaos/ — 3800 documentos (acordaos)".
        for k in Kind::TODOS {
            assert_ne!(k.rotulo(), k.as_str(), "{k}");
            assert_ne!(k.titulo(), k.as_str(), "{k}");
        }
        // O `plural` fica de fora do laço: em `consultas` ele COINCIDE com o nome da coleção, e é
        // assim mesmo — o nome já é o plural. Os outros três são conferidos um a um.
        assert_eq!(Kind::Consultas.plural(), Kind::Consultas.as_str());
        assert_eq!(Kind::Acordaos.plural(), "acórdãos");
        assert_eq!(Kind::Servicos.plural(), "serviços");
        assert_eq!(Kind::Faqs.plural(), "perguntas frequentes");
        assert_eq!(Kind::Legislacao.plural(), "perguntas de legislação");
    }
}
