//! acordaos — os acórdãos do Conselho Estadual de Recursos Fiscais do Espírito Santo (CERF), a segunda instância
//! administrativa do ES (o par do TARF do RS, do TAT de SC, do CCRF do PR, do TIT de SP, do CCMG de MG, do TATE de PE e
//! do CCMT de MT), e as súmulas do Conselho. Estudo e decisões D-CERF-1..10: `docs/ESTUDO-ES-Acordaos.md`.
//!
//! FONTE (D-CERF-2) — a "Consulta On-line aos Acórdãos" (`www3.sefaz.es.gov.br/cerf/`): a árvore inteira num JSON
//! (`/cerf/api/menu`), sempre da rede, e um HTML do Word por acórdão, em Windows-1252, no endereço que o `menu.js` do
//! site monta, com o caminho codificado inteiro (as barras viram `%2F`). O HTML fica em cache por endereço: a rodada
//! de atualização só baixa os endereços novos.
//!
//! RECORTE (D-CERF-1, D-CERF-4, D-CERF-9) — as pastas de 2020 em diante, menos as cópias de outro ano dentro delas
//! (`2020/2021`, `2020/2021 - Copia`) e as erratas avulsas; as súmulas, de qualquer ano. Ficam de fora também o
//! acórdão que o site marca como NULO e o de antes de 2020 que esteja numa pasta nova.
//!
//! IDENTIDADE (D-CERF-3, D-CERF-5) — (ano, órgão, tipo no Pleno, número). O número e o ano saem de três fontes que
//! erram uma de cada vez: a linha "Publica Acórdão nº NNN/AAAA" da instrução de serviço, o título do bloco ("ACÓRDÃO
//! N.º NNN/AAAA DA …") e o nome do arquivo, que só confirma. Vale a leitura com o ano da pasta e, entre elas, a mais
//! repetida. O órgão sai do título do bloco e é conferido com a pasta. É o título:
//! `Acórdão CERF 2ª Câmara nº 288/2026`, `Acórdão CERF Pleno (Revista) nº 001/2026`, `Súmula CERF nº 004/2015`. O
//! mesmo título duas vezes: com o texto igual, fica um; a versão corrigida (`-ERRATA` no nome) fica no lugar da
//! original; o resto para a rodada. O "parte 02" (os votos do 140/2021) vai para o fim do corpo do acórdão do mesmo
//! nome.
//!
//! DOCUMENTO (D-CERF-6, D-CERF-7) — `ementa` = a manchete da EMENTA (na linha do rótulo, na seguinte ou, sem o rótulo,
//! a linha em maiúsculas antes das razões); `## resumo` = o resultado por extenso, a votação,
//! a publicação no DIO/ES e a ementa, sem LLM; `## corpo` = do tipo do recurso ao fim da decisão, sem a instrução de
//! serviço do começo nem a intimação, a sessão e as assinaturas do fim. O resultado fala da cobrança e sai da "ação
//! fiscal procedente / improcedente / parcialmente procedente", nunca do "provido" sozinho, que depende de quem
//! recorreu. A decisão manda sobre a manchete, e, com mais de uma votação, vale a última.
//!
//! PARTES (D-CERF-8) — os nomes das partes e dos advogados não são gravados: as linhas do cabeçalho dizem "o contribuinte" ou
//! "a Fazenda Pública Estadual", e a do advogado sai. A turma que recorre de ofício fica, e também a inscrição estadual. O
//! nome de uma pessoa que o texto repete vira "[NOME OMITIDO]" ([`auli_scraper_kit::pessoais`]); o de empresa, no meio do
//! texto, fica, e o de quem julga ou fala pelo Estado também. O CPF e o CNPJ viram `[CPF 1]` e `[CNPJ 1]` ([`Marcas`]),
//! numa conta só para o acórdão e o "parte 02". O nome do arquivo, no `link`, só traz o prenome de conselheiros.
//!
//! GUARDAS — a rodada lê tudo antes de gravar e junta numa lista o que não reconheceu: o título do bloco que falta, o
//! número em que as fontes empatam, o órgão da pasta que não bate com o do texto, os dois resultados numa votação só,
//! a manchete com dois resultados quando a decisão não diz nenhum, a mesma identidade com texto diferente, a linha do
//! cabeçalho sem um campo conhecido, que pode trazer um nome. Com a lista não vazia, nada é gravado. O `--usecache` lê a
//! lista e os acórdãos do cache, sem rede.

use std::collections::{BTreeMap, HashMap};
use std::path::Path;
use std::sync::LazyLock;
use std::thread::sleep;
use std::time::Duration;

use anyhow::{Context, Result, anyhow, bail};
use regex::Regex;
use serde_json::Value;

use auli_contract::mddoc::{self, DocHeader};
use auli_scraper_kit::cache;
use auli_scraper_kit::html::{Opcoes, html_para_texto};
use auli_scraper_kit::http::GetOpts;
use auli_scraper_kit::pessoais::{Marcas, pessoas, pessoas_do_texto, sem_dados_pessoais};

const BASE: &str = "https://www3.sefaz.es.gov.br/cerf";
const DOCS_DIR: &str = "../data/es/docs/acordaos";
const CACHE: &str = "acordaos";
/// Antes de cada pedido (D-FROTA-ROBOTS).
const CORTESIA: Duration = Duration::from_secs(1);
const TENTATIVAS: u32 = 3;
const ESPERA: Duration = Duration::from_secs(5);
/// O corte de ano dos acórdãos (D-CERF-1); as súmulas não têm corte.
const ANO_MINIMO: u32 = 2020;
const ACORDAOS: &str = "ACÓRDÃOS";
const SUMULAS: &str = "SÚMULAS";
const LOG: &str = "ES acórdãos";

type Doc = (DocHeader, Option<String>, String);

pub fn run(data_dir: &str, use_cache: bool) -> Result<()> {
    let agente = (!use_cache)
        .then(|| auli_scraper_kit::build_agent(crate::UA, Some(Duration::from_secs(60))));
    let s = selecionar(&lista(agente.as_ref(), data_dir)?)?;
    let sumulas = s.arquivos.iter().filter(|a| a.sumula).count();
    println!(
        "📇 Lista do CERF: {} arquivos de acórdãos de {ANO_MINIMO} em diante e {sumulas} súmulas; fora: {} cópias de \
         outro ano e {} erratas avulsas.",
        s.arquivos.len() - sumulas,
        s.copias,
        s.erratas
    );
    let (docs, fora) = ler(&s.arquivos, |a| html(agente.as_ref(), data_dir, &a.url()))?;
    for (motivo, n) in &fora {
        println!("   fora: {n} {motivo}");
    }

    let dir = Path::new(DOCS_DIR);
    std::fs::create_dir_all(dir).with_context(|| format!("criar {DOCS_DIR}"))?;
    let (criados, pulados) = mddoc::escrever_lote_se_ausente_com_resumo(dir, &docs)?;
    println!(
        "✅ árvore {}: {criados} novo(s), {pulados} já existente(s) (pulados). Rode `scripts/build-packs.sh es \
         acordaos` para indexar.",
        dir.display()
    );
    Ok(())
}

// ───────────────────────────── rede ─────────────────────────────

/// A árvore inteira do site (JSON, UTF-8). Sempre da rede, fora do `--usecache`.
fn lista(agente: Option<&ureq::Agent>, data_dir: &str) -> Result<Value> {
    let url = format!("{BASE}/api/menu");
    let json = match agente {
        None => cache::read(data_dir, CACHE, &url)
            .ok_or_else(|| anyhow!("cache miss para {url} (modo --usecache, sem rede)"))?,
        Some(agente) => {
            sleep(CORTESIA);
            let json = auli_scraper_kit::http::get_string(
                agente,
                &url,
                &GetOpts {
                    log_prefix: LOG,
                    accept: Some("application/json"),
                    base_delay: ESPERA,
                    ..Default::default()
                },
            )?;
            cache::write(data_dir, CACHE, &url, &json);
            json
        }
    };
    serde_json::from_str(&json).with_context(|| format!("{url}: a lista não é JSON"))
}

/// O HTML de um acórdão, do cache ou da rede, já decodificado: o Word grava em Windows-1252, e o cabeçalho da
/// resposta declara dois charsets.
fn html(agente: Option<&ureq::Agent>, data_dir: &str, url: &str) -> Result<String> {
    if let Some(html) = cache::read(data_dir, CACHE, url) {
        return Ok(html);
    }
    let Some(agente) = agente else {
        bail!("cache miss para {url} (modo --usecache, sem rede)");
    };
    let html = cp1252(&baixar(agente, url)?);
    cache::write(data_dir, CACHE, url, &html);
    Ok(html)
}

/// O Word do CERF grava em Windows-1252, qualquer que seja o charset que o cabeçalho declare.
fn cp1252(bytes: &[u8]) -> String {
    encoding_rs::WINDOWS_1252.decode(bytes).0.into_owned()
}

fn baixar(agente: &ureq::Agent, url: &str) -> Result<Vec<u8>> {
    println!("Fetching: {url}");
    let mut espera = ESPERA;
    let mut ultimo = anyhow!("sem tentativa");
    for tentativa in 1..=TENTATIVAS {
        sleep(CORTESIA);
        match agente
            .get(url)
            .call()
            .and_then(|mut r| r.body_mut().read_to_vec())
        {
            Ok(b) if !b.is_empty() => return Ok(b),
            Ok(_) => ultimo = anyhow!("resposta vazia"),
            Err(e) => ultimo = anyhow!(e),
        }
        if tentativa < TENTATIVAS {
            eprintln!(
                "⚠️  {LOG}: {url}: tentativa {tentativa} falhou ({ultimo}); de novo em {espera:?}"
            );
            sleep(espera);
            espera *= 2;
        }
    }
    Err(anyhow!("{url}: {TENTATIVAS} tentativas falharam: {ultimo}"))
}

/// O `encodeURIComponent` do JavaScript, que o `menu.js` aplica a cada parte do endereço.
fn componente(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for b in s.bytes() {
        if b.is_ascii_alphanumeric() || b"-_.!~*'()".contains(&b) {
            out.push(b as char);
        } else {
            out.push_str(&format!("%{b:02X}"));
        }
    }
    out
}

// ───────────────────────────── a lista ─────────────────────────────

/// Um arquivo da árvore.
#[derive(Debug)]
struct Arquivo {
    /// A pasta do ano ("2025"); vazia nas súmulas, que ficam na raiz da categoria.
    ano: String,
    /// O caminho dentro da pasta do ano, com o nome do arquivo ("Segunda Câmara/AC024_2025 V Bismarck.htm").
    caminho: String,
    sumula: bool,
}

impl Arquivo {
    fn url(&self) -> String {
        let categoria = if self.sumula { SUMULAS } else { ACORDAOS };
        let ano = if self.ano.is_empty() {
            String::new()
        } else {
            format!("{}/", componente(&self.ano))
        };
        format!(
            "{BASE}/doc/{}/{ano}{}",
            componente(categoria),
            componente(&self.caminho)
        )
    }

    fn nome(&self) -> &str {
        self.caminho.rsplit('/').next().unwrap_or_default()
    }

    /// A pasta do ano e as subpastas, sem o nome do arquivo.
    fn pasta(&self) -> String {
        let sub = self.caminho.rsplit_once('/').map_or("", |(p, _)| p);
        format!("{}/{sub}", self.ano)
    }
}

struct Selecao {
    arquivos: Vec<Arquivo>,
    copias: usize,
    erratas: usize,
}

/// A subpasta com nome de ano dentro da pasta de um ano é cópia (`2020/2021`, `2020/2021 - Copia`).
static COPIA: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^\d{4}\b").unwrap());
/// A errata avulsa ("Errata AC049-2020.htm"), que corrige um campo de outro acórdão.
static ERRATA_AVULSA: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)^errata\b").unwrap());

/// Os arquivos a ler: as pastas de acórdãos de 2020 em diante, sem as cópias e as erratas avulsas, e as súmulas.
fn selecionar(menu: &Value) -> Result<Selecao> {
    let mut s = Selecao {
        arquivos: Vec::new(),
        copias: 0,
        erratas: 0,
    };
    let acordaos = menu[ACORDAOS]
        .as_object()
        .ok_or_else(|| anyhow!("a lista não traz a categoria {ACORDAOS}"))?;
    for (ano, pasta) in acordaos {
        let n: u32 = ano
            .parse()
            .map_err(|_| anyhow!("{ACORDAOS}: a pasta {ano:?} não é um ano"))?;
        if n < ANO_MINIMO {
            continue;
        }
        for (caminho, nome) in arquivos_de(pasta)? {
            if caminho.first().is_some_and(|p| COPIA.is_match(p)) {
                s.copias += 1;
            } else if ERRATA_AVULSA.is_match(&nome) {
                s.erratas += 1;
            } else {
                s.arquivos.push(Arquivo {
                    ano: ano.clone(),
                    caminho: juntar(&caminho, &nome),
                    sumula: false,
                });
            }
        }
    }
    if s.arquivos.is_empty() {
        bail!("a lista não trouxe nenhum acórdão de {ANO_MINIMO} em diante");
    }
    // As súmulas ficam na pasta `_ROOT_`, que o `menu.js` tira do endereço.
    for (caminho, nome) in arquivos_de(&menu[SUMULAS])? {
        let caminho: Vec<String> = caminho.into_iter().filter(|p| p != "_ROOT_").collect();
        s.arquivos.push(Arquivo {
            ano: String::new(),
            caminho: juntar(&caminho, &nome),
            sumula: true,
        });
    }
    Ok(s)
}

fn juntar(caminho: &[String], nome: &str) -> String {
    caminho
        .iter()
        .map(String::as_str)
        .chain([nome])
        .collect::<Vec<_>>()
        .join("/")
}

/// Os arquivos de uma pasta da árvore, com as subpastas de cada um: cada pasta é um objeto, e a lista `_FILES_`
/// traz os arquivos dela.
fn arquivos_de(pasta: &Value) -> Result<Vec<(Vec<String>, String)>> {
    fn andar(
        no: &Value,
        caminho: &mut Vec<String>,
        out: &mut Vec<(Vec<String>, String)>,
    ) -> Result<()> {
        let no = no
            .as_object()
            .ok_or_else(|| anyhow!("a pasta {caminho:?} da lista não é um objeto"))?;
        for (k, v) in no {
            if k == "_FILES_" {
                for f in v.as_array().into_iter().flatten() {
                    let nome = f["file"]
                        .as_str()
                        .ok_or_else(|| anyhow!("um arquivo da pasta {caminho:?} não tem `file`"))?;
                    out.push((caminho.clone(), nome.to_string()));
                }
            } else {
                caminho.push(k.clone());
                andar(v, caminho, out)?;
                caminho.pop();
            }
        }
        Ok(())
    }
    let mut out = Vec::new();
    andar(pasta, &mut Vec::new(), &mut out)?;
    Ok(out)
}

// ───────────────────────────── a leitura ─────────────────────────────

/// O que a leitura de um arquivo deu: um documento, com o ano da identidade, ou o motivo de ficar de fora.
enum Leitura {
    Doc(u32, Box<Doc>),
    Fora(&'static str),
}

/// O "parte 02" de um acórdão ("AC140_2021-parte 02.htm"): o principal é o mesmo nome sem o sufixo.
static PARTE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)^(.*?)\s*-\s*parte\s*0*2\s*\.htm$").unwrap());
/// A versão corrigida de um acórdão ("AC049_2020-ERRATA.htm").
static CORRIGIDA: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)errata").unwrap());

/// Lê todos os arquivos e devolve os documentos e quantos ficaram de fora, por motivo. O que não foi reconhecido vai
/// para uma lista; com a lista não vazia, a rodada para sem devolver nada.
fn ler(
    arquivos: &[Arquivo],
    mut buscar: impl FnMut(&Arquivo) -> Result<String>,
) -> Result<(Vec<Doc>, BTreeMap<&'static str, usize>)> {
    let mut lidos: Vec<(&Arquivo, u32, Doc)> = Vec::new();
    let mut partes: Vec<(&Arquivo, Vec<String>)> = Vec::new();
    let mut fora: BTreeMap<&'static str, usize> = BTreeMap::new();
    let mut problemas: Vec<String> = Vec::new();
    for a in arquivos {
        let linhas = linhas(&buscar(a)?);
        if PARTE.is_match(a.nome()) {
            partes.push((a, linhas));
            continue;
        }
        let leitura = if a.sumula {
            sumula(a, &linhas)
        } else {
            acordao(a, &linhas)
        };
        match leitura {
            Ok(Leitura::Doc(ano, doc)) => lidos.push((a, ano, *doc)),
            Ok(Leitura::Fora(motivo)) => *fora.entry(motivo).or_default() += 1,
            Err(e) => problemas.push(format!("{}: {e:#}", a.url())),
        }
    }
    // O "parte 02" vai para o documento do acórdão principal depois de tirar os repetidos: o principal pode ter uma
    // cópia, com o mesmo texto, em outra pasta.
    let mut votos: Vec<(String, Vec<String>)> = Vec::new();
    for (p, linhas) in partes {
        let principal = PARTE.replace(p.nome(), "$1.htm");
        match lidos
            .iter()
            .find(|(a, _, _)| a.pasta() == p.pasta() && a.nome() == principal)
        {
            Some((_, _, doc)) => votos.push((doc.0.titulo.clone(), linhas)),
            None => problemas.push(format!(
                "{}: o acórdão `{principal}` não está na mesma pasta",
                p.url()
            )),
        }
    }
    let mut docs = sem_repetidos(lidos, &mut problemas);
    for (titulo, linhas) in votos {
        if let Some(doc) = docs.iter_mut().find(|d| d.0.titulo == titulo) {
            anexar_parte(&mut doc.2, &linhas);
        }
    }
    if !problemas.is_empty() {
        for p in &problemas {
            eprintln!("❌ {p}");
        }
        bail!(
            "{} arquivo(s) do CERF não reconhecido(s), listados acima: nada foi gravado",
            problemas.len()
        );
    }
    // O último passo, com os votos do "parte 02" já no corpo: a conta é uma só para o documento.
    for (h, resumo, corpo) in &mut docs {
        let mut campos = vec![&mut h.ementa];
        campos.extend(resumo);
        campos.push(corpo);
        Marcas::default().fechar(&mut campos);
    }
    Ok((docs, fora))
}

/// Um documento por título. Com o texto igual, fica o da pasta do próprio ano, ou o primeiro; com o texto
/// diferente, a versão corrigida fica no lugar da original, e o resto é problema.
fn sem_repetidos(lidos: Vec<(&Arquivo, u32, Doc)>, problemas: &mut Vec<String>) -> Vec<Doc> {
    let mut docs: Vec<(&Arquivo, u32, Doc)> = Vec::with_capacity(lidos.len());
    let mut indice: HashMap<String, usize> = HashMap::new();
    for (a, ano, doc) in lidos {
        let Some(&i) = indice.get(&doc.0.titulo) else {
            indice.insert(doc.0.titulo.clone(), docs.len());
            docs.push((a, ano, doc));
            continue;
        };
        let (b, _, anterior) = &docs[i];
        let mesmo_texto =
            anterior.0.ementa == doc.0.ementa && anterior.1 == doc.1 && anterior.2 == doc.2;
        let trocar = if mesmo_texto {
            b.ano.parse() != Ok(ano) && a.ano.parse() == Ok(ano)
        } else {
            match (CORRIGIDA.is_match(b.nome()), CORRIGIDA.is_match(a.nome())) {
                (true, false) => false,
                (false, true) => true,
                _ => {
                    problemas.push(format!(
                        "{} aparece duas vezes, com textos diferentes: {} e {}",
                        doc.0.titulo,
                        b.url(),
                        a.url()
                    ));
                    false
                }
            }
        };
        if trocar {
            docs[i] = (a, ano, doc);
        }
    }
    docs.into_iter().map(|(_, _, d)| d).collect()
}

static CORPO_HTML: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?is)<body\b[^>]*>(.*)</body>").unwrap());

/// As linhas do texto, um parágrafo do Word por linha. Só o `<body>`: o `<title>` do `<head>` não é texto.
fn linhas(html: &str) -> Vec<String> {
    let corpo = CORPO_HTML
        .captures(html)
        .map_or(html, |c| c.get(1).unwrap().as_str());
    html_para_texto(corpo, Opcoes::default())
        .lines()
        .map(str::to_string)
        .collect()
}

/// Os votos do "parte 02" no fim do corpo, sem a linha da instrução de serviço que os abre. O nome da parte, que cada voto
/// repete no seu cabeçalho, vira o papel dela, a linha do advogado sai, com a OAB, e o nome das pessoas também (D-CERF-8).
fn anexar_parte(corpo: &mut String, linhas: &[String]) {
    static RECORRENTE: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"(?m)^RECORRENTE: (.+)$").unwrap());
    static ADVOGADO: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"(?im)^ADVOGAD[OA]S?\s*:.*\n?").unwrap());
    let inicio = usize::from(
        linhas
            .first()
            .is_some_and(|l| l.starts_with("INSTRUÇÃO DE SERVIÇO")),
    );
    corpo.push_str("\n\nVotos publicados à parte, no arquivo \"parte 02\":\n");
    let mut votos = ADVOGADO
        .replace_all(&linhas[inicio..].join("\n"), "")
        .into_owned();
    if let Some(c) = RECORRENTE.captures(&votos) {
        let palavras: Vec<&str> = c[1]
            .split(|c: char| !c.is_alphanumeric())
            .filter(|p| !p.is_empty())
            .collect();
        let parte = Regex::new(&format!(r"\b{}\b\.?", palavras.join(r"\W+"))).unwrap();
        votos = parte.replace_all(&votos, CONTRIBUINTE).into_owned();
    }
    let nomes = pessoas(citados(&votos));
    corpo.push_str(&sem_dados_pessoais(&votos, &nomes));
}

// ───────────────────────────── o acórdão ─────────────────────────────

/// A linha da instrução de serviço que abre o texto; às vezes grudada na anterior ("… DE 2021.6Publica Acórdão").
static PUBLICA: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)publica\s+(?:o\s+)?ac[óo]rd[ãa]o\s+n\s*[º°o.]*\s*(\d{1,4})\s*/\s*(\d{4})\b")
        .unwrap()
});
/// O título do bloco do acórdão ("ACÓRDÃO N.º 260/2020 DA PRIMEIRA CÂMARA DE JULGAMENTO", "ACÓRDÃO Nº 001/2026 –
/// PLENO/CERF"), às vezes sem a primeira letra ("CÓRDÃO N.º").
static TITULO: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^A?C[ÓO]RD[ÃA]O\s+(?:N|\d)").unwrap());
static NUMERO_DO_TITULO: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^A?C[ÓO]RD[ÃA]O\s+(?:N\s*\.?\s*[º°o]*\s*)?(\d{1,4})\s*/\s*(\d{4})\b").unwrap()
});
/// O nome do arquivo ("AC260_2020.htm", "AC035_2024 V Hudson.htm").
static NUMERO_DO_NOME: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)^AC\s*(\d{1,4})\s*[_\-\s]\s*(\d{4})\b").unwrap());
/// O tipo do recurso, na linha antes do título ("RECURSO VOLUNTÁRIO", "RECURSOS DE OFÍCIO E VOLUNTÁRIO"); às vezes no
/// fim da linha do "Art. 1.º … conforme abaixo:", e uma vez sem o R ("ECURSO VOLUNTÁRIO").
static TIPO: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?:^|:\s*)(R?ECURSOS?\b.*)$").unwrap());
static EMENTA: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^\W*EMENTA\s*:?\s*(.*)$").unwrap());
/// O começo da decisão: o rótulo DECISÃO ou, sem ele, o "ACORDA" que a abre.
static DECISAO: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^(?:DECIS[ÃA]O\s*:?$|ACORDAM?\b)").unwrap());
/// Uma palavra em minúsculas: os parágrafos das razões da ementa têm; a manchete e os campos do cabeçalho, não.
static MINUSCULAS: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\p{Ll}{3,}").unwrap());
static TOPICOS: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\s[-–]\s").unwrap());
/// O que vem depois da decisão: a intimação, a lista de quem participou da sessão (às vezes com sobra do Word na frente:
/// ".Participaram", "P Participaram", "Par Participaram"), o local, a data e as assinaturas.
static FIM: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"(?i)^(?:(?:\.|p\s*|par\s+)?participaram\b|intima[çc][ãa]o\s*:?$|vit[óo]ria\s*,\s*\d)",
    )
    .unwrap()
});
/// A marca que o site põe no acórdão anulado ("Acórdão258/2020 NULO").
static NULO: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\bNULO\b").unwrap());
static DIO: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"DIO/ES\s*:\s*(\d{2}/\d{2}/\d{4})").unwrap());

/// O termo do resultado: o da ação fiscal decide a cobrança (§5.3 do estudo). "Parcialmente a procedente" é erro de
/// digitação publicado.
const TERMO: &str =
    r"(parcialmente\s+(?:a\s+)?procedente|procedente\s+em\s+parte|improcedente|procedente)";
static AF_NA_DECISAO: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(&format!(
        r"(?i)\b{TERMO}\s+a\s+a[çc][ãa]o\s+fiscal\b|\ba\s+a[çc][ãa]o\s+fiscal\s+{TERMO}"
    ))
    .unwrap()
});
static AF_NA_MANCHETE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(&format!(r"(?i)\ba[çc][ãa]o\s+fiscal\s+{TERMO}")).unwrap());
/// O auto de infração parcialmente subsistente com a ação fiscal procedente: a multa foi reduzida.
static AUTO_PARCIAL: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)\bparcialmente\s+subsistente\s+o\s+auto\b").unwrap());
/// A decisão em mais de uma votação ("1) Em primeira votação – recurso de ofício: … 2) Em segunda votação – recurso
/// voluntário: …"), em que cada uma julga uma parte.
static SEGUNDA_VOTACAO: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)\bsegunda\s+vota[çc][ãa]o\b").unwrap());
static VOTACAO: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)\b(?:à|a|por)\s+unanimidade|\bpor\s+maioria|\bvoto\s+(?:de\s+)?(?:desempate|qualidade)").unwrap()
});

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum AcaoFiscal {
    Procedente,
    Parcial,
    Improcedente,
}

impl AcaoFiscal {
    fn de(termo: &str) -> Self {
        let t = termo.to_lowercase();
        if t.starts_with("improcedente") {
            Self::Improcedente
        } else if t.contains("parcial") || t.contains("em parte") {
            Self::Parcial
        } else {
            Self::Procedente
        }
    }
}

/// Os termos de ação fiscal em `texto`, na ordem, com as repetições.
fn acoes_fiscais(re: &Regex, texto: &str) -> Vec<AcaoFiscal> {
    re.captures_iter(texto)
        .map(|c| AcaoFiscal::de(c.iter().skip(1).flatten().next().unwrap().as_str()))
        .collect()
}

fn orgao_do_titulo(s: &str) -> Option<&'static str> {
    let s = s.to_lowercase();
    if s.contains("primeira câmara") {
        Some("1ª Câmara")
    } else if s.contains("segunda câmara") {
        Some("2ª Câmara")
    } else if s.contains("pleno") {
        Some("Pleno")
    } else {
        None
    }
}

fn orgao_da_pasta(pasta: &str) -> Option<&'static str> {
    let p = pasta.to_lowercase();
    if p.contains("pleno") {
        Some("Pleno")
    } else if p.contains("primeira") {
        Some("1ª Câmara")
    } else if p.contains("segunda") {
        Some("2ª Câmara")
    } else {
        None
    }
}

/// O tipo do recurso no Pleno, que tem uma numeração para cada um: o da pasta e o do texto.
fn tipo_no_pleno(s: &str) -> Option<&'static str> {
    let s = s.to_lowercase();
    if s.contains("revista") {
        Some("Revista")
    } else if s.contains("volunt") {
        Some("Voluntário")
    } else {
        None
    }
}

/// O número e o ano. A linha "Publica" erra quando foi copiada do arquivo anterior ou digitada errado ("1490/2021"); o
/// título do bloco, quando ficou o ano do modelo ("013/2010" num acórdão de 2021); o nome do arquivo erra com o
/// título ("AC035_2024 V Hudson.htm", o 035/2025 da pasta de 2025) e por isso só confirma uma leitura do texto. Vale
/// a leitura com o ano da pasta e, entre elas, a mais repetida; o empate é problema (D-CERF-3).
fn identidade(
    publica: Option<(u32, u32)>,
    titulo: Option<(u32, u32)>,
    nome: Option<(u32, u32)>,
    ano_da_pasta: Option<u32>,
) -> Result<(u32, u32)> {
    let mut votos: Vec<((u32, u32), usize)> = Vec::new();
    for f in [publica, titulo].into_iter().flatten() {
        match votos.iter_mut().find(|(v, _)| *v == f) {
            Some((_, n)) => *n += 1,
            None => votos.push((f, 1)),
        }
    }
    if let Some((_, n)) = votos.iter_mut().find(|(v, _)| Some(*v) == nome) {
        *n += 1;
    }
    let peso = |&((_, ano), n): &((u32, u32), usize)| (Some(ano) == ano_da_pasta, n);
    votos.sort_by_key(|v| std::cmp::Reverse(peso(v)));
    match votos.as_slice() {
        [] => bail!("sem o número do acórdão na linha \"Publica\" nem no título"),
        [a, b, ..] if peso(a) == peso(b) => bail!(
            "o número não fecha: a linha \"Publica\" diz {publica:?}, o título {titulo:?} e o nome do arquivo {nome:?}"
        ),
        [(v, _), ..] => Ok(*v),
    }
}

fn num_ano(c: Option<regex::Captures>) -> Option<(u32, u32)> {
    c.map(|c| (c[1].parse().unwrap(), c[2].parse().unwrap()))
}

/// A manchete sem o rótulo EMENTA: a linha em maiúsculas, com os tópicos separados por travessão, logo antes dos
/// parágrafos das razões e logo depois de um campo do cabeçalho ("ADVOGADA: …"). Sem o campo antes, a linha pode ser
/// o fim de uma manchete de duas linhas, e não vale.
fn manchete_sem_rotulo(linhas: &[String], titulo: usize, decisao: usize) -> Option<usize> {
    let mut i = decisao;
    while i > titulo + 1 && MINUSCULAS.is_match(&linhas[i - 1]) {
        i -= 1;
    }
    let m = i - 1;
    (m > titulo + 1
        && TOPICOS.is_match(&linhas[m])
        && !linhas[m].contains(':')
        && linhas[m - 1].contains(':'))
    .then_some(m)
}

/// A posição da primeira linha de `linhas[desde..]` que casa com `re`.
fn achar(linhas: &[String], desde: usize, re: &Regex) -> Option<usize> {
    linhas
        .get(desde..)?
        .iter()
        .position(|l| re.is_match(l))
        .map(|i| desde + i)
}

fn acordao(a: &Arquivo, linhas: &[String]) -> Result<Leitura> {
    let t = achar(linhas, 0, &TITULO)
        .ok_or_else(|| anyhow!("sem o título do acórdão (\"ACÓRDÃO N.º NNN/AAAA DA <órgão>\")"))?;
    let (numero, ano) = identidade(
        num_ano(linhas[..t].iter().find_map(|l| PUBLICA.captures(l))),
        num_ano(NUMERO_DO_TITULO.captures(&linhas[t])),
        num_ano(NUMERO_DO_NOME.captures(a.nome())),
        a.ano.parse().ok(),
    )?;
    let orgao = orgao_do_titulo(&linhas[t])
        .ok_or_else(|| anyhow!("o título não diz o órgão: {:?}", linhas[t]))?;
    let pasta = orgao_da_pasta(&a.pasta())
        .ok_or_else(|| anyhow!("a pasta {:?} não diz o órgão", a.pasta()))?;
    if pasta != orgao {
        bail!("a pasta diz {pasta}, e o texto diz {orgao}");
    }

    let tipo = t
        .checked_sub(1)
        .and_then(|i| TIPO.captures(&linhas[i]))
        .map(|c| c.get(1).unwrap().as_str())
        .ok_or_else(|| {
            anyhow!(
                "o acórdão não começa pelo tipo do recurso: {:?}",
                t.checked_sub(1).map(|i| &linhas[i])
            )
        })?;
    let rotulo = if orgao == "Pleno" {
        let da_pasta = tipo_no_pleno(&a.pasta());
        let do_texto = tipo_no_pleno(tipo);
        if da_pasta.is_none() || da_pasta != do_texto {
            bail!("no Pleno, a pasta diz {da_pasta:?} e o texto diz {tipo:?}");
        }
        format!("Pleno ({})", do_texto.unwrap())
    } else {
        orgao.to_string()
    };
    let titulo = format!("Acórdão CERF {rotulo} nº {numero:03}/{ano}");

    let d = achar(linhas, t, &DECISAO).ok_or_else(|| anyhow!("sem a DECISÃO"))?;
    // A manchete é o resto da linha "EMENTA:" ou, com o rótulo sozinho, a linha seguinte; os parágrafos seguintes, até
    // a DECISÃO, são as razões.
    let rotulo_da_ementa = achar(linhas, t, &EMENTA).filter(|&e| e < d);
    let (m, manchete) = match rotulo_da_ementa {
        Some(e) => match &EMENTA.captures(&linhas[e]).unwrap()[1] {
            "" if e + 1 < d => (e + 1, linhas[e + 1].clone()),
            "" => bail!("a EMENTA não traz a manchete"),
            resto => (e, resto.to_string()),
        },
        None => manchete_sem_rotulo(linhas, t, d)
            .map(|m| (m, linhas[m].clone()))
            .ok_or_else(|| anyhow!("sem a EMENTA"))?,
    };
    let f = achar(linhas, d, &FIM)
        .ok_or_else(|| anyhow!("sem o fim da decisão (\"Participaram da sessão…\")"))?;
    if linhas[f..].iter().any(|l| NULO.is_match(l)) {
        return Ok(Leitura::Fora("acórdãos marcados como NULO"));
    }
    if ano < ANO_MINIMO {
        return Ok(Leitura::Fora("acórdãos de antes de 2020 nas pastas novas"));
    }

    let razoes = m + 1;
    // Sem o rótulo DECISÃO, a decisão começa no próprio "ACORDA".
    let decisao = &linhas[d + usize::from(!linhas[d].starts_with("ACORDA"))..f];
    if decisao.is_empty() {
        bail!("a DECISÃO está vazia");
    }

    let texto_decisao = decisao.join(" ");
    let na_decisao = acoes_fiscais(&AF_NA_DECISAO, &texto_decisao);
    let na_manchete = acoes_fiscais(&AF_NA_MANCHETE, &manchete);
    // A decisão manda (a manchete às vezes diz outra coisa), e, com mais de uma votação, vale a última; a manchete só
    // conta quando a decisão não fala da ação fiscal (D-CERF-6). Dois resultados numa votação só são ambíguos: um
    // deles pode ser o da primeira instância.
    if na_decisao.windows(2).any(|w| w[0] != w[1]) && !SEGUNDA_VOTACAO.is_match(&texto_decisao) {
        bail!("resultado ambíguo: a decisão diz {na_decisao:?} numa votação só");
    }
    if na_decisao.is_empty() && na_manchete.windows(2).any(|w| w[0] != w[1]) {
        bail!("resultado ambíguo: a decisão não diz, e a manchete diz {na_manchete:?}");
    }
    let resultado = match na_decisao.last().or(na_manchete.first()) {
        Some(AcaoFiscal::Procedente) if AUTO_PARCIAL.is_match(&texto_decisao) => {
            "cobrança mantida em parte (ação fiscal procedente; auto de infração parcialmente subsistente)"
        }
        Some(AcaoFiscal::Procedente) => "cobrança mantida (ação fiscal procedente)",
        Some(AcaoFiscal::Parcial) => {
            "cobrança mantida em parte (ação fiscal parcialmente procedente)"
        }
        Some(AcaoFiscal::Improcedente) => "cobrança cancelada (ação fiscal improcedente)",
        None => "sem decisão sobre a cobrança",
    };

    let mut cabeca = format!("Resultado: {resultado}.");
    let mut votos: Vec<&str> = Vec::new();
    for m in VOTACAO.find_iter(&texto_decisao) {
        let t = m.as_str().to_lowercase();
        let voto = if t.contains("unanimidade") {
            "por unanimidade"
        } else if t.contains("maioria") {
            "por maioria"
        } else {
            "pelo voto de desempate do presidente"
        };
        if !votos.contains(&voto) {
            votos.push(voto);
        }
    }
    if !votos.is_empty() {
        let rotulo = if votos.len() == 1 {
            "Votação"
        } else {
            "Votações"
        };
        cabeca.push_str(&format!(" {rotulo}: {}.", votos.join("; ")));
    }
    let datas: Vec<&str> = linhas[f..]
        .iter()
        .filter_map(|l| DIO.captures(l).map(|c| c.get(1).unwrap().as_str()))
        .collect();
    if let Some(publicacao) = datas.first() {
        cabeca.push_str(&format!(" Publicação no DIO/ES: {publicacao}"));
        let errata = datas.last().filter(|e| *e != publicacao);
        if let Some(errata) = errata.filter(|_| linhas[f..].iter().any(|l| l.starts_with("ERRATA")))
        {
            cabeca.push_str(&format!("; errata: {errata}"));
        }
        cabeca.push('.');
    }

    // Sem o nome das partes, dos advogados e das outras pessoas (D-CERF-8). O resultado, acima, sai do texto como publicado.
    let c = rotulo_da_ementa.unwrap_or(m);
    let (cabecalho, partes) = sem_partes(&linhas[t + 1..c].join("\n"));
    if let Some(l) = cabecalho.lines().find(|l| !DO_CABECALHO.is_match(l)) {
        bail!("linha do cabeçalho sem um campo conhecido, que pode trazer um nome: {l:?}");
    }
    let texto = linhas[c..f].join("\n");
    let mut nomes = pessoas(partes.iter().map(String::as_str).chain(citados(&texto)));
    nomes.extend(pessoas_do_texto(&texto));
    let limpo = |s: &str| sem_dados_pessoais(s, &nomes);
    let manchete = limpo(&manchete);

    let mut resumo = vec![cabeca];
    if na_decisao.is_empty() && na_manchete.is_empty() {
        resumo.push(limpo(&decisao[0]));
    }
    resumo.push(manchete.clone());
    if razoes < d {
        resumo.push(limpo(&linhas[razoes..d].join("\n")));
    }
    let corpo = format!("{tipo}\n{}\n{cabecalho}\n{}", linhas[t], limpo(&texto));
    Ok(Leitura::Doc(
        ano,
        Box::new((
            mddoc::cabecalho_jurisprudencia(&titulo, &manchete, &a.url()),
            Some(resumo.join("\n\n")),
            corpo,
        )),
    ))
}

// ───────────────────────────── os nomes (D-CERF-8) ─────────────────────────────

const CONTRIBUINTE: &str = "o contribuinte";
/// As linhas do cabeçalho depois do [`sem_partes`]: um campo conhecido, a turma que continua na linha seguinte ou só a sobra
/// de pontuação. O rótulo com um erro de digitação novo ("RECORENTE: FULANO DE TAL") não é nenhuma delas.
static DO_CABECALHO: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"^[\W\d]*(?:PROCESSO|APENSO|AUTO DE INFRA|INSE?CRI|CNPJ|CPF|SU\w+ PAS+IVO|RECORRENTES?|RECORRID[AO]|RECURSO|ACÓRDÃO|$)|^(?:D[AE] |TURMA DE )?(?:JULGAMENTO|SUJUP)",
    )
    .unwrap()
});

/// A turma que recorre de ofício, como publicada: "SEXTA TURMA DE JULGAMENTO DA SUJUP/GETRI", "3.ª TURMA DE JULGAMENTO".
static TURMA: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?:(?:[\w.]+\s+)?TURMA|\w+TURMA)\b(?:\s+\w+\s+TURMA)?(?:\s+DE\s+JULGAMENTO)?(?:\s*(?:/|DA\b)?\s*S\w*UJUP)?(?:\s*/\s*GETRI)?")
        .unwrap()
});

/// O cabeçalho com o papel de cada parte no lugar do nome, sem os advogados e com o CPF [`na_forma`], e os nomes que saíram e
/// podem ser de pessoa. O rótulo às vezes vem sem os dois-pontos, com erro de digitação ou grudado no fim da linha anterior
/// ("…/GETRIADVOGADO: FULANO DE TAL"), e o valor pode continuar na linha seguinte.
fn sem_partes(cabecalho: &str) -> (String, Vec<String>) {
    static CAMPO: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(
            r"(?m)(SU\w+ PAS+IVO|RECORRENTES?|RECORRID[AO]|ADVOGAD[OA]S?|NOVA RAZÃO SOCIAL)\s*[:;–-]?\s*|^\W*[\d ]*(?:PROCESSO|APENSO|AUTO DE INFRA|INSE?CRI|CNPJ|CPF)",
        )
        .unwrap()
    });
    static DECISAO_RECORRIDA: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"RESOLU|ACÓRDÃO|JULGAMENTO|GETRI").unwrap());
    // Com menos de 13 algarismos, o "CNPJ" também é um CPF.
    static CPF: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"^(C(?:NPJ|PF)\b[^\d*]*)((?:[\d*][^\d*]*){1,12})$").unwrap());
    static EMPRESA: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"\b(?:LTDA|S\s?[/.]?\s?A|EIRELL?I|CIA)\b").unwrap());
    let campos: Vec<regex::Captures> = CAMPO.captures_iter(cabecalho).collect();
    let inicio = |i: usize| {
        campos
            .get(i)
            .map_or(cabecalho.len(), |c| c.get(0).unwrap().start())
    };
    let (mut out, mut nomes) = (cabecalho[..inicio(0)].to_string(), Vec::new());
    for (i, c) in campos.iter().enumerate() {
        let publicado = &cabecalho[inicio(i)..inicio(i + 1)];
        let (marca, valor) = publicado.split_at(c.get(0).unwrap().len());
        match c.get(1).map(|r| r.as_str()) {
            None => out.push_str(publicado),
            Some(r) if r.starts_with("ADVOGAD") || r.starts_with("NOVA") => {
                nomes.push(valor.replace('\n', " "));
                out.push('\n');
            }
            Some(r) if r.starts_with("RECORRID") && DECISAO_RECORRIDA.is_match(valor) => {
                out.push_str(marca);
                for l in valor.split_inclusive('\n') {
                    if DECISAO_RECORRIDA.is_match(l) {
                        out.push_str(l);
                    } else {
                        // O advogado sem o rótulo, na linha seguinte.
                        nomes.push(l.to_string());
                    }
                }
            }
            Some(r) => match papel(valor) {
                None => out.push_str(publicado),
                Some(p) => {
                    nomes.push(TURMA.replace(valor, ";").replace('\n', " "));
                    out.push_str(&format!("\n{r}: {p}\n"));
                }
            },
        }
    }
    nomes.retain(|n| !EMPRESA.is_match(n));
    let linhas: Vec<_> = out
        .lines()
        .map(|l| {
            CPF.replace(l.trim(), |c: &regex::Captures| {
                format!("{}{}", &c[1], na_forma(&c[2]))
            })
        })
        .filter(|l| !l.is_empty())
        .collect();
    (linhas.join("\n"), nomes)
}

/// O CPF do cabeçalho na forma oficial, que as [`Marcas`] tiram com qualquer dígito: o publicado pode ter os pontos fora do
/// lugar, ou um algarismo a mais ou a menos. O que o próprio CERF escondeu com asteriscos não ganha número: não se sabe se
/// dois deles são da mesma pessoa.
fn na_forma(numero: &str) -> String {
    if numero.contains('*') {
        return "[CPF omitido]".to_string();
    }
    let n: String = numero.chars().filter(char::is_ascii_digit).collect();
    let n = format!("{n:0<11}");
    format!("{}.{}.{}-{}", &n[..3], &n[3..6], &n[6..9], &n[9..11])
}

/// O valor da linha de quem recorre ou do sujeito passivo com o papel no lugar do nome; `None` no que não nomeia ninguém: a
/// turma que recorre de ofício e, na linha trocada, a decisão recorrida.
fn papel(valor: &str) -> Option<String> {
    static DECISAO: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"^(?:RESOLUÇÃO|ACÓRDÃO)\b").unwrap());
    if DECISAO.is_match(valor) {
        return None;
    }
    if valor.starts_with("FAZENDA PÚBLICA") {
        return Some("a Fazenda Pública Estadual".to_string());
    }
    let tem_nome = |s: &str| {
        s.split(|c: char| !c.is_alphanumeric())
            .any(|p| p.chars().count() > 1)
    };
    let Some(turma) = TURMA.find(valor) else {
        return tem_nome(valor).then(|| CONTRIBUINTE.to_string());
    };
    let t = turma
        .as_str()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ");
    if tem_nome(&valor[..turma.start()]) {
        Some(format!("{CONTRIBUINTE} e {t}"))
    } else if tem_nome(&valor[turma.end()..]) {
        Some(format!("{t} e {CONTRIBUINTE}"))
    } else {
        None
    }
}

/// As pessoas que o texto nomeia sem o "Sr." que o kit procura: o falecido ("os bens deixados por Fulano de Tal"), a firma
/// individual ("emitida por FULANO DE TAL – ME") e quem assiste à sessão ("Assistência: Fulano de Tal e Beltrano de Tal, para
/// acompanhar").
fn citados(texto: &str) -> Vec<&str> {
    const NOME: &str = r"\p{Lu}[\p{L}'’]+(?:\s+(?:(?i:d[aeo]s?|e)\s+)?\p{Lu}[\p{L}'’]+)+";
    static CITADOS: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(&format!(
            r"\bdeixad[oa]s?\s+por\s+({NOME})|\bpor\s+({NOME})\s*[–-]\s*(?:ME|EPP)\b|\bAssistência:\s*([^,\n]+)"
        ))
        .unwrap()
    });
    CITADOS
        .captures_iter(texto)
        .filter_map(|c| c.iter().skip(1).flatten().next())
        .map(|m| m.as_str())
        .collect()
}

// ───────────────────────────── a súmula ─────────────────────────────

/// "SÚMULA N.º 001 DO CONSELHO …, APROVADA, À UNANIMIDADE, EM SESSÃO PLENÁRIA REALIZADA NO DIA 18/02/2005"; o ano
/// pode vir partido ("07/12/201 0").
static SUMULA: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)^s[úu]mula\s+n\s*[º°o.]*\s*(\d{1,4})\b.*?\bno\s+dia\s+(\d{1,2})[./](\d{1,2})[./]((?:\d\s*){4})")
        .unwrap()
});
static ENUNCIADO: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)^enunciado\s*:?\s*(.*)$").unwrap());

fn sumula(a: &Arquivo, linhas: &[String]) -> Result<Leitura> {
    let s = achar(linhas, 0, &SUMULA).ok_or_else(|| anyhow!("sem a linha \"SÚMULA N.º …\""))?;
    let c = SUMULA.captures(&linhas[s]).unwrap();
    let numero: u32 = c[1].parse()?;
    let ano: String = c[4].split_whitespace().collect();
    let data = format!("{:0>2}/{:0>2}/{ano}", &c[2], &c[3]);
    let unanime = linhas[s].to_lowercase().contains("unanimidade");

    let e = achar(linhas, s, &ENUNCIADO).ok_or_else(|| anyhow!("sem o ENUNCIADO"))?;
    // As assinaturas começam pelo nome do presidente, na linha antes de "Presidente".
    let presidente = linhas[e..]
        .iter()
        .position(|l| l == "Presidente")
        .map(|i| e + i)
        .filter(|&i| i > e + 1)
        .ok_or_else(|| anyhow!("sem a assinatura do presidente depois do enunciado"))?;
    let resto = ENUNCIADO.captures(&linhas[e]).unwrap()[1].to_string();
    let enunciado: Vec<&str> = std::iter::once(resto.as_str())
        .filter(|r| !r.is_empty())
        .chain(linhas[e + 1..presidente - 1].iter().map(String::as_str))
        .collect();
    if enunciado.is_empty() {
        bail!("o ENUNCIADO está vazio");
    }
    let enunciado = enunciado.join("\n");

    let titulo = format!("Súmula CERF nº {numero:03}/{ano}");
    let aprovada = if unanime {
        "aprovada por unanimidade"
    } else {
        "aprovada"
    };
    let resumo = format!(
        "Súmula do Conselho Estadual de Recursos Fiscais, {aprovada} em sessão plenária de {data}.\n\n{enunciado}"
    );
    let corpo = linhas[s..presidente - 1].join("\n");
    Ok(Leitura::Doc(
        ano.parse()?,
        Box::new((
            mddoc::cabecalho_jurisprudencia(&titulo, &enunciado.replace('\n', " "), &a.url()),
            Some(resumo),
            corpo,
        )),
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    // Acórdãos reais do CERF, com os nomes, a inscrição estadual e os números do processo trocados.
    const CAMARA: &str = include_str!("../tests/fixtures/es-cerf-camara.htm");
    const PLENO_REVISTA: &str = include_str!("../tests/fixtures/es-cerf-pleno-revista.htm");
    const PLENO_VOLUNTARIO: &str = include_str!("../tests/fixtures/es-cerf-pleno-voluntario.htm");
    const AUTO_PARCIAL: &str = include_str!("../tests/fixtures/es-cerf-auto-parcial.htm");
    const INTIMACAO: &str = include_str!("../tests/fixtures/es-cerf-intimacao.htm");
    const SEM_COBRANCA: &str = include_str!("../tests/fixtures/es-cerf-sem-cobranca.htm");
    const CORRIGIDO: &str = include_str!("../tests/fixtures/es-cerf-corrigido.htm");
    const NULO: &str = include_str!("../tests/fixtures/es-cerf-nulo.htm");
    const SUMULA: &str = include_str!("../tests/fixtures/es-cerf-sumula.htm");

    fn arq(ano: &str, caminho: &str) -> Arquivo {
        Arquivo {
            ano: ano.into(),
            caminho: caminho.into(),
            sumula: ano.is_empty(),
        }
    }

    fn ler_um(html: &str, ano: &str, caminho: &str) -> Result<Leitura> {
        let a = arq(ano, caminho);
        if a.sumula {
            sumula(&a, &linhas(html))
        } else {
            acordao(&a, &linhas(html))
        }
    }

    /// O documento pronto, como a rodada o grava.
    fn doc(html: &str, ano: &str, caminho: &str) -> (DocHeader, String, String) {
        let (mut docs, fora) = ler(&[arq(ano, caminho)], |_| Ok(html.to_string())).unwrap();
        assert!(fora.is_empty(), "ficou de fora: {fora:?}");
        let (h, r, c) = docs.pop().unwrap();
        (h, r.unwrap(), c)
    }

    fn erro(html: &str, ano: &str, caminho: &str) -> String {
        match ler_um(html, ano, caminho) {
            Err(e) => format!("{e:#}"),
            Ok(_) => panic!("devia ter falhado"),
        }
    }

    const PRIMEIRA_2020: &str = "Acórdãos - Primeira Câmara - 2020";

    #[test]
    fn o_endereco_e_o_do_menu_js() {
        assert_eq!(
            arq("2020", &format!("{PRIMEIRA_2020}/AC260_2020.htm")).url(),
            "https://www3.sefaz.es.gov.br/cerf/doc/AC%C3%93RD%C3%83OS/2020/Ac%C3%B3rd%C3%A3os%20-%20Primeira%20C%C3%A2mara%20-%202020%2FAC260_2020.htm"
        );
        assert_eq!(
            arq("", "Súmula 0004_2015.htm").url(),
            "https://www3.sefaz.es.gov.br/cerf/doc/S%C3%9AMULAS/S%C3%BAmula%200004_2015.htm"
        );
        assert_eq!(componente("a-b_c.d!~*'()"), "a-b_c.d!~*'()");
        assert_eq!(componente("a/b c&d"), "a%2Fb%20c%26d");
    }

    #[test]
    fn o_texto_vem_em_windows_1252() {
        assert_eq!(
            cp1252(b"DECIS\xc3O \x96 Ac\xf3rd\xe3o"),
            "DECISÃO – Acórdão"
        );
    }

    #[test]
    fn a_selecao_da_lista() {
        let arquivos = |nomes: &[&str]| json!({"_FILES_": nomes.iter().map(|n| json!({"display": n, "file": n})).collect::<Vec<_>>()});
        let menu = json!({
            "ACÓRDÃOS": {
                "2019": {"Primeira Câmara": arquivos(&["AC001_2019.htm"])},
                "2020": {
                    "2021": {"Primeira camara": arquivos(&["AC001_2021.htm", "AC002_2021.htm"])},
                    "2021 - Copia": {"Pleno": {"Recurso de revista": arquivos(&["AC001_2021.htm"])}},
                    PRIMEIRA_2020: arquivos(&["AC001_2020.htm", "Errata AC001-2020.htm"]),
                },
                "2026": {"Pleno": {"REVISTA": arquivos(&["AC001_2026 Arthur.htm"])}},
            },
            "PAUTAS": {"2026": arquivos(&["Pauta N.º 001.htm"])},
            "SÚMULAS": {"_ROOT_": arquivos(&["Súmula 0004_2015.htm"])},
        });
        let s = selecionar(&menu).unwrap();
        assert_eq!((s.copias, s.erratas), (3, 1));
        let caminhos: Vec<(&str, &str, bool)> = s
            .arquivos
            .iter()
            .map(|a| (a.ano.as_str(), a.caminho.as_str(), a.sumula))
            .collect();
        assert_eq!(
            caminhos,
            [
                ("2020", &*format!("{PRIMEIRA_2020}/AC001_2020.htm"), false),
                ("2026", "Pleno/REVISTA/AC001_2026 Arthur.htm", false),
                ("", "Súmula 0004_2015.htm", true),
            ]
        );
        assert_eq!(s.arquivos[1].pasta(), "2026/Pleno/REVISTA");
        assert_eq!(s.arquivos[1].nome(), "AC001_2026 Arthur.htm");

        let mut sem_ano = menu.clone();
        sem_ano["ACÓRDÃOS"]["Antigos"] = json!({});
        assert!(format!("{:#}", selecionar(&sem_ano).err().unwrap()).contains("não é um ano"));
        let so_antigos =
            json!({"ACÓRDÃOS": {"2019": menu["ACÓRDÃOS"]["2019"].clone()}, "SÚMULAS": {}});
        assert!(format!("{:#}", selecionar(&so_antigos).err().unwrap()).contains("nenhum acórdão"));
    }

    #[test]
    fn o_acordao_de_uma_camara() {
        let caminho = format!("{PRIMEIRA_2020}/AC260_2020.htm");
        // O `<title>` do `<head>` não entra no texto.
        assert!(linhas(CAMARA)[0].starts_with("INSTRUÇÃO DE SERVIÇO N.º CERF – 260.1AC"));
        let (h, resumo, corpo) = doc(CAMARA, "2020", &caminho);
        assert_eq!(h.titulo, "Acórdão CERF 1ª Câmara nº 260/2020");
        assert_eq!(h.link, arq("2020", &caminho).url());
        assert!(
            h.ementa
                .starts_with("FALTA DE RECOLHIMENTO DO ICMS – DIFERENCIAL DE ALIQUOTAS")
        );
        assert!(
            h.ementa
                .ends_with("DECISÃO DE PRIMEIRA INSTÂNCIA REFORMADA.")
        );

        // O resumo: o resultado, a votação e a publicação, a manchete e os parágrafos da ementa.
        assert!(resumo.starts_with(
            "Resultado: cobrança mantida em parte (ação fiscal parcialmente procedente). Votação: por unanimidade. \
             Publicação no DIO/ES: 11/12/2020.\n\nFALTA DE RECOLHIMENTO DO ICMS"
        ));
        assert!(
            resumo
                .contains("REFORMADA.\n\nO Conselho Estadual de Recursos Fiscais não é competente")
        );
        assert!(resumo.ends_with("exigindo-se o ICMS, além da multa e acréscimo legais."));

        // O corpo: do tipo do recurso ao fim da decisão, com o papel no lugar do nome das partes (D-CERF-8).
        assert!(corpo.starts_with(
            "RECURSO VOLUNTÁRIO\nACÓRDÃO N.º 260/2020 DA PRIMEIRA CÂMARA DE JULGAMENTO\n"
        ));
        assert!(corpo.contains(
            "\nINSCRIÇÃO ESTADUAL: 313.560.34-3\nRECORRENTE: o contribuinte\nRECORRIDA: SEGUNDA TURMA DE JULGAMENTO DA \
             SUJUP/GETRI\nEMENTA: FALTA DE RECOLHIMENTO"
        ));
        assert!(corpo.contains("\nDECISÃO\nACORDA a Primeira Câmara"));
        assert!(corpo.ends_with("que ficam fazendo parte integrante do presente julgado."));
        for fora in [
            "INSTRUÇÃO DE SERVIÇO",
            "Publica Acórdão",
            "Participaram",
            "Vitória,",
            "Assinado",
            "DIO/ES",
        ] {
            assert!(!corpo.contains(fora), "{fora}");
        }
    }

    #[test]
    fn a_identidade_vem_do_texto() {
        let x = format!("{PRIMEIRA_2020}/x.htm");
        let titulo = |html: &str, ano: &str, caminho: &str| doc(html, ano, caminho).0.titulo;
        // O nome do arquivo e a pasta do ano erram; o título sai do texto.
        assert_eq!(
            titulo(CAMARA, "2024", "Primeira Câmara/AC261_2024 V Fulano.htm"),
            "Acórdão CERF 1ª Câmara nº 260/2020"
        );
        // A linha "Publica" copiada do arquivo anterior: o título e o nome do arquivo ganham dela.
        let publica_velha =
            CAMARA.replace("nº\r\n260/2020, da primeira", "nº\r\n259/2020, da primeira");
        assert_ne!(publica_velha, CAMARA);
        assert_eq!(
            titulo(
                &publica_velha,
                "2020",
                &format!("{PRIMEIRA_2020}/AC260_2020.htm")
            ),
            "Acórdão CERF 1ª Câmara nº 260/2020"
        );
        // Sem o nome para desempatar, a linha "Publica" contra o título, no mesmo ano, não fecha.
        assert!(erro(&publica_velha, "2020", &x).contains("o número não fecha"));
        // O título e o nome com o ano do modelo (o "AC035_2024 V Hudson.htm" da pasta de 2025): vale a leitura com o
        // ano da pasta.
        let modelo = CAMARA.replace("260/2020 DA\r\nPRIMEIRA", "260/2019 DA\r\nPRIMEIRA");
        assert_ne!(modelo, CAMARA);
        assert_eq!(
            titulo(
                &modelo,
                "2020",
                &format!("{PRIMEIRA_2020}/AC260_2019 V Fulano.htm")
            ),
            "Acórdão CERF 1ª Câmara nº 260/2020"
        );
        // Grudada no fim da linha anterior, a linha "Publica" ainda conta; o título às vezes perde a primeira letra.
        assert_eq!(
            num_ano(PUBLICA.captures(
                "… DE 17 DE JUNHO DE 2021.6Publica Acórdão nº 176/2021, da primeira Câmara"
            )),
            Some((176, 2021))
        );
        assert_eq!(
            num_ano(
                NUMERO_DO_TITULO.captures("CÓRDÃO N.º 185/2022 DA SEGUNDA CÂMARA DE JULGAMENTO")
            ),
            Some((185, 2022))
        );
        // O órgão do título confere o da pasta.
        assert!(
            erro(CAMARA, "2020", "Segunda Câmara/AC260_2020.htm")
                .contains("a pasta diz 2ª Câmara, e o texto diz 1ª Câmara")
        );
        assert!(erro(CAMARA, "2020", "Outros/AC260_2020.htm").contains("não diz o órgão"));
        // Sem o título do bloco (a errata avulsa, um formato novo), o arquivo não é reconhecido.
        let sem_titulo = CAMARA.replace("ACÓRDÃO N.º 260/2020 DA", "N.º 260/2020 DA");
        assert!(erro(&sem_titulo, "2020", &x).contains("sem o título do acórdão"));
        // O acórdão de antes de 2020 numa pasta nova fica de fora.
        let antigo = CAMARA.replace("260/2020", "260/2019");
        assert!(matches!(
            ler_um(&antigo, "2020", &x).unwrap(),
            Leitura::Fora(m) if m.contains("antes de 2020")
        ));
    }

    #[test]
    fn as_variacoes_do_word() {
        let x = format!("{PRIMEIRA_2020}/x.htm");
        let (h, resumo, corpo) = doc(CAMARA, "2020", &x);
        let ler = |html: &str| {
            let (h, r, c) = doc(html, "2020", &x);
            (h.ementa, r, c)
        };
        // A EMENTA com o rótulo sozinho na linha, com sobra do Word na frente ou sem o rótulo: a mesma manchete e o
        // mesmo resumo.
        for v in [
            CAMARA.replace("EMENTA: </span></b>", "EMENTA</span></b></p><p>"),
            CAMARA.replace(">EMENTA: <", ">.EMENTA: <"),
            CAMARA.replace("EMENTA: ", ""),
        ] {
            assert_ne!(v, CAMARA);
            let (e, r, _) = ler(&v);
            assert_eq!((e, r), (h.ementa.clone(), resumo.clone()));
        }
        // Sem o rótulo e com a manchete em duas linhas, a segunda não passa pela manchete inteira.
        let em_duas = CAMARA.replace("EMENTA: ", "").replace(
            "\r\n– AÇÃO FISCAL PARCIALMENTE",
            "</span></p><p><span>– AÇÃO FISCAL PARCIALMENTE",
        );
        assert!(erro(&em_duas, "2020", &x).contains("sem a EMENTA"));
        // O fim da decisão com sobra do Word na frente, ou sem a lista da sessão (vale o "Vitória, <data>").
        let mut fins: Vec<String> = [
            ".Participaram",
            "P Participaram",
            "PParticiparam",
            "Par Participaram",
        ]
        .iter()
        .map(|p| CAMARA.replace(">Participaram da sessão", &format!(">{p} da sessão")))
        .collect();
        fins.push(
            Regex::new(r"<p class=MsoNormal>Participaram[^<]*</p>")
                .unwrap()
                .replace(CAMARA, "")
                .into_owned(),
        );
        for v in fins {
            assert_ne!(v, CAMARA);
            assert_eq!(ler(&v), (h.ementa.clone(), resumo.clone(), corpo.clone()));
        }
        // Sem o rótulo DECISÃO, a decisão começa no "ACORDA".
        let sem_rotulo = CAMARA.replace(
            "<p class=MsoNormal><b><span style='font-size:12.0pt'>DECISÃO</span></b></p>",
            "",
        );
        assert_ne!(sem_rotulo, CAMARA);
        assert_eq!(
            ler(&sem_rotulo),
            (
                h.ementa.clone(),
                resumo.clone(),
                corpo.replace("\nDECISÃO\n", "\n")
            )
        );
        // O tipo do recurso no fim da linha do "Art. 1.º" e sem o R; o "RECURSOS FISCAIS" do cabeçalho não é tipo.
        let tipo = |l: &str| TIPO.captures(l).map(|c| c[1].to_string());
        for (linha, esperado) in [
            ("RECURSO VOLUNTÁRIO", Some("RECURSO VOLUNTÁRIO")),
            (
                "Art. 1.º Publicar o Acórdão nº 089/2021, da primeira Câmara de Julgamento, conforme abaixo: RECURSO VOLUNTÁRIO",
                Some("RECURSO VOLUNTÁRIO"),
            ),
            ("ECURSO VOLUNTÁRIO", Some("ECURSO VOLUNTÁRIO")),
            (
                "O PRESIDENTE DO CONSELHO ESTADUAL DE RECURSOS FISCAIS – CERF, no uso de suas atribuições,",
                None,
            ),
        ] {
            assert_eq!(tipo(linha).as_deref(), esperado, "{linha}");
        }
    }

    #[test]
    fn o_pleno_numera_a_revista_e_o_voluntario_a_parte() {
        let (h, resumo, corpo) = doc(PLENO_REVISTA, "2026", "Pleno/REVISTA/AC001_2026 Arthur.htm");
        assert_eq!(h.titulo, "Acórdão CERF Pleno (Revista) nº 001/2026");
        // A Fazenda recorreu e ganhou: "provido" com a cobrança mantida.
        assert!(resumo.starts_with(
            "Resultado: cobrança mantida (ação fiscal procedente). Votação: por maioria. Publicação no DIO/ES: 24/08/2026."
        ));
        assert!(
            corpo.starts_with("RECURSO DE REVISTA\n")
                && corpo.contains("\nRECORRENTE: a Fazenda Pública Estadual\n")
        );
        assert!(!corpo.contains("Vencido"));

        let (h, resumo, corpo) = doc(
            PLENO_VOLUNTARIO,
            "2025",
            "Pleno/RECURSO VOLUNTARIO/AC003_2025 Fulana - Beltrano.htm",
        );
        assert_eq!(h.titulo, "Acórdão CERF Pleno (Voluntário) nº 003/2025");
        // A decisão não fala da ação fiscal; a manchete fala.
        assert!(resumo.starts_with("Resultado: cobrança mantida em parte (ação fiscal parcialmente procedente). Votação: por maioria."));
        assert!(corpo.starts_with("RECURSO VOLUNTÁRIO AO PLENO\n"));

        // O tipo da pasta confere o do texto.
        assert!(
            erro(PLENO_REVISTA, "2026", "Pleno/VOLUNTARIO/AC001_2026.htm")
                .contains("no Pleno, a pasta diz Some(\"Voluntário\")")
        );
        assert!(
            erro(PLENO_REVISTA, "2026", "Pleno/AC001_2026.htm")
                .contains("no Pleno, a pasta diz None")
        );
    }

    #[test]
    fn o_resultado_fala_da_cobranca() {
        // A ação fiscal procedente com o auto parcialmente subsistente: a multa foi reduzida.
        let (_, resumo, _) = doc(
            AUTO_PARCIAL,
            "2026",
            "Segunda câmara/AC261_2026 V Fulano.htm",
        );
        assert!(resumo.starts_with(
            "Resultado: cobrança mantida em parte (ação fiscal procedente; auto de infração parcialmente subsistente). \
             Votação: por unanimidade."
        ));
        // Anulação: sem decisão sobre a cobrança, e o resumo repete a decisão antes da manchete.
        let (_, resumo, _) = doc(
            SEM_COBRANCA,
            "2024",
            "Pleno/RECURSO DE REVISTA/AC001_2024.htm",
        );
        assert!(resumo.starts_with(
            "Resultado: sem decisão sobre a cobrança. Votação: pelo voto de desempate do presidente. Publicação no \
             DIO/ES: 14/08/2024.\n\nACORDAM as Câmaras de Julgamento"
        ));
        assert!(resumo.contains(
            "presente julgado.\n\nICMS – DEIXAR DE RECOLHER O IMPOSTO DEVIDO – PRELIMINAR"
        ));
        let x = format!("{PRIMEIRA_2020}/x.htm");
        let resultado = |html: &str| {
            doc(html, "2020", &x)
                .1
                .split(". Votação")
                .next()
                .unwrap()
                .to_string()
        };
        // A manchete que diz outra coisa: a decisão manda.
        let outra_manchete = CAMARA.replace(
            "AÇÃO FISCAL PARCIALMENTE PROCEDENTE",
            "AÇÃO FISCAL IMPROCEDENTE",
        );
        assert_ne!(outra_manchete, CAMARA);
        assert_eq!(
            resultado(&outra_manchete),
            "Resultado: cobrança mantida em parte (ação fiscal parcialmente procedente)"
        );
        // Duas votações: vale a última.
        let duas = CAMARA.replace(
            "julgando parcialmente procedente a ação fiscal",
            "julgando parcialmente procedente a ação fiscal; em segunda votação, julgando improcedente a ação fiscal",
        );
        assert_ne!(duas, CAMARA);
        assert_eq!(
            resultado(&duas),
            "Resultado: cobrança cancelada (ação fiscal improcedente)"
        );
        // Dois resultados numa votação só, ou a manchete que diz dois sem a decisão dizer nenhum, param a rodada.
        let dois = CAMARA.replace(
            "julgando parcialmente procedente a ação fiscal",
            "julgando parcialmente procedente a ação fiscal, que a 1ª instância julgou improcedente a ação fiscal",
        );
        assert!(erro(&dois, "2020", &x).contains("numa votação só"));
        let manchete_dupla = CAMARA
            .replace(
                "julgando parcialmente procedente a ação fiscal e",
                "julgando",
            )
            .replace(
                "AÇÃO FISCAL PARCIALMENTE PROCEDENTE",
                "AÇÃO FISCAL PROCEDENTE – AÇÃO FISCAL IMPROCEDENTE",
            );
        assert!(erro(&manchete_dupla, "2020", &x).contains("a decisão não diz"));
        // O erro de digitação "parcialmente a procedente" ainda é parcial.
        assert_eq!(
            acoes_fiscais(
                &AF_NA_DECISAO,
                "julgando parcialmente a procedente a ação fiscal"
            ),
            [AcaoFiscal::Parcial]
        );
        // "Provido" sozinho não decide nada.
        assert_eq!(AcaoFiscal::de("procedente em parte"), AcaoFiscal::Parcial);
        assert_eq!(
            acoes_fiscais(&AF_NA_DECISAO, "julgou a ação fiscal improcedente"),
            [AcaoFiscal::Improcedente]
        );
        assert!(acoes_fiscais(&AF_NA_DECISAO, "dar-lhe provimento").is_empty());
    }

    #[test]
    fn a_intimacao_sai_do_corpo() {
        let (_, resumo, corpo) = doc(
            INTIMACAO,
            "2020",
            &format!("{PRIMEIRA_2020}/AC263_2020.htm"),
        );
        assert!(resumo.starts_with("Resultado: cobrança mantida (ação fiscal procedente)."));
        assert!(corpo.starts_with("RECURSO DE OFÍCIO\n"));
        assert!(corpo.ends_with("que ficam fazendo parte integrante do presente julgado."));
        assert!(!corpo.contains("INTIMAÇÃO") && !corpo.contains("Fica o sujeito passivo"));
        assert!(corpo.contains("\nCPF: [CPF 1]\nSUJEITO PASSIVO: o contribuinte\n"));
    }

    #[test]
    fn o_cabecalho_diz_o_papel_no_lugar_do_nome() {
        for (publicado, esperado) in [
            // Os dois lados recorrem, em qualquer ordem; a turma fica como publicada, mesmo grudada.
            (
                "SUJEITO PASSIVO: FICTÍCIA PEÇAS E SERVIÇOS LTDA\n\
                 RECORRENTES: 3.ª TURMA DE JULGAMENTO DA SUJUP/GETRI E FICTÍCIA PEÇAS E SERVIÇOS LTDA\n\
                 RECORRIDA: RESOLUÇÃO Nº 001/2025",
                "SUJEITO PASSIVO: o contribuinte\n\
                 RECORRENTES: 3.ª TURMA DE JULGAMENTO DA SUJUP/GETRI e o contribuinte\n\
                 RECORRIDA: RESOLUÇÃO Nº 001/2025",
            ),
            (
                "RECORRENTES: FULANO DE TAL - ME E SEXTATURMA DE JULGAMENTO/SUJUP/GETRI",
                "RECORRENTES: o contribuinte e SEXTATURMA DE JULGAMENTO/SUJUP/GETRI",
            ),
            // O nome na linha seguinte.
            (
                "RECORRENTES: OITAVA TURMA DE JULGAMENTO/SUJUP/GETRI E\nFICTÍCIA ENGENHARIA LTDA\nRECORRIDA: RESOLUÇÃO 1/2021",
                "RECORRENTES: OITAVA TURMA DE JULGAMENTO/SUJUP/GETRI e o contribuinte\nRECORRIDA: RESOLUÇÃO 1/2021",
            ),
            // Quem não tem nome fica como publicado: a turma, a linha vazia e a decisão, na linha dela ou na trocada.
            (
                "RECORRENTE: DÉCIMA TURMA DE JULGAMENTO DA SUJUP/GETRI\nRECORRIDA: ACÓRDÃO Nº 017/2025 DA SEGUNDA CÂMARA",
                "RECORRENTE: DÉCIMA TURMA DE JULGAMENTO DA SUJUP/GETRI\nRECORRIDA: ACÓRDÃO Nº 017/2025 DA SEGUNDA CÂMARA",
            ),
            (
                "RECORRENTES:\nRECORRIDA: DECISÃO GETRI 348/2009",
                "RECORRENTES:\nRECORRIDA: DECISÃO GETRI 348/2009",
            ),
            (
                "RECORRENTE: RESOLUÇÃO Nº 001/2020 DA SEXTA TURMA DE JULGAMENTO\nRECORRIDA: RESOLUÇÃO Nº 001/2020 DA SEXTA\n\
                 TURMA DE JULGAMENTO DA SUJUP/GETRI",
                "RECORRENTE: RESOLUÇÃO Nº 001/2020 DA SEXTA TURMA DE JULGAMENTO\nRECORRIDA: RESOLUÇÃO Nº 001/2020 DA SEXTA\n\
                 TURMA DE JULGAMENTO DA SUJUP/GETRI",
            ),
            // Sem os dois-pontos, com um travessão ou com erro de digitação no rótulo.
            (
                "SUUJEITO PASSIVO: FICTÍCIA S/A\nRECORRENTE FICTÍCIA LTDA ME\nRECORRIDA; SEXTA TURMA DE JULGAMENTO",
                "SUUJEITO PASSIVO: o contribuinte\nRECORRENTE: o contribuinte\nRECORRIDA; SEXTA TURMA DE JULGAMENTO",
            ),
            (
                "RECORRENTE – FAZENDA PÚBLICA ESTADUAL\nRECORRIDO - F. T. EXEMPLO ME",
                "RECORRENTE: a Fazenda Pública Estadual\nRECORRIDO: o contribuinte",
            ),
            ("RECORRIDA: FULANO DE TAL", "RECORRIDA: o contribuinte"),
            (
                "RECORRIDO: FULANO DE TAL 11122233344",
                "RECORRIDO: o contribuinte",
            ),
            (
                "RECORRENTE - FAZENDA PÚBLICA",
                "RECORRENTE: a Fazenda Pública Estadual",
            ),
            // O rótulo grudado no fim da linha anterior.
            (
                "RECORRENTE: FICTÍCIA S.A RECORRIDA: RESOLUÇÃO Nº 127/2021\nPROCESSO Nº: 1",
                "RECORRENTE: o contribuinte\nRECORRIDA: RESOLUÇÃO Nº 127/2021\nPROCESSO Nº: 1",
            ),
            (
                "RECORRENTE: QUARTA TURMA DE JULGAMENTO DA SUJUP/GETRIADVOGADO: FULANO DE TAL",
                "RECORRENTE: QUARTA TURMA DE JULGAMENTO DA SUJUP/GETRI",
            ),
            // O advogado sai, com o rótulo, sem os dois-pontos ou sem o rótulo; a nova razão social também.
            (
                "RECORRIDA: RESOLUÇÃO Nº 1/2020\nADVOGADAS: FULANA DE TAL, SICRANA DE TAL\nE BELTRANA DE TAL",
                "RECORRIDA: RESOLUÇÃO Nº 1/2020",
            ),
            (
                "ADVOGADO FULANO DE TAL\nCNPJ: 11.222.333/0001-81",
                "CNPJ: 11.222.333/0001-81",
            ),
            (
                "RECORRIDA: RESOLUÇÃO N.º 1/2020 DA PRIMEIRA TURMA DE JULGAMENTO/SUJUP/GETRI\nFULANA DE TAL EXEMPLO",
                "RECORRIDA: RESOLUÇÃO N.º 1/2020 DA PRIMEIRA TURMA DE JULGAMENTO/SUJUP/GETRI",
            ),
            (
                "SUJEITO PASSIVO: FICTÍCIA LTDA\nNOVA RAZÃO SOCIAL: (EXEMPLO INCORPORADORA LTDA)\nRECORRENTE:",
                "SUJEITO PASSIVO: o contribuinte\nRECORRENTE:",
            ),
            // O CPF em cada jeito de escrever, também o errado e o do rótulo trocado: na forma oficial. O que o CERF já
            // mascarou fica sem número.
            (
                "CPF Nº: 111.222.3334-4\nCPF: 11122233344SUJEITO PASSIVO: FULANO DE TAL\nCPF Nº: ***.222.***-44:",
                "CPF Nº: 111.222.333-44\nCPF: 111.222.333-44\nSUJEITO PASSIVO: o contribuinte\nCPF Nº: [CPF omitido]",
            ),
            (
                "CNPJ: 1112223334-4\nCPF: 111.222.333-444\nCPF: 11122233\nCNPJ/CPF: 11222333000181\nCNPJ: 1222333000181",
                "CNPJ: 111.222.333-44\nCPF: 111.222.333-44\nCPF: 111.222.330-00\nCNPJ/CPF: 11222333000181\nCNPJ: 1222333000181",
            ),
        ] {
            assert_eq!(sem_partes(publicado).0, esperado);
        }
        // Os nomes que saíram e podem ser de pessoa; o de empresa não vai, para não sair pela metade do texto.
        let (_, nomes) = sem_partes(
            "SUJEITO PASSIVO: FICTÍCIA PEÇAS E SERVIÇOS LTDA\nRECORRENTE: FULANO DE TAL\nADVOGADO: SICRANO\nDE TAL",
        );
        assert_eq!(nomes, ["FULANO DE TAL ", "SICRANO DE TAL"]);
    }

    #[test]
    fn a_linha_do_cabecalho_que_nao_se_reconhece_para_a_rodada() {
        let caminho = format!("{PRIMEIRA_2020}/x.htm");
        // O rótulo com um erro de digitação novo, em minúsculas ou sem rótulo nenhum: o nome passaria como publicado.
        for l in [
            "RECORENTE: FULANO DE TAL",
            "SUJEITO PASSVO: FULANO DE TAL",
            "Recorrente: Fulano de Tal",
            "ADVOGDO: FULANO DE TAL",
            "FULANO DE TAL",
        ] {
            let html = CAMARA.replace("RECORRENTE: ", &format!("{l}</p><p>RECORRENTE: "));
            assert_ne!(html, CAMARA);
            let e = erro(&html, "2020", &caminho);
            assert!(e.contains("sem um campo conhecido") && e.contains(l), "{e}");
        }
        for l in [
            "",
            ".",
            "9 INSCRIÇÃO ESTADUAL: 1",
            "INSECRIÇÃO ESTADUAL: 1",
            ".PROCESSO N.º: 1 – APENSOS: 2",
            "1 2 AUTO DE INFRAÇÃO: 3",
            "RECORRIDATERCEIRA TURMA DE JULGAMENTO",
            "DE JULGAMENTO DA SUJUP/GETRI",
            "TURMA DE JULGAMENTO DA SUJUP/GETRI",
            "SUJUP/GETRI",
        ] {
            assert!(DO_CABECALHO.is_match(l), "{l}");
        }
        // O CPF na linha de outro campo.
        let (_, _, corpo) = doc(
            &CAMARA.replace("313.560.34-3", "313.560.34-3 CPF: 111.222.333-44"),
            "2020",
            &caminho,
        );
        assert!(corpo.contains("\nINSCRIÇÃO ESTADUAL: 313.560.34-3 CPF: [CPF 1]\n"));
    }

    #[test]
    fn a_turma_que_recorre_com_a_pessoa_fica_no_texto() {
        let html = CAMARA
            .replace(
                "RECORRENTE: ",
                "RECORRENTES: SEXTA TURMA DE JULGAMENTO DA SUJUP/GETRI E CAIO FICTÍCIO LAGO</p><p>SUJEITO PASSIVO: ",
            )
            .replace(
                "de conformidade com o relatório",
                "devendo Caio Fictício Lago voltar à Sexta Turma de Julgamento da SUJUP/GETRI, de conformidade com o relatório",
            );
        let (_, _, corpo) = doc(&html, "2020", &format!("{PRIMEIRA_2020}/x.htm"));
        assert!(corpo.contains(
            "\nRECORRENTES: SEXTA TURMA DE JULGAMENTO DA SUJUP/GETRI e o contribuinte\n"
        ));
        assert!(corpo.contains(
            "devendo [NOME OMITIDO] voltar à Sexta Turma de Julgamento da SUJUP/GETRI, de conformidade"
        ));
    }

    #[test]
    fn o_nome_de_pessoa_sai_do_texto() {
        let pessoa = CAMARA
            .replace("EMPRESA EXEMPLO LTDA", "JOÃO FICTÍCIO DE EXEMPLO")
            .replace(
                "O Conselho Estadual de\r\nRecursos",
                "Os bens deixados por Beltrana Fictícia Paz, a nota emitida por CAIO FICTÍCIO LAGO – ME e a de Exemplo \
                 Comércio Ltda, vendidos por João Fictício Exemplo à Sra. Lara Fictícia Reis, CPF 111.222.333-44. O \
                 Conselho Estadual de Recursos",
            )
            .replace(
                "de conformidade com o relatório",
                "mantido o voto do Conselheiro Hugo Fictício Reis, vencido o de JOAO FICTICIO EXEMPLO, de conformidade \
                 com o relatório",
            )
            .replace("(DIFAL)", "(DIFAL) DE JOÃO FICTÍCIO DE EXEMPLO E LARA FICTÍCIA REIS");
        let (h, resumo, corpo) = doc(&pessoa, "2020", &format!("{PRIMEIRA_2020}/x.htm"));
        assert!(
            h.ementa
                .contains("ALIQUOTAS (DIFAL) DE [NOME OMITIDO] E [NOME OMITIDO], APURADO")
        );
        let razoes = "Os bens deixados por [NOME OMITIDO], a nota emitida por [NOME OMITIDO] – ME e a de Exemplo Comércio \
                      Ltda, vendidos por [NOME OMITIDO] à Sra. [NOME OMITIDO], CPF [CPF 1]. O Conselho Estadual";
        for texto in [&resumo, &corpo] {
            assert!(texto.contains(razoes), "{texto}");
            assert!(texto.contains("(DIFAL) DE [NOME OMITIDO] E [NOME OMITIDO], APURADO"));
            assert!(!texto.to_uppercase().contains("JOÃO"));
        }
        assert!(corpo.contains(
            "mantido o voto do Conselheiro Hugo Fictício Reis, vencido o de [NOME OMITIDO], de conformidade"
        ));
        // Sem o rótulo EMENTA, o cabeçalho acaba na manchete.
        let (_, _, corpo) = doc(
            &CAMARA.replace("EMENTA: ", ""),
            "2020",
            &format!("{PRIMEIRA_2020}/x.htm"),
        );
        assert!(corpo.contains("SUJUP/GETRI\nFALTA DE RECOLHIMENTO DO ICMS"));
        // A decisão que o resumo repete quando não há resultado sobre a cobrança.
        let decisao =
            SEM_COBRANCA.replace("ACORDAM ", "ACORDAM, a pedido da Sra. Lara Fictícia Reis, ");
        assert_ne!(decisao, SEM_COBRANCA);
        let (_, resumo, _) = doc(&decisao, "2024", "Pleno/RECURSO DE REVISTA/AC001_2024.htm");
        assert!(resumo.contains("ACORDAM, a pedido da Sra. [NOME OMITIDO], "));
    }

    #[test]
    fn os_votos_a_parte_tambem_saem_sem_os_nomes() {
        let linhas = [
            "INSTRUÇÃO DE SERVIÇO N.º CERF – 260.1AC",
            "a) Voto do Conselheiro Relator Hugo Fictício Reis:",
            "RECORRENTE: FICTÍCIA VIAGENS LTDA. ME.",
            "SUJEITO PASSIVO",
            "FICTÍCIA VIAGENS LTDA ME",
            "Advogado: Caio Fictício Lago – OAB/ES 1, pela empresa EXEMPLO DO BRASIL LTDA.",
            "Assistência: Ana Fictícia Paz e Rui Fictício Sá, para acompanhar o julgamento.",
            "ADVOGADA: LARA FICTÍCIA REIS",
        ]
        .map(String::from);
        let mut corpo = "Corpo.".to_string();
        anexar_parte(&mut corpo, &linhas);
        assert_eq!(
            corpo,
            "Corpo.\n\nVotos publicados à parte, no arquivo \"parte 02\":\n\
             a) Voto do Conselheiro Relator Hugo Fictício Reis:\n\
             RECORRENTE: o contribuinte\n\
             SUJEITO PASSIVO\n\
             o contribuinte\n\
             Assistência: [NOME OMITIDO] e [NOME OMITIDO], para acompanhar o julgamento.\n"
        );
    }

    #[test]
    fn o_acordao_e_os_votos_a_parte_tem_uma_conta_so() {
        let html = CAMARA
            .replace("(DIFAL)", "(DIFAL) DO CNPJ 11.222.333/0001-81")
            .replace(
                "O Conselho Estadual de\r\nRecursos",
                "A sócia, CPF 529.982.247-25, vendeu ao CPF 111.222.333-44. O Conselho Estadual de Recursos",
            )
            // No cabeçalho, o CPF com os pontos fora do lugar e o que o CERF já mascarou.
            .replace(
                "RECORRENTE: ",
                "CPF Nº: 111.222.3334-4</p><p>CPF Nº: ***.222.***-44:</p><p>CNPJ: 11.222.333/0001-81</p><p>RECORRENTE: ",
            )
            .replace(
                "de conformidade com o relatório",
                "excluída a empresa de CNPJ 12.345.678/0001-95, de conformidade com o relatório",
            );
        let parte = "<html><body><p>INSTRUÇÃO DE SERVIÇO N.º CERF – 260.1AC</p><p>Voto: a venda ao CPF 11122233344, pelo \
                     CNPJ 12345678000195, e a do CPF 123.456.789-09.</p></body></html>";
        let sumula = SUMULA.replace("Fisco.", "Fisco, CNPJ 12.345.678/0001-95.");
        let p = |n: &str| arq("2020", &format!("{PRIMEIRA_2020}/{n}"));
        let paginas = HashMap::from([
            (p("AC260_2020.htm").url(), html.as_str()),
            (p("AC260_2020-parte 02.htm").url(), parte),
            (arq("", "Súmula 0003_2010.htm").url(), &sumula),
        ]);
        let arquivos = [
            p("AC260_2020.htm"),
            p("AC260_2020-parte 02.htm"),
            arq("", "Súmula 0003_2010.htm"),
        ];
        let (docs, _) = ler(&arquivos, |a| Ok(paginas[&a.url()].to_string())).unwrap();
        let [(h, Some(resumo), corpo), (_, _, da_sumula)] = docs.as_slice() else {
            panic!("{docs:?}")
        };
        // Outro documento, outra conta.
        assert!(da_sumula.ends_with("CNPJ [CNPJ 1]."), "{da_sumula}");
        // A conta segue a leitura: a manchete, o resumo e o corpo, com o cabeçalho e, no fim, os votos.
        assert!(
            h.ementa.contains("(DIFAL) DO CNPJ [CNPJ 1], APURADO"),
            "{}",
            h.ementa
        );
        for campo in [resumo, corpo] {
            assert!(
                campo.contains("(DIFAL) DO CNPJ [CNPJ 1], APURADO"),
                "{campo}"
            );
            assert!(
                campo.contains("A sócia, CPF [CPF 1], vendeu ao CPF [CPF 2]. O"),
                "{campo}"
            );
        }
        assert!(
            corpo.contains(
                "\nCPF Nº: [CPF 2]\nCPF Nº: [CPF omitido]\nCNPJ: [CNPJ 1]\nRECORRENTE: o contribuinte\n"
            ),
            "{corpo}"
        );
        assert!(
            corpo.contains("excluída a empresa de CNPJ [CNPJ 2], de conformidade"),
            "{corpo}"
        );
        assert!(
            corpo
                .ends_with("Voto: a venda ao CPF [CPF 2], pelo CNPJ [CNPJ 2], e a do CPF [CPF 3]."),
            "{corpo}"
        );
    }

    #[test]
    fn a_versao_corrigida_traz_a_data_da_errata() {
        let (h, resumo, _) = doc(
            CORRIGIDO,
            "2020",
            "Acórdãos - Segunda Câmara - 2020/AC049_2020-ERRATA.htm",
        );
        assert_eq!(h.titulo, "Acórdão CERF 2ª Câmara nº 049/2020");
        assert!(resumo.starts_with(
            "Resultado: cobrança mantida (ação fiscal procedente). Votação: por unanimidade. Publicação no DIO/ES: \
             29/04/2020; errata: 05/01/2023.\n\n"
        ));
    }

    #[test]
    fn o_acordao_nulo_fica_de_fora() {
        assert!(matches!(
            ler_um(NULO, "2020", &format!("{PRIMEIRA_2020}/AC258_2020 -nulo.htm")).unwrap(),
            Leitura::Fora(m) if m.contains("NULO")
        ));
    }

    #[test]
    fn a_sumula() {
        let (h, resumo, corpo) = doc(SUMULA, "", "Súmula 0003_2010.htm");
        // O ano vem partido no Word ("07/12/201 0").
        assert_eq!(h.titulo, "Súmula CERF nº 003/2010");
        assert_eq!(h.link, arq("", "Súmula 0003_2010.htm").url());
        assert!(
            h.ementa
                .starts_with("A inscrição no Cadastro de Contribuintes do ICMS")
        );
        assert!(resumo.starts_with(
            "Súmula do Conselho Estadual de Recursos Fiscais, aprovada por unanimidade em sessão plenária de \
             07/12/2010.\n\nA inscrição"
        ));
        assert!(corpo.starts_with("SÚMULA N.º 003 DO CONSELHO ESTADUAL DE RECURSOS FISCAIS"));
        assert!(corpo.ends_with("perante o Fisco."));
        assert!(!corpo.contains("FULANO") && !corpo.contains("GOVERNO DO ESTADO"));
        // O CNPJ sai dos três campos.
        let com_cnpj = SUMULA.replace("Fisco.", "Fisco, CNPJ 11.222.333/0001-81.");
        let (h, resumo, corpo) = doc(&com_cnpj, "", "Súmula 0003_2010.htm");
        for campo in [&h.ementa, &resumo, &corpo] {
            assert!(campo.ends_with("Fisco, CNPJ [CNPJ 1]."), "{campo}");
        }
        let sem_assinatura = SUMULA.replace(">Presidente<", ">Presidenta da sessão<");
        assert!(
            erro(&sem_assinatura, "", "Súmula 0003_2010.htm").contains("assinatura do presidente")
        );
    }

    #[test]
    fn a_rodada_inteira_e_as_guardas() {
        let p = |n: &str| format!("{PRIMEIRA_2020}/{n}");
        let s = |n: &str| format!("Acórdãos - Segunda Câmara - 2020/{n}");
        let original = CORRIGIDO
            .replace("314.402.26-9", "314.402.20-9")
            .replace("ERRATA:", "")
            .replace("DIO/ES:05/01/2023", "");
        let parte = "<html><body><p>INSTRUÇÃO DE SERVIÇO N.º CERF – 260.1AC</p><p>a) Voto do Conselheiro Relator:</p>\
                     <p>Voto.</p></body></html>";
        let paginas: HashMap<String, &str> = [
            (arq("2020", &p("AC260_2020.htm")).url(), CAMARA),
            (arq("2020", &p("AC260_2020-parte 02.htm")).url(), parte),
            // A cópia de outro ano na pasta de 2024, com o mesmo texto: fica a da pasta de 2020.
            (
                arq("2024", "Primeira Câmara/AC260_2020 OK.htm").url(),
                CAMARA,
            ),
            (arq("2020", &s("AC049_2020-ERRATA.htm")).url(), CORRIGIDO),
            (arq("2020", &s("AC049_2020.htm")).url(), &original),
            (arq("2020", &p("AC258_2020 -nulo.htm")).url(), NULO),
            (arq("", "Súmula 0003_2010.htm").url(), SUMULA),
        ]
        .into_iter()
        .collect();
        let buscar = |a: &Arquivo| Ok(paginas[&a.url()].to_string());

        let arquivos = vec![
            arq("2024", "Primeira Câmara/AC260_2020 OK.htm"),
            arq("2020", &p("AC260_2020.htm")),
            arq("2020", &p("AC260_2020-parte 02.htm")),
            arq("2020", &s("AC049_2020-ERRATA.htm")),
            arq("2020", &s("AC049_2020.htm")),
            arq("2020", &p("AC258_2020 -nulo.htm")),
            arq("", "Súmula 0003_2010.htm"),
        ];
        let (docs, fora) = ler(&arquivos, buscar).unwrap();
        let titulos: Vec<&str> = docs.iter().map(|d| d.0.titulo.as_str()).collect();
        assert_eq!(
            titulos,
            [
                "Acórdão CERF 1ª Câmara nº 260/2020",
                "Acórdão CERF 2ª Câmara nº 049/2020",
                "Súmula CERF nº 003/2010"
            ]
        );
        assert_eq!(
            fora.into_iter().collect::<Vec<_>>(),
            [("acórdãos marcados como NULO", 1)]
        );
        // A cópia da pasta de 2024 foi lida primeiro, mas o link é o da pasta de 2020, com o "parte 02" no fim.
        assert_eq!(docs[0].0.link, arq("2020", &p("AC260_2020.htm")).url());
        assert!(docs[0].2.ends_with(
            "presente julgado.\n\nVotos publicados à parte, no arquivo \"parte 02\":\na) Voto do Conselheiro Relator:\nVoto."
        ));
        // A versão corrigida fica no lugar da original, em qualquer ordem.
        assert!(docs[1].0.link.contains("ERRATA") && docs[1].2.contains("314.402.26-9"));
        let invertidos = vec![
            arq("2020", &s("AC049_2020.htm")),
            arq("2020", &s("AC049_2020-ERRATA.htm")),
        ];
        let (docs, _) = ler(&invertidos, buscar).unwrap();
        assert!(docs.len() == 1 && docs[0].0.link.contains("ERRATA"));

        // Os problemas vão todos para a lista, e nada volta: o texto diferente com a mesma identidade, o "parte 02"
        // sem o principal e o arquivo sem o título do acórdão.
        let outro = CAMARA.replace("à unanimidade", "por maioria de votos");
        let sem_titulo = CAMARA.replace("ACÓRDÃO N.º 260/2020 DA", "N.º 260/2020 DA");
        let ruins: HashMap<String, String> = [
            (arq("2020", &p("AC260_2020.htm")).url(), CAMARA.to_string()),
            (arq("2020", &p("AC260_2020 rep.htm")).url(), outro),
            (
                arq("2020", &p("AC999_2020-parte 02.htm")).url(),
                parte.to_string(),
            ),
            (arq("2020", &p("AC261_2020.htm")).url(), sem_titulo),
        ]
        .into_iter()
        .collect();
        let arquivos: Vec<Arquivo> = [
            "AC260_2020.htm",
            "AC260_2020 rep.htm",
            "AC999_2020-parte 02.htm",
            "AC261_2020.htm",
        ]
        .iter()
        .map(|n| arq("2020", &p(n)))
        .collect();
        let e = ler(&arquivos, |a| Ok(ruins[&a.url()].clone()))
            .err()
            .unwrap();
        assert!(
            format!("{e:#}").contains("3 arquivo(s) do CERF não reconhecido(s)"),
            "{e:#}"
        );
    }
}
