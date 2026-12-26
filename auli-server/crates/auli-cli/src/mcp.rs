//! Face MCP do Auli — servidor Model Context Protocol sobre o MESMO motor do chat.
//!
//! Sete ferramentas (D-MCP-7, ampliada três vezes), pensadas para a IA de um
//! auditor/analista fiscal e para o atendimento ao contribuinte:
//!   - `listar_entidades`          — o que cada UF tem indexado (as cinco coleções)
//!   - `buscar_consultas`          — busca semântica nas consultas; metadados + sinopse + link
//!   - `obter_consulta`            — corpo integral de UMA consulta, pelo número exato
//!   - `buscar_acordaos`           — idem, nos acórdãos do tribunal administrativo
//!   - `obter_acordao`             — idem, corpo integral de UM acórdão
//!   - `consultar_servicos_faqs`   — serviços + FAQs no MESMO bloco de contexto do chat
//!   - `buscar_legislacao`         — pares pergunta/resposta de lei, no MESMO bloco do tipo 4
//!
//! **E duas obsoletas, até [`kind::PRAZO_APELIDOS`]** (D-CON-2): `buscar_pareceres` e
//! `obter_parecer`, os nomes de antes do rename da coleção `pareceres` → `consultas`. Seguem com o
//! `colecao` de sempre (consultas por padrão, ou acórdãos) e o mesmo resultado, e cada chamada a
//! elas traz, num segundo bloco, o aviso da troca — o mecanismo do apelido `tarf`.
//!
//! **Por que a legislação ganhou ferramenta própria e não um valor de `colecao`** (D-LEG-14,
//! reaberta em 20/08/2026): as ferramentas de jurisprudência devolvem `JurisprudenciaHit`, que é
//! `{numero, assunto, resumo, link}`. Um par de legislação não tem número — a identidade dele é a
//! pergunta — e não tem resumo (a coleção não promete `## resumo`, D-LEG-11). Três dos quatro
//! campos sairiam vazios ou inventados, e o `obter_consulta`, que busca pelo número exato, não
//! teria o que receber. Some-se que `search_jurisprudencia` carrega
//! `debug_assert!(kind.exige_resumo())`. A legislação segue o OUTRO caminho, o dos serviços e
//! FAQs: payload `DocumentoPack` → `rag::blocos` → bloco de contexto pronto.
//!
//! Privacidade (D-MCP-5): a pergunta é embedada localmente e NUNCA sai do processo; nenhum LLM
//! externo é chamado neste caminho; o tracing registra só metadados.

use std::sync::Arc;
use std::time::Instant;

use rmcp::{
    ErrorData as McpError, ServerHandler,
    handler::server::{router::tool::ToolRouter, wrapper::Parameters},
    model::*,
    schemars, tool, tool_handler, tool_router,
};

use auli_anon::{Anonimizador, TEXTO_FALLBACK_ERRO};
use auli_contract::Kind;
use auli_contract::kind;
use auli_core::corpus::{FAQS, LEGISLACAO, SERVICES};
use auli_retrieval::{Engine, JurisprudenciaHit};

use crate::rag::TemposConsulta;
use crate::{entities, rag};

/// Teto de top_k das buscas MCP (mesmo racional do /v1/retrieve).
const MAX_TOP_K: usize = 20;
const DEFAULT_TOP_K: usize = 5;

/// Kind das consultas — o único que a v1 expunha por MCP (D-MCP-7), então como `pareceres`.
const KIND_CONSULTAS: &str = Kind::Consultas.as_str();

/// Kinds da consulta Serviços+FAQs — a mesma dupla do tipo `ServicosFaqs` do chat.
const KIND_SERVICOS: &str = Kind::Servicos.as_str();
const KIND_FAQS: &str = Kind::Faqs.as_str();

/// Kind dos acórdãos (TARF no RS, TAT em SC) — a coleção opcional das ferramentas de
/// jurisprudência (D-A6).
const KIND_ACORDAOS: &str = Kind::Acordaos.as_str();

/// Kind dos pares P/R de legislação — a quinta coleção, exposta pelo `buscar_legislacao`.
const KIND_LEGISLACAO: &str = Kind::Legislacao.as_str();

/// Kinds que o `listar_entidades` reporta, na ordem de exibição: primeiro o que INTERPRETA a norma
/// (consultas, acórdãos), depois a NORMA (legislação), depois o atendimento (serviços, FAQs). Kind com
/// zero documentos é omitido da linha, então incluir a legislação não polui as 26 UFs que não a
/// têm.
const KINDS_LISTADOS: [&str; 5] = [
    KIND_CONSULTAS,
    KIND_ACORDAOS,
    KIND_LEGISLACAO,
    KIND_SERVICOS,
    KIND_FAQS,
];

/// Resolve o parâmetro opcional `colecao` das ferramentas obsoletas (`buscar_pareceres`,
/// `obter_parecer`) — as novas não o têm: o nome da ferramenta já fixa a coleção.
///
/// **Ausente ⇒ `consultas`** — é o que mantém o cliente MCP antigo funcionando: ele nunca manda o
/// campo, e continua consultando exatamente o que consultava. Nome fora da jurisprudência
/// (inclusive `servicos`, que é coleção legítima mas de outra natureza) é erro de parâmetro, não
/// fallback silencioso para o padrão.
///
/// É borda pública: aceita também `tarf` e `pareceres`, os nomes antigos, durante a transição
/// ([`Kind::parse_publico`], D-ACO-2, D-CON-3).
fn resolver_colecao(colecao: Option<&str>) -> Result<Kind, McpError> {
    let nome = colecao.map(str::trim).filter(|s| !s.is_empty());
    let Some(nome) = nome else {
        return Ok(Kind::Consultas);
    };
    Kind::parse_publico(nome)
        .filter(|k| k.exige_resumo())
        .ok_or_else(|| McpError::invalid_params(erro_colecao_invalida(nome), None))
}

/// O aviso de transição quando o `colecao` é o nome antigo — [`kind::aviso_apelido`], o MESMO texto
/// das rotas HTTP. Aparado como no [`resolver_colecao`], para valer para o mesmo valor aceito.
fn aviso_apelido(colecao: Option<&str>) -> Option<String> {
    colecao.map(str::trim).and_then(kind::aviso_apelido)
}

/// O aviso de quem chamou uma ferramenta obsoleta (D-CON-2): o nome novo, que depende da coleção
/// consultada (`buscar_pareceres` com `colecao: "acordaos"` vira `buscar_acordaos`), e o prazo.
/// Mesmo tom do [`kind::aviso_apelido`]: quem lê é, em geral, uma IA.
fn aviso_ferramenta_obsoleta(antiga: &str, nova: &str) -> String {
    format!(
        "AVISO: a ferramenta \"{antiga}\" agora se chama \"{nova}\". O nome antigo segue \
         aceito, com o mesmo resultado, até {}; depois dessa data, será removido. Troque \
         \"{antiga}\" por \"{nova}\" nas suas chamadas e, se for o caso, nas instruções ou na \
         configuração do seu assistente.",
        kind::PRAZO_APELIDOS
    )
}

/// Os avisos de uma chamada a ferramenta obsoleta: o da ferramenta, sempre, e o do `colecao`, se
/// ele também usou um nome antigo — num texto só, para ir num bloco só.
fn avisos_da_obsoleta(antiga: &str, nova: &str, colecao: Option<&str>) -> Option<String> {
    let ferramenta = aviso_ferramenta_obsoleta(antiga, nova);
    Some(match aviso_apelido(colecao) {
        Some(do_nome) => format!("{ferramenta}\n\n{do_nome}"),
        None => ferramenta,
    })
}

/// A ferramenta nova que substitui a obsoleta, para a coleção resolvida.
fn substituta(
    colecao: Kind,
    de_consultas: &'static str,
    de_acordaos: &'static str,
) -> &'static str {
    match colecao {
        Kind::Acordaos => de_acordaos,
        _ => de_consultas,
    }
}

/// O resultado de uma ferramenta de jurisprudência: o texto e, se a chamada usou um nome antigo, o
/// aviso num SEGUNDO bloco — o primeiro segue sendo só o JSON, para quem o lê como dado.
fn com_aviso(texto: String, aviso: Option<String>) -> CallToolResult {
    let mut blocos = vec![ContentBlock::text(texto)];
    blocos.extend(aviso.map(ContentBlock::text));
    CallToolResult::success(blocos)
}

/// Mensagem de erro com o aviso do apelido ao fim, quando a chamada o usou.
fn erro_com_aviso(mensagem: String, aviso: &Option<String>) -> String {
    match aviso {
        Some(a) => format!("{mensagem}\n\n{a}"),
        None => mensagem,
    }
}

/// Um item da lista que as buscas de jurisprudência devolvem: o documento e, só nos que vieram do
/// grafo, a marca `relacionado_por_grafo: true`. Nos da busca o campo não aparece — a saída das UFs
/// sem grafo, e a dos acórdãos, fica byte a byte a de antes.
#[derive(serde::Serialize)]
struct ItemBusca<'a> {
    #[serde(flatten)]
    documento: &'a JurisprudenciaHit,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    relacionado_por_grafo: bool,
}

/// A saída da busca: os resultados, na ordem do score, e depois deles as consultas relacionadas
/// por grafo, na ordem do grafo.
fn saida_da_busca(
    hits: &[JurisprudenciaHit],
    relacionados: &[JurisprudenciaHit],
) -> serde_json::Result<String> {
    let itens: Vec<ItemBusca> = hits
        .iter()
        .map(|documento| ItemBusca {
            documento,
            relacionado_por_grafo: false,
        })
        .chain(relacionados.iter().map(|documento| ItemBusca {
            documento,
            relacionado_por_grafo: true,
        }))
        .collect();
    serde_json::to_string_pretty(&itens)
}

/// Os argumentos do `buscar_consultas`: o `colecao` não existe — o nome da ferramenta já o fixa.
#[derive(Debug, serde::Deserialize, schemars::JsonSchema)]
pub struct BuscarConsultasArgs {
    /// Sigla da UF em minúsculas (ex.: "rs", "sc", "sp", "pr", "rj"). Use `listar_entidades` para
    /// ver as disponíveis.
    pub uf: String,
    /// Pergunta ou tema em linguagem natural (ex.: "crédito de ICMS na aquisição de energia
    /// elétrica pela indústria").
    pub pergunta: String,
    /// Quantos resultados da busca devolver (1 a 20; padrão 5). As consultas relacionadas por
    /// grafo, onde houver, vêm além deles.
    #[serde(default)]
    pub top_k: Option<usize>,
}

/// Os argumentos do `buscar_pareceres`, a ferramenta obsoleta (D-CON-2): os de sempre, com o
/// `colecao` — quem a usa a usa como sempre usou.
#[derive(Debug, serde::Deserialize, schemars::JsonSchema)]
pub struct BuscarPareceresArgs {
    /// Sigla da UF em minúsculas (ex.: "rs", "sc", "sp", "pr"). Use `listar_entidades` para ver
    /// as disponíveis.
    pub uf: String,
    /// Pergunta ou tema em linguagem natural (ex.: "crédito de ICMS na aquisição de energia
    /// elétrica pela indústria").
    pub pergunta: String,
    /// Quantos resultados devolver (1 a 20; padrão 5).
    #[serde(default)]
    pub top_k: Option<usize>,
    /// Acervo a consultar: "consultas" (padrão) ou "acordaos" (acórdãos do tribunal administrativo
    /// estadual — TARF no RS, TAT em SC, CCRF no PR, TIT em SP, CCMG em MG, TATE em PE, CCMT em MT, CERF no ES,
    /// TAT em MS, TARF no DF, CONSEF na BA —, disponível só onde
    /// `listar_entidades` o reporta). Os nomes antigos "pareceres" e "tarf" ainda são aceitos até
    /// 31/03/2027, com um aviso na resposta.
    #[serde(default)]
    pub colecao: Option<String>,
}

#[derive(Debug, serde::Deserialize, schemars::JsonSchema)]
pub struct ConsultarServicosFaqsArgs {
    /// Sigla da UF em minúsculas (ex.: "rs", "sp"). Use `listar_entidades` para ver as
    /// disponíveis.
    pub uf: String,
    /// Pergunta em linguagem natural, como um contribuinte faria (ex.: "como emitir a segunda
    /// via da guia do IPVA?").
    pub pergunta: String,
}

#[derive(Debug, serde::Deserialize, schemars::JsonSchema)]
pub struct BuscarLegislacaoArgs {
    /// Sigla da UF em minúsculas (ex.: "rs"). Use `listar_entidades` para ver quais têm
    /// legislação indexada.
    pub uf: String,
    /// Pergunta em linguagem natural sobre a norma (ex.: "qual a alíquota de IPVA para
    /// locadoras?", "quando a empresa é excluída do Simples Nacional?").
    pub pergunta: String,
}

/// Os argumentos do `obter_consulta`: o `colecao` não existe — o nome da ferramenta já o fixa.
#[derive(Debug, serde::Deserialize, schemars::JsonSchema)]
pub struct ObterConsultaArgs {
    /// Sigla da UF em minúsculas (ex.: "sc").
    pub uf: String,
    /// Número EXATO como devolvido por `buscar_consultas` (ex.: "CONSULTA COPAT nº 0091/17").
    pub numero: String,
}

/// Os argumentos do `obter_parecer`, a ferramenta obsoleta (D-CON-2), com o `colecao` de sempre.
#[derive(Debug, serde::Deserialize, schemars::JsonSchema)]
pub struct ObterParecerArgs {
    /// Sigla da UF em minúsculas (ex.: "sc").
    pub uf: String,
    /// Número EXATO como devolvido por `buscar_pareceres` (ex.: "CONSULTA COPAT nº 0091/17").
    pub numero: String,
    /// Acervo do documento: "consultas" (padrão) ou "acordaos". Use o MESMO valor da busca que
    /// devolveu este número. Os nomes antigos "pareceres" e "tarf" ainda são aceitos até
    /// 31/03/2027, com um aviso na resposta.
    #[serde(default)]
    pub colecao: Option<String>,
}

/// Os argumentos do `buscar_acordaos`: os do `buscar_consultas`, que o nome da ferramenta fixa
/// (06/12/2026: a IA que procura "acórdãos" acha a ferramenta pelo nome).
#[derive(Debug, serde::Deserialize, schemars::JsonSchema)]
pub struct BuscarAcordaosArgs {
    /// Sigla da UF em minúsculas (ex.: "rs", "sc"). Use `listar_entidades` para ver quais têm
    /// acórdãos.
    pub uf: String,
    /// Pergunta ou tema em linguagem natural (ex.: "glosa de créditos de ICMS por documento
    /// inidôneo").
    pub pergunta: String,
    /// Quantos resultados devolver (1 a 20; padrão 5).
    #[serde(default)]
    pub top_k: Option<usize>,
}

/// Os argumentos do `obter_acordao`: os do `obter_consulta`.
#[derive(Debug, serde::Deserialize, schemars::JsonSchema)]
pub struct ObterAcordaoArgs {
    /// Sigla da UF em minúsculas (ex.: "rs").
    pub uf: String,
    /// Número EXATO como devolvido por `buscar_acordaos` (ex.: "ACÓRDÃO 727/25").
    pub numero: String,
}

#[derive(Clone)]
pub struct AuliMcp {
    engine: Arc<Engine>,
    /// Usado SÓ para produzir a seção `PERGUNTA (ANONIMIZADA)` do registro de auditoria. Este
    /// caminho não chama LLM externo (D-MCP-5), então não há texto a proteger na saída — o par
    /// original/anonimizada existe pelo mesmo motivo do chat: auditar o que o `auli-anon` deixa
    /// passar (§7.0 do `auli_operations.md`).
    anonimizador: Arc<Anonimizador>,
    tool_router: ToolRouter<AuliMcp>,
}

#[tool_router]
impl AuliMcp {
    pub fn new(engine: Arc<Engine>, anonimizador: Arc<Anonimizador>) -> Self {
        Self {
            engine,
            anonimizador,
            tool_router: Self::tool_router(),
        }
    }

    /// Grava o registro de auditoria de uma chamada MCP pelo **mesmo caminho do chat**: mesmo
    /// diretório (`$AULI_LOG_DIR`), mesmas permissões (0700/0600), mesmo formato — sem a seção
    /// `RESPOSTA`, que aqui não existe (nenhum LLM é chamado; quem redige é o assistente do
    /// usuário).
    ///
    /// **O que NÃO é registrado, por construção:** nome, IP, sessão ou qualquer identificador de
    /// quem chamou. O registro é `pergunta + horário + o que foi devolvido` — a mesma doutrina da
    /// §7.0, que troca privacidade-no-disco por auditabilidade, com os controles compensatórios
    /// de acesso e retenção.
    ///
    /// Falha de gravação **não derruba a chamada**: é uma API pública somente-leitura, e recusar
    /// uma consulta porque o disco falhou seria pior que perder um registro. Desde 09/08/2026 o
    /// chat segue a MESMA regra (D-LOG-2) — antes ele propagava o erro, e a divergência, que este
    /// comentário registrava como deliberada, acabava entregando o texto do erro de I/O ao usuário
    /// como se fosse a resposta do assistente.
    ///
    /// O UUID que o `log_question` devolve é ignorado aqui: o MCP não tem por onde entregá-lo a
    /// quem chamou (D-LOG-2 o mantém fora do escopo). O que importa nesta face é o outro efeito de
    /// D-LOG-1 — o nome de arquivo único, que impede duas chamadas do mesmo segundo de se
    /// misturarem num só registro.
    ///
    /// `aderencia` é a seção de proximidade já montada (vazia quando a chamada não fez busca
    /// vetorial — só o `obter_consulta`/`obter_acordao`, que vão pelo número).
    fn registrar(
        &self,
        uf: &str,
        ferramenta: &str,
        pergunta: &str,
        aderencia: &str,
        devolvido: &str,
        tempos: TemposConsulta,
    ) {
        let anonimizada = match self.anonimizador.anonimizar(pergunta) {
            Ok(a) => a.texto,
            Err(e) => {
                tracing::warn!("anonimização falhou no log MCP: {e}");
                TEXTO_FALLBACK_ERRO.to_string()
            }
        };
        if let Err(e) = rag::log_question(&rag::RegistroConsulta {
            entidade: uf,
            tipo: &format!("mcp:{ferramenta}"),
            original: pergunta,
            sanitizada: &anonimizada,
            answer: None, // sem LLM neste caminho
            aderencia,
            triagem: None, // a triagem é só do chat
            rag: devolvido,
            tempos,
        }) {
            tracing::warn!("falha ao gravar o log da chamada MCP: {e}");
        }
    }

    /// O miolo das buscas de jurisprudência — `buscar_consultas`, `buscar_acordaos` e a obsoleta
    /// `buscar_pareceres` chegam aqui com a coleção já resolvida. `ferramenta` é o nome que vai ao log e ao registro.
    async fn buscar(
        &self,
        ferramenta: &str,
        uf: &str,
        pergunta: &str,
        top_k: Option<usize>,
        colecao: Kind,
        aviso: Option<String>,
    ) -> Result<CallToolResult, McpError> {
        let uf = uf.trim().to_lowercase();

        // Guarda ANTES do embed, e pelo teste CERTO: com o `load_all` do auli-cli, toda entidade
        // registrada tem store de cada kind (possivelmente VAZIO), então `store().is_some()` não
        // distingue nada. `entidades_com` exige store não-vazio = "tem acervo de verdade".
        // De quebra, este caminho de erro fica testável sem carregar o modelo.
        if !self.engine.entidades_com(colecao.as_str()).contains(&uf) {
            return Err(McpError::invalid_params(
                erro_com_aviso(erro_uf_sem_acervo(&uf, colecao), &aviso),
                None,
            ));
        }

        let top_k = top_k.unwrap_or(DEFAULT_TOP_K).clamp(1, MAX_TOP_K);
        let engine = self.engine.clone();
        let pergunta_busca = pergunta.to_string();
        let uf2 = uf.clone();

        // Embed + scan são CPU-bound: fora do runtime async (mesma disciplina das outras faces).
        let t = Instant::now();
        let (hits, relacionados) = tokio::task::spawn_blocking(move || {
            engine
                .search_jurisprudencia(&uf2, colecao, &pergunta_busca, top_k, 0, f32::INFINITY)
                .map(|hits| {
                    // A expansão por grafo do chat, com os mesmos limites — e, como lá, só nas
                    // consultas (o índice de dispositivos é derivado da árvore de consultas). Aqui
                    // em metadados: o corpo, quem quiser, pede ao `obter_consulta`. UF sem
                    // `dispositivos-index.json` devolve vazio, e a saída fica a de antes.
                    let relacionados = if colecao == Kind::Consultas {
                        let seeds: Vec<String> = hits.iter().map(|h| h.numero.clone()).collect();
                        engine.relacionados_por_grafo(
                            &uf2,
                            &seeds,
                            rag::MAX_RELACIONADOS,
                            rag::MIN_DISPOSITIVOS_COMUNS,
                        )
                    } else {
                        Vec::new()
                    };
                    (hits, relacionados)
                })
        })
        .await
        .map_err(|e| McpError::internal_error(e.to_string(), None))?
        // `ColecaoAusente` é inalcançável aqui (guarda acima); o que restar é interno de verdade.
        .map_err(|e| McpError::internal_error(e.to_string(), None))?;

        // D-MCP-5: só metadados no log — nunca o texto da pergunta.
        let ms = t.elapsed().as_millis() as u64;
        tracing::info!(uf = %uf, colecao = %colecao, top_k, hits = hits.len(),
            relacionados = relacionados.len(), ms, "mcp {ferramenta}");

        // JSON estruturado no content de texto: é o formato que assistentes consomem melhor.
        let json = saida_da_busca(&hits, &relacionados)
            .map_err(|e| McpError::internal_error(e.to_string(), None))?;
        // `search_jurisprudencia` funde embed + varredura, então o split não existe aqui: o tempo vai
        // inteiro em `retrieve_ms` (rotulado "retrieve+montagem" na linha TEMPOS).
        // O JSON devolvido já carrega o score de cada documento; a seção é montada assim mesmo para
        // que o registro tenha o MESMO formato nas ferramentas e no chat — inclusive a linha
        // "consulta relacionada" das que vieram do grafo.
        let mut itens = rag::aderencia(
            &colecao.rotulo().to_lowercase(),
            hits.iter().map(|h| h.score),
        );
        itens.extend(rag::aderencia(
            rag::ROTULO_ADERENCIA_RELACIONADA,
            relacionados.iter().map(|_| None),
        ));
        let aderencia = rag::montar_aderencia(&itens);
        self.registrar(
            &uf,
            ferramenta,
            pergunta,
            &aderencia,
            &json,
            TemposConsulta {
                retrieve_ms: ms,
                total_ms: ms,
                ..Default::default()
            },
        );
        Ok(com_aviso(json, aviso))
    }

    /// O miolo da leitura pelo número — `obter_consulta`, `obter_acordao` e a obsoleta
    /// `obter_parecer`.
    async fn obter(
        &self,
        ferramenta: &str,
        uf: &str,
        numero: &str,
        colecao: Kind,
        aviso: Option<String>,
    ) -> Result<CallToolResult, McpError> {
        let uf = uf.trim().to_lowercase();

        // Mesma guarda da busca, pelo mesmo motivo.
        if !self.engine.entidades_com(colecao.as_str()).contains(&uf) {
            return Err(McpError::invalid_params(
                erro_com_aviso(erro_uf_sem_acervo(&uf, colecao), &aviso),
                None,
            ));
        }

        let numero_busca = numero.to_string();
        let engine = self.engine.clone();
        let uf2 = uf.clone();

        // I/O de disco + varredura da lista: também fora do runtime.
        let t = Instant::now();
        let achado = tokio::task::spawn_blocking(move || {
            engine.documento_por_numero(&uf2, colecao, &numero_busca)
        })
        .await
        .map_err(|e| McpError::internal_error(e.to_string(), None))?
        .map_err(|e| McpError::internal_error(e.to_string(), None))?;

        tracing::info!(uf = %uf, colecao = %colecao, achou = achado.is_some(),
            ms = t.elapsed().as_millis() as u64, "mcp {ferramenta}");

        let ms = t.elapsed().as_millis() as u64;
        let devolvido = match &achado {
            Some(p) => serde_json::to_string_pretty(p)
                .map_err(|e| McpError::internal_error(e.to_string(), None))?,
            None => erro_numero_nao_achado(numero, &uf, colecao),
        };
        // Aqui a "pergunta" é o número pedido — é o que o usuário digitou nesta chamada.
        self.registrar(
            &uf,
            ferramenta,
            numero,
            "", // sem busca vetorial: o documento é achado pelo número exato
            &devolvido,
            TemposConsulta {
                retrieve_ms: ms,
                total_ms: ms,
                ..Default::default()
            },
        );
        Ok(com_aviso(devolvido, aviso))
    }

    #[tool(
        description = "Lista as UFs (secretarias estaduais de Fazenda) com acervo indexado no \
        Auli, informando o que cada uma tem e os totais: consultas tributárias respondidas e \
        acórdãos do tribunal administrativo estadual — TARF no RS, TAT em SC, CCRF no PR, TIT em \
        SP, CCMG em MG, TATE em PE, CCMT em MT, CERF no ES, TAT em MS, TARF no DF, CONSEF na BA (as consultas para `buscar_consultas`/`obter_consulta`, os \
        acórdãos para \
        `buscar_acordaos`/`obter_acordao`), legislação (para `buscar_legislacao`), serviços de \
        atendimento e FAQs (para `consultar_servicos_faqs`)."
    )]
    fn listar_entidades(&self) -> Result<CallToolResult, McpError> {
        let texto = formatar_entidades(&self.engine);
        Ok(CallToolResult::success(vec![ContentBlock::text(texto)]))
    }

    #[tool(
        description = "Busca semântica nas CONSULTAS TRIBUTÁRIAS respondidas de uma UF — a \
        interpretação da legislação pela administração tributária, em resposta à dúvida de um \
        contribuinte (os Pareceres no RS, as Respostas à Consulta Tributária em SP, as Consultas \
        COPAT em SC, as Consultas no PR, as Consultas Tributárias no RJ, as Consultas de \
        Contribuinte em MG, as Resoluções de Consulta em PE, as Informações e Soluções de \
        Consulta em MT, os Pareceres da GEOT em GO). Disponível só nas UFs \
        em que `listar_entidades` reporta consultas. Devolve para cada resultado: número, \
        assunto (ementa), sinopse, link oficial e score de proximidade (menor = mais próximo). \
        Nas UFs com grafo de citações (hoje, o RS), depois dos resultados vêm até 5 consultas \
        RELACIONADAS, marcadas com `relacionado_por_grafo: true` e sem score: as que citam ao \
        menos 2 dos mesmos dispositivos legais (artigo, parágrafo, inciso) dos resultados — \
        conexão jurídica que a busca por sentido pode não ver. NÃO devolve o corpo integral — use \
        `obter_consulta` com o número para lê-lo. Para os acórdãos do tribunal administrativo, \
        use `buscar_acordaos`."
    )]
    async fn buscar_consultas(
        &self,
        Parameters(args): Parameters<BuscarConsultasArgs>,
    ) -> Result<CallToolResult, McpError> {
        self.buscar(
            "buscar_consultas",
            &args.uf,
            &args.pergunta,
            args.top_k,
            Kind::Consultas,
            None,
        )
        .await
    }

    #[tool(
        description = "OBSOLETA — use `buscar_consultas` (ou `buscar_acordaos`, para os \
        acórdãos). Segue aceita, com o mesmo resultado, até 31/03/2027, e cada chamada traz um \
        aviso. Busca semântica na jurisprudência tributária de uma UF: por padrão nas consultas; \
        com `colecao: \"acordaos\"`, nos acórdãos do tribunal administrativo estadual."
    )]
    async fn buscar_pareceres(
        &self,
        Parameters(args): Parameters<BuscarPareceresArgs>,
    ) -> Result<CallToolResult, McpError> {
        let colecao = resolver_colecao(args.colecao.as_deref())?;
        let nova = substituta(colecao, "buscar_consultas", "buscar_acordaos");
        let aviso = avisos_da_obsoleta("buscar_pareceres", nova, args.colecao.as_deref());
        self.buscar(
            "buscar_pareceres",
            &args.uf,
            &args.pergunta,
            args.top_k,
            colecao,
            aviso,
        )
        .await
    }

    #[tool(
        description = "Busca semântica nos ACÓRDÃOS do tribunal administrativo estadual de uma \
        UF — o TARF (Tribunal Administrativo de Recursos Fiscais) no RS, o TAT (Tribunal \
        Administrativo Tributário) em SC, o CCRF (Conselho de Contribuintes e Recursos Fiscais) \
        no PR, o TIT (Tribunal de Impostos e Taxas) em SP, o CCMG (Conselho de Contribuintes do \
        Estado de Minas Gerais) em MG, o TATE (Tribunal Administrativo Tributário do Estado) em \
        PE, o CCMT (Conselho de Contribuintes do Estado de Mato Grosso) em MT, que publica só a \
        ementa, o CERF (Conselho Estadual de Recursos Fiscais) no ES, que publica a ementa e a \
        decisão, o TAT (Tribunal Administrativo Tributário) em MS, que também publica a ementa e a \
        decisão, o TARF (Tribunal Administrativo de Recursos Fiscais) no DF, que também publica a \
        ementa e a decisão, o CONSEF (Conselho de Fazenda Estadual) na BA, com os acórdãos das Câmaras de \
        Julgamento Fiscal —: decisões em recursos de contribuintes, \
        caso a caso, \
        que não valem como norma geral. Disponível só nas UFs em que `listar_entidades` reporta \
        acórdãos. Devolve para cada resultado: número, assunto (ementa), resumo, link oficial e \
        score de proximidade (menor = mais próximo). NÃO devolve o corpo integral — use \
        `obter_acordao` com o número para lê-lo."
    )]
    async fn buscar_acordaos(
        &self,
        Parameters(args): Parameters<BuscarAcordaosArgs>,
    ) -> Result<CallToolResult, McpError> {
        self.buscar(
            "buscar_acordaos",
            &args.uf,
            &args.pergunta,
            args.top_k,
            Kind::Acordaos,
            None,
        )
        .await
    }

    #[tool(
        description = "Devolve o corpo integral de UMA consulta tributária de uma UF, dado o \
        número exato como devolvido por `buscar_consultas`. Inclui assunto, sinopse e link \
        oficial."
    )]
    async fn obter_consulta(
        &self,
        Parameters(args): Parameters<ObterConsultaArgs>,
    ) -> Result<CallToolResult, McpError> {
        self.obter(
            "obter_consulta",
            &args.uf,
            &args.numero,
            Kind::Consultas,
            None,
        )
        .await
    }

    #[tool(
        description = "OBSOLETA — use `obter_consulta` (ou `obter_acordao`, para os acórdãos). \
        Segue aceita, com o mesmo resultado, até 31/03/2027, e cada chamada traz um aviso. \
        Devolve o corpo integral de um documento de jurisprudência de uma UF, dado o número \
        exato; passe o MESMO `colecao` usado na busca — sem ele, procura nas consultas."
    )]
    async fn obter_parecer(
        &self,
        Parameters(args): Parameters<ObterParecerArgs>,
    ) -> Result<CallToolResult, McpError> {
        let colecao = resolver_colecao(args.colecao.as_deref())?;
        let nova = substituta(colecao, "obter_consulta", "obter_acordao");
        let aviso = avisos_da_obsoleta("obter_parecer", nova, args.colecao.as_deref());
        self.obter("obter_parecer", &args.uf, &args.numero, colecao, aviso)
            .await
    }

    #[tool(
        description = "Devolve o corpo integral de UM acórdão do tribunal administrativo estadual \
        de uma UF (TARF no RS, TAT em SC, CCRF no PR, TIT em SP, CCMG em MG, TATE em PE, CCMT em \
        MT, CERF no ES, TAT em MS, TARF no DF, CONSEF na BA), dado o \
        número \
        exato como \
        devolvido por \
        `buscar_acordaos`. Inclui assunto, resumo e link oficial."
    )]
    async fn obter_acordao(
        &self,
        Parameters(args): Parameters<ObterAcordaoArgs>,
    ) -> Result<CallToolResult, McpError> {
        self.obter(
            "obter_acordao",
            &args.uf,
            &args.numero,
            Kind::Acordaos,
            None,
        )
        .await
    }

    #[tool(
        description = "Consulta os serviços de atendimento e as perguntas frequentes (FAQs) \
        de uma UF. Devolve UM bloco de texto com os serviços e FAQs mais próximos da pergunta \
        (até 5 serviços e até 10 FAQs) — o MESMO contexto que o chat do portal Auli usa para \
        responder. Ideal para dúvidas de 'como fazer' do contribuinte (guias, cadastros, \
        certidões, parcelamentos, prazos de atendimento); para fundamentação tributária \
        (interpretação da legislação), prefira `buscar_pareceres`."
    )]
    async fn consultar_servicos_faqs(
        &self,
        Parameters(args): Parameters<ConsultarServicosFaqsArgs>,
    ) -> Result<CallToolResult, McpError> {
        let uf = args.uf.trim().to_lowercase();

        // Guarda no padrão das outras ferramentas, mas em DUPLA: a UF serve se tiver serviços
        // OU FAQs (hoje só o RS tem FAQs; quase todas as UFs têm serviços). O caso "só um dos
        // dois" NÃO é erro — o chat tem a mesma tolerância e a parte ausente sai vazia.
        let tem_svc = self.engine.entidades_com(KIND_SERVICOS).contains(&uf);
        let tem_faq = self.engine.entidades_com(KIND_FAQS).contains(&uf);
        if !tem_svc && !tem_faq {
            return Err(McpError::invalid_params(
                erro_uf_sem_servicos_faqs(&uf),
                None,
            ));
        }

        // Embed UMA vez, fora do runtime async (CPU-bound, mesma disciplina das outras faces).
        // D-MCP-5: a pergunta nunca sai do processo.
        let t = Instant::now();
        let engine = self.engine.clone();
        let pergunta = args.pergunta.clone();
        let embedding = tokio::task::spawn_blocking(move || engine.embed(&pergunta))
            .await
            .map_err(|e| McpError::internal_error(e.to_string(), None))?
            .map_err(|e| McpError::internal_error(e.to_string(), None))?;
        let embed_ms = t.elapsed().as_millis() as u64;
        let t_ret = Instant::now();

        // As MESMAS constantes do chat — a paridade byte a byte depende disso. `rag::retrieve`
        // é tolerante a coleção ausente (contribui vazio), exatamente como no chat.
        let svc_fut = rag::retrieve(
            self.engine.clone(),
            format!("{uf}-{KIND_SERVICOS}"),
            "svc",
            embedding.clone(),
            SERVICES.n_results,
            rag::SVC_FLOOR,
            rag::SVC_BAND,
        );
        let faq_fut = rag::retrieve(
            self.engine.clone(),
            format!("{uf}-{KIND_FAQS}"),
            "faq",
            embedding,
            FAQS.n_results,
            rag::FAQ_FLOOR,
            rag::FAQ_BAND,
        );
        let (svc_hits, faq_hits) = tokio::try_join!(svc_fut, faq_fut)
            .map_err(|e| McpError::internal_error(e.to_string(), None))?;

        // D-MCP-5: só metadados no log — nunca o texto da pergunta.
        tracing::info!(uf = %uf, servicos = svc_hits.len(), faqs = faq_hits.len(),
            ms = t.elapsed().as_millis() as u64, "mcp consultar_servicos_faqs");

        // Pack v2: os blocos são montados aqui, lendo a árvore — pelo MESMO ponto que o chat usa
        // (`rag::blocos`), que é o que mantém a paridade byte a byte entre as duas faces.
        let docs_root = self.engine.docs_root();
        let bloco = rag::montar_rag_servicos_faqs(
            &rag::blocos(&svc_hits, docs_root, &uf),
            &rag::blocos(&faq_hits, docs_root, &uf),
        );
        // Os mesmos rótulos do chat — mesma pergunta, mesmos números nos dois registros.
        let mut itens = rag::aderencia("servico", svc_hits.iter().map(|h| Some(h.score)));
        itens.extend(rag::aderencia(
            "faq",
            faq_hits.iter().map(|h| Some(h.score)),
        ));
        let aderencia = rag::montar_aderencia(&itens);
        // Único caminho MCP onde embed e retrieve são medidos separadamente — é o que torna a
        // linha TEMPOS comparável com a do chat para a MESMA pergunta.
        self.registrar(
            &uf,
            "consultar_servicos_faqs",
            &args.pergunta,
            &aderencia,
            &bloco,
            TemposConsulta {
                embed_ms,
                retrieve_ms: t_ret.elapsed().as_millis() as u64,
                total_ms: t.elapsed().as_millis() as u64,
                ..Default::default()
            },
        );
        Ok(CallToolResult::success(vec![ContentBlock::text(bloco)]))
    }

    #[tool(
        description = "Consulta a LEGISLAÇÃO TRIBUTÁRIA de uma UF — o texto da norma explicado em \
        pares pergunta/resposta, com o dispositivo citado (ex.: \"Art. 18-A, § 2º\") e o link \
        oficial. Use para o que a LEI diz: alíquota, prazo, isenção, obrigação, definição legal. \
        Para como a Receita INTERPRETA a lei num caso concreto, use `buscar_pareceres`; para como \
        FAZER algo no portal, `consultar_servicos_faqs`. Devolve um bloco de texto pronto para \
        citar, com a trilha da norma em cada resposta."
    )]
    async fn buscar_legislacao(
        &self,
        Parameters(args): Parameters<BuscarLegislacaoArgs>,
    ) -> Result<CallToolResult, McpError> {
        let uf = args.uf.trim().to_lowercase();

        // Mesma guarda das demais, e pelo mesmo motivo: `entidades_com` exige store NÃO-VAZIO, o
        // que distingue "entidade registrada" de "tem acervo". Hoje só o `rs` tem legislação, e
        // esta é a mensagem que as outras 26 UFs recebem — em vez de um bloco vazio.
        if !self.engine.entidades_com(KIND_LEGISLACAO).contains(&uf) {
            return Err(McpError::invalid_params(erro_uf_sem_legislacao(&uf), None));
        }

        // D-MCP-5: a pergunta é embedada no processo e nunca sai dele. CPU-bound, fora do runtime.
        let t = Instant::now();
        let engine = self.engine.clone();
        let pergunta = args.pergunta.clone();
        let embedding = tokio::task::spawn_blocking(move || engine.embed(&pergunta))
            .await
            .map_err(|e| McpError::internal_error(e.to_string(), None))?
            .map_err(|e| McpError::internal_error(e.to_string(), None))?;
        let embed_ms = t.elapsed().as_millis() as u64;
        let t_ret = Instant::now();

        // As MESMAS constantes do tipo 4 do chat (`LEGISLACAO.n_results`, `LEG_FLOOR`, `LEG_BAND`)
        // — calibrar a banda no rag.rs move as duas faces junto, sem ninguém lembrar.
        let hits = rag::retrieve(
            self.engine.clone(),
            format!("{uf}-{KIND_LEGISLACAO}"),
            "leg",
            embedding,
            LEGISLACAO.n_results,
            rag::LEG_FLOOR,
            rag::LEG_BAND,
        )
        .await
        .map_err(|e| McpError::internal_error(e.to_string(), None))?;
        let retrieve_ms = t_ret.elapsed().as_millis() as u64;

        // D-MCP-5: só metadados no log — nunca o texto da pergunta.
        tracing::info!(uf = %uf, hits = hits.len(), embed_ms, retrieve_ms, "mcp buscar_legislacao");

        // O MESMO montador do tipo 4 do chat, com `relacionados` vazio — e por isso sem rótulo de
        // relacionado: a expansão por grafo é das consultas (co-citação de dispositivos), e a
        // legislação não tem grafo.
        let docs_root = self.engine.docs_root();
        let bloco = rag::montar_rag_colecao_unica(
            Kind::Legislacao.rotulo(),
            "",
            &rag::blocos(&hits, docs_root, &uf),
            &[],
        );
        let aderencia = rag::montar_aderencia(&rag::aderencia(
            &Kind::Legislacao.rotulo().to_lowercase(),
            hits.iter().map(|h| Some(h.score)),
        ));
        self.registrar(
            &uf,
            "buscar_legislacao",
            &args.pergunta,
            &aderencia,
            &bloco,
            TemposConsulta {
                embed_ms,
                retrieve_ms,
                total_ms: embed_ms + retrieve_ms,
                ..Default::default()
            },
        );
        Ok(CallToolResult::success(vec![ContentBlock::text(bloco)]))
    }
}

// ---- Funções livres: a lógica testável sem Engine-com-modelo, no espírito da D-MCP-4 ----

/// Coleta do `listar_entidades`: só toca o Engine (métodos que não embedam) e delega a montagem
/// do texto a [`linhas_entidades`]. A separação é a D-MCP-4 na prática — a lógica de exibição
/// (união das UFs entre kinds, omissão de kind vazio, ordem) fica testável sem construir um
/// `Engine`, que carregaria o BGE-M3.
fn formatar_entidades(engine: &Engine) -> String {
    use std::collections::BTreeSet;

    // BTreeSet: a UF aparece uma vez só e a ordem alfabética sai de graça.
    let mut ufs: BTreeSet<String> = BTreeSet::new();
    for kind in KINDS_LISTADOS {
        ufs.extend(engine.entidades_com(kind));
    }

    let dados: Vec<AcervoUf> = ufs
        .into_iter()
        .map(|id| {
            let nome = entities::get_entity(Some(&id))
                .map(|c| c.name.clone())
                .unwrap_or_else(|_| id.clone());
            let totais = KINDS_LISTADOS
                .iter()
                .map(|&kind| {
                    let total = engine
                        .store(&format!("{id}-{kind}"))
                        .map(|s| s.len())
                        .unwrap_or(0);
                    (kind, total)
                })
                .collect();
            (id, nome, totais)
        })
        .collect();

    linhas_entidades(&dados)
}

/// Uma UF na listagem: `(id, nome da secretaria, [(kind, total)])`.
type AcervoUf = (String, String, Vec<(&'static str, usize)>);

/// A parte PURA do `listar_entidades`: dados já coletados → texto. Kind com zero documentos é
/// OMITIDO da linha (mesma semântica de `entidades_com`, que é quem decide se a UF entra na lista).
fn linhas_entidades(dados: &[AcervoUf]) -> String {
    if dados.is_empty() {
        return "Nenhuma UF com acervo carregado.".to_string();
    }
    let linhas: Vec<String> = dados
        .iter()
        .map(|(id, nome, totais)| {
            let partes: Vec<String> = totais
                .iter()
                .filter(|(_, total)| *total > 0)
                .map(|(kind, total)| format!("{total} {kind}"))
                .collect();
            format!("- {id} ({nome}): {}", partes.join(", "))
        })
        .collect();
    format!("UFs com acervo indexado:\n{}", linhas.join("\n"))
}

fn erro_uf_sem_acervo(uf: &str, colecao: Kind) -> String {
    format!(
        "UF '{uf}' sem acervo de {}. Use `listar_entidades`.",
        colecao.plural()
    )
}

/// Nome de coleção que não é jurisprudência. Enumera as válidas em vez de mandar o cliente adivinhar
/// — `servicos` e `faqs` caem aqui de propósito: são coleções reais, mas destas ferramentas não.
fn erro_colecao_invalida(nome: &str) -> String {
    format!(
        "Coleção '{nome}' desconhecida para esta ferramenta. Use '{}' (padrão) ou '{}'; para \
         legislação, use `buscar_legislacao`; para serviços e FAQs, `consultar_servicos_faqs`.",
        Kind::Consultas.as_str(),
        Kind::Acordaos.as_str()
    )
}

fn erro_uf_sem_servicos_faqs(uf: &str) -> String {
    format!("UF '{uf}' sem acervo de serviços nem de FAQs. Use `listar_entidades`.")
}

fn erro_uf_sem_legislacao(uf: &str) -> String {
    format!("UF '{uf}' sem acervo de legislação. Use `listar_entidades` para ver quais têm.")
}

fn erro_numero_nao_achado(numero: &str, uf: &str, colecao: Kind) -> String {
    // Cada coleção aponta para a SUA busca: as ferramentas novas não têm `colecao`.
    let busca = match colecao {
        Kind::Acordaos => "`buscar_acordaos`",
        _ => "`buscar_consultas`",
    };
    format!(
        "Nenhum documento de {} com número '{numero}' na UF '{uf}'. Confira o número exato via \
         {busca}.",
        colecao.plural()
    )
}

// `router = self.tool_router` aponta o macro para o campo montado UMA vez no `new()`. Sem isso o
// default é `Self::tool_router()`, que reconstrói o roteador a cada `list_tools`/`call_tool` (e
// deixa o campo morto — foi o aviso de dead_code que revelou a diferença).
#[tool_handler(router = self.tool_router)]
impl ServerHandler for AuliMcp {
    fn get_info(&self) -> ServerInfo {
        // NÃO usar `Implementation::from_build_env()`: o `env!` dele expande no build do RMCP, e
        // o servidor se anunciaria como "rmcp 2.2.0" para o assistente. O nome que o auditor vê
        // no cliente MCP tem que ser o nosso.
        ServerInfo::new(ServerCapabilities::builder().enable_tools().build())
            .with_server_info(
                Implementation::new("auli", env!("CARGO_PKG_VERSION"))
                    .with_title("Auli — acervo tributário das Fazendas estaduais"),
            )
            .with_instructions(
                "Acervo Auli das Secretarias da Fazenda estaduais brasileiras (conteúdo \
                 público, com links oficiais). Dois fluxos: (1) fundamentação tributária — \
                 `listar_entidades` → `buscar_consultas` (uma busca por UF; as consultas \
                 tributárias respondidas, a interpretação da legislação) → `obter_consulta` \
                 para o corpo integral; scores são distância cosseno, menor = mais próximo. Para \
                 os acórdãos do tribunal administrativo (decisões caso a caso), \
                 `buscar_acordaos` → `obter_acordao`. `buscar_pareceres` e `obter_parecer` são os \
                 nomes antigos de `buscar_consultas` e `obter_consulta`, aceitos até \
                 31/03/2027. (2) atendimento ao contribuinte ('como fazer') — `consultar_servicos_faqs`, \
                 que devolve os serviços e FAQs da UF num bloco de texto pronto para \
                 fundamentar a resposta."
                    .to_string(),
            )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use auli_retrieval::Collections;
    use std::sync::Arc;
    use vector_store::{ReadStore, Record};

    fn store_de(payloads: Vec<&str>) -> Arc<ReadStore<String>> {
        let records = payloads
            .into_iter()
            .enumerate()
            .map(|(i, p)| Record {
                id: format!("id-{i}"),
                embedding: vec![1.0, 0.0],
                payload: p.to_string(),
                key_hash: None,
            })
            .collect();
        Arc::new(ReadStore::from_records(records))
    }

    /// Coleções sintéticas: `sc` com acervo, `mg` registrada mas VAZIA (o caso que
    /// `store().is_some()` deixaria passar), `zz` nem existe.
    fn cols() -> Collections {
        let mut c = Collections::new();
        c.insert("sc-consultas".into(), store_de(vec!["{}"]));
        c.insert(
            "mg-consultas".into(),
            Arc::new(ReadStore::from_records(vec![])),
        );
        c
    }

    #[test]
    fn a_guarda_da_uf_recusa_tanto_a_inexistente_quanto_a_de_acervo_vazio() {
        // Esta é a asserção central do blocker 1 da revisão: os DOIS casos precisam ser recusados,
        // e o de acervo vazio é o que uma guarda por `store().is_some()` aceitaria por engano.
        let c = cols();
        let com_acervo = auli_retrieval::entidades_com(&c, KIND_CONSULTAS);

        assert!(com_acervo.contains(&"sc".to_string()), "sc tem acervo");
        assert!(
            !com_acervo.contains(&"mg".to_string()),
            "mg está registrada mas com store VAZIO"
        );
        assert!(!com_acervo.contains(&"zz".to_string()), "zz não existe");

        // E o store de mg EXISTE — é exatamente por isso que a guarda não pode ser `is_some()`.
        assert!(c.contains_key("mg-consultas"), "o store vazio está no mapa");
    }

    #[test]
    fn mensagem_de_uf_sem_acervo_aponta_para_listar_entidades() {
        let msg = erro_uf_sem_acervo("mg", Kind::Consultas);
        assert!(msg.contains("mg"), "cita a UF: {msg}");
        assert!(msg.contains("consultas"), "cita a coleção: {msg}");
        assert!(
            msg.contains("listar_entidades"),
            "ensina o próximo passo: {msg}"
        );
        // A mensagem NOMEIA a coleção pedida: sem isso, quem pede `acordaos` numa UF que só tem
        // consultas lê "sem acervo de consultas" e conclui a coisa errada.
        assert!(
            erro_uf_sem_acervo("sp", Kind::Acordaos).contains("acórdãos"),
            "a coleção pedida tem de aparecer"
        );
    }

    #[test]
    fn colecao_ausente_e_consultas_e_nome_invalido_e_erro() {
        // A COMPATIBILIDADE da D-A6: cliente antigo não manda o campo e continua nas consultas.
        assert_eq!(resolver_colecao(None).unwrap(), Kind::Consultas);
        assert_eq!(resolver_colecao(Some("")).unwrap(), Kind::Consultas);
        assert_eq!(resolver_colecao(Some("  ")).unwrap(), Kind::Consultas);
        assert_eq!(
            resolver_colecao(Some(" acordaos ")).unwrap(),
            Kind::Acordaos
        );
        assert_eq!(
            resolver_colecao(Some("consultas")).unwrap(),
            Kind::Consultas
        );
        // D-ACO-2 e D-CON-3: os nomes antigos seguem valendo para os clientes que já os mandam.
        assert_eq!(resolver_colecao(Some("tarf")).unwrap(), Kind::Acordaos);
        assert_eq!(
            resolver_colecao(Some("pareceres")).unwrap(),
            Kind::Consultas
        );
        // `servicos` é coleção legítima, mas não DESTAS ferramentas — erro, não fallback mudo.
        for invalido in ["servicos", "faqs", "acordao", "TARF", "tat"] {
            assert!(
                resolver_colecao(Some(invalido)).is_err(),
                "{invalido} deveria ser recusado"
            );
        }
    }

    #[test]
    fn so_os_apelidos_recebem_o_aviso_de_transicao() {
        // D-ACO-2 (06/12/2026) e D-CON-3: toda chamada com um nome antigo de coleção é avisada da
        // troca e do prazo.
        for (antigo, novo) in [("tarf", "acordaos"), ("pareceres", "consultas")] {
            let aviso = aviso_apelido(Some(antigo)).expect("o apelido leva aviso");
            assert!(
                aviso.contains(&format!("\"{novo}\"")),
                "ensina o nome novo: {aviso}"
            );
            assert!(aviso.contains(kind::PRAZO_APELIDOS), "dá o prazo: {aviso}");
            // O `resolver_colecao` apara o valor; o aviso tem de valer para o MESMO valor aceito.
            assert!(aviso_apelido(Some(&format!(" {antigo} "))).is_some());
        }
        // Quem já usa o nome novo, o padrão ou nada não é incomodado.
        for sem_aviso in [None, Some("acordaos"), Some("consultas"), Some("")] {
            assert_eq!(aviso_apelido(sem_aviso), None, "{sem_aviso:?}");
        }
    }

    #[test]
    fn a_ferramenta_obsoleta_sempre_avisa_e_aponta_a_substituta_da_colecao() {
        // D-CON-2: TODA chamada a `buscar_pareceres`/`obter_parecer` leva o aviso — mesmo sem
        // `colecao`, que é o jeito de sempre de chamá-las.
        let aviso = avisos_da_obsoleta("buscar_pareceres", "buscar_consultas", None)
            .expect("a obsoleta sempre avisa");
        assert!(aviso.starts_with("AVISO:"), "{aviso}");
        assert!(
            aviso.contains("\"buscar_pareceres\" agora se chama \"buscar_consultas\""),
            "{aviso}"
        );
        assert!(aviso.contains(kind::PRAZO_APELIDOS), "dá o prazo: {aviso}");
        // A substituta depende da coleção: acórdãos têm a sua ferramenta.
        assert_eq!(
            substituta(Kind::Consultas, "buscar_consultas", "buscar_acordaos"),
            "buscar_consultas"
        );
        assert_eq!(
            substituta(Kind::Acordaos, "buscar_consultas", "buscar_acordaos"),
            "buscar_acordaos"
        );
        // Com `colecao` antigo também, os DOIS avisos, num texto só.
        let dois = avisos_da_obsoleta("obter_parecer", "obter_acordao", Some("tarf")).unwrap();
        assert!(
            dois.contains("\"obter_parecer\" agora se chama \"obter_acordao\""),
            "{dois}"
        );
        assert!(
            dois.contains("\"tarf\" agora se chama \"acordaos\""),
            "{dois}"
        );
    }

    #[test]
    fn o_aviso_vai_num_segundo_bloco_e_o_json_fica_intacto() {
        let texto = |r: &CallToolResult| -> Vec<String> {
            r.content
                .iter()
                .map(|c| c.as_text().expect("bloco de texto").text.clone())
                .collect()
        };
        let sem = com_aviso("[]".into(), None);
        assert_eq!(texto(&sem), ["[]"]);
        let com = com_aviso("[]".into(), aviso_apelido(Some("tarf")));
        let blocos = texto(&com);
        assert_eq!(blocos.len(), 2);
        assert_eq!(blocos[0], "[]", "o primeiro bloco segue sendo só o dado");
        assert!(blocos[1].starts_with("AVISO:"), "{}", blocos[1]);

        // No erro, o aviso vem depois da mensagem de sempre.
        let erro = erro_com_aviso("UF 'sp' sem acervo.".into(), &aviso_apelido(Some("tarf")));
        assert!(erro.starts_with("UF 'sp' sem acervo.\n\nAVISO:"), "{erro}");
        assert_eq!(erro_com_aviso("x".into(), &None), "x");
    }

    #[test]
    fn mensagem_de_colecao_invalida_lista_as_validas() {
        let msg = erro_colecao_invalida("acordao");
        assert!(msg.contains("'acordao'"), "cita o valor recebido: {msg}");
        assert!(
            msg.contains("'consultas'") && msg.contains("acordaos"),
            "{msg}"
        );
        // Quem pediu uma coleção de outra natureza é mandado para a ferramenta certa, não
        // deixado no escuro — e são DUAS as saídas, desde que a legislação ganhou a dela.
        assert!(msg.contains("consultar_servicos_faqs"), "{msg}");
        assert!(msg.contains("buscar_legislacao"), "{msg}");
    }

    #[test]
    fn mensagem_de_numero_nao_achado_ensina_o_proximo_passo() {
        let msg = erro_numero_nao_achado("PARECER Nº 999", "sc", Kind::Consultas);
        assert!(
            msg.contains("PARECER Nº 999") && msg.contains("sc"),
            "msg: {msg}"
        );
        assert!(msg.contains("`buscar_consultas`."), "msg: {msg}");
        let msg = erro_numero_nao_achado("ACÓRDÃO 1/25", "rs", Kind::Acordaos);
        assert!(msg.contains("`buscar_acordaos`."), "msg: {msg}");
    }

    #[test]
    fn as_ferramentas_por_colecao_existem_e_nao_pedem_colecao() {
        // 06/12/2026: `buscar_acordaos`/`obter_acordao` fixam a coleção — sem parâmetro `colecao`;
        // D-CON-2: `buscar_consultas`/`obter_consulta` idem. As obsoletas seguem com ele, como
        // sempre foram, até o prazo.
        let ferramentas = AuliMcp::tool_router().list_all();
        let args = |nome: &str| -> Vec<String> {
            let t = ferramentas
                .iter()
                .find(|t| t.name == nome)
                .unwrap_or_else(|| panic!("falta a ferramenta {nome}"));
            let mut a: Vec<String> = t.input_schema["properties"]
                .as_object()
                .map(|p| p.keys().cloned().collect())
                .unwrap_or_default();
            a.sort();
            a
        };
        assert_eq!(args("buscar_consultas"), ["pergunta", "top_k", "uf"]);
        assert_eq!(args("obter_consulta"), ["numero", "uf"]);
        assert_eq!(args("buscar_acordaos"), ["pergunta", "top_k", "uf"]);
        assert_eq!(args("obter_acordao"), ["numero", "uf"]);
        assert!(args("buscar_pareceres").contains(&"colecao".to_string()));
        assert!(args("obter_parecer").contains(&"colecao".to_string()));
        // A descrição das obsoletas COMEÇA dizendo que são obsoletas: é o que o modelo lê para
        // escolher entre as duas enquanto coexistem.
        for obsoleta in ["buscar_pareceres", "obter_parecer"] {
            let t = ferramentas.iter().find(|t| t.name == obsoleta).unwrap();
            let d = t.description.as_deref().unwrap_or_default();
            assert!(d.starts_with("OBSOLETA"), "{obsoleta}: {d}");
            assert!(d.contains(kind::PRAZO_APELIDOS), "{obsoleta}: {d}");
        }
        assert_eq!(
            ferramentas.len(),
            9,
            "as sete ferramentas e as duas obsoletas"
        );
    }

    #[test]
    fn listar_entidades_ignora_store_vazio_e_ordena() {
        // A lógica do texto, sem Engine: `entidades_com` é a fonte da listagem.
        let mut c = cols();
        c.insert("rs-consultas".into(), store_de(vec!["{}", "{}"]));
        assert_eq!(
            auli_retrieval::entidades_com(&c, KIND_CONSULTAS),
            vec!["rs", "sc"]
        );
    }

    #[test]
    fn top_k_e_limitado_como_no_retrieve() {
        // Mesmo contrato da rota HTTP: 1..=20, com 5 de padrão. A expressão vem por closure, e não
        // aplicada a `None`/`Some(_)` literal, porque o literal dispara `unnecessary_literal_unwrap`
        // — e a reescrita que o lint sugere (o valor já desembrulhado) apagaria justamente o que se
        // testa aqui: que a `Option` do argumento cai no padrão.
        let efetivo = |top_k: Option<usize>| top_k.unwrap_or(DEFAULT_TOP_K).clamp(1, MAX_TOP_K);
        assert_eq!(efetivo(None), 5);
        assert_eq!(efetivo(Some(9999)), MAX_TOP_K);
        assert_eq!(efetivo(Some(0)), 1);
    }

    fn documento(numero: &str, score: Option<f32>) -> JurisprudenciaHit {
        JurisprudenciaHit {
            numero: numero.into(),
            assunto: format!("Assunto do {numero}"),
            resumo: "Sinopse.".into(),
            link: format!("http://x/{numero}"),
            score,
            corpo: None,
        }
    }

    #[test]
    fn sem_relacionados_a_saida_da_busca_e_a_de_antes() {
        // UF sem grafo e acórdãos: o cliente que lia a lista de `JurisprudenciaHit` lê a mesma
        // coisa, byte a byte — nenhum campo novo nos resultados da busca.
        let hits = vec![documento("P1", Some(0.25)), documento("P2", Some(0.5))];
        assert_eq!(
            saida_da_busca(&hits, &[]).unwrap(),
            serde_json::to_string_pretty(&hits).unwrap()
        );
    }

    #[test]
    fn os_relacionados_vem_depois_da_busca_marcados_e_sem_score() {
        let hits = vec![documento("P1", Some(0.25)), documento("P2", Some(0.5))];
        let relacionados = vec![documento("P7", None), documento("P3", None)];
        let v: serde_json::Value =
            serde_json::from_str(&saida_da_busca(&hits, &relacionados).unwrap()).unwrap();
        let itens = v.as_array().unwrap();

        let numeros: Vec<&str> = itens
            .iter()
            .map(|i| i["numero"].as_str().unwrap())
            .collect();
        assert_eq!(numeros, ["P1", "P2", "P7", "P3"], "a busca, depois o grafo");
        for i in &itens[..2] {
            assert!(i.get("relacionado_por_grafo").is_none(), "{i}");
            assert!(i["score"].is_number(), "{i}");
        }
        for i in &itens[2..] {
            assert_eq!(i["relacionado_por_grafo"], true, "{i}");
            assert!(i.get("score").is_none(), "sem distância inventada: {i}");
            assert!(
                i.get("corpo").is_none(),
                "o corpo é do `obter_consulta`: {i}"
            );
            assert_eq!(
                i["link"],
                format!("http://x/{}", i["numero"].as_str().unwrap())
            );
        }
    }

    // ---- `consultar_servicos_faqs` ----

    #[test]
    fn a_guarda_de_servicos_faqs_e_um_ou_para_os_dois_kinds() {
        // O desenho da guarda: a UF entra se tiver serviços OU FAQs; só a dupla ausência recusa.
        // Exercitado via `entidades_com`, que é o que a guarda consulta — e que também aplica o
        // critério de store NÃO-VAZIO (o blocker 1 da revisão das consultas, aqui de graça).
        let mut c = Collections::new();
        c.insert("sp-servicos".into(), store_de(vec!["{}"])); // só serviços
        c.insert("rs-servicos".into(), store_de(vec!["{}"]));
        c.insert("rs-faqs".into(), store_de(vec!["{}"])); // serviços E faqs
        c.insert("xx-faqs".into(), store_de(vec!["{}"])); // só faqs (hipotético)
        c.insert(
            "mg-servicos".into(),
            Arc::new(ReadStore::from_records(vec![])), // registrada, mas VAZIA
        );

        let svc = auli_retrieval::entidades_com(&c, KIND_SERVICOS);
        let faq = auli_retrieval::entidades_com(&c, KIND_FAQS);
        let entra = |uf: &str| svc.contains(&uf.to_string()) || faq.contains(&uf.to_string());

        assert!(entra("sp"), "só serviços basta");
        assert!(entra("rs"), "os dois, com mais razão");
        assert!(entra("xx"), "só faqs basta");
        assert!(!entra("mg"), "store vazio não conta");
        assert!(!entra("zz"), "inexistente recusa");
    }

    #[test]
    fn mensagem_de_uf_sem_servicos_faqs_aponta_para_listar_entidades() {
        let msg = erro_uf_sem_servicos_faqs("mg");
        assert!(msg.contains("mg"), "cita a UF: {msg}");
        assert!(
            msg.contains("listar_entidades"),
            "ensina o próximo passo: {msg}"
        );
    }

    // ---- `listar_entidades`: a montagem do texto (parte pura) ----

    #[test]
    fn linhas_entidades_omite_kind_zerado_e_preserva_a_ordem() {
        // A regra que importa: kind com zero documentos NÃO aparece na linha. Sem isso, uma UF
        // sem FAQs (que é quase toda) anunciaria "0 faqs" e convidaria o assistente a chamar
        // `consultar_servicos_faqs` esperando FAQs que não existem.
        let dados: Vec<AcervoUf> = vec![
            (
                "rs".into(),
                "SEFAZ-RS".into(),
                vec![("consultas", 2905), ("servicos", 586), ("faqs", 1937)],
            ),
            (
                "sp".into(),
                "SEFAZ-SP".into(),
                vec![("consultas", 16123), ("servicos", 537), ("faqs", 0)],
            ),
        ];
        assert_eq!(
            linhas_entidades(&dados),
            "UFs com acervo indexado:\n\
             - rs (SEFAZ-RS): 2905 consultas, 586 servicos, 1937 faqs\n\
             - sp (SEFAZ-SP): 16123 consultas, 537 servicos"
        );
    }

    #[test]
    fn a_guarda_da_legislacao_e_por_kind_proprio_e_exige_store_nao_vazio() {
        // A legislação não segue a tolerância do par serviços/FAQs: é UMA coleção, então a UF
        // entra se tiver legislação e só. Hoje isso é o `rs` sozinho, e as outras 26 recebem a
        // mensagem em vez de um bloco de contexto vazio — que é convite a alucinação.
        let mut c = Collections::new();
        c.insert("rs-legislacao".into(), store_de(vec!["{}"]));
        c.insert("sp-consultas".into(), store_de(vec!["{}"])); // tem acervo, mas de outra coleção
        c.insert(
            "sc-legislacao".into(),
            Arc::new(ReadStore::from_records(vec![])), // registrada, mas VAZIA
        );

        let leg = auli_retrieval::entidades_com(&c, KIND_LEGISLACAO);
        assert!(leg.contains(&"rs".to_string()));
        assert!(!leg.contains(&"sp".to_string()), "outra coleção não vale");
        assert!(!leg.contains(&"sc".to_string()), "store vazio não conta");
    }

    #[test]
    fn mensagem_de_uf_sem_legislacao_aponta_para_listar_entidades() {
        // Mesma disciplina das outras mensagens: dizer o que fazer a seguir, não só o que falhou.
        let msg = erro_uf_sem_legislacao("sp");
        assert!(msg.contains("'sp'"));
        assert!(msg.contains("listar_entidades"));
    }

    #[test]
    fn legislacao_entra_no_listar_entidades_entre_a_jurisprudencia_e_o_atendimento() {
        // A ordem dos KINDS_LISTADOS é o que o assistente lê primeiro, e ela conta uma história:
        // quem INTERPRETA a norma, a NORMA, o atendimento. E a omissão de kind zerado é o que
        // permite incluir a legislação sem poluir as 26 UFs que não a têm.
        assert_eq!(
            KINDS_LISTADOS,
            ["consultas", "acordaos", "legislacao", "servicos", "faqs"]
        );
        let dados: Vec<AcervoUf> = vec![
            (
                "rs".into(),
                "SEFAZ-RS".into(),
                vec![
                    ("consultas", 372),
                    ("acordaos", 22476),
                    ("legislacao", 509),
                    ("servicos", 586),
                    ("faqs", 1947),
                ],
            ),
            (
                "sp".into(),
                "SEFAZ-SP".into(),
                vec![
                    ("consultas", 16123),
                    ("acordaos", 0),
                    ("legislacao", 0),
                    ("servicos", 537),
                    ("faqs", 0),
                ],
            ),
        ];
        assert_eq!(
            linhas_entidades(&dados),
            "UFs com acervo indexado:\n\
             - rs (SEFAZ-RS): 372 consultas, 22476 acordaos, 509 legislacao, 586 servicos, 1947 faqs\n\
             - sp (SEFAZ-SP): 16123 consultas, 537 servicos"
        );
    }

    #[test]
    fn legislacao_nao_e_valor_aceito_de_colecao_nas_ferramentas_de_jurisprudencia() {
        // O par `buscar_consultas`/`obter_consulta` (e as obsoletas) devolve e consome
        // `numero`+`resumo`, que um par de legislação não tem. Aceitá-la ali daria três campos vazios e um `obter_consulta` sem
        // chave de busca — daí a ferramenta própria. Este teste trava a fronteira.
        assert!(resolver_colecao(Some("legislacao")).is_err());
        assert!(resolver_colecao(Some("servicos")).is_err());
    }

    #[test]
    fn linhas_entidades_sem_dados_avisa_em_vez_de_devolver_vazio() {
        // Server sem pack nenhum carregado: o assistente precisa ler uma frase, não uma string
        // vazia que ele interpretaria como falha da ferramenta.
        assert_eq!(linhas_entidades(&[]), "Nenhuma UF com acervo carregado.");
    }
}
