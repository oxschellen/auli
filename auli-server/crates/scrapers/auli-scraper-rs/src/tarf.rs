//! tarf — Acórdãos do **TARF** (Tribunal Administrativo de Recursos Fiscais) do RS, no portal
//! `tarf.sefaz.rs.gov.br` (Angular SPA "Legislacao 3.0"). Coleção irmã de `consultas` dentro da
//! entidade rs; materializa a árvore `data/rs/docs/acordaos/*.md` (a coleção `acordaos`, que chamava
//! `tarf` até 05/12/2026) no formato das consultas.
//!
//! ⚠️ ROBOTS/ACESSO: em 08/08/2026 o `https://tarf.sefaz.rs.gov.br/robots.txt` responde
//! (HTTP 200) exatamente:
//!
//! ```text
//! User-Agent: *
//! Disallow: /
//!
//! User-Agent: MS Search 6.0 Robot
//! Disallow: /
//! ```
//!
//! É o mesmo `Disallow: /` do portal de legislação da SEFAZ-RS, cuja coleta (ver
//! [`crate::consultas`]) foi autorizada pelo mantenedor — a própria SEFAZ-RS, de quem o TARF é
//! órgão julgador e a quem este scraper serve. Os acórdãos são **documentos públicos** publicados
//! no portal, e a coleta atende demanda de quem atende consultas. UA institucional AuliBot +
//! cortesia de 1 s entre requisições + cache agressivo (uma re-coleta não repete rede).
//!
//! FONTE — API JSON, sem headless e sem HTML server-rendered na listagem (D-TARF-2):
//! - Listagem `GET /api/PesquisaDocumentos?TamanhoPagina=500&NumeroPagina=N&grupos=14543`
//!   (`grupos` minúsculo; `NumeroPagina` começa em 1). Envelope `{ totalItens, resultado[] }`;
//!   o campo `ementa` do item **vem sempre vazio** — a ementa real está no corpo.
//! - Corpo `GET /api/documentos/{id}/DocumentoHtml?NumeroPagina=N&TamanhoPagina=4000`, que
//!   **pagina dispositivos** (mesmo envelope). Não é seguro assumir 1 dispositivo: o 475/19 tem
//!   dois, e o primeiro é um stub de 14 caracteres (D-TARF-5).
//!
//! DOIS LAYOUTS DE CABEÇALHO (medido em amostra estratificada por ano, 103 documentos):
//! - **moderno** (~34%, 2015+): a `<tr>` rotulada `EMENTA:` traz a ementa sozinha na célula
//!   (máximo 1 parágrafo em toda a amostra) e a fundamentação vem nas `<tr>` SEGUINTES, de rótulo
//!   vazio.
//! - **antigo** (~66%, 2005–2014 e 2019): export do Word (`MsoNormalTable`), em que a primeira
//!   `<table>` é só um cabeçalho `RECURSO Nº | ACÓRDÃO Nº` e a `EMENTA:` mora numa tabela
//!   posterior, com ementa e fundamentação empacotadas na MESMA célula (mediana 5 parágrafos).
//!
//! Daí a regra única de [`extrair`], que atende os dois sem ramificar por layout: varre **todas**
//! as tabelas até achar a linha rotulada `EMENTA`; a ementa é o **primeiro parágrafo** da célula e
//! a fundamentação é o resto da célula mais as linhas seguintes de rótulo vazio. No layout moderno
//! "primeiro parágrafo" e "célula inteira" coincidem (a célula só tem um); no antigo é o que separa
//! um `assunto` telegráfico (mediana 144 caracteres) de um que arrastaria a fundamentação inteira
//! (mediana 764, máximo 21.658).
//!
//! QUATRO ACIDENTES DE ORIGEM (varredura completa dos 22.590, 09/08/2026). A amostra de 103 não os
//! continha; abrir os 83 recusados um a um mostrou que **não era um terceiro layout** — eram
//! defeitos pequenos do export do Word, cada um custando o documento inteiro. Os quatro estão
//! cobertos por fixture em `tests/fixtures/`, e juntos devolveram **54 acórdãos** à árvore:
//!
//! 1. **Rótulo partido pela quebra de linha** — `EMEN-TA:`, `EMEN TA:`, `EMENT A:`, `EMENTA .`.
//!    Por isso [`e_rotulo_ementa`] compara só as letras, e não uma lista de grafias.
//! 2. **Célula de margem antes do rótulo** (`<td width="2">&nbsp;</td>`) — o rótulo pode não estar
//!    na primeira célula da linha.
//! 3. **Rótulos e valores empilhados** na mesma célula: o k-ésimo rótulo casa com o k-ésimo valor
//!    (daí [`paragrafos_alinhados`], que preserva os vazios). Sem isso o `496/21` recebia como
//!    ementa o número do acórdão recorrido.
//! 4. **Cabeçalho sem tabela nenhuma**, em parágrafos soltos — ver [`extrair_do_cabecalho_solto`],
//!    restrito ao trecho anterior à primeira seção porque um acórdão que **cita a ementa do STJ**
//!    no voto teria a citação promovida a ementa própria (o `054/12` fazia exatamente isso).
//!
//! O que sobra sem ementa é da fonte, não do parser: 19 acórdãos que o tribunal publicou sem
//! ementa e 10 que o portal declara `ACÓRDÃO INEXISTENTE`. Lista em `docs/lista-tarf-sem-ementa.md`.
//!
//! ESCOPO (D-TARF-9, decisão do mantenedor, 07/11/2026): só os acórdãos de **2020 em diante**, pelo
//! ano do número ("ACÓRDÃO 409/26"). O grupo do portal vai de 2005; os 17.802 de 2005–2019 saíram
//! do acervo (`auli remover`) e os `.md` deles estão arquivados em
//! `data/rs/arquivo/rs-tarf-2005-2019.tar.gz`. Número sem ano reconhecível fica: "Acórdão 00121" e
//! "Acórdão 36721" são, pela leitura mais provável, 001/21 e 367/21.

use std::collections::{HashMap, HashSet};
use std::path::Path;
use std::sync::LazyLock;
use std::thread::sleep;
use std::time::Duration;

use anyhow::{Context, Result, bail};
use auli_contract::mddoc::{self, DocHeader};
use auli_scraper_kit::{
    build_agent, cache, clean,
    http::{GetOpts, get_string},
    pessoais::Marcas,
};
use regex::Regex;
use serde::Deserialize;

const API_BASE: &str = "https://tarf.sefaz.rs.gov.br/api";
/// Deep link do documento na SPA — concatenação pura, sem requisição extra (D-TARF-4).
const DEEP_LINK_BASE: &str = "https://tarf.sefaz.rs.gov.br/documento/";
/// Único grupo no escopo: "ACÓRDÃOS A PARTIR DE 2005" (D-TARF-2).
const GRUPO_ACORDAOS: &str = "14543";
/// Desde quando o acervo guarda acórdãos (D-TARF-9).
const ANO_MINIMO: u32 = 2020;
/// O ano no fim do número: "409/26", "071-24", "037A/08".
static RE_ANO: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"[/-]\s*(\d{2,4})\b").unwrap());
/// Árvore de documentos (G5): um `.md` por acórdão inédito.
const DOCS_DIR: &str = "../data/rs/docs/acordaos";
/// Namespace de cache da frota: `<CACHE_BASE>/cache/<CACHE_KIND>`, irmão de `cache/consultas`.
const CACHE_BASE: &str = "../data/rs/raw";
const CACHE_KIND: &str = "acordaos";
/// Onde os documentos não emitidos são registrados para decisão humana (D-TARF-6).
const ANOMALIAS: &str = "../data/rs/raw/acordaos-anomalias.txt";
const UA: &str =
    "AuliBot/0.1 (+https://github.com/oxschellen/auli; carlos.schellenberger@gmail.com)";
const COURTESY: Duration = Duration::from_millis(1000);
/// O maior corpo conhecido tem 14 MB (o 233/23, com 11 imagens em base64); o `ureq` para em 10 MB.
const LIMITE_BYTES: u64 = 64 * 1024 * 1024;
/// Aceito pelo portal (46 páginas para os ~22,6k acórdãos).
const TAM_PAGINA_LISTAGEM: usize = 500;
/// Teto validado pelo servidor para o `DocumentoHtml` (aceita 10–4000).
const TAM_PAGINA_DISPOSITIVOS: usize = 4000;
/// De quantos em quantos documentos a árvore é gravada (~3 min de coleta por lote).
const LOTE: usize = 200;
/// Passadas pela listagem antes de desistir de fechar o `totalItens` (ver [`listar`]).
const TENTATIVAS_LISTAGEM: usize = 3;
/// Corpos que podem falhar EM SEQUÊNCIA antes de a coleta desistir: isolado é defeito do
/// documento, sequência é portal fora do ar.
const FALHAS_SEGUIDAS_MAX: usize = 5;

// ---------------------------------------------------------------------------
// Shape da API
// ---------------------------------------------------------------------------

/// Envelope paginado, compartilhado pela listagem e pelo `DocumentoHtml`.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Envelope<T> {
    total_itens: usize,
    resultado: Vec<T>,
}

/// Item da listagem. Campos não usados (grupo, área, numero achatado, ementa vazia…) são ignorados.
#[derive(Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
struct Item {
    id: String,
    titulo: String,
    /// Usada só para desempatar revisões do mesmo acórdão (ver [`dedup_por_slug`]).
    #[serde(default)]
    data_documento: String,
}

impl Item {
    /// `numero` do frontmatter: o título da listagem, normalizado como todo texto raspado da frota.
    /// O colapso de espaço não é cosmético — sem ele `"ACÓRDÃO  061/25"` e `"ACÓRDÃO 061/25"` são
    /// `numero` distintos que disputam o mesmo `.md`, o que o contrato trata como colisão.
    fn numero(&self) -> String {
        clean(&self.titulo)
    }

    fn link(&self) -> String {
        format!("{DEEP_LINK_BASE}{}", self.id)
    }
}

/// Um dispositivo do documento. `texto` é o HTML limpo; o irmão `textoFormatado` traz o mesmo
/// conteúdo embrulhado no `<style>`/`<span>` da classe `tarfHack` do portal — não usamos.
#[derive(Deserialize)]
struct Dispositivo {
    texto: String,
}

/// O ano do número do acórdão ("ACÓRDÃO 409/26" → 2026). Os dois dígitos são de 2000 em diante: o grupo
/// começa em 2005. Sem ano reconhecível, `None` — e o acórdão fica (D-TARF-9).
fn ano(numero: &str) -> Option<u32> {
    let a: u32 = RE_ANO.captures(numero)?[1].parse().ok()?;
    Some(if a < 100 { 2000 + a } else { a })
}

/// De 2020 em diante, ou sem ano reconhecível (D-TARF-9).
fn no_escopo(numero: &str) -> bool {
    ano(numero).is_none_or(|a| a >= ANO_MINIMO)
}

// ---------------------------------------------------------------------------
// Coleta
// ---------------------------------------------------------------------------

pub fn run(use_cache: bool) -> Result<()> {
    let agent = build_agent(UA, Some(Duration::from_secs(90)));

    // 1) Listagem inteira (barata: 46 GETs) — é re-percorrida a cada rodada, sempre.
    let itens = listar(&agent, use_cache)?;

    // 1b) Só de 2020 em diante (D-TARF-9): sem isto, o "existe ⇒ pula" do passo 3 buscaria de novo, como
    //     inéditos, os corpos dos acórdãos que saíram do acervo.
    let na_listagem = itens.len();
    let itens: Vec<Item> = itens
        .into_iter()
        .filter(|i| no_escopo(&i.numero()))
        .collect();
    println!(
        "🗓️  {} acórdão(s) anteriores a {ANO_MINIMO} fora do acervo (D-TARF-9).",
        na_listagem - itens.len()
    );

    // 2) Um `.md` por slug: revisões do mesmo acórdão não podem disputar o arquivo (D-TARF-3).
    let (itens, descartados) = dedup_por_slug(itens);
    if !descartados.is_empty() {
        println!(
            "🔁 {} documento(s) descartado(s) por slug repetido (revisões do mesmo acórdão); \
             registrados em {ANOMALIAS}.",
            descartados.len()
        );
    }

    // 3) Incremental (D-TARF-8): o corpo só é buscado para quem ainda não tem `.md` na árvore.
    let dir = Path::new(DOCS_DIR);
    let ineditos: Vec<Item> = itens
        .iter()
        .filter(|i| {
            !dir.join(format!("{}.md", mddoc::slug(&i.numero())))
                .exists()
        })
        .cloned()
        .collect();
    println!(
        "📇 {} acórdãos na listagem; {} inéditos a coletar ({} já na árvore).",
        itens.len(),
        ineditos.len(),
        itens.len() - ineditos.len()
    );

    // 4) Corpo + extração, emitindo a cada LOTE documentos.
    //
    // A emissão é incremental de propósito. A carga inicial são ~22,6 mil corpos a 1 req/s (~6 h):
    // guardar tudo para gravar no fim significaria perder a rodada inteira numa queda às 5 h — e
    // segurar os corpos todos em memória. Gravando por lote, o "existe ⇒ pula" da rodada seguinte
    // retoma de onde parou, que é o resume prometido em D-TARF-8.
    let total = ineditos.len();
    let mut lote: Vec<(DocHeader, Option<String>, String)> = Vec::with_capacity(LOTE);
    let (mut criados, mut pulados, mut fallbacks, mut sem_ementa) =
        (0usize, 0usize, 0usize, 0usize);
    let (mut falhas, mut falhas_seguidas) = (0usize, 0usize);
    reiniciar_anomalias(&descartados)?;
    for (i, item) in ineditos.iter().enumerate() {
        let numero = item.numero();
        // Um documento cujo corpo o portal não entrega não derruba a coleta: vira anomalia, como
        // o sem-ementa. Observado no `001afa1b-9166-4d11-8431-08dc11d4a7ca`, cujo `DocumentoHtml`
        // pendura a conexão até o timeout enquanto o resto do portal responde em ~1 s. Com o `?`
        // aqui, esse único documento mataria as 6 h de coleta — e mataria de novo a cada rodada,
        // porque o "existe ⇒ pula" o mantém inédito para sempre.
        let bruto = match corpo_bruto(&agent, &item.id, use_cache) {
            Ok(bruto) => {
                falhas_seguidas = 0;
                bruto
            }
            Err(e) => {
                falhas_seguidas += 1;
                falhas += 1;
                eprintln!("⚠️  corpo indisponível: {numero} ({}) — {e}", item.id);
                anexar_anomalias(&[format!(
                    "FALHA-CORPO\t{numero}\t{}\t{}",
                    item.id,
                    item.link()
                )])?;
                // Falhas isoladas são do documento; uma sequência delas é do portal — e aí
                // continuar só produziria uma árvore com buracos e um relatório otimista.
                if falhas_seguidas >= FALHAS_SEGUIDAS_MAX {
                    gravar(dir, &mut lote, &mut criados, &mut pulados)?;
                    bail!(
                        "{FALHAS_SEGUIDAS_MAX} corpos seguidos falharam (último: {}) — portal \
                         indisponível? {criados} documento(s) já gravado(s); a próxima rodada \
                         retoma de onde parou.",
                        item.id
                    );
                }
                continue;
            }
        };
        let Some(extraido) = extrair(&bruto) else {
            eprintln!("⚠️  sem linha EMENTA: {numero} ({})", item.id);
            sem_ementa += 1;
            anexar_anomalias(&[format!(
                "SEM-EMENTA\t{numero}\t{}\t{}",
                item.id,
                item.link()
            )])?;
            continue;
        };
        fallbacks += usize::from(extraido.fundamentacao.is_empty());
        lote.push(documento(numero, item.link(), extraido, &bruto));
        if lote.len() >= LOTE {
            gravar(dir, &mut lote, &mut criados, &mut pulados)?;
            println!("   {}/{total} — {criados} gravados.", i + 1);
        }
    }
    // O resto do lote, fora do laço: se o último documento for anomalia, o `continue` acima pula
    // o flush, e sem isto o último lote parcial se perderia.
    gravar(dir, &mut lote, &mut criados, &mut pulados)?;

    // 5) Relatório final, no padrão da frota.
    println!(
        "✅ árvore {}: {criados} novo(s), {pulados} já existente(s) (pulados). \
         {fallbacks} com sinopse = ementa (sem fundamentação no cabeçalho); \
         {sem_ementa} sem ementa, {falhas} com corpo indisponível e {} descartado(s) por slug \
         repetido — todos em {ANOMALIAS}.",
        dir.display(),
        descartados.len()
    );
    Ok(())
}

/// O `.md` de um acórdão, com as marcas no lugar do CPF e do CNPJ ([`Marcas`]).
fn documento(
    numero: String,
    link: String,
    extraido: Extraido,
    bruto: &str,
) -> (DocHeader, Option<String>, String) {
    let mut sinopse = if extraido.fundamentacao.is_empty() {
        extraido.ementa.clone() // D-TARF-6: sem fundamentação, a sinopse é a própria ementa
    } else {
        extraido.fundamentacao.join("\n\n")
    };
    let mut corpo = html_para_texto(bruto);
    let mut h = DocHeader {
        titulo: numero,
        // Jurisprudência não tem classificação: a trilha fica vazia (D-FMT-2).
        trilha: String::new(),
        ementa: extraido.ementa,
        link,
        orgao: None,
        // `resumo_info` registra proveniência LLM, que aqui não existe: o resumo é do
        // próprio acórdão. E `docs/acordaos/` está fora do alcance do passo
        // `auli-collections <id> sinopse` (que varre só `docs/consultas/`), então o
        // documento nunca é confundido com um pendente.
        resumo_info: None,
    };
    Marcas::default().fechar(&mut [&mut h.ementa, &mut sinopse, &mut corpo]);
    (h, Some(sinopse), corpo)
}

/// Esvazia o lote na árvore, acumulando os contadores. No-op se o lote está vazio.
fn gravar(
    dir: &Path,
    lote: &mut Vec<(DocHeader, Option<String>, String)>,
    criados: &mut usize,
    pulados: &mut usize,
) -> Result<()> {
    if lote.is_empty() {
        return Ok(());
    }
    let (c, p) = mddoc::escrever_lote_se_ausente_com_resumo(dir, lote)?;
    *criados += c;
    *pulados += p;
    lote.clear();
    Ok(())
}

/// Percorre a listagem inteira do grupo, acumulando por GUID.
///
/// Guarda primária (D-TARF-3), sempre dinâmica: os GUIDs únicos coletados têm que bater com o
/// `totalItens` que o próprio portal informa — nunca um total hardcoded.
///
/// A paginação do portal **não é estável**: a listagem vem ordenada por atualização, então um
/// acórdão editado durante os ~46 s da varredura salta para a primeira página e empurra os demais,
/// fazendo um item de fronteira ser visto duas vezes e outro nenhuma (observado: 22.588 de 22.590).
/// Por isso a varredura é repetida enquanto faltar item, acumulando no mesmo mapa — a repetição
/// converge porque cada passada tem um recorte diferente. O `bail!` continua lá para quando nem
/// assim fechar: faltar documento em silêncio é o que não pode.
fn listar(agent: &ureq::Agent, use_cache: bool) -> Result<Vec<Item>> {
    let mut vistos: HashSet<String> = HashSet::new();
    let mut itens: Vec<Item> = Vec::new();
    let mut total_itens = 0usize;

    for tentativa in 1..=TENTATIVAS_LISTAGEM {
        total_itens = percorrer(agent, use_cache, &mut vistos, &mut itens)?;
        if itens.len() >= total_itens {
            break;
        }
        eprintln!(
            "⚠️  listagem: {} de {total_itens} após a passada {tentativa}/{TENTATIVAS_LISTAGEM} \
             (paginação instável); repassando.",
            itens.len()
        );
    }

    if itens.len() < total_itens {
        bail!(
            "listagem incompleta: {} GUIDs únicos coletados em {TENTATIVAS_LISTAGEM} passadas, \
             mas o portal informa totalItens={total_itens}",
            itens.len()
        );
    }
    if itens.len() > total_itens {
        // Acórdão publicado no meio da varredura: superset, não truncamento — segue o jogo.
        println!(
            "ℹ️  {} acórdãos vistos para um totalItens={total_itens}: o acervo cresceu durante a \
             varredura.",
            itens.len()
        );
    }
    Ok(itens)
}

/// Uma passada completa pela paginação, acrescentando ao acumulador o que ainda não foi visto.
/// Devolve o `totalItens` informado na última página lida.
fn percorrer(
    agent: &ureq::Agent,
    use_cache: bool,
    vistos: &mut HashSet<String>,
    itens: &mut Vec<Item>,
) -> Result<usize> {
    let mut pagina = 1usize;
    // Sem valor inicial de propósito: quem manda é o `totalItens` que o portal devolve na 1ª
    // página, e toda saída do laço acontece depois de lê-lo.
    let mut total_itens;

    loop {
        let url = format!(
            "{API_BASE}/PesquisaDocumentos?TamanhoPagina={TAM_PAGINA_LISTAGEM}\
             &NumeroPagina={pagina}&grupos={GRUPO_ACORDAOS}"
        );
        // Live: sempre fresca. A listagem é o que traz acórdãos novos — servi-la do cache
        // congelaria o acervo na primeira coleta e o incremental nunca mais acharia nada.
        let corpo = buscar(agent, &url, use_cache, Cache::Ignorar)?;
        let envelope: Envelope<Item> = serde_json::from_str(&corpo)
            .with_context(|| format!("listagem: JSON inesperado na página {pagina}"))?;
        total_itens = envelope.total_itens;
        if envelope.resultado.is_empty() {
            break;
        }
        for item in envelope.resultado {
            if vistos.insert(item.id.clone()) {
                itens.push(item);
            }
        }
        println!(
            "   página {pagina}: {} acumulados de {total_itens}.",
            itens.len()
        );
        if itens.len() >= total_itens {
            break;
        }
        pagina += 1;
    }
    Ok(total_itens)
}

/// Garante **um item por slug**, mantendo o de `dataDocumento` mais recente (desempate pelo GUID,
/// para a escolha não depender da ordem em que o portal devolveu a listagem).
///
/// O título do acórdão não é identidade: 60 números aparecem em 2+ GUIDs, e conferindo o conteúdo
/// são revisões/republicações do mesmo acórdão (num caso, byte a byte idênticas). Sem este passo o
/// lote ou aborta (dois `numero` textualmente distintos gerando o mesmo `.md`) ou perde documentos
/// em silêncio. Devolve também a linha de registro de cada descartado, para o arquivo de anomalias:
/// a decisão sobre eles é humana.
fn dedup_por_slug(itens: Vec<Item>) -> (Vec<Item>, Vec<String>) {
    let mut melhor: HashMap<String, Item> = HashMap::new();
    let mut descartados: Vec<String> = Vec::new();
    let mut registrar = |perdedor: &Item| {
        descartados.push(format!(
            "SLUG-DUPLICADO\t{}\t{}\t{}",
            perdedor.numero(),
            perdedor.id,
            perdedor.link()
        ));
    };
    for item in itens {
        let slug = mddoc::slug(&item.numero());
        match melhor.get(&slug) {
            None => {
                melhor.insert(slug, item);
            }
            Some(atual) => {
                let chave = |i: &Item| (i.data_documento.clone(), i.id.clone());
                if chave(&item) > chave(atual) {
                    registrar(atual);
                    melhor.insert(slug, item);
                } else {
                    registrar(&item);
                }
            }
        }
    }
    let mut itens: Vec<Item> = melhor.into_values().collect();
    itens.sort_by(|a, b| a.id.cmp(&b.id)); // ordem estável, independente do HashMap
    (itens, descartados)
}

/// HTML bruto do documento: todos os dispositivos, na ordem devolvida, concatenados.
///
/// D-TARF-5: `totalItens` do envelope manda. Truncar em silêncio é proibido — o 475/19 mostra por
/// quê: seu primeiro dispositivo é um stub de 14 caracteres e o acórdão inteiro está no segundo.
fn corpo_bruto(agent: &ureq::Agent, id: &str, use_cache: bool) -> Result<String> {
    let mut partes: Vec<String> = Vec::new();
    let mut pagina = 1usize;
    loop {
        let url = format!(
            "{API_BASE}/documentos/{id}/DocumentoHtml\
             ?NumeroPagina={pagina}&TamanhoPagina={TAM_PAGINA_DISPOSITIVOS}"
        );
        let corpo = buscar(agent, &url, use_cache, Cache::Preferir)?;
        let envelope: Envelope<Dispositivo> = serde_json::from_str(&corpo)
            .with_context(|| format!("corpo de {id}: JSON inesperado na página {pagina}"))?;
        let nesta = envelope.resultado.len();
        partes.extend(envelope.resultado.into_iter().map(|d| d.texto));
        if partes.len() >= envelope.total_itens || nesta == 0 {
            if partes.len() < envelope.total_itens {
                bail!(
                    "documento {id}: portal informa {} dispositivos mas devolveu {}",
                    envelope.total_itens,
                    partes.len()
                );
            }
            break;
        }
        pagina += 1;
    }
    Ok(partes.join("\n"))
}

/// Como uma requisição trata o cache no modo live. Sob `--usecache` a distinção some: ali tudo vem
/// do cache, ou a coleta erra.
#[derive(Clone, Copy, PartialEq)]
enum Cache {
    /// Corpo do documento: imutável para nós (D-TARF-8), então o cache manda.
    Preferir,
    /// Listagem: muda a cada publicação, então vai à rede — mas ainda grava o cache, para o
    /// `--usecache` conseguir reproduzir a coleta inteira offline.
    Ignorar,
}

/// Como a API é pedida, na listagem e no corpo.
fn opcoes() -> GetOpts<'static> {
    GetOpts {
        log_prefix: "RS-tarf",
        accept: Some("application/json"),
        limite_bytes: Some(LIMITE_BYTES),
        ..GetOpts::default()
    }
}

/// GET com cache. Cortesia só em requisição real: cache hit não dorme (como o resto da frota).
fn buscar(agent: &ureq::Agent, url: &str, use_cache: bool, modo: Cache) -> Result<String> {
    if (modo == Cache::Preferir || use_cache)
        && let Some(cached) = cache::read_or_bail(CACHE_BASE, CACHE_KIND, url, use_cache)?
    {
        return Ok(cached);
    }
    let corpo = get_string(agent, url, &opcoes())?;
    cache::write(CACHE_BASE, CACHE_KIND, url, &corpo);
    sleep(COURTESY);
    Ok(corpo)
}

/// Recomeça o arquivo de anomalias com os descartes por slug, que já são conhecidos antes de
/// qualquer requisição de corpo.
///
/// É reescrita, não acréscimo: o conteúdo é inteiramente derivado da rodada — os descartes vêm da
/// listagem e os "sem ementa" nunca viram `.md`, então seguem inéditos e são recalculados sempre.
/// Acrescentar só empilharia as mesmas linhas a cada re-execução.
fn reiniciar_anomalias(descartes: &[String]) -> Result<()> {
    if let Some(pai) = Path::new(ANOMALIAS).parent() {
        std::fs::create_dir_all(pai)?;
    }
    let cabecalho =
        "# tag\tnumero\tid\tlink — gerado por `auli-scraper-rs tarf`; decisão humana.\n";
    std::fs::write(ANOMALIAS, format!("{cabecalho}{}", linhas(descartes)))?;
    Ok(())
}

/// Acrescenta anomalias encontradas durante a coleta, para que uma rodada interrompida ainda deixe
/// registro do que já achou.
///
/// **Este arquivo NÃO é escrito atomicamente, e é decisão, não esquecimento.** A pergunta óbvia —
/// "por que ele não usa o `escrever_atomico` como o resto do pipeline?" — tem três respostas que só
/// valem juntas: (1) o `append` acima existe de propósito, para que uma rodada interrompida deixe
/// registro, e append **não se protege com `rename`**; (2) proteger só o [`reiniciar_anomalias`]
/// daria falsa sensação de segurança sobre um arquivo cuja outra metade continua exposta; (3) o
/// consumidor é humano e o custo de refazer é ~46 requisições — quem lê um arquivo de anomalias
/// truncado percebe, e refazê-lo é barato. Mudar isso é decidir sobre o PAR, não sobre uma linha.
fn anexar_anomalias(novas: &[String]) -> Result<()> {
    use std::io::Write;
    let mut f = std::fs::OpenOptions::new().append(true).open(ANOMALIAS)?;
    f.write_all(linhas(novas).as_bytes())?;
    Ok(())
}

fn linhas(ls: &[String]) -> String {
    ls.iter().map(|l| format!("{l}\n")).collect()
}

// ---------------------------------------------------------------------------
// Extração do cabeçalho (D-TARF-6)
// ---------------------------------------------------------------------------

static RE_TABELA: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?is)<table[^>]*>(.*?)</table>").unwrap());
static RE_LINHA: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?is)<tr[^>]*>(.*?)</tr>").unwrap());
static RE_CELULA: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?is)<t[dh][^>]*>(.*?)</t[dh]>").unwrap());
static RE_FIM_PARAGRAFO: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?is)</p\s*>").unwrap());
/// Parágrafo solto, para o layout em que o cabeçalho NÃO é tabelado.
static RE_PARAGRAFO: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?is)<p[^>]*>(.*?)</p>").unwrap());
/// Tabela inteira, para removê-las e sobrar só o cabeçalho solto.
static RE_TABELA_TODA: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?is)<table[^>]*>.*?</table>").unwrap());
/// Rótulo `EMENTA` **embutido** no mesmo bloco do valor: `EMENTA: ICMS. AUDITORIA…`.
///
/// `\W{0,3}` entre as letras absorve a hifenização de quebra de linha que o export do Word deixa
/// no texto (`EMEN-TA:`, `EMEN TA:`, `EMENT A:`) — ver [`e_rotulo_ementa`].
static RE_ROTULO_EMBUTIDO: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?is)^\s*(e\W{0,3}m\W{0,3}e\W{0,3}n\W{0,3}t\W{0,3}a)\s*[:.]\s*(.+)$").unwrap()
});

/// Só as letras, sem acento e em caixa alta. Reusa o [`mddoc::slug`] — a dobra de acento já está
/// testada lá, e duplicá-la aqui criaria duas tabelas para manter em sincronia.
fn so_letras(s: &str) -> String {
    mddoc::slug(s)
        .chars()
        .filter(char::is_ascii_alphabetic)
        .map(|c| c.to_ascii_uppercase())
        .collect()
}

/// O bloco é o rótulo `EMENTA`, escrito de qualquer jeito?
///
/// Comparar só as letras, e não uma lista de grafias, é deliberado: o portal produz o rótulo a
/// partir de export do Word, e a varredura dos 22.590 acórdãos achou **quatro** grafias
/// (`EMEN-TA:`, `EMEN TA:`, `EMENT A:`, `EMENTA .`) que são o mesmo acidente — a palavra partida
/// no fim de uma linha. Enumerar separadores só adiaria o próximo caso.
fn e_rotulo_ementa(bloco: &str) -> bool {
    so_letras(bloco) == "EMENTA"
}

/// O bloco abre uma seção do acórdão? É a fronteira da fundamentação.
///
/// Sem isto, no layout de cabeçalho solto a "fundamentação" seguiria pelo relatório e pelo voto
/// adentro — medido: o `ACÓRDÃO DO PLENO Nº 090/17` produzia 18.869 caracteres de `## resumo`,
/// contra 943 com a fronteira.
fn e_secao(bloco: &str) -> bool {
    matches!(
        so_letras(bloco).as_str(),
        "ACORDAO" | "RELATORIO" | "VOTO" | "EOVOTO" | "EORELATORIO"
    )
}

/// Os parágrafos da fundamentação: os blocos seguintes, até a primeira seção.
fn ate_a_secao<'a>(blocos: impl Iterator<Item = &'a String>) -> Vec<String> {
    blocos
        .take_while(|b| !e_secao(b))
        .filter(|b| !b.is_empty())
        .cloned()
        .collect()
}

/// Tira um rótulo que tenha sobrado grudado no valor (`EMENTA: EMENTA: ICMS…` existe no acervo).
fn sem_rotulo_repetido(valor: &str) -> String {
    match RE_ROTULO_EMBUTIDO.captures(valor) {
        Some(c) if e_rotulo_ementa(&c[1]) => c[2].trim().to_string(),
        _ => valor.trim().to_string(),
    }
}

/// O que o cabeçalho do acórdão fornece ao documento: a ementa (vira `assunto`) e a fundamentação
/// resumida (vira `## resumo`).
struct Extraido {
    ementa: String,
    fundamentacao: Vec<String>,
}

/// Extrai ementa e fundamentação do cabeçalho tabelado, sobre o HTML BRUTO — a estrutura
/// `<table>/<tr>/<td>` é a âncora, não o texto. Ver a nota de layouts no topo do módulo.
///
/// `None` = nenhuma linha rotulada `EMENTA` em nenhuma tabela ⇒ anomalia; o chamador não emite
/// `.md` (documento sem `assunto` não existe) e registra o caso.
fn extrair(html: &str) -> Option<Extraido> {
    extrair_de_tabela(html).or_else(|| extrair_do_cabecalho_solto(html))
}

/// Cabeçalho **tabelado** — os dois layouts históricos e as duas variações achadas na varredura
/// completa. A âncora é a estrutura; o texto só decide o que é rótulo.
fn extrair_de_tabela(html: &str) -> Option<Extraido> {
    for tabela in RE_TABELA.captures_iter(html) {
        let linhas: Vec<&str> = RE_LINHA
            .captures_iter(&tabela[1])
            .map(|c| c.get(1).unwrap().as_str())
            .collect();
        for (i, linha) in linhas.iter().enumerate() {
            let cels = celulas(linha);
            // O rótulo pode não estar na PRIMEIRA célula: metade dos acórdãos do Pleno recentes tem
            // uma célula de margem (`<td width="2">&nbsp;</td>`) antes dele.
            for (n, cel) in cels.iter().enumerate() {
                let rotulos = paragrafos_alinhados(cel);
                let valores: Vec<String> = cels[n + 1..]
                    .iter()
                    .flat_map(|c| paragrafos_alinhados(c))
                    .collect();

                // (a) rótulo e valor em células distintas, **alinhados por índice**: uma linha pode
                // empilhar dois rótulos numa célula e os dois valores na outra, e aí "o próximo
                // parágrafo" pega o valor do rótulo errado (visto no `ACÓRDÃO 496/21`, que
                // devolvia o número do acórdão recorrido no lugar da ementa).
                if let Some(k) = rotulos.iter().position(|r| e_rotulo_ementa(r))
                    && let Some(ementa) = valores.get(k).filter(|v| !v.is_empty())
                {
                    let mut fundamentacao = ate_a_secao(valores.iter().skip(k + 1));
                    // Layout moderno: a fundamentação continua nas linhas seguintes de rótulo
                    // vazio, até uma linha com rótulo ou o fim da tabela.
                    for seguinte in &linhas[i + 1..] {
                        let cels = celulas(seguinte);
                        let Some(rotulo) = cels.first() else { continue };
                        if !texto_de(rotulo).is_empty() {
                            break;
                        }
                        for c in &cels[1..] {
                            fundamentacao.extend(paragrafos(c));
                        }
                    }
                    return Some(Extraido {
                        ementa: sem_rotulo_repetido(ementa),
                        fundamentacao,
                    });
                }

                // (b) rótulo EMBUTIDO no mesmo parágrafo do valor.
                for (k, p) in rotulos.iter().enumerate() {
                    if let Some(c) = RE_ROTULO_EMBUTIDO.captures(p)
                        && e_rotulo_ementa(&c[1])
                    {
                        let resto = rotulos.iter().skip(k + 1).chain(valores.iter());
                        return Some(Extraido {
                            ementa: sem_rotulo_repetido(&c[2]),
                            fundamentacao: ate_a_secao(resto),
                        });
                    }
                }
            }
        }
    }
    None
}

/// Cabeçalho **não tabelado** — o acórdão abre em parágrafos soltos, com o rótulo como parágrafo
/// próprio ou embutido.
///
/// A busca para na primeira seção (`ACÓRDÃO`/`RELATÓRIO`/`VOTO`) de propósito: sem esse limite, um
/// acórdão que **cita a ementa de outro tribunal** no voto teria a citação promovida a ementa
/// própria — o `ACÓRDÃO DO PLENO Nº 054/12` devolvia `PROCESSUAL CIVIL. RECURSO ESPECIAL`, ementa
/// do STJ transcrita na fundamentação.
fn extrair_do_cabecalho_solto(html: &str) -> Option<Extraido> {
    let fora = RE_TABELA_TODA.replace_all(html, " ");
    let blocos: Vec<String> = RE_PARAGRAFO
        .captures_iter(&fora)
        .map(|c| texto_de(c.get(1).unwrap().as_str()))
        .collect();
    let cabecalho = &blocos[..blocos
        .iter()
        .position(|b| e_secao(b))
        .unwrap_or(blocos.len())];

    for (n, bloco) in cabecalho.iter().enumerate() {
        let resto = || cabecalho.iter().skip(n + 1).filter(|b| !b.is_empty());
        if e_rotulo_ementa(bloco) {
            let mut seguintes = resto();
            let ementa = seguintes.next()?;
            return Some(Extraido {
                ementa: sem_rotulo_repetido(ementa),
                fundamentacao: seguintes.cloned().collect(),
            });
        }
        if let Some(c) = RE_ROTULO_EMBUTIDO.captures(bloco)
            && e_rotulo_ementa(&c[1])
        {
            return Some(Extraido {
                ementa: sem_rotulo_repetido(&c[2]),
                fundamentacao: resto().cloned().collect(),
            });
        }
    }
    None
}

/// HTML de cada célula de uma linha.
fn celulas(linha: &str) -> Vec<&str> {
    RE_CELULA
        .captures_iter(linha)
        .map(|c| c.get(1).unwrap().as_str())
        .collect()
}

/// Texto de um fragmento, em linha única: tags fora, entidades decodificadas, espaços colapsados.
fn texto_de(html: &str) -> String {
    clean(&decode_entidades(&sem_tags(html)))
}

/// Parágrafos não-vazios de uma célula. Sem `<p>`, a célula inteira conta como um parágrafo.
fn paragrafos(celula: &str) -> Vec<String> {
    RE_FIM_PARAGRAFO
        .split(celula)
        .map(texto_de)
        .filter(|p| !p.is_empty())
        .collect()
}

/// Idem, mas **preservando os vazios** — é o que permite casar o k-ésimo rótulo de uma célula com
/// o k-ésimo valor da célula ao lado. Descartar os vazios aqui desalinharia os índices, que é
/// exatamente o defeito que o alinhamento existe para evitar.
fn paragrafos_alinhados(celula: &str) -> Vec<String> {
    RE_FIM_PARAGRAFO.split(celula).map(texto_de).collect()
}

// ---------------------------------------------------------------------------
// HTML → texto (D-TARF-7)
// ---------------------------------------------------------------------------

static RE_STYLE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?is)<style[^>]*>.*?</style>").unwrap());
static RE_SCRIPT: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?is)<script[^>]*>.*?</script>").unwrap());
static RE_COMENTARIO: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?s)<!--.*?-->").unwrap());
static RE_BLOCO: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?is)</(p|div|tr|table|h[1-6]|li|blockquote)>|<br\s*/?>").unwrap()
});
static RE_TAG: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?s)<[^>]+>").unwrap());
static RE_ENTIDADE_NUM: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"&#(x?)([0-9A-Fa-f]+);").unwrap());

/// Corpo integral em texto, cabeçalho tabelado incluído: recorrentes, processo e auto de lançamento
/// viram texto pesquisável, sem frontmatter novo (D-TARF-4).
///
/// O `<style>`/`<script>` são removidos por garantia: no campo `texto` que consumimos eles não
/// aparecem (o CSS `tarfHack` do portal vive só no irmão `textoFormatado`), mas a remoção custa duas
/// regexes e impede que uma mudança de campo despeje CSS dentro do `.md`. As imagens embutidas em
/// `data:` URI (o 141/26 tem três, e sozinhas respondem por ~900 KB do documento) saem junto com as
/// tags: base64 não contém `>`, então `<img …>` é sempre uma tag só.
fn html_para_texto(html: &str) -> String {
    let mut s = html.to_string();
    for re in [&*RE_STYLE, &*RE_SCRIPT, &*RE_COMENTARIO] {
        s = re.replace_all(&s, " ").into_owned();
    }
    s = RE_BLOCO.replace_all(&s, "\n").into_owned();
    let texto = decode_entidades(&sem_tags(&s));
    normalizar_linhas(&texto)
}

fn sem_tags(s: &str) -> String {
    RE_TAG.replace_all(s, " ").into_owned()
}

/// Entidades numéricas (`&#160;`, `&#xA0;`) e o punhado de nomeadas que o portal emite — quase toda
/// a pontuação tipográfica do Word. Numéricas primeiro; `&amp;` por último, para não re-decodificar
/// o que já foi decodificado.
fn decode_entidades(s: &str) -> String {
    let s = RE_ENTIDADE_NUM.replace_all(s, |c: &regex::Captures| {
        let base = if &c[1] == "x" { 16 } else { 10 };
        u32::from_str_radix(&c[2], base)
            .ok()
            .and_then(char::from_u32)
            .map(String::from)
            .unwrap_or_else(|| c[0].to_string())
    });
    let mut s = s.into_owned();
    for (ent, ch) in NOMEADAS {
        if s.contains(ent) {
            s = s.replace(ent, ch);
        }
    }
    s
}

const NOMEADAS: &[(&str, &str)] = &[
    ("&nbsp;", " "),
    ("&ldquo;", "“"),
    ("&rdquo;", "”"),
    ("&lsquo;", "‘"),
    ("&rsquo;", "’"),
    ("&ndash;", "–"),
    ("&mdash;", "—"),
    ("&hellip;", "…"),
    ("&sect;", "§"),
    ("&ordm;", "º"),
    ("&ordf;", "ª"),
    ("&deg;", "°"),
    ("&quot;", "\""),
    ("&apos;", "'"),
    ("&lt;", "<"),
    ("&gt;", ">"),
    ("&amp;", "&"),
];

/// Colapsa espaços por linha e limita a uma linha em branco entre parágrafos.
fn normalizar_linhas(s: &str) -> String {
    let mut out: Vec<String> = Vec::new();
    let mut vazia = false;
    for bruta in s.split('\n') {
        let linha = clean(bruta);
        if linha.is_empty() {
            if !vazia && !out.is_empty() {
                out.push(String::new());
            }
            vazia = true;
        } else {
            out.push(linha);
            vazia = false;
        }
    }
    while out.last().is_some_and(|l| l.is_empty()) {
        out.pop();
    }
    out.join("\n")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ano_do_numero_e_o_corte_de_2020() {
        assert_eq!(ano("ACÓRDÃO 409/26"), Some(2026));
        assert_eq!(ano("ACÓRDÃO 071-24"), Some(2024));
        assert_eq!(ano("ACÓRDÃO Nº 037A/08"), Some(2008));
        assert_eq!(ano("ACÓRDÃO 085/20 fisico"), Some(2020));
        assert_eq!(ano("ACÓRDÃO 1389/2012"), Some(2012));
        // Sem ano reconhecível: fica no acervo (a leitura mais provável é 001/21).
        assert_eq!(ano("Acórdão 00121"), None);
        assert!(no_escopo("ACÓRDÃO 001/20") && no_escopo("Acórdão 36721"));
        assert!(!no_escopo("ACÓRDÃO 1389/12") && !no_escopo("ACÓRDÃO 475/19"));
    }

    #[test]
    fn corpo_maior_que_10_mb_chega_inteiro() {
        use std::io::{Read, Write};
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let url = format!("http://{}/", listener.local_addr().unwrap());
        // O tamanho do 233/23.
        let tamanho = 14 * 1024 * 1024;
        std::thread::spawn(move || {
            for conexao in listener.incoming() {
                let mut s = conexao.unwrap();
                let _ = s.read(&mut [0u8; 4096]);
                // Quem recusa o corpo fecha a conexão no meio: o erro de escrita não é do teste.
                let _ = write!(
                    s,
                    "HTTP/1.1 200 OK\r\nContent-Length: {tamanho}\r\nConnection: close\r\n\r\n{}",
                    "a".repeat(tamanho)
                );
            }
        });
        let corpo = get_string(&build_agent(UA, None), &url, &opcoes()).unwrap();
        assert_eq!(corpo.len(), tamanho);
    }

    /// 510/24 — layout moderno, aparado depois do início do RELATÓRIO.
    const MODERNO: &str = include_str!("../tests/fixtures/tarf-510-24.html");
    /// 141/26 — moderno, com as variações reais: link para o PDF antes da tabela, três recorrentes,
    /// "RECORRIDo(s): os mesmos", recursos ex officio + voluntário e uma linha de rótulo vazio
    /// ANTES da linha da ementa.
    const MODERNO_VARIANTE: &str = include_str!("../tests/fixtures/tarf-141-26.html");
    /// 1389/12 — layout antigo (Word/MsoNormalTable), íntegro: a primeira tabela é só
    /// `RECURSO Nº | ACÓRDÃO Nº` e a ementa mora numa tabela posterior, junto da fundamentação.
    const ANTIGO: &str = include_str!("../tests/fixtures/tarf-1389-12.html");

    #[test]
    fn moderno_extrai_ementa_e_fundamentacao() {
        let e = extrair(MODERNO).expect("510/24 tem linha EMENTA");
        assert_eq!(
            e.ementa,
            "ICMS. INDUSTRIALIZAÇÃO POR ENCOMENDA. ESTABELECIMENTO SIMULADO. DIFERIMENTO \
             INAPLICÁVEL. OPERAÇÃO INTERESTADUAL TRIBUTADA. SIMULAÇÃO. RECURSO VOLUNTÁRIO. \
             DESPROVIMENTO."
        );
        assert_eq!(
            e.fundamentacao.len(),
            6,
            "5 parágrafos + o dispositivo final"
        );
        assert!(e.fundamentacao[0].starts_with("Para fins da legislação tributária"));
        assert!(
            e.fundamentacao
                .last()
                .unwrap()
                .starts_with("Por unanimidade, não conheceram")
        );
    }

    #[test]
    fn moderno_corpo_tem_cabecalho_e_relatorio_e_nao_vaza_css() {
        let corpo = html_para_texto(MODERNO);
        assert!(
            corpo.contains("RECORRENTE"),
            "cabeçalho vira texto pesquisável"
        );
        assert!(corpo.contains("MOINHOS CONSOLATA LTDA."));
        assert!(corpo.contains("23/1404-0025519-8"), "número do processo");
        assert!(corpo.contains("RELATÓRIO"));
        assert!(!corpo.contains("tarfHack"), "nenhum resíduo de CSS");
        assert!(!corpo.contains('{'), "nenhum resíduo de CSS");
    }

    #[test]
    fn moderno_variante_com_pdf_e_multiplos_recorrentes() {
        let e = extrair(MODERNO_VARIANTE).expect("141/26 tem linha EMENTA");
        assert!(
            e.ementa
                .starts_with("RECURSOs ex officio e VOLUNTÁRIO. ITCD.")
        );
        assert_eq!(e.fundamentacao.len(), 9);
        // A linha de rótulo vazio que aparece ANTES da ementa não é confundida com fundamentação.
        assert!(e.fundamentacao[0].starts_with("A transferência de quotas sociais"));
        let corpo = html_para_texto(MODERNO_VARIANTE);
        assert!(corpo.contains("EPIFANIO GENELCI LOSS"));
        assert!(corpo.contains("os mesmos"), "RECORRIDo(s) sem nome próprio");
    }

    #[test]
    fn antigo_separa_ementa_da_fundamentacao_na_mesma_celula() {
        // O caso que a regra do "primeiro parágrafo" existe para atender: no export do Word a
        // célula da ementa carrega também a fundamentação inteira.
        let e = extrair(ANTIGO).expect("1389/12 tem linha EMENTA (na 2ª tabela)");
        assert_eq!(
            e.ementa,
            "ICMS. TRÂNSITO DE MERCADORIA. DOCUMENTO INIDÔNEO. CARGA. CONFERÊNCIA. DIFERENÇAS \
             ENCONTRADAS A MAIOR E A MENOR. IRREGULARIDADES. CONFIGURAM INFRAÇÃO DE NATUREZA \
             MATERIAL QUALIFICADA prevista no art. 8º, I, \"d\" da Lei Nº 6.537/73 e alterações."
        );
        assert!(
            e.ementa.len() < 300,
            "a ementa não pode arrastar a fundamentação: {} chars",
            e.ementa.len()
        );
        assert_eq!(e.fundamentacao.len(), 6);
        assert!(e.fundamentacao[0].starts_with("O trânsito de mercadorias"));
        assert_eq!(e.fundamentacao.last().unwrap(), "Unânime.");
        // A primeira tabela (RECURSO Nº | ACÓRDÃO Nº) não tem rótulo EMENTA e é ignorada sem drama.
        let corpo = html_para_texto(ANTIGO);
        assert!(corpo.contains("RECURSO Nº 171/12") && corpo.contains("ACÓRDÃO Nº 1389/12"));
    }

    #[test]
    fn sem_fundamentacao_devolve_lista_vazia_para_o_fallback() {
        let html = r#"<table><tr><td><p>EMENTA:</p></td>
            <td><p>TAXA DE SERVIÇOS. RECURSO VOLUNTÁRIO DESPROVIDO.</p></td></tr></table>"#;
        let e = extrair(html).unwrap();
        assert_eq!(e.ementa, "TAXA DE SERVIÇOS. RECURSO VOLUNTÁRIO DESPROVIDO.");
        assert!(
            e.fundamentacao.is_empty(),
            "o chamador usa a ementa como sinopse"
        );
    }

    #[test]
    fn sem_linha_ementa_e_anomalia() {
        let html = r#"<table><tr><td><p>RECURSO Nº 762/07</p></td>
            <td><p>ACÓRDÃO Nº 872/07</p></td></tr></table><p>Corpo sem ementa.</p>"#;
        assert!(extrair(html).is_none());
    }

    #[test]
    fn linha_com_rotulo_encerra_a_fundamentacao() {
        let html = r#"<table>
            <tr><td><p>EMENTA:</p></td><td><p>A EMENTA.</p></td></tr>
            <tr><td><p>&nbsp;</p></td><td><p>Fundamento um.</p></td></tr>
            <tr><td><p>OBSERVAÇÃO:</p></td><td><p>Não é fundamentação.</p></td></tr>
            <tr><td><p>&nbsp;</p></td><td><p>Nem isto.</p></td></tr>
        </table>"#;
        let e = extrair(html).unwrap();
        assert_eq!(e.ementa, "A EMENTA.");
        assert_eq!(e.fundamentacao, vec!["Fundamento um."]);
    }

    #[test]
    fn dedup_mantem_a_revisao_mais_recente_e_registra_as_demais() {
        let item = |id: &str, titulo: &str, data: &str| Item {
            id: id.into(),
            titulo: titulo.into(),
            data_documento: data.into(),
        };
        let itens = vec![
            item("aaa", "ACÓRDÃO 051/24", "2024-01-31T00:00:00"),
            item("bbb", "ACÓRDÃO 051/24", "2024-12-10T00:00:00"),
            // Só o espaço duplo difere: `clean` no numero evita que virem uma colisão de slug.
            item("ccc", "ACÓRDÃO  061/25", "2025-05-13T00:00:00"),
            item("ddd", "ACÓRDÃO 061/25", "2025-06-11T00:00:00"),
            item("eee", "ACÓRDÃO 007/26", "2026-02-02T00:00:00"),
        ];
        let (mantidos, descartados) = dedup_por_slug(itens);
        let ids: Vec<&str> = mantidos.iter().map(|i| i.id.as_str()).collect();
        assert_eq!(ids, vec!["bbb", "ddd", "eee"]);
        assert_eq!(descartados.len(), 2);
        assert!(
            descartados
                .iter()
                .all(|l| l.starts_with("SLUG-DUPLICADO\t"))
        );
        assert!(descartados.iter().any(|l| l.contains("aaa")));
        assert!(descartados.iter().any(|l| l.contains("ccc")));
        // E o lote resultante passa na guarda do contrato (nenhum slug repetido).
        assert!(!mantidos.is_empty());
    }

    #[test]
    fn numero_colapsa_espaco_do_titulo() {
        let i = Item {
            id: "x".into(),
            titulo: "ACÓRDÃO  061/25 ".into(),
            data_documento: String::new(),
        };
        assert_eq!(i.numero(), "ACÓRDÃO 061/25");
        assert_eq!(i.link(), "https://tarf.sefaz.rs.gov.br/documento/x");
    }

    #[test]
    fn style_e_imagem_embutida_nao_vazam_para_o_corpo() {
        // O `textoFormatado` do portal embrulha o mesmo conteúdo num <style> da classe tarfHack.
        let html = concat!(
            "<style>.tarfHack p { text-align:justify; } </style>",
            "<span class=\"tarfHack\"><p>Texto do acórdão.</p>",
            "<img src=\"data:image/png;base64,iVBORw0KGgoAAAANSUhEUg\" width=\"29\" />",
            "<p>Fim.</p></span>"
        );
        let corpo = html_para_texto(html);
        assert_eq!(corpo, "Texto do acórdão.\nFim.");
        assert!(!corpo.contains("tarfHack") && !corpo.contains('{'));
        assert!(!corpo.contains("base64"), "data: URI sai junto com a tag");
    }

    #[test]
    fn entidades_numericas_e_tipograficas() {
        // As que o portal emite de fato (nenhuma entidade de letra acentuada apareceu nos 137
        // documentos amostrados — os acentos vêm em UTF-8 direto; só a pontuação do Word e as
        // numéricas são escapadas).
        assert_eq!(texto_de("a&#160;b"), "a b");
        assert_eq!(
            texto_de("&ldquo;cita&#231;&atilde;o&rdquo;"),
            "“citaç&atilde;o”"
        );
        assert_eq!(texto_de("art. 8&ordm; &ndash; inciso"), "art. 8º – inciso");
        assert_eq!(texto_de("&#x2044; e &#8260;"), "⁄ e ⁄");
        assert_eq!(texto_de("a &amp; b"), "a & b");
    }

    #[test]
    fn documento_emitido_faz_round_trip_com_resumo() {
        // Fecha o ciclo: o que este módulo produz é parseável pelo contrato e nasce COM resumo —
        // o que satisfaz por construção a guarda `recusar_jurisprudencia_sem_resumo` do update.
        let e = extrair(MODERNO).unwrap();
        let header = DocHeader {
            titulo: "ACÓRDÃO 510/24".into(),
            trilha: String::new(),
            ementa: e.ementa,
            link: "https://tarf.sefaz.rs.gov.br/documento/ee87f4bc".into(),
            orgao: None,
            resumo_info: None,
        };
        let sinopse = e.fundamentacao.join("\n\n");
        let texto = mddoc::render_doc(&header, Some(&sinopse), &html_para_texto(MODERNO));
        let (h, s, corpo) = mddoc::parse_doc(&texto).unwrap();
        assert_eq!(h, header);
        assert!(s.is_some_and(|s| !s.trim().is_empty()));
        assert!(corpo.contains("RELATÓRIO"));
        assert_eq!(mddoc::slug(&h.titulo), "acordao-510-24");
    }

    #[test]
    fn o_numero_vira_marca_na_ementa_na_sinopse_e_no_corpo() {
        let e = extrair(MODERNO).unwrap();
        let comeco: String = e.ementa.chars().take(12).collect();
        assert!(MODERNO.contains(&comeco), "{comeco}");
        // O 2º só vai no corpo, antes da ementa.
        let html = MODERNO
            .replacen(&comeco, &format!("CNPJ 11.222.333/0001-81 {comeco}"), 1)
            .replacen("RECURSO", "CNPJ 11.444.777/0001-61 RECURSO", 1);
        for sem_fundamentacao in [false, true] {
            let mut e = extrair(&html).unwrap();
            if sem_fundamentacao {
                e.fundamentacao.clear();
            } else {
                e.fundamentacao
                    .push("CPF 529.982.247-25 e 11.222.333/0001-81.".into());
            }
            let (h, sinopse, corpo) =
                documento("ACÓRDÃO 510/24".into(), "https://x".into(), e, &html);
            let sinopse = sinopse.unwrap();
            assert!(h.ementa.contains("CNPJ [CNPJ 1] "), "{}", h.ementa);
            assert!(corpo.contains("CNPJ [CNPJ 1] "), "{corpo}");
            assert!(corpo.contains("CNPJ [CNPJ 2] RECURSO"), "{corpo}");
            if sem_fundamentacao {
                assert_eq!(sinopse, h.ementa);
            } else {
                assert!(sinopse.ends_with("CPF [CPF 1] e [CNPJ 1]."), "{sinopse}");
            }
        }
    }

    // -----------------------------------------------------------------------
    // Os quatro acidentes de origem (varredura completa dos 22.590, 09/08/2026)
    // -----------------------------------------------------------------------
    //
    // Os 83 acórdãos que o extrator recusava não eram um layout novo: eram quatro defeitos
    // pequenos, cada um achado abrindo um documento concreto. Estes fixtures são esses documentos.

    /// 055/21 — rótulo hifenizado pela quebra de linha do Word (`EMEN-TA:`) **e** célula de margem
    /// vazia antes dele.
    const ROTULO_HIFENIZADO: &str = include_str!("../tests/fixtures/tarf-055-21.html");
    /// 001/17 — rótulo e valor no MESMO parágrafo da célula (`EMENTA: ICMS…`).
    const ROTULO_EMBUTIDO: &str = include_str!("../tests/fixtures/tarf-001-17.html");
    /// 090/17 — cabeçalho em parágrafos soltos, sem tabela.
    const CABECALHO_SOLTO: &str = include_str!("../tests/fixtures/tarf-090-17.html");
    /// 054/12 — não tem rótulo de ementa, mas **cita a ementa de um acórdão do STJ** no voto.
    const CITA_OUTRO_TRIBUNAL: &str = include_str!("../tests/fixtures/tarf-054-12.html");

    #[test]
    fn rotulo_hifenizado_pela_quebra_de_linha_e_reconhecido() {
        let e = extrair(ROTULO_HIFENIZADO).expect("`EMEN-TA:` é o rótulo, com hífen e tudo");
        assert!(
            e.ementa
                .starts_with("PROCESSUAL. APELO EXTREMO QUE NÃO ATENDE"),
            "ementa: {}",
            e.ementa
        );
        assert!(
            !e.fundamentacao.is_empty(),
            "a fundamentação vem nas linhas seguintes de rótulo vazio"
        );
    }

    #[test]
    fn rotulo_embutido_no_mesmo_paragrafo_do_valor() {
        let e = extrair(ROTULO_EMBUTIDO).expect("`EMENTA: ICMS…` numa célula só");
        assert!(
            e.ementa.starts_with("ICMS"),
            "o rótulo sai e o valor fica: {}",
            e.ementa
        );
        assert!(
            !e.ementa.to_uppercase().contains("EMENTA"),
            "o rótulo não pode sobrar dentro do valor: {}",
            e.ementa
        );
    }

    #[test]
    fn cabecalho_solto_para_na_primeira_secao() {
        let e = extrair(CABECALHO_SOLTO).expect("cabeçalho sem tabela também tem ementa");
        assert!(e.ementa.starts_with("ITCD. TRANSMISSÃO CAUSA MORTIS"));
        // A fronteira é o que impede o `## resumo` de virar o acórdão inteiro: sem ela este
        // documento produzia 18.869 caracteres, arrastando o relatório e o voto.
        let resumo = e.fundamentacao.join("\n\n");
        assert!(
            resumo.len() < 2_000,
            "a fundamentação parou na seção? {} chars",
            resumo.len()
        );
        assert!(
            !resumo.contains("É o relatório"),
            "o relatório não pode entrar no resumo"
        );
    }

    /// A regressão mais perigosa das quatro: promover a ementa de OUTRO tribunal, citada no voto,
    /// a ementa deste acórdão. Recusar é a resposta certa — o documento vai para as anomalias.
    #[test]
    fn ementa_citada_no_voto_nao_vira_ementa_do_acordao() {
        assert!(
            CITA_OUTRO_TRIBUNAL.contains("RECURSO ESPECIAL"),
            "o fixture precisa conter a citação do STJ para o teste valer"
        );
        assert!(
            extrair(CITA_OUTRO_TRIBUNAL).is_none(),
            "sem rótulo no cabeçalho, nada é extraído — nem o que está citado adiante"
        );
    }
}
