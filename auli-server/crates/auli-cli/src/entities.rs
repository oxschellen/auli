// Multi-tenant entity registry (server side) — lê o registro ÚNICO `config/registry.toml`.
//
// O catálogo vive em `config/`, irmã da raiz de dados; quem resolve o caminho é o
// `auli_contract::config`, e ninguém mais (ver o doc daquele módulo). O `registry.toml` lista as
// entidades; o system prompt de cada uma é lido de `<config>/<prompt>`. Os campos de UI do registry
// (uf, state, collections) são ignorados aqui (serde descarta chaves desconhecidas) — só interessam
// ao frontend.
//
// Nomes de coleção vetorial seguem `<id>-<kind>` (ex.: "rs-faqs"), isolando os vetores por entidade.

use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;
use std::sync::LazyLock;

use serde::Deserialize;

/// Default entity id — the **first** entity in the registry, the same rule the frontend uses
/// (`entities[0].id` in `gen-frontend-entities.mjs`), so reordering `registry.toml` moves BOTH
/// defaults together instead of silently diverging. Falls back to `"rs"` if the registry is
/// unreadable/empty.
pub static DEFAULT_ENTITY: LazyLock<String> = LazyLock::new(|| {
    read_registry()
        .entities
        .into_iter()
        .next()
        .map(|e| e.id)
        .unwrap_or_else(|| "rs".to_string())
});

// Fallback system prompt used when an entity has no prompt file.
const DEFAULT_SYSTEM_PROMPT: &str = r#"
'''
### Instructions
### Responda sempre no idioma português do brasil.
### Para responder use as informações apresentadas na lista de serviços e nas perguntas frequentes (Faq) apresentados abaixo.
### Cada documento do contexto inicia com o marcador: ## documento (seguido do número e do tipo — Serviço ou FAQ).
### Dentro de cada documento, o título vem após o marcador ## pergunta e o conteúdo após o marcador ## resposta.
### Sempre apresente os links de chamadas https
### Se a pergunta não puder ser respondida com as informações disponíveis, responda que não é possível responder
"#;

// Fallback prompt for consultas queries (type=2) when an entity has no `prompt_consultas` file. Os
// marcadores são os genéricos do contrato (`Consulta`, `Consulta relacionada`): sem prompt próprio,
// a entidade também não declara o seu `rotulo_consulta`.
const DEFAULT_CONSULTAS_PROMPT: &str = r#"
'''
### Instructions
### Responda sempre no idioma português do brasil, usando exclusivamente as consultas apresentadas abaixo.
### Cite o número da consulta (ex.: CONSULTA Nº 165/2022) e apresente o link https correspondente.
### Cada consulta inicia com o marcador: ## documento (seguido do número e do tipo — Consulta ou Consulta relacionada); o assunto vem após ## pergunta e o conteúdo após ## resposta.
### Não responda perguntas fora do assunto relativo a tributos.
### Se a pergunta não puder ser respondida com as consultas disponíveis, responda que não é possível responder.
"#;

// Fallback prompt for legislação queries (type=4) when an entity has no `prompt_legislacao` file.
//
// O fallback é GLOBAL, e não o `prompt_consultas` da entidade (como faz o TARF): acórdão sem prompt
// próprio ainda é jurisprudência e as instruções de citar número e link continuam certas, mas
// legislação não é jurisprudência nenhuma — cair no prompt de consultas mandaria o modelo citar
// "o número da consulta" sobre um texto de lei.
const DEFAULT_LEGISLACAO_PROMPT: &str = r#"
'''
### Instructions
### Responda sempre no idioma português do brasil, usando exclusivamente os documentos de legislação apresentados abaixo.
### Cite sempre o dispositivo (ex.: art. 28; art. 11, § 3º) e a lei a que ele pertence, e apresente o link https correspondente.
### Cada documento inicia com o marcador: ## documento (seguido do número e do tipo — Legislação); a hierarquia da lei, a pergunta e o dispositivo vêm após ## pergunta, e a resposta após ## resposta.
### NÃO extrapole o texto legal: responda o que o dispositivo diz, sem completar com prática administrativa, jurisprudência ou analogia.
### Reproduza prazos, percentuais e valores exatamente como estão no documento.
### Não responda perguntas fora do assunto relativo a tributos.
### Se a pergunta não puder ser respondida com os documentos disponíveis, responda que não é possível responder.
"#;

#[derive(Debug, Deserialize)]
struct Registry {
    #[serde(default)]
    entities: Vec<RegistryEntity>,
}

// Only the fields the server needs; serde ignores the UI-only keys (uf/state/collections).
#[derive(Debug, Deserialize)]
struct RegistryEntity {
    id: String,
    name: String,
    #[serde(default)]
    prompt: String,
    // Optional per-entity prompt for consultas queries (type=2); empty -> DEFAULT_CONSULTAS_PROMPT.
    // `prompt_pareceres` é o nome antigo do campo, aceito até o prazo dos apelidos (D-CON-3).
    #[serde(default, alias = "prompt_pareceres")]
    prompt_consultas: String,
    // Como UMA consulta desta entidade é rotulada no bloco de contexto do LLM (D-CON-5): o nome que
    // o portal dá ao documento — "Parecer" no RS, "Consulta COPAT" em SC. Vazio ⇒ o genérico do
    // contrato, "Consulta".
    #[serde(default)]
    rotulo_consulta: String,
    // O rótulo da consulta RELACIONADA por grafo, por extenso porque o gênero muda ("Parecer
    // relacionado", "Consulta relacionada"). Vazio ⇒ "Consulta relacionada". Só o RS tem o grafo.
    #[serde(default)]
    rotulo_consulta_relacionada: String,
    // Optional per-entity prompt for acórdãos queries (type=3); empty -> DEFAULT_CONSULTAS_PROMPT. O
    // fallback é o de consultas, e não um terceiro texto: sem prompt próprio, um acórdão ainda é
    // jurisprudência, e as instruções de citar o número e o link valem igual. `prompt_tarf` é o nome
    // antigo do campo, aceito durante a transição (D-ACO-2).
    #[serde(default, alias = "prompt_tarf")]
    prompt_acordaos: String,
    // Sigla do tribunal administrativo cujos acórdãos estão na coleção `acordaos` (D-TAT-4): "TAT" em
    // SC. Vazio ⇒ "TARF", o do RS. Dá o rótulo do documento no bloco de contexto do LLM.
    #[serde(default)]
    tribunal: String,
    // Optional per-entity prompt for legislação queries (type=4); empty -> DEFAULT_LEGISLACAO_PROMPT
    // (global, não o de consultas da entidade — ver o doc da const).
    #[serde(default)]
    prompt_legislacao: String,
    // Optional per-entity prompt for the TRIAGEM step of serviços+faqs (D-SF-9). Vazio ⇒ sem
    // triagem: a resposta sai de uma chamada só, como antes. Não há default global de propósito —
    // a triagem é opt-in por entidade.
    #[serde(default)]
    prompt_triagem: String,
    // Optional per-entity prompt for the GERAL query (type=5, D-GER-9). Vazio ⇒ a entidade não a
    // oferece. Também sem default global: o texto diz o que vale cada fonte daquela entidade.
    #[serde(default)]
    prompt_geral: String,
}

#[derive(Debug, Clone)]
pub struct EntityConfig {
    pub id: String,
    pub name: String,
    pub system_prompt: String,
    // Prompt used for consultas queries (type=2); the entity's `prompt_consultas` or the default.
    pub consultas_prompt: String,
    // Rótulo de UMA consulta no contexto do LLM ("Parecer" no RS — D-CON-5) e o da relacionada.
    pub rotulo_consulta: String,
    pub rotulo_consulta_relacionada: String,
    // Prompt used for acórdãos queries (type=3); the entity's `prompt_acordaos` or the consultas
    // default.
    pub acordaos_prompt: String,
    // Sigla do tribunal dos acórdãos da coleção `acordaos` ("TARF" no RS, "TAT" em SC — D-TAT-4).
    pub tribunal: String,
    // Prompt used for legislação queries (type=4); the entity's `prompt_legislacao` or the global
    // legislação default.
    pub legislacao_prompt: String,
    // Prompt da triagem de serviços+faqs (D-SF-9); `None` = resposta em uma chamada só.
    pub triagem_prompt: Option<String>,
    // Prompt da consulta Geral (type=5, D-GER-9); `None` = a entidade não a oferece.
    pub geral_prompt: Option<String>,
}

/// O tribunal da coleção `acordaos` quando a entidade não declara o seu: o do RS, o primeiro a tê-la.
const TRIBUNAL_PADRAO: &str = "TARF";

/// O rótulo da consulta relacionada quando a entidade não declara o seu (D-CON-5).
const ROTULO_CONSULTA_RELACIONADA_PADRAO: &str = "Consulta relacionada";

impl EntityConfig {
    /// Como UM documento da coleção é rotulado no bloco de contexto do LLM (`## documento N: …`).
    /// É o do contrato ([`auli_contract::Kind::rotulo`]), menos nos acórdãos, que são do tribunal
    /// DESTA entidade: "Acórdão TAT" em SC, para o modelo não chamar de TARF uma decisão
    /// catarinense (D-TAT-4); e nas consultas, que levam o nome que o portal DESTA entidade dá ao
    /// documento: "Parecer" no RS, "Resposta à Consulta Tributária" em SP (D-CON-5).
    pub fn rotulo(&self, kind: auli_contract::Kind) -> String {
        match kind {
            auli_contract::Kind::Acordaos => format!("Acórdão {}", self.tribunal),
            auli_contract::Kind::Consultas => self.rotulo_consulta.clone(),
            _ => kind.rotulo().to_string(),
        }
    }

    /// O nome da coleção inteira, idem [`EntityConfig::rotulo`]: "Acórdãos TAT" em SC. As consultas
    /// ficam no genérico do contrato: o plural só aparece no aviso das entidades SEM a coleção
    /// (D-CON-5), e lá não há nome de portal para dar.
    pub fn titulo(&self, kind: auli_contract::Kind) -> String {
        match kind {
            auli_contract::Kind::Acordaos => format!("Acórdãos {}", self.tribunal),
            _ => kind.titulo().to_string(),
        }
    }

    // kind ∈ {"servicos", "faqs", "consultas", "acordaos"} -> "rs-faqs"
    pub fn collection(&self, kind: &str) -> String {
        format!("{}-{}", self.id, kind)
    }

    /// O prompt de sistema de UMA coleção consultada sozinha — jurisprudência ou legislação.
    ///
    /// Serviços e FAQs não passam por aqui: eles são consultados JUNTOS e compartilham o
    /// `system_prompt`, que é o prompt do chat de atendimento. Se um dia passarem, cairiam no
    /// prompt de consultas, que é errado; daí o `debug_assert`, que faz o engano aparecer em teste
    /// em vez de na resposta. (Antes o assert era `exige_resumo()`, que era o mesmo teste enquanto
    /// jurisprudência era a única coleção solitária — a legislação separou as duas ideias.)
    pub fn prompt_de(&self, kind: auli_contract::Kind) -> &str {
        use auli_contract::Kind;
        debug_assert!(
            !matches!(kind, Kind::Servicos | Kind::Faqs),
            "prompt_de é só para coleção consultada sozinha; servicos/faqs usam o system_prompt"
        );
        match kind {
            Kind::Acordaos => &self.acordaos_prompt,
            Kind::Legislacao => &self.legislacao_prompt,
            _ => &self.consultas_prompt,
        }
    }
}

/// Root of the shared `data/` dir, from `AULI_DATA_DIR` (default `./data`). Holds the per-entity
/// `<id>/{docs,packs}/`. O CATÁLOGO (`registry.toml`, `prompts/`) NÃO mora aqui: vive na `config/`
/// irmã, resolvida por `auli_contract::config` — daí esta função continuar sendo só a raiz de dado.
/// `auli server --packs-dir` overrides the packs root; when it's omitted the server falls back to
/// this same dir (see `run_server`), so the two never silently look in different places.
pub fn data_dir() -> PathBuf {
    std::env::var("AULI_DATA_DIR")
        .unwrap_or_else(|_| "./data".to_string())
        .into()
}

pub static ENTITIES: LazyLock<HashMap<String, EntityConfig>> = LazyLock::new(load_entities);

/// Parse `registry.toml` (entities in file order). Empty on read/parse error (already logged), so
/// callers degrade gracefully. Read at startup by both `ENTITIES` and `DEFAULT_ENTITY`.
fn read_registry() -> Registry {
    // Guarda de migração: resíduo do layout antigo é erro, nunca fallback silencioso (D-CFG-6).
    if let Err(e) = auli_contract::config::recusar_layout_antigo(&data_dir()) {
        eprintln!("❌ {e}");
        return Registry {
            entities: Vec::new(),
        };
    }
    let registry_path = auli_contract::config::registry_path(&data_dir());
    let text = match fs::read_to_string(&registry_path) {
        Ok(t) => t,
        Err(e) => {
            eprintln!(
                "⚠️  Não foi possível ler o registro de entidades {:?}: {}",
                registry_path, e
            );
            return Registry {
                entities: Vec::new(),
            };
        }
    };
    toml::from_str(&text).unwrap_or_else(|e| {
        eprintln!("⚠️  registry.toml inválido ({:?}): {}", registry_path, e);
        Registry {
            entities: Vec::new(),
        }
    })
}

/// Read a prompt file relative to the CONFIG dir (the `base` given), falling back to `default` when
/// the path is empty (entity didn't configure it) or the file can't be read (missing/unreadable —
/// logged).
fn load_prompt(
    base: &std::path::Path,
    id: &str,
    rel_path: &str,
    kind: &str,
    default: &str,
) -> String {
    if rel_path.is_empty() {
        return default.to_string();
    }
    fs::read_to_string(base.join(rel_path)).unwrap_or_else(|_| {
        eprintln!(
            "⚠️  prompt de {} ausente para a entidade '{}' ({}), usando o padrão.",
            kind, id, rel_path
        );
        default.to_string()
    })
}

/// Como [`load_prompt`], mas para um passo OPCIONAL, sem texto padrão: caminho vazio ⇒ `None` (o
/// passo não existe para a entidade); arquivo ilegível ⇒ aviso e `None` — o passo cai fora, e a
/// consulta segue pelo caminho de sempre em vez de rodar com um prompt que ninguém escreveu.
fn load_prompt_opcional(
    base: &std::path::Path,
    id: &str,
    rel_path: &str,
    kind: &str,
) -> Option<String> {
    if rel_path.is_empty() {
        return None;
    }
    match fs::read_to_string(base.join(rel_path)) {
        Ok(p) => Some(p),
        Err(_) => {
            eprintln!(
                "⚠️  prompt de {} ausente para a entidade '{}' ({}), passo desligado.",
                kind, id, rel_path
            );
            None
        }
    }
}

fn load_entities() -> HashMap<String, EntityConfig> {
    let mut map = HashMap::new();
    // Os caminhos de prompt do registry (`prompts/rs.txt`) são relativos à pasta DO REGISTRY, e
    // sempre foram — por isso a migração não tocou no conteúdo dele.
    let base = auli_contract::config::config_dir(&data_dir());

    for ent in read_registry().entities {
        let system_prompt = load_prompt(
            &base,
            &ent.id,
            &ent.prompt,
            "sistema",
            DEFAULT_SYSTEM_PROMPT,
        );
        let consultas_prompt = load_prompt(
            &base,
            &ent.id,
            &ent.prompt_consultas,
            "consultas",
            DEFAULT_CONSULTAS_PROMPT,
        );
        // Sem `prompt_acordaos`, cai no prompt de CONSULTAS da própria entidade (não no default global):
        // ele já fala a língua do acervo daquela UF, e é a aproximação mais útil disponível.
        let acordaos_prompt = load_prompt(
            &base,
            &ent.id,
            &ent.prompt_acordaos,
            "acordaos",
            &consultas_prompt,
        );
        // Legislação cai no default GLOBAL, não no prompt de consultas da entidade — ver o doc de
        // `DEFAULT_LEGISLACAO_PROMPT`.
        let legislacao_prompt = load_prompt(
            &base,
            &ent.id,
            &ent.prompt_legislacao,
            "legislacao",
            DEFAULT_LEGISLACAO_PROMPT,
        );
        let triagem_prompt = load_prompt_opcional(&base, &ent.id, &ent.prompt_triagem, "triagem");
        let geral_prompt = load_prompt_opcional(&base, &ent.id, &ent.prompt_geral, "geral");
        map.insert(
            ent.id.clone(),
            EntityConfig {
                id: ent.id,
                name: ent.name,
                system_prompt,
                consultas_prompt,
                rotulo_consulta: if ent.rotulo_consulta.is_empty() {
                    auli_contract::Kind::Consultas.rotulo().to_string()
                } else {
                    ent.rotulo_consulta
                },
                rotulo_consulta_relacionada: if ent.rotulo_consulta_relacionada.is_empty() {
                    ROTULO_CONSULTA_RELACIONADA_PADRAO.to_string()
                } else {
                    ent.rotulo_consulta_relacionada
                },
                acordaos_prompt,
                tribunal: if ent.tribunal.is_empty() {
                    TRIBUNAL_PADRAO.to_string()
                } else {
                    ent.tribunal
                },
                legislacao_prompt,
                triagem_prompt,
                geral_prompt,
            },
        );
    }

    map
}

/// O prompt da RESPOSTA MISTA (D-USR-\*): compara a nota do usuário com as fontes oficiais. Um só para
/// todas as entidades. O texto embutido é o próprio arquivo do repositório, então a falta dele em
/// `config/` não muda a resposta; editá-lo lá vale no próximo reinício, sem recompilar.
pub static PROMPT_MINHAS_NOTAS: LazyLock<String> = LazyLock::new(|| {
    load_prompt(
        &auli_contract::config::config_dir(&data_dir()),
        "todas",
        "prompts/minhas-notas.txt",
        "minhas notas",
        include_str!("../../../../config/prompts/minhas-notas.txt"),
    )
});

// Resolve an entity id. None / empty -> DEFAULT_ENTITY. Unknown id -> Err with a message.
pub fn get_entity(id: Option<&str>) -> Result<&'static EntityConfig, String> {
    let id = id
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| DEFAULT_ENTITY.as_str());

    ENTITIES.get(id).ok_or_else(|| {
        format!(
            "Entidade desconhecida: '{}'. Entidades disponíveis: [{}]",
            id,
            available_ids()
        )
    })
}

pub fn available_ids() -> String {
    let mut ids: Vec<&str> = ENTITIES.keys().map(String::as_str).collect();
    ids.sort_unstable();
    ids.join(", ")
}

// Force registry initialization and log the loaded entities at startup.
pub fn init() {
    println!("🏛️  Entidades carregadas: [{}]", available_ids());
}

#[cfg(test)]
mod tests {
    use super::{
        DEFAULT_CONSULTAS_PROMPT, DEFAULT_LEGISLACAO_PROMPT, EntityConfig,
        ROTULO_CONSULTA_RELACIONADA_PADRAO, TRIBUNAL_PADRAO, load_prompt,
    };
    use auli_contract::Kind;

    fn cfg_de(legislacao_prompt: &str) -> EntityConfig {
        EntityConfig {
            id: "xx".into(),
            name: "XX".into(),
            system_prompt: "SISTEMA".into(),
            consultas_prompt: "CONSULTAS".into(),
            rotulo_consulta: Kind::Consultas.rotulo().into(),
            rotulo_consulta_relacionada: ROTULO_CONSULTA_RELACIONADA_PADRAO.into(),
            acordaos_prompt: "ACORDAOS".into(),
            tribunal: TRIBUNAL_PADRAO.into(),
            legislacao_prompt: legislacao_prompt.into(),
            triagem_prompt: None,
            geral_prompt: None,
        }
    }

    #[test]
    fn prompt_tarf_ainda_vale_como_apelido_de_prompt_acordaos() {
        // D-ACO-2: um registry de antes do rename (o de quem adotou o Auli) segue carregando.
        let antigo: super::Registry = toml::from_str(
            "[[entities]]\nid = \"rs\"\nname = \"SEFAZ-RS\"\nprompt_tarf = \"prompts/rs.txt\"\n",
        )
        .unwrap();
        assert_eq!(antigo.entities[0].prompt_acordaos, "prompts/rs.txt");
        let novo: super::Registry = toml::from_str(
            "[[entities]]\nid = \"rs\"\nname = \"SEFAZ-RS\"\nprompt_acordaos = \"prompts/rs.txt\"\n",
        )
        .unwrap();
        assert_eq!(novo.entities[0].prompt_acordaos, "prompts/rs.txt");
    }

    #[test]
    fn prompt_pareceres_ainda_vale_como_apelido_de_prompt_consultas() {
        // D-CON-3: um registry de antes do rename das consultas segue carregando até o prazo.
        let antigo: super::Registry = toml::from_str(
            "[[entities]]\nid = \"rs\"\nname = \"SEFAZ-RS\"\nprompt_pareceres = \"prompts/rs.txt\"\n",
        )
        .unwrap();
        assert_eq!(antigo.entities[0].prompt_consultas, "prompts/rs.txt");
        let novo: super::Registry = toml::from_str(
            "[[entities]]\nid = \"rs\"\nname = \"SEFAZ-RS\"\nprompt_consultas = \"prompts/rs.txt\"\n",
        )
        .unwrap();
        assert_eq!(novo.entities[0].prompt_consultas, "prompts/rs.txt");
    }

    #[test]
    fn o_rotulo_das_consultas_e_o_do_portal_da_entidade() {
        // D-CON-5: cada entidade nomeia o documento como o portal dela nomeia.
        let rs = EntityConfig {
            rotulo_consulta: "Parecer".into(),
            rotulo_consulta_relacionada: "Parecer relacionado".into(),
            ..cfg_de("L")
        };
        assert_eq!(rs.rotulo(Kind::Consultas), "Parecer");
        assert_eq!(rs.rotulo_consulta_relacionada, "Parecer relacionado");
        // O plural fica no genérico (só aparece em entidade SEM a coleção).
        assert_eq!(rs.titulo(Kind::Consultas), Kind::Consultas.titulo());
        // Sem declarar, o genérico do contrato.
        let xx = cfg_de("L");
        assert_eq!(xx.rotulo(Kind::Consultas), "Consulta");
        assert_eq!(xx.rotulo_consulta_relacionada, "Consulta relacionada");
    }

    #[test]
    fn o_registry_vazio_cai_nos_rotulos_genericos() {
        // O carregamento, não só o struct: entidade sem `rotulo_consulta` recebe "Consulta".
        let reg: super::Registry = toml::from_str(
            "[[entities]]\nid = \"xx\"\nname = \"X\"\n[[entities]]\nid = \"sc\"\nname = \"S\"\nrotulo_consulta = \"Consulta COPAT\"\n",
        )
        .unwrap();
        assert_eq!(reg.entities[0].rotulo_consulta, "");
        assert_eq!(reg.entities[1].rotulo_consulta, "Consulta COPAT");
    }

    #[test]
    fn o_rotulo_dos_acordaos_e_o_do_tribunal_da_entidade() {
        // O padrão é o TARF — o RS segue vendo "Acórdão TARF" no contexto do LLM.
        let rs = cfg_de("L");
        assert_eq!(rs.rotulo(Kind::Acordaos), "Acórdão TARF");
        assert_eq!(rs.titulo(Kind::Acordaos), "Acórdãos TARF");
        let sc = EntityConfig {
            tribunal: "TAT".into(),
            ..cfg_de("L")
        };
        assert_eq!(sc.rotulo(Kind::Acordaos), "Acórdão TAT");
        assert_eq!(sc.titulo(Kind::Acordaos), "Acórdãos TAT");
        // As outras coleções não dependem do tribunal.
        assert_eq!(sc.rotulo(Kind::Consultas), Kind::Consultas.rotulo());
        assert_eq!(sc.titulo(Kind::Legislacao), Kind::Legislacao.titulo());
    }

    #[test]
    fn prompt_de_serve_um_texto_por_colecao_solitaria() {
        let cfg = cfg_de("LEGISLACAO");
        assert_eq!(cfg.prompt_de(Kind::Consultas), "CONSULTAS");
        assert_eq!(cfg.prompt_de(Kind::Acordaos), "ACORDAOS");
        // O que este teste impede: legislação caindo no prompt de consultas, que mandaria o modelo
        // citar "o número da consulta" sobre um texto de lei — resposta plausível e errada.
        assert_eq!(cfg.prompt_de(Kind::Legislacao), "LEGISLACAO");
    }

    /// O fallback da legislação é o default GLOBAL, e não o `prompt_consultas` da entidade (que é o
    /// do TARF). Entidade sem prompt próprio é o caso das outras 26 no dia em que ganharem a
    /// coleção, então o default é o que vai ao LLM na estreia — e ele precisa falar de dispositivo.
    #[test]
    fn sem_prompt_proprio_a_legislacao_cai_no_default_global() {
        let base = std::env::temp_dir();
        let escolhido = load_prompt(&base, "xx", "", "legislacao", DEFAULT_LEGISLACAO_PROMPT);
        assert_eq!(escolhido, DEFAULT_LEGISLACAO_PROMPT);
        assert_ne!(escolhido, DEFAULT_CONSULTAS_PROMPT);
        // E o default diz o que a coleção exige: dispositivo e link.
        assert!(escolhido.contains("dispositivo"), "{escolhido}");
        assert!(escolhido.contains("link"), "{escolhido}");
        assert!(!escolhido.contains("parecer"), "{escolhido}");
    }

    #[test]
    fn load_prompt_falls_back_when_empty_or_missing() {
        let base = std::env::temp_dir();
        // Unconfigured (empty path) -> default.
        assert_eq!(load_prompt(&base, "rs", "", "consultas", "DEF"), "DEF");
        // Configured but the file is missing -> default (logged).
        assert_eq!(
            load_prompt(
                &base,
                "rs",
                "prompts/does-not-exist.txt",
                "consultas",
                "DEF"
            ),
            "DEF"
        );
    }

    #[test]
    fn load_prompt_reads_the_file_when_present() {
        let mut dir = std::env::temp_dir();
        dir.push(format!("auli_prompt_test_{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("p.txt"), "conteúdo do prompt").unwrap();
        assert_eq!(
            load_prompt(&dir, "rs", "p.txt", "consultas", "DEF"),
            "conteúdo do prompt"
        );
        let _ = std::fs::remove_dir_all(&dir);
    }
}
