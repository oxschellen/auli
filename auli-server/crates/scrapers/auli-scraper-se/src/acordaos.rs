//! acordaos — os acórdãos do Conselho de Contribuintes do Estado de Sergipe (CONTRIB/SE), a segunda instância
//! administrativa da SE (o par do TARF do RS e do DF, do TAT de SC e do MS, do CCRF do PR, do TIT de SP, do CCMG de MG,
//! do TATE de PE, do CCMT de MT, do CERF do ES e do CONSEF da BA). Estudo e decisões D-CCSE-1..12:
//! `docs/ESTUDO-SE-Consultas-Acordaos.md`.
//!
//! FONTE (D-CCSE-2) — a biblioteca "Conselho de Contribuinte" do SharePoint da SEFAZ, lida pelo [`crate::biblioteca`]. A
//! lista vai à rede em toda rodada, do arquivo mais novo ao mais velho: a primeira para depois de [`PAGINAS_VELHAS`]
//! páginas seguidas só com arquivos de antes de 2020; as outras, na página em que todos já estão na lista guardada, que só
//! se grava inteira. O PDF é pedido uma vez, e o cache guarda o texto.
//!
//! RECORTE (D-CCSE-1, D-CCSE-5) — os de número de 2020 em diante, das três Câmaras e do Pleno, com todos os recursos.
//!
//! IDENTIDADE (D-CCSE-3, D-CCSE-4) — o número da certidão, de 9 dígitos: o ano, a série (1 = 1ª Câmara, 2 = 2ª Câmara, 3 =
//! Pleno e 3ª Câmara) e a ordem. O da lista é digitado à mão e só propõe. O título é `Acórdão CONTRIB/SE nº 202530041`.
//! Dois arquivos com o mesmo número: fica o de ID maior, e a rodada avisa.
//!
//! DOCUMENTO (D-CCSE-6, D-CCSE-8, D-CCSE-10) — `ementa` = a ementa inteira; `## resumo` = o resultado por extenso, o
//! recurso, o órgão, a votação, a data da certidão, a decisão e a ementa, sem LLM; `## corpo` = a certidão e, depois, a
//! ementa, o relatório, a fundamentação e o voto, sem a lista dos conselheiros e as assinaturas. O resultado é o que a
//! certidão diz do auto de infração ("julgar PROCEDENTE EM PARTE"), nunca o "provimento", que fala do recurso.
//!
//! O VOTO VENCIDO (D-CCSE-7) — o PDF traz às vezes a ementa e o voto de quem perdeu. Quando o voto diz outro resultado que
//! não o da certidão, a ementa, o resumo e o corpo avisam. Ver [`divergencia`].
//!
//! PARTES (D-CCSE-9) — o nome delas não é gravado: as duas linhas dizem "o contribuinte" e "a Fazenda Pública Estadual".
//! O nome de pessoa que o texto repete e a placa de veículo saem pelo [`auli_scraper_kit::pessoais`]; o CPF e o CNPJ viram
//! `[CPF 1]` e `[CNPJ 1]` ([`Marcas`]); o nome de empresa no meio do texto fica, e também o de quem julga ou fala pelo Estado.
//! Saem também o e-mail (o do Estado fica), o telefone e o endereço da casa de uma pessoa ([`sem_endereco`]).
//!
//! GUARDAS — param a rodada sem gravar nada: a página da lista sem linhas ou fora de ordem; a lista que acaba antes da
//! hora ou com menos de [`MIN_ARQUIVOS`] acórdãos; cinco PDFs seguidos que não baixam; mais de [`MAX_FORA`] em 100 sem as
//! marcas do acórdão. O PDF que não se lê fica de fora, com o motivo na saída, e o que não baixou volta na rodada seguinte.

use std::collections::HashSet;
use std::path::Path;
use std::sync::LazyLock;
use std::time::Duration;

use anyhow::{Context, Result, anyhow, bail};
use regex::Regex;

use auli_contract::mddoc::{self, DocHeader};
use auli_scraper_kit::pessoais::{Marcas, pessoas, pessoas_do_texto, sem_dados_pessoais};
use auli_scraper_kit::{build_agent, clean};

use crate::biblioteca::{self, Arquivo, mostrar, textos};
use crate::consultas::sem_email;

const BIBLIOTECA: &str = "/Conselho%20de%20Contribuinte";
const DOCS_DIR: &str = "../data/se/docs/acordaos";
const CACHE: &str = "acordaos";
/// O corte de ano (D-CCSE-1), no ano do número do acórdão.
const ANO_MINIMO: u32 = 2020;
/// Páginas seguidas só com arquivos de antes de [`ANO_MINIMO`] que encerram a lista.
const PAGINAS_VELHAS: usize = 2;
/// Guarda contra lista truncada: 6.665 acórdãos em 25/12/2026.
const MIN_ARQUIVOS: usize = 6_500;
/// O que fica no lugar do endereço da casa de uma pessoa.
const ENDERECO_OMITIDO: &str = "[ENDEREÇO OMITIDO]";
/// Mais PDFs sem as marcas do acórdão que isto, em 100: o formato mudou.
const MAX_FORA: usize = 2;

type Doc = (DocHeader, Option<String>, String);

pub fn run(data_dir: &str, use_cache: bool) -> Result<()> {
    let agente = (!use_cache).then(|| build_agent(crate::UA, Some(Duration::from_secs(120))));
    let lista = lista(agente.as_ref(), data_dir)?;
    let arquivos: Vec<Arquivo> = lista
        .into_iter()
        .filter(|a| ano_do_numero(&a.numero).is_none_or(|ano| ano >= ANO_MINIMO))
        .collect();
    println!(
        "📇 Lista do CONTRIB/SE: {} acórdãos de {ANO_MINIMO} em diante.",
        arquivos.len()
    );

    let (textos, falhas) = textos(&arquivos, |url| {
        biblioteca::texto_do_pdf(agente.as_ref(), data_dir, CACHE, url)
    })?;
    let mut lidos: Vec<(&Arquivo, Acordao)> = Vec::new();
    let mut fora: Vec<(String, String)> = Vec::new();
    for (a, texto) in &textos {
        match ler(texto) {
            Ok(ac) if ano_do_numero(&ac.numero).is_some_and(|ano| ano >= ANO_MINIMO) => {
                lidos.push((a, ac));
            }
            Ok(ac) => fora.push((
                a.caminho.clone(),
                format!("é o {}, de antes de {ANO_MINIMO}", ac.titulo()),
            )),
            Err(e) => fora.push((a.caminho.clone(), format!("{e:#}"))),
        }
    }
    mostrar("⤫ ", &fora);
    if fora.len() * 100 > arquivos.len() * MAX_FORA {
        bail!(
            "{} de {} PDFs sem as marcas do acórdão: o formato mudou? Nada foi gravado",
            fora.len(),
            arquivos.len()
        );
    }

    let total = lidos.len();
    let (unicos, avisos) = unicos(lidos);
    for a in &avisos {
        println!("⚠️  {a}");
    }
    let docs: Vec<Doc> = unicos.iter().map(|(a, ac)| documento(a, ac)).collect();
    relatar_leitura(&unicos);
    println!(
        "📚 {total} PDFs lidos → {} acórdãos ({} fora).",
        docs.len(),
        fora.len()
    );

    let dir = Path::new(DOCS_DIR);
    std::fs::create_dir_all(dir).with_context(|| format!("criar {DOCS_DIR}"))?;
    let (criados, pulados) = mddoc::escrever_lote_se_ausente_com_resumo(dir, &docs)?;
    println!(
        "✅ árvore {}: {criados} novo(s), {pulados} já existente(s) (pulados). Rode `scripts/build-packs.sh se \
         acordaos` para indexar.",
        dir.display()
    );
    if !falhas.is_empty() {
        mostrar("❌", &falhas);
        bail!(
            "{} PDF(s) não baixaram; a próxima rodada tenta só eles",
            falhas.len()
        );
    }
    Ok(())
}

/// O que conferir antes do pack: os acórdãos cuja certidão o leitor não traduziu (D-CCSE-6), e quantos levam o aviso do voto
/// vencido (D-CCSE-7).
fn relatar_leitura(unicos: &[(&Arquivo, Acordao)]) {
    let sem: Vec<&str> = unicos
        .iter()
        .filter(|(_, ac)| resultado(&ac.decisao).is_none())
        .map(|(_, ac)| ac.numero.as_str())
        .collect();
    if !sem.is_empty() {
        println!(
            "🔎 {} sem o resultado do auto na certidão (o resumo só repete a decisão): {}",
            sem.len(),
            sem.join(", ")
        );
    }
    println!(
        "🔎 {} com o voto do relator diferente da decisão (levam o aviso).",
        unicos
            .iter()
            .filter(|(_, ac)| divergencia(ac).is_some())
            .count()
    );
}

// ───────────────────────────── a lista ─────────────────────────────

/// A lista inteira: as páginas novas, da rede, mais a guardada na última rodada; no `--usecache`, só a guardada.
fn lista(agente: Option<&ureq::Agent>, data_dir: &str) -> Result<Vec<Arquivo>> {
    let guardada = biblioteca::lista_do_cache(data_dir, CACHE)?;
    let Some(agente) = agente else {
        conferir(&guardada)?;
        return Ok(guardada);
    };
    let mut parada = Parada::nova(&guardada);
    let novas = biblioteca::listar(agente, BIBLIOTECA, |pagina| parada.chega(pagina))?;
    if !parada.chegou {
        bail!("a lista do CONTRIB/SE acabou antes de {ANO_MINIMO}: a paginação mudou?");
    }
    let lista = juntar(novas, guardada);
    conferir(&lista)?;
    biblioteca::guardar_lista(data_dir, CACHE, &lista);
    Ok(lista)
}

/// Quando a leitura da lista pode parar (D-CCSE-2).
struct Parada {
    conhecidos: HashSet<u32>,
    velhas: usize,
    chegou: bool,
}

impl Parada {
    fn nova(guardada: &[Arquivo]) -> Self {
        Self {
            conhecidos: guardada.iter().map(|a| a.id).collect(),
            velhas: 0,
            chegou: false,
        }
    }

    fn chega(&mut self, pagina: &[Arquivo]) -> bool {
        let velha = pagina
            .iter()
            .all(|a| a.criado.is_some_and(|c| c < ANO_MINIMO));
        self.velhas = if velha { self.velhas + 1 } else { 0 };
        self.chegou =
            self.velhas == PAGINAS_VELHAS || pagina.iter().all(|a| self.conhecidos.contains(&a.id));
        self.chegou
    }
}

/// As linhas novas e, das guardadas, as que não vieram de novo.
fn juntar(novas: Vec<Arquivo>, guardada: Vec<Arquivo>) -> Vec<Arquivo> {
    let ids: HashSet<u32> = novas.iter().map(|a| a.id).collect();
    let mut lista = novas;
    lista.extend(guardada.into_iter().filter(|a| !ids.contains(&a.id)));
    lista
}

fn conferir(lista: &[Arquivo]) -> Result<()> {
    let n = lista
        .iter()
        .filter(|a| ano_do_numero(&a.numero).is_some_and(|ano| ano >= ANO_MINIMO))
        .count();
    if n < MIN_ARQUIVOS {
        bail!(
            "a lista do CONTRIB/SE traz {n} acórdãos de {ANO_MINIMO} em diante (< {MIN_ARQUIVOS}): veio truncada, ou \
             falta a lista no cache?"
        );
    }
    Ok(())
}

/// "202530041" → 2025. `None` no que não é número de acórdão.
fn ano_do_numero(numero: &str) -> Option<u32> {
    static NUMERO: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"^(20\d{2})[1-3]\d{4}$").unwrap());
    NUMERO.captures(numero)?[1].parse().ok()
}

// ───────────────────────────── o PDF ─────────────────────────────

/// O que se lê de um PDF.
#[derive(Debug, PartialEq)]
struct Acordao {
    numero: String,
    /// "SEGUNDA CAMARA DE RECURSOS FISCAIS".
    orgao: String,
    /// Da linha do número à do tipo do recurso, com o papel de cada parte no lugar do nome ("RECORRENTE: o contribuinte").
    cabecalho: Vec<String>,
    /// "REEXAME NECESSÁRIO".
    recurso: String,
    /// "Certificamos que, … acordaram os membros …", até a lista dos conselheiros.
    decisao: String,
    /// "Aracaju, 25 de Março de 2025.".
    data: String,
    /// "VOTO EM SEPARADO", "PEDIDO DE RECONSIDERAÇÃO".
    antes_da_ementa: Vec<String>,
    /// Vazia no acórdão que não a tem.
    ementa: String,
    /// Do relatório à última linha do voto, sem a assinatura.
    texto: Vec<String>,
}

impl Acordao {
    fn titulo(&self) -> String {
        format!("Acórdão CONTRIB/SE nº {}", self.numero)
    }
}

static NUMERO: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)^AC[ÓO]RD[ÃA]O\s+N\S*\s*(20\d{2}[1-3]\d{4})$").unwrap());
static RECORRIDA: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^RECORRID[AO]\s*:").unwrap());
static PARTE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^(RECORRENTE|RECORRID[AO])\s*:\s*(.*)$").unwrap());
static RECURSO: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^(?:REEXAME|RECURSO|PEDIDO|REMESSA|EMBARGOS)\b").unwrap());
static CERTIFICAMOS: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^(?:Assim, c|C)ertificamos\b").unwrap());
static CONSELHEIROS: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^CONSELHEIROS$").unwrap());
static DATA: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)^Aracaju\s*,?\s*(\d{1,2})[º°]?\s+de\s+(\p{L}+)\s+de\s+(\d{4})\b").unwrap()
});
static VOTO_DO_RELATOR: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^VOTO D[OA] RELATORA?$").unwrap());
static EMENTA: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^(?:EMENTA\b\s*[:.–-]?\s*)+").unwrap());
/// "RELATÓRIO", "I – DO RELATÓRIO:", "Relatório", "ADOTO RELATÓRIO DO ILUSTRE RELATOR …".
static RELATORIO: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"^(?:(?:[IVX\d]+\s*[-–.]*\s*)?(?i:(?:DO\s+)?RELAT[ÓO]RIO)\s*[:.]?$|ADOTO\s+(?:O\s+)?RELAT[ÓO]RIO\b)",
    )
    .unwrap()
});
static FUNDAMENTACAO: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"^(?:[IVX\d]+\s*[-–.]*\s*)?(?:(?i:(?:DA\s+)?FUNDAMENTA[ÇC][ÃA]O)\s*[:.]?$|(?:DA\s+)?FUNDAMENTA[ÇC])",
    )
    .unwrap()
});
static VOTO: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^(?:[IVX\d]+\s*[-–.]*\s*)?(?i:(?:DO\s+)?VOTO)\s*[:.]?$").unwrap()
});
/// O que pode vir entre o "VOTO DO RELATOR" do sistema e a ementa: "VOTO EM SEPARADO", "PEDIDO DE RECONSIDERAÇÃO".
static OUTRO_TITULO: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"^(?:VOTO\b.{0,30}|PEDIDO DE RECONSIDERA[ÇC][ÃA]O|REEXAME NECESS[ÁA]RIO|RECURSO (?:ESPECIAL|VOLUNT[ÁA]RIO))$",
    )
    .unwrap()
});
/// "(79) 99999-0000", com o código da cidade.
static TELEFONE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\(\d{2}\)\s?(?:9[.\s]?)?\d{4}-?\d{4}\b").unwrap());
static CONSELHEIRO: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)^(?:Conselheir[oa](?:\s+Relatora?)?|Relatora?)$").unwrap());

/// Lê o texto de um PDF. Erro, com o motivo, se falta o número, a decisão, a data ou o voto.
fn ler(texto_do_pdf: &str) -> Result<Acordao> {
    if texto_do_pdf.trim().is_empty() {
        bail!("PDF sem texto");
    }
    let ls = linhas(&sem_entidades(texto_do_pdf));
    let achar = |re: &Regex, de: usize, oque: &str| {
        ls[de..]
            .iter()
            .position(|l| re.is_match(l))
            .map(|k| de + k)
            .ok_or_else(|| anyhow!("sem {oque}"))
    };

    // A certidão.
    let i_numero = achar(&NUMERO, 0, "a linha \"ACÓRDÃO Nº …\" com os 9 dígitos")?;
    let i_certificamos = achar(&CERTIFICAMOS, i_numero, "o \"Certificamos que\"")?;
    let i_data = achar(&DATA, i_certificamos, "a data da certidão")?;
    let i_recorrida = achar(&RECORRIDA, i_numero, "a linha \"RECORRIDA:\"")?;
    // O tipo do recurso vem depois da recorrida, cujo nome pode passar de uma linha.
    let i_recurso = (i_recorrida + 1..i_certificamos)
        .find(|&i| RECURSO.is_match(&ls[i]))
        .unwrap_or(i_certificamos);
    // O que vem entre o recurso e o "Assim, certificamos" conta a votação (1 em 6.659), e é da decisão.
    let i_decisao = (i_recurso..i_certificamos)
        .find(|&i| ls[i].is_empty())
        .unwrap_or(i_certificamos);
    let fim_da_decisao = (i_certificamos..i_data)
        .find(|&i| CONSELHEIROS.is_match(&ls[i]))
        .unwrap_or(i_data);

    // O voto: o que vem depois do 2º cabeçalho, que repete o da certidão.
    let i_voto = achar(&VOTO_DO_RELATOR, i_data, "o \"VOTO DO RELATOR\"")? + 1;
    let voto = &ls[i_voto..];
    let ementa = ementa(voto);

    // Os nomes de pessoa (D-CCSE-9): os das linhas das partes, os dos parentes e os que o texto apresenta.
    let (cabecalho, partes) = sem_partes(&sem_vazias(&ls[i_numero..i_recurso]));
    let tudo = ls.join("\n");
    let mut nomes = pessoas(partes.iter().map(String::as_str).chain(parentes(&tudo)));
    nomes.extend(pessoas_do_texto(&tudo));
    let de_herdeiro = tudo.contains("ITCMD");
    // As marcas vêm antes do endereço, que levaria o começo do número que vem depois do CEP. O [`documento`] as põe em ordem.
    let mut marcas = Marcas::default();
    let cabecalho = cabecalho.iter().map(|l| marcas.tirar(l)).collect();
    let recurso = marcas.tirar(&junto(&ls[i_recurso..i_decisao]));
    let mut limpo = |s: &str| {
        let s = marcas.tirar(&sem_dados_pessoais(s, &nomes));
        let s = sem_email(&s, "[E-MAIL OMITIDO]");
        sem_endereco(&TELEFONE.replace_all(&s, "[TELEFONE OMITIDO]"), de_herdeiro)
    };
    // O que o sistema imprime no lugar da ementa que não há: "DO RELATOR", "DILIGENCIA:", ".".
    let ementa_publicada = EMENTA
        .replace(&junto(&voto[ementa.clone()]), "")
        .into_owned();
    let ementa_publicada = if ementa_publicada.split(' ').count() < 4 {
        String::new()
    } else {
        limpo(&ementa_publicada)
    };
    Ok(Acordao {
        numero: NUMERO.captures(&ls[i_numero]).expect("casou acima")[1].to_string(),
        orgao: ls[..i_numero]
            .iter()
            .rfind(|l| !l.is_empty())
            .cloned()
            .unwrap_or_default(),
        cabecalho,
        // O sistema da SEFAZ imprime só "PEDIDO DE" (12 em 75).
        recurso: match recurso {
            r if r == "PEDIDO DE" => "PEDIDO DE RECONSIDERAÇÃO".to_string(),
            r => r,
        },
        decisao: limpo(&junto(&ls[i_decisao..fim_da_decisao])),
        data: ls[i_data].clone(),
        antes_da_ementa: sem_vazias(&voto[..ementa.start])
            .iter()
            .map(|l| limpo(l))
            .collect(),
        ementa: ementa_publicada,
        texto: limpo(&sem_assinatura(&voto[ementa.end..]).join("\n"))
            .lines()
            .map(String::from)
            .collect(),
    })
}

/// O cabeçalho com o papel de cada parte no lugar do nome, que pode passar de uma linha, e os nomes que saíram e podem ser
/// de pessoa. O da empresa não vai: a linha traz um nome só, e o kit partiria "FICTÍCIA PEÇAS E SERVIÇOS LTDA" no "e". O da
/// firma individual ("FULANO DE TAL TRANSPORTES ME") vai também sem o ramo.
fn sem_partes(ls: &[String]) -> (Vec<String>, Vec<String>) {
    static EMPRESA: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"\b(?:LTDA|LIMITADA?|S\s?[/.]\s?A|EIRELI|CIA)\b").unwrap());
    static RAMO: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"\s(?:LOJA|TRANSP|COM\b|COM[ÉE]RCI|IND\b|IND[ÚU]STRIA|SERVI[ÇC]O|REPRES|DISTRIB|CONSTRU|MERC|MINIMERC|SUPERMERC|RESTAURANTE|PADARIA|FARM[ÁA]CIA|DROGARIA|MODAS?\b|CAL[ÇC]ADOS|CONFEC|M[ÓO]VEIS|PE[ÇC]AS|ALIMENTOS|BEBIDAS|VE[ÍI]CULOS)")
            .unwrap()
    });
    let (mut cabecalho, mut nomes) = (Vec::new(), Vec::<String>::new());
    for l in ls {
        if let Some(c) = PARTE.captures(l) {
            let papel = if c[2].starts_with("FAZENDA P") && c[2].contains("BLICA") {
                "a Fazenda Pública Estadual"
            } else {
                "o contribuinte"
            };
            cabecalho.push(format!("{}: {papel}", &c[1]));
            nomes.push(c[2].to_string());
        } else if let Some(nome) = nomes.last_mut() {
            *nome = format!("{nome} {l}");
        } else {
            cabecalho.push(l.clone());
        }
    }
    nomes.retain(|n| !EMPRESA.is_match(n));
    let sem_ramo: Vec<String> = nomes
        .iter()
        .filter_map(|n| RAMO.find(n).map(|m| n[..m.start()].to_string()))
        .collect();
    nomes.extend(sem_ramo);
    (cabecalho, nomes)
}

/// As pessoas que o texto nomeia sem o "Sr." que o kit procura: "sua tia Fulana de Tal", "Fulana de Tal, irmã do
/// autuado", "os herdeiros Fulana de Tal, Beltrano de Tal e Sicrano de Tal", "a doação feita por Fulano de Tal", "o
/// falecimento de Fulano de Tal", "Fulano de Tal/CPF", "os seguintes herdeiros: a) Fulana de Tal; b) …".
fn parentes(texto: &str) -> Vec<&str> {
    const NOME: &str = r"\p{Lu}[\p{L}'’]+(?:\s+(?:(?i:d[aeo]s?|e)\s+)?\p{Lu}[\p{L}'’]+)+";
    const PARENTE: &str = r"(?:herdeir[oa]s?|filh[oa]s?|irm(?:[ãa]o?|[ãa]os|[ãa]s)|m[ãa]e|pai|ti[oa]|av[óô]|net[oa]s?|sobrinh[oa]s?|sogr[oa]|companheir[oa])";
    const OUTRO: &str = r"(?:donat[áa]ri[oa]s?|produtor|transportador(?:es)?)";
    const BENS: &str = r"(?:(?:falecimento|[óo]bito|heran[çc]a|esp[óo]lio|invent[áa]rio(?:\s+e\s+partilha)?|sucess[ãa]o|usufruto|doa[çc](?:[ãa]o|[õo]es)|doad[oa]s?)(?:\s+(?:feita|recebida|efetuada|realizada|deixada)s?)?\s+(?:d[eoa]|por|pel[oa]|para)|recebid[oa]s?\s+de)(?:\s+(?:seu|sua)\s+\p{Ll}+,?)?";
    static PESSOAS: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(&format!(
            r"\b(?:{PARENTE}|{OUTRO}|{BENS})\s+({NOME}(?:,\s+{NOME})*)|({NOME}),\s+(?:[oa]\s+)?{PARENTE}\b|({NOME})\s*[/;]\s*CPF\b"
        ))
        .unwrap()
    });
    static HERDEIROS: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"herdeiros\s*:[^.]{0,400}").unwrap());
    static ITEM: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(&format!(r"\b[a-z]\)\s*({NOME})")).unwrap());
    PESSOAS
        .captures_iter(texto)
        .chain(
            HERDEIROS
                .find_iter(texto)
                .flat_map(|m| ITEM.captures_iter(m.as_str())),
        )
        .filter_map(|c| c.iter().skip(1).flatten().next())
        .map(|m| m.as_str().trim_end_matches(" CPF"))
        .collect()
}

/// O texto sem o endereço da casa de uma pessoa: a rua e o número com o apartamento, ou depois de "residente", e todos no
/// acórdão do imposto sobre heranças e doações (`de_herdeiro`), que só fala dos bens de pessoas. O endereço da empresa fica.
fn sem_endereco(texto: &str, de_herdeiro: bool) -> String {
    const RUA: &str = r"(?i:rua|av\.|avenida|travessa|alameda|pra[çc]a)\s+\p{L}[\p{L}\s.'’]{2,60}?,?\s*(?i:n\s?[º°o.]*\s*)?\d[\d.]*";
    const APTO: &str = r"[^;()]{0,60}?\b(?i:apt[oº]?|apartamento|ap)\b\.?\s*\d+";
    const CEP: &str = r"(?:[^;()]{0,100}?\bCEP:?\s*\d[\d.\s-]{7,9}\d)?";
    static COM_APTO: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(&format!(r"\b{RUA}{APTO}{CEP}")).unwrap());
    static RESIDENTE: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(&format!(r"(\bresidente\s[\p{{Ll}}\s]{{0,30}}?){RUA}{CEP}")).unwrap()
    });
    static QUALQUER: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(&format!(r"\b{RUA}{CEP}")).unwrap());
    let t = COM_APTO.replace_all(texto, ENDERECO_OMITIDO);
    let t = RESIDENTE.replace_all(&t, format!("${{1}}{ENDERECO_OMITIDO}"));
    if de_herdeiro {
        QUALQUER.replace_all(&t, ENDERECO_OMITIDO).into_owned()
    } else {
        t.into_owned()
    }
}

/// O texto com os caracteres que a SEFAZ publicou como entidade ("FUNDAMENTAC&#807;A&#771;O", 62 acórdãos), e o acento na
/// letra.
fn sem_entidades(texto: &str) -> String {
    static ENTIDADE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"&#(\d{2,5});").unwrap());
    const ACENTOS: [(char, &str, &str); 5] = [
        ('\u{300}', "aA", "àÀ"),
        ('\u{301}', "aeiouAEIOU", "áéíóúÁÉÍÓÚ"),
        ('\u{302}', "aeoAEO", "âêôÂÊÔ"),
        ('\u{303}', "aoAO", "ãõÃÕ"),
        ('\u{327}', "cC", "çÇ"),
    ];
    let t = ENTIDADE.replace_all(texto, |c: &regex::Captures| {
        match c[1].parse().ok().and_then(char::from_u32) {
            // As aspas do Windows e o marcador de lista da fonte Wingdings.
            Some('\u{93}') => "“".to_string(),
            Some('\u{94}') => "”".to_string(),
            Some('\u{e000}'..='\u{f8ff}') => "• ".to_string(),
            Some(c) => c.to_string(),
            None => c[0].to_string(),
        }
    });
    let mut out = String::with_capacity(t.len());
    for c in t.chars() {
        let com_acento = ACENTOS
            .iter()
            .find(|(acento, ..)| *acento == c)
            .and_then(|(_, sem, com)| com.chars().nth(sem.chars().position(|l| out.ends_with(l))?));
        if com_acento.is_some() {
            out.pop();
        }
        out.push(com_acento.unwrap_or(c));
    }
    out
}

/// As linhas do PDF, com os espaços colapsados. Um parágrafo pode continuar na página seguinte: as linhas vazias do alto e
/// do pé de cada página saem.
fn linhas(texto: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for pagina in texto.split('\u{c}') {
        let ls: Vec<String> = pagina.lines().map(clean).collect();
        let Some(ini) = ls.iter().position(|l| !l.is_empty()) else {
            continue;
        };
        let fim = ls.iter().rposition(|l| !l.is_empty()).unwrap_or(ini);
        out.extend_from_slice(&ls[ini..=fim]);
    }
    out
}

fn sem_vazias(ls: &[String]) -> Vec<String> {
    ls.iter().filter(|l| !l.is_empty()).cloned().collect()
}

/// Onde está a ementa no voto. Vai do rótulo "EMENTA:" até o relatório; no acórdão sem o rótulo, começa depois dos outros
/// títulos, e, no que não tem o título do relatório, acaba na 1ª linha que não está em maiúsculas. Vazia no acórdão que
/// não tem ementa (3 em 192).
fn ementa(voto: &[String]) -> std::ops::Range<usize> {
    let relatorio = voto.iter().position(|l| RELATORIO.is_match(l));
    let fundamentacao = voto.iter().position(|l| FUNDAMENTACAO.is_match(l));
    let titulo = relatorio
        .into_iter()
        .chain(fundamentacao)
        .min()
        .unwrap_or(voto.len());
    let ini = voto[..titulo]
        .iter()
        .position(|l| EMENTA.is_match(l))
        .or_else(|| {
            voto[..titulo]
                .iter()
                .position(|l| !l.is_empty() && !OUTRO_TITULO.is_match(l))
        })
        .unwrap_or(titulo);
    let fim = if relatorio == Some(titulo) {
        titulo
    } else {
        (ini..titulo)
            .find(|&i| !voto[i].is_empty() && !em_maiusculas(&voto[i]))
            .unwrap_or(titulo)
    };
    ini..fim
}

/// Mais de 80% das letras da linha são maiúsculas.
fn em_maiusculas(l: &str) -> bool {
    let letras = l.chars().filter(|c| c.is_alphabetic()).count();
    let maiusculas = l.chars().filter(|c| c.is_uppercase()).count();
    maiusculas * 10 > letras * 8
}

/// O texto sem as assinaturas do fim, cada uma com o nome numa linha e o cargo na outra ("Jorge de Tal" / "Conselheiro
/// Relator" / "JORGE DE TAL" / "Conselheiro"), e sem linhas vazias repetidas.
fn sem_assinatura(ls: &[String]) -> Vec<String> {
    let mut out: Vec<String> = Vec::with_capacity(ls.len());
    for l in ls {
        if !l.is_empty() || out.last().is_some_and(|u| !u.is_empty()) {
            out.push(l.clone());
        }
    }
    let aparar = |out: &mut Vec<String>| {
        while out.last().is_some_and(|l| l.is_empty()) {
            out.pop();
        }
    };
    aparar(&mut out);
    while out.last().is_some_and(|l| CONSELHEIRO.is_match(l)) {
        out.pop();
        aparar(&mut out);
        out.pop();
        aparar(&mut out);
    }
    out
}

/// As linhas num parágrafo só. A palavra composta partida no hífen ("negar-" / "lhe") volta a ser uma.
fn junto(ls: &[String]) -> String {
    let mut out = String::new();
    for l in ls.iter().filter(|l| !l.is_empty()) {
        let partida = out
            .strip_suffix('-')
            .is_some_and(|o| o.ends_with(char::is_alphabetic));
        if !out.is_empty() && !partida {
            out.push(' ');
        }
        out.push_str(l);
    }
    out
}

/// "Aracaju, 25 de Março de 2025." → "25/03/2025".
fn data(s: &str) -> Option<String> {
    const MESES: [&str; 12] = [
        "janeiro",
        "fevereiro",
        "março",
        "abril",
        "maio",
        "junho",
        "julho",
        "agosto",
        "setembro",
        "outubro",
        "novembro",
        "dezembro",
    ];
    let c = DATA.captures(s)?;
    let mes = MESES.iter().position(|m| *m == c[2].to_lowercase())? + 1;
    Some(format!("{:0>2}/{mes:02}/{}", &c[1], &c[3]))
}

// ───────────────────────────── o resultado ─────────────────────────────

/// O que a decisão ou o voto fez da cobrança.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Resultado {
    Mantida,
    EmParte,
    Cancelada,
    AutoNulo,
    /// A nulidade é da decisão recorrida, e não do auto.
    DecisaoNula,
}

impl Resultado {
    fn por_extenso(self) -> &'static str {
        match self {
            Self::Mantida => "cobrança mantida (auto de infração procedente)",
            Self::EmParte => "cobrança mantida em parte (auto de infração procedente em parte)",
            Self::Cancelada => "cobrança cancelada (auto de infração improcedente)",
            Self::AutoNulo => "auto de infração anulado",
            Self::DecisaoNula => {
                "decisão recorrida anulada, e o processo volta para novo julgamento"
            }
        }
    }
}

/// O resultado e, depois dele, de que se fala: "PROCEDENTE EM PARTE o Auto", "Nulidade absoluta da Decisão".
const DITO: &str = r"((?:IM)?PROCED(?:ENTE|[ÊE]NCIA)[\s,]*(?:EM\s+PARTE|PARCIAL(?:MENTE)?)|PARCIAL(?:MENTE)?\s+PROCED(?:ENTE|[ÊE]NCIA)|PROCEDENTE|PROCED[ÊE]NCIA|IMPROCEDENTE|IMPROCED[ÊE]NCIA|NUL[OA]|NULIDADE)\b(?:(?:\s+\p{L}{2,}){0,3}?\s+d?[oa]s?\s+(?:(?:presente|referid[oa]|citad[oa])\s+)?(\p{L}{2,}))?";

/// O resultado de um trecho do `texto` casado com [`DITO`]; `None` quando a palavra fala de outra coisa, e não do auto nem
/// da decisão recorrida ("a procedência do pedido", "a nulidade da intimação").
fn traduzir(c: &regex::Captures, texto: &str) -> Option<Resultado> {
    /// "PROCEDENTE o Auto de Infração nº 123, em parte".
    static EM_PARTE: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"(?i)^(?:\s+de\s+infra\p{L}+)?(?:\s+n\S*\s*[\d./-]+)?\s*,?\s*(?:em\s+parte|parcialmente)\b")
            .unwrap()
    });
    let inteiro = c.get(0).unwrap();
    let dito = c[1].to_uppercase();
    let de_que = c
        .get(2)
        .map_or(String::new(), |m| m.as_str().to_lowercase());
    let fala_de = |raizes: &[&str]| raizes.iter().any(|r| de_que.starts_with(r));
    let do_auto = fala_de(&[
        "auto", "autua", "ai", "aç", "acao", "lanç", "lanc", "exig", "cobran", "infra",
    ]);
    let da_decisao = fala_de(&["decis", "julgam", "senten", "acórd", "acord"]);
    if dito.starts_with("NUL") {
        return if da_decisao {
            Some(Resultado::DecisaoNula)
        } else if do_auto && !inteiro.as_str().to_lowercase().contains("parcial")
            || de_que.is_empty() && dito != "NULA"
        {
            Some(Resultado::AutoNulo)
        } else {
            None
        };
    }
    // "IMPROCEDENTE confirmando o julgamento anterior": sem dizer de quê, é do auto.
    if !(de_que.is_empty() || do_auto || da_decisao) {
        return None;
    }
    Some(
        if dito.contains("PARTE")
            || dito.contains("PARCIAL")
            || EM_PARTE.is_match(&texto[inteiro.end()..])
        {
            Resultado::EmParte
        } else if dito.starts_with("IMP") {
            Resultado::Cancelada
        } else {
            Resultado::Mantida
        },
    )
}

/// Os resultados que `re` acha no texto e onde está cada um. O de "a decisão que julgou procedente", "o relator que votou
/// pela improcedência" e "reformando a decisão singular pela nulidade" é de outro, e o de "a parte procedente já foi paga", de
/// uma parte: não contam. O de "reformando a decisão singular votar pela procedência" é de quem vota.
fn ditos<'a>(re: &'a Regex, texto: &'a str) -> impl Iterator<Item = (usize, Resultado)> + 'a {
    static DE_OUTRO: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"(?i)\bparte\s+$|\b(?:que|(?:reform|modific|discord)\p{L}*\s+(?:d?[oa]\s+)?(?:decis|julgam|senten)\p{L}*)\s+(?:\p{L}{2,}\s+|o\s+){0,4}$")
            .unwrap()
    });
    static DE_QUEM_VOTA: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"(?i)\s(?:votar|julgar)\s").unwrap());
    re.captures_iter(texto).filter_map(|c| {
        let ini = c.get(0).unwrap().start();
        if DE_OUTRO
            .find(&texto[..ini])
            .is_some_and(|m| !DE_QUEM_VOTA.is_match(m.as_str()))
        {
            return None;
        }
        Some((ini, traduzir(&c, texto)?))
    })
}

/// O ponto que acaba a frase é o seguido de maiúscula: o de "AI nº. 201850317" não acaba.
static FIM_DE_FRASE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\.\s+\p{Lu}").unwrap());

/// O resultado da certidão (D-CCSE-6) e onde ele está: o 1º dito pela própria decisão ("julgar", "votar pela", "decidir").
/// Depois da 1ª frase, o da que conta o voto de alguém ("Registra-se o voto divergente pela procedência") não vale, salvo o
/// do vencedor.
fn resultado_em(acordaram: &str) -> Option<(usize, Resultado)> {
    static JULGAR: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(&format!(
            r"(?i)\b(?:(?:julg\p{{L}}+(?:-se)?|decidir|considerando)\s+(?:totalmente\s+)?|pela\s*){DITO}"
        ))
        .unwrap()
    });
    static VOTO_DE_ALGUEM: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"(?i)\bvot(?:o|ou|aram)\b|diverg|vencid").unwrap());
    // "julgando Procedente o lançamento, porém …, o que enseja a PROCEDÊNCIA PARCIAL do auto".
    static ENSEJA: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(&format!(r"(?i)\bo\s+que\s+enseja\s+a\s+{DITO}")).unwrap());
    let (ini, r) = ditos(&JULGAR, acordaram).find(|(ini, _)| {
        FIM_DE_FRASE
            .find_iter(&acordaram[..*ini])
            .last()
            .is_none_or(|m| {
                let frase = &acordaram[m.start()..*ini];
                !VOTO_DE_ALGUEM.is_match(frase) || frase.contains("vencedor o voto")
            })
    })?;
    Some(ditos(&ENSEJA, acordaram).last().unwrap_or((ini, r)))
}

fn resultado(decisao: &str) -> Option<Resultado> {
    resultado_em(acordaram(decisao)).map(|(_, r)| r)
}

/// A decisão a partir do último "acordaram os membros": antes dele pode vir a votação de uma preliminar. Sem ele, a partir
/// do empate, que o presidente decide: antes vem o voto de cada lado.
fn acordaram(decisao: &str) -> &str {
    static ACORDARAM: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"(?i)\bacorda(?:ra)?m\s+os\s+(?:demais\s+)?membros").unwrap());
    static EMPATE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)\bempat").unwrap());
    let ini = [&ACORDARAM, &EMPATE]
        .iter()
        .find_map(|re| re.find_iter(decisao).last())
        .map_or(0, |m| m.start());
    &decisao[ini..]
}

/// "voto pela", "votar pela", "julgando", "julgando-se pela", "votar pela declaração da", "determinar a", "declarar".
static VOTO_PELA: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(&format!(
        r"(?i)\b(?:vot|julg|determin|declar)\p{{L}}+(?:-se)?\s+(?:pel[ao]\s+)*(?:declara[çc][ãa]o\s+d)?(?:a\s+)?{DITO}"
    ))
    .unwrap()
});
/// Qualquer dito, com ou sem verbo.
static TODOS: LazyLock<Regex> = LazyLock::new(|| Regex::new(&format!(r"(?i)\b{DITO}")).unwrap());

/// O resultado de um texto do relator: o único que ele diz; quando diz mais de um, o do "voto pela …" (o voto conta também o
/// que a 1ª instância decidiu). `None` quando não dá para saber.
fn resultado_do_relator(texto: &str) -> Option<Resultado> {
    let mut todos = ditos(&TODOS, texto).map(|(_, r)| r);
    let um = todos.next()?;
    if todos.all(|r| r == um) {
        return Some(um);
    }
    ditos(&VOTO_PELA, texto).map(|(_, r)| r).next()
}

/// O resultado do voto publicado, quando é outro que não o da certidão (D-CCSE-7); quando o voto não o diz, o da ementa.
/// Quando a ementa diz o mesmo que a certidão, não há o que avisar. A ementa diz o resultado no fim: antes dele pode vir o
/// da 1ª instância. Sem o voto, só vale nela o que fala do auto ou da decisão: "NULIDADE NÃO CONFIGURADA" não anula.
fn divergencia(ac: &Acordao) -> Option<Resultado> {
    static DO_AUTO: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"(?i)^[^.]*?\bd?[oa]\s+(?:aut[ou]|ac[óo]rd|decis|julgam)").unwrap()
    });
    let decidido = resultado(&ac.decisao)?;
    let da_ementa = ditos(&TODOS, &ac.ementa).last();
    if da_ementa.is_some_and(|(_, r)| r == decidido) {
        return None;
    }
    let voto = ac
        .texto
        .iter()
        .rposition(|l| VOTO.is_match(l))
        .map_or(String::new(), |i| junto(&ac.texto[i + 1..]));
    resultado_do_relator(&voto)
        // "Rejeito a preliminar de nulidade" não anula: a nulidade precisa ser votada.
        .filter(|r| *r != Resultado::AutoNulo || ditos(&VOTO_PELA, &voto).any(|(_, v)| v == *r))
        .or(da_ementa
            .filter(|(ini, _)| DO_AUTO.is_match(&ac.ementa[*ini..]))
            .map(|(_, r)| r))
        .filter(|r| *r != decidido)
}

// ───────────────────────────── o documento ─────────────────────────────

/// Um acórdão por número (D-CCSE-3): entre dois arquivos, o de ID maior. Devolve também os avisos.
fn unicos(mut lidos: Vec<(&Arquivo, Acordao)>) -> (Vec<(&Arquivo, Acordao)>, Vec<String>) {
    lidos.sort_by(|(a, x), (b, y)| (&x.numero, b.id).cmp(&(&y.numero, a.id)));
    let mut avisos = Vec::new();
    let mut out: Vec<(&Arquivo, Acordao)> = Vec::new();
    for (a, ac) in lidos {
        if ac.numero != a.numero {
            avisos.push(format!(
                "{}: a lista diz {}, e o PDF, {}; vale o PDF",
                a.caminho, a.numero, ac.numero
            ));
        }
        match out.last() {
            Some((fica, u)) if u.numero == ac.numero => avisos.push(format!(
                "{} em dois arquivos: fica {}, o mais novo, e não {}{}",
                u.titulo(),
                fica.caminho,
                a.caminho,
                if fica.nome() == a.nome() {
                    ""
                } else {
                    ". OS AUTOS SÃO DIFERENTES: confira se não são dois acórdãos"
                }
            )),
            _ => out.push((a, ac)),
        }
    }
    (out, avisos)
}

/// O documento de um acórdão (D-CCSE-7, D-CCSE-8).
fn documento(a: &Arquivo, ac: &Acordao) -> Doc {
    let decidido = resultado(&ac.decisao);
    let decisao = frase_do_resultado(acordaram(&ac.decisao));
    let mut ementa = if ac.ementa.is_empty() {
        format!("Acórdão publicado sem ementa. Decisão: {decisao}")
    } else {
        ac.ementa.clone()
    };
    let mut resumo: Vec<String> = Vec::new();
    let mut corpo = vec![ac.orgao.clone()];
    corpo.extend(ac.cabecalho.iter().cloned());
    corpo.extend([
        ac.recurso.clone(),
        String::new(),
        ac.decisao.clone(),
        ac.data.clone(),
        String::new(),
    ]);
    if let (Some(voto), Some(decidido)) = (divergencia(ac), decidido) {
        let (voto, decidido) = (voto.por_extenso(), decidido.por_extenso());
        let aviso = format!(
            "ATENÇÃO: a ementa e o voto publicados neste acórdão propõem outro resultado: {voto}. Vale a decisão do \
             colegiado, na certidão: {decidido}."
        );
        ementa.push_str(&format!(
            " [Ementa de voto que propõe outro resultado. Decisão do colegiado: {decidido}.]"
        ));
        resumo.push(aviso.clone());
        corpo.extend([aviso, String::new()]);
    }
    resumo.push(primeira_linha(ac, decidido));
    resumo.push(format!("Decisão: {decisao}"));
    corpo.extend(ac.antes_da_ementa.iter().cloned());
    if !ac.ementa.is_empty() {
        resumo.push(format!("Ementa: {}", ac.ementa));
        corpo.extend([format!("EMENTA: {}", ac.ementa), String::new()]);
    }
    corpo.extend(ac.texto.iter().cloned());
    let (mut resumo, mut corpo) = (resumo.join("\n\n"), corpo.join("\n"));
    let mut h = mddoc::cabecalho_jurisprudencia(&ac.titulo(), &ementa, &a.url());
    Marcas::default().em_ordem(&mut [&mut h.ementa, &mut resumo, &mut corpo]);
    (h, Some(resumo), corpo)
}

/// "Resultado: cobrança cancelada (auto de infração improcedente). Recurso: reexame necessário. Órgão: 2ª Câmara de
/// Recursos Fiscais. Votação: por unanimidade. Certidão de 27/09/2022."
fn primeira_linha(ac: &Acordao, decidido: Option<Resultado>) -> String {
    let mut partes = Vec::new();
    if let Some(r) = decidido {
        partes.push(format!("Resultado: {}.", r.por_extenso()));
    }
    if !ac.recurso.is_empty() {
        partes.push(format!("Recurso: {}.", ac.recurso.to_lowercase()));
    }
    partes.push(format!("Órgão: {}.", orgao(&ac.orgao)));
    if let Some(v) = votacao(acordaram(&ac.decisao)) {
        partes.push(format!("Votação: {v}."));
    }
    if let Some(d) = data(&ac.data) {
        partes.push(format!("Certidão de {d}."));
    }
    partes.join(" ")
}

/// "SEGUNDA CAMARA DE RECURSOS FISCAIS" → "2ª Câmara de Recursos Fiscais".
fn orgao(publicado: &str) -> String {
    let p = publicado.to_uppercase();
    let nome = if p.starts_with("PRIMEIRA") {
        "1ª Câmara de Recursos Fiscais"
    } else if p.starts_with("SEGUNDA") {
        "2ª Câmara de Recursos Fiscais"
    } else if p.starts_with("TERCEIRA") {
        "3ª Câmara de Recursos Fiscais"
    } else if p.contains("PLENO") {
        "Conselho Pleno"
    } else if p.contains("SUPERIOR") {
        "Conselho Superior de Recursos Fiscais (o Pleno)"
    } else {
        publicado
    };
    nome.to_string()
}

/// "por unanimidade" ou "por maioria", o último dito antes do resultado ("conhecido o recurso, por maioria, … no mérito, por
/// unanimidade, … julgar"), e o voto de qualidade.
fn votacao(acordaram: &str) -> Option<String> {
    static VOTOS: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"(?i)\bpor\s+(unanimidade|maioria)\b").unwrap());
    let ate = resultado_em(acordaram).map_or(0, |(ini, _)| ini);
    let votos = VOTOS
        .captures_iter(&acordaram[..ate])
        .last()
        .or_else(|| VOTOS.captures(acordaram))?[1]
        .to_lowercase();
    let qualidade = if acordaram.to_lowercase().contains("voto de qualidade") {
        ", com voto de qualidade do presidente"
    } else {
        ""
    };
    Some(format!("por {votos}{qualidade}"))
}

/// Do começo ao fim da frase que diz o resultado; sem resultado, a 1ª frase.
fn frase_do_resultado(acordaram: &str) -> &str {
    let ini = resultado_em(acordaram).map_or(0, |(ini, _)| ini);
    FIM_DE_FRASE
        .find_at(acordaram, ini)
        .map_or(acordaram, |m| &acordaram[..=m.start()])
}

#[cfg(test)]
mod tests {
    use super::*;
    use auli_scraper_kit::pessoais::NOME_OMITIDO;

    /// Um reexame necessário com a cobrança cancelada, com os nomes e os números trocados.
    const PDF: &str = include_str!("../tests/fixtures/se-acordao.txt");

    fn arquivo(id: u32, numero: &str, nome: &str, criado: u32) -> Arquivo {
        Arquivo {
            id,
            caminho: format!("/Conselho de Contribuinte/Pleno/{nome}.pdf"),
            numero: numero.into(),
            criado: Some(criado),
        }
    }

    /// O documento do PDF da fixture com as trocas feitas: (ementa, resumo, corpo).
    fn doc(trocas: &[(&str, &str)]) -> (String, String, String) {
        let mut t = PDF.to_string();
        for (de, para) in trocas {
            assert!(t.contains(de), "a fixture não tem {de:?}");
            t = t.replace(de, para);
        }
        let (h, resumo, corpo) = documento(
            &arquivo(1, "202220001", "2021000001", 2022),
            &ler(&t).unwrap(),
        );
        (h.ementa, resumo.unwrap(), corpo)
    }

    #[test]
    fn o_cnpj_ganha_a_mesma_marca_na_ementa_no_resumo_e_no_corpo() {
        let (ementa, resumo, corpo) = doc(&[
            ("ICMS. FALTA", "ICMS. CNPJ 11.222.333/0001-81. FALTA"),
            (
                "AUTO DE INFRAÇÃO Nº 2021000001\n",
                "AUTO DE INFRAÇÃO Nº 2021000001, CNPJ 11.444.777/0001-61\n",
            ),
        ]);
        for campo in [&ementa, &resumo, &corpo] {
            assert!(campo.contains("ICMS. CNPJ [CNPJ 1]. FALTA"), "{campo}");
        }
        // A conta começa na ementa, e não no cabeçalho, que se lê antes.
        assert!(
            corpo.contains("AUTO DE INFRAÇÃO Nº 2021000001, CNPJ [CNPJ 2]\n"),
            "{corpo}"
        );
    }

    #[test]
    fn o_cpf_sai_tambem_da_linha_do_recurso() {
        let (_, resumo, corpo) = doc(&[(
            "REEXAME NECESSÁRIO\n\nCertificamos",
            "REEXAME NECESSÁRIO, CPF 529.982.247-25\n\nCertificamos",
        )]);
        assert!(corpo.contains("REEXAME NECESSÁRIO, CPF [CPF 1]"), "{corpo}");
        assert!(!resumo.contains("529.982"), "{resumo}");
    }

    #[test]
    fn o_endereco_nao_leva_o_comeco_do_cpf() {
        let (_, _, corpo) = doc(&[(
            "Fulano de Tal, CPF nº 111.222.333-\n44, foi",
            "Fulano de Tal, residente na Rua das Flores, nº 10, Aracaju, CEP 49000-000 529.982.247-25, foi",
        )]);
        assert!(
            corpo.contains("residente na [ENDEREÇO OMITIDO] [CPF 1], foi"),
            "{corpo}"
        );
    }

    #[test]
    fn o_documento_de_um_reexame_com_a_cobranca_cancelada() {
        let (h, _, _) = documento(
            &arquivo(1, "202220001", "2021000001", 2022),
            &ler(PDF).unwrap(),
        );
        assert_eq!(h.titulo, "Acórdão CONTRIB/SE nº 202220001");
        assert!(
            h.link
                .ends_with("/Conselho%20de%20Contribuinte/Pleno/2021000001.pdf")
        );
        let (ementa, resumo, corpo) = doc(&[]);
        assert_eq!(
            ementa,
            "ICMS. FALTA DE RECOLHIMENTO DO IMPOSTO. AUSÊNCIA DE PROVA DA INFRAÇÃO. REEXAME NECESSÁRIO CONHECIDO E \
             IMPROVIDO. IMPROCEDÊNCIA DA AÇÃO FISCAL."
        );
        assert_eq!(
            resumo,
            format!(
                "Resultado: cobrança cancelada (auto de infração improcedente). Recurso: reexame necessário. Órgão: 2ª \
                 Câmara de Recursos Fiscais. Votação: por unanimidade. Certidão de 27/09/2022.\n\nDecisão: acordaram \
                 os membros da SEGUNDA CAMARA DE RECURSOS FISCAIS, por Unanimidade em conhecer do Recurso Necessário \
                 para negar-lhe provimento e julgar IMPROCEDENTE o AI nº. 2021000001, confirmando o julgamento \
                 anterior.\n\nEmenta: {ementa}"
            )
        );
        assert!(corpo.starts_with(
            "SEGUNDA CAMARA DE RECURSOS FISCAIS\nACÓRDÃO Nº 202220001\nAUTO DE INFRAÇÃO Nº 2021000001\nRECORRENTE: \
             a Fazenda Pública Estadual\nRECORRIDA: o contribuinte\nREEXAME NECESSÁRIO\n\nCertificamos que, "
        ));
        assert!(
            corpo.contains(
                "Beltrana de Tal.\nAracaju, 27 de Setembro de 2022.\n\nEMENTA: ICMS. FALTA"
            )
        );
        assert!(corpo.contains("por [NOME OMITIDO], CPF nº [CPF 1], foi autuada"));
        // O parágrafo que atravessa a página não ganha linha vazia.
        assert!(corpo.contains("decidiu pela\nimprocedência do auto.\n\nÉ o relatório."));
        // Sem os conselheiros, o presidente, o 2º cabeçalho e as duas assinaturas.
        assert!(corpo.ends_with("\n\nSala das Sessões, 20 de setembro de 2022."));
        for fora in [
            "CONSELHEIROS",
            "Presidente",
            "PROCESSO Nº",
            "GOVERNO DE SERGIPE",
            "ATENÇÃO",
        ] {
            assert!(!corpo.contains(fora), "{fora} ficou no corpo");
        }
    }

    #[test]
    fn o_resultado_e_o_do_auto_e_nunca_o_do_recurso() {
        use Resultado::*;
        let r = |d: &str| resultado(&format!("Certificamos que acordaram os membros, em {d}"));
        for (decisao, esperado) in [
            (
                "para negar-lhe provimento e julgar IMPROCEDENTE, confirmando",
                Some(Cancelada),
            ),
            (
                "negar-lhe provimento e julgar PROCEDENTE TOTAL O AI nº. 1",
                Some(Mantida),
            ),
            (
                "e votar pela Procedência do Auto de Infração",
                Some(Mantida),
            ),
            (
                "Mantém a decisão da Segunda Câmara, pela Procedente Total do Auto",
                Some(Mantida),
            ),
            ("e julgar PROCEDENTE EM PARTE o auto", Some(EmParte)),
            ("e votar pela Procedência Parcial do Auto", Some(EmParte)),
            ("e julgar procedente parcialmente o auto", Some(EmParte)),
            ("e votar pela PROCEDÊNCIAEM PARTE DO AUTO", Some(EmParte)),
            ("e julgar parcialmente procedente o auto", Some(EmParte)),
            ("e decidir pela Improcedência do Auto", Some(Cancelada)),
            ("e julgar NULO O AUTO DE INFRACAO", Some(AutoNulo)),
            ("e votar pela Nulidade do Auto de Infração", Some(AutoNulo)),
            (
                "e votar pela Nulidade da Decisão Singular referente ao Auto",
                Some(DecisaoNula),
            ),
            (
                "e julgar NULO O JULGAMENTO SINGULAR do Auto",
                Some(DecisaoNula),
            ),
            ("não conhecer do Reexame, mantendo a decisão de piso", None),
            (
                "negar provimento, confirmando a decisão que julgou PROCEDENTE o auto",
                None,
            ),
            (
                "reformar a decisão que julgou PROCEDENTE o auto e julgar IMPROCEDENTE",
                Some(Cancelada),
            ),
            (
                "votar pela procedência do Pedido e julgar IMPROCEDENTE o auto",
                Some(Cancelada),
            ),
            (
                "não acolher a Nulidade suscitada e julgar PROCEDENTE o auto",
                Some(Mantida),
            ),
            ("e julgar PROCEDENTE, EM PARTE, o auto", Some(EmParte)),
            (
                "e julgar PROCEDENTE o Auto de Infração nº 2021.1/1, em parte",
                Some(EmParte),
            ),
            ("e julgar IMPROCEDENTE EM PARTE o auto", Some(EmParte)),
            (
                "e julgar IMPROCEDENTE confirmando o julgamento anterior",
                Some(Cancelada),
            ),
            (
                "e julgar NULO para arquivamento o A.I. nº 1",
                Some(AutoNulo),
            ),
            (
                "e votar pela nulidade absoluta da decisão singular",
                Some(DecisaoNula),
            ),
            ("e julgar NULA, de ofício, a decisão singular", None),
            ("e votar pela nulidade da intimação", None),
            ("e votar pela nulidade parcial do auto", None),
            (
                "pela improcedência das alegações e julgar PROCEDENTE o auto",
                Some(Mantida),
            ),
            ("e julgar procedente a preliminar de decadência", None),
            (
                "reformar a decisão que havia julgado PROCEDENTE o auto e julgar IMPROCEDENTE",
                Some(Cancelada),
            ),
            (
                "reformar a decisão que decidiu pela improcedência e votar pela procedência do auto",
                Some(Mantida),
            ),
            (
                "dar-lhe provimento, reformando a decisão singular pela improcedência do auto",
                None,
            ),
            (
                "dar-lhe provimento. Registra-se o voto divergente pela improcedência do auto",
                None,
            ),
            (
                "não conhecer do Recurso. Mantém a decisão da Câmara, pela Procedência do auto",
                Some(Mantida),
            ),
            ("homologar a desistência do recurso", None),
            ("e decidir Procedência do Auto de Infração", Some(Mantida)),
            ("julgando-se Improcedente o auto", Some(Cancelada)),
            ("e julgar TOTALMENTE PROCEDENTE o auto", Some(Mantida)),
            (
                "dando-lhe provimento e considerando NULO O AUTO",
                Some(AutoNulo),
            ),
            (
                "acompanhar o voto pelaPROCEDÊNCIA EM PARTE do AI",
                Some(EmParte),
            ),
            (
                "julgando Procedente o lançamento, com a dedução do que foi pago, o que enseja a PROCEDÊNCIA PARCIAL do auto",
                Some(EmParte),
            ),
            ("converter o julgamento em diligência", None),
            ("dar provimento em parte ao recurso de ofício", None),
        ] {
            assert_eq!(r(decisao), esperado, "{decisao}");
        }
        // A preliminar votada antes do "acordaram os membros".
        let com_preliminar = "Certificamos que acordaram os membros, por maioria, votar pela Nulidade do Auto. \
                              Vencida a preliminar, acordaram os membros em julgar PROCEDENTE o auto";
        assert_eq!(resultado(com_preliminar), Some(Mantida));
        let vencida = "Certificamos a votação: o Conselheiro votou pela Nulidade do Auto. Rejeitada, acordaram os demais \
                       membros em julgar IMPROCEDENTE o auto";
        assert_eq!(resultado(vencida), Some(Cancelada));
        // Sem o "acordaram": o voto de cada lado, e o do presidente, que desempata.
        let empate = "Certificamos que um Conselheiro votou por julgar improcedente o auto. Empatada a votação, o \
                      Presidente acompanhou o voto do relator pela PROCEDÊNCIA EM PARTE do auto.";
        assert_eq!(resultado(empate), Some(EmParte));
        let vencedor = "Certificamos que acordaram os membros, por maioria, não acolher a preliminar. No mérito, \
                        vencedor o voto do relator para julgar PROCEDENTE TOTAL o auto. Registra-se o voto divergente \
                        pela Improcedência do Auto.";
        assert_eq!(resultado(vencedor), Some(Mantida));
    }

    #[test]
    fn a_certidao_sem_o_resultado_do_auto_nao_e_traduzida() {
        let (_, resumo, _) = doc(&[(
            "julgar IMPROCEDENTE o AI nº. 2021000001, confirmando o julgamento anterior",
            "manter a decisão de piso",
        )]);
        assert!(resumo.starts_with("Recurso: reexame necessário. Órgão: "));
        assert!(resumo.contains("\n\nDecisão: acordaram os membros"));
    }

    #[test]
    fn o_voto_com_outro_resultado_ganha_o_aviso_na_ementa_no_resumo_e_no_corpo() {
        let (ementa, resumo, corpo) = doc(&[(
            "julgar IMPROCEDENTE o AI nº. 2021000001, confirmando",
            "julgar PROCEDENTE EM PARTE o AI nº. 2021000001, reformando",
        )]);
        let aviso = "ATENÇÃO: a ementa e o voto publicados neste acórdão propõem outro resultado: cobrança cancelada \
                     (auto de infração improcedente). Vale a decisão do colegiado, na certidão: cobrança mantida em \
                     parte (auto de infração procedente em parte).";
        assert!(ementa.ends_with(
            "DA AÇÃO FISCAL. [Ementa de voto que propõe outro resultado. Decisão do colegiado: cobrança mantida em parte \
             (auto de infração procedente em parte).]"
        ));
        assert!(resumo.starts_with(&format!("{aviso}\n\nResultado: cobrança mantida em parte")));
        assert!(corpo.contains(&format!("de 2022.\n\n{aviso}\n\nEMENTA: ICMS.")));
    }

    #[test]
    fn a_divergencia_compara_o_voto_e_nao_o_que_ele_conta_de_outros() {
        let d = |certidao: &str, ementa: &str, voto: &str| {
            let mut ac = ler(PDF).unwrap();
            ac.decisao = format!("acordaram os membros em julgar {certidao} o auto");
            ac.ementa = ementa.into();
            ac.texto = ["RELATÓRIO", "Julgado NULO.", "VOTO", voto]
                .map(String::from)
                .to_vec();
            divergencia(&ac)
        };
        // O voto conta o que outro decidiu, e diz o seu em "votar pela".
        let misto = "Divirjo quanto à nulidade e voto pela Procedência em Parte do Auto.";
        assert_eq!(d("PROCEDENTE EM PARTE", "ICMS.", misto), None);
        assert_eq!(d("IMPROCEDENTE", "ICMS.", misto), Some(Resultado::EmParte));
        let relator =
            "Voto pela nulidade do auto, discordando do relator que votou pela improcedência.";
        assert_eq!(
            d("IMPROCEDENTE", "ICMS.", relator),
            Some(Resultado::AutoNulo)
        );
        // Não dá para saber: sem resultado nenhum, ou com dois e sem o "voto pela".
        assert_eq!(
            d(
                "IMPROCEDENTE",
                "ICMS.",
                "Voto pelo não conhecimento do recurso."
            ),
            None
        );
        assert_eq!(
            d("IMPROCEDENTE", "ICMS.", "Era nulo; seria procedente."),
            None
        );
        // A nulidade rejeitada e a decisão reformada não são o resultado do voto.
        for voto in [
            "Rejeito a preliminar de nulidade do auto e nego provimento ao recurso.",
            "Dou provimento ao reexame, reformando a decisão que julgou IMPROCEDENTE o auto.",
            "Falta a prova da procedência da mercadoria.",
            "Nada há a julgar, pois a parte procedente já foi paga.",
        ] {
            assert_eq!(d("PROCEDENTE EM PARTE", "ICMS.", voto), None, "{voto}");
        }
        // A ementa que diz o mesmo que a certidão não é a de um voto vencido.
        assert_eq!(
            d(
                "IMPROCEDENTE",
                "ICMS. AUTO IMPROCEDENTE.",
                "Voto pela procedência do auto."
            ),
            None
        );
        // As formas de votar.
        for (voto, esperado) in [
            (
                "Conheço do recurso para, reformando a decisão singular votar pela IMPROCEDÊNCIA do auto.",
                Resultado::Cancelada,
            ),
            (
                "Dou provimento, julgando-se pela nulidade da autuação.",
                Resultado::AutoNulo,
            ),
            (
                "Dou provimento, para determinar a nulidade do auto.",
                Resultado::AutoNulo,
            ),
            (
                "Voto pela declaração da nulidade da decisão, e não do auto procedente.",
                Resultado::DecisaoNula,
            ),
        ] {
            assert_eq!(d("PROCEDENTE", "ICMS.", voto), Some(esperado), "{voto}");
        }
        // O voto que não diz o resultado: vale o do fim da ementa, se ele é do auto ou da decisão.
        let calado = "Voto pelo provimento.";
        for (ementa, esperado) in [
            (
                "AUTO JULGADO IMPROCEDENTE NA PRIMEIRA INSTÂNCIA. NULIDADE DA AUTUAÇÃO.",
                Some(Resultado::AutoNulo),
            ),
            (
                "RECURSO PROVIDO. NULO O ACÓRDÃO RECORRIDO.",
                Some(Resultado::DecisaoNula),
            ),
            ("NULIDADE NÃO CONFIGURADA. RECURSO PROVIDO.", None),
            ("JULGADO IMPROCEDENTE EM PRIMEIRA INSTÂNCIA.", None),
        ] {
            assert_eq!(d("PROCEDENTE", ementa, calado), esperado, "{ementa}");
        }
    }

    #[test]
    fn o_rotulo_no_lugar_da_ementa_nao_e_ementa() {
        let i = PDF.find("EMENTA:").unwrap();
        let f = PDF.find("RELATÓRIO").unwrap();
        for rotulo in [
            "EMENTA: DILIGENCIA:\n",
            "EMENTA: .\n",
            "EMENTA DO RELATOR\n",
        ] {
            let (ementa, resumo, _) = doc(&[(&PDF[i..f], rotulo)]);
            assert!(
                ementa.starts_with("Acórdão publicado sem ementa. "),
                "{ementa}"
            );
            assert!(!resumo.contains("Ementa:"));
        }
    }

    #[test]
    fn a_certidao_que_comeca_pela_votacao() {
        let (_, resumo, corpo) = doc(&[(
            "REEXAME NECESSÁRIO\n\nCertificamos que",
            "REEXAME NECESSÁRIO\n\nA Conselheira Beltrana de Tal vota pela Nulidade do Auto.\nAssim, certificamos que",
        )]);
        assert!(resumo.starts_with("Resultado: cobrança cancelada"));
        assert!(resumo.contains("Recurso: reexame necessário. "));
        assert!(corpo.contains("REEXAME NECESSÁRIO\n\nA Conselheira Beltrana de Tal vota pela"));
    }

    #[test]
    fn a_entidade_vira_letra_com_o_acento() {
        assert_eq!(
            sem_entidades(
                "FUNDAMENTAC&#807;A&#771;O, a&#768; &#147;c&#148; &#61656;Base &#769;s &#8213;a"
            ),
            "FUNDAMENTAÇÃO, à “c” • Base \u{301}s ―a"
        );
        let (inteira, _, _) = doc(&[]);
        assert_eq!(doc(&[("RELATÓRIO", "RELATO&#769;RIO")]).0, inteira);
    }

    #[test]
    fn o_contato_e_a_casa_da_pessoa_saem() {
        let texto = |t: &str| doc(&[("É o relatório.", t)]).2;
        let c = texto(
            "Escreveu a fulano@exemplo.com.br e a setor@sefaz.exemplo.gov.br, ligou para (79) 99999-0000, e pede as \
             intimações na Rua Fictícia de Tal n° 1, apt. 2, Bairro Exemplo, CEP 49000- 000. O sócio, residente e \
             domiciliado à Av. Exemplo, 3, comprou da loja da Rua das Empresas, nº 4.",
        );
        assert!(
            c.contains(
                "Escreveu a [E-MAIL OMITIDO] e a setor@sefaz.exemplo.gov.br, ligou para [TELEFONE OMITIDO], e pede as \
                 intimações na [ENDEREÇO OMITIDO]. O sócio, residente e domiciliado à [ENDEREÇO OMITIDO], comprou da \
                 loja da Rua das Empresas, nº 4."
            ),
            "{c}"
        );
        // No imposto sobre heranças e doações, todo imóvel é de uma pessoa.
        assert!(
            texto("O ITCMD do imóvel da Rua Fictícia, 5, em Aracaju, art. 6 da lei.")
                .contains("do imóvel da [ENDEREÇO OMITIDO], em Aracaju, art. 6 da lei.")
        );
    }

    #[test]
    fn os_nomes_dos_donos_dos_bens_saem_e_as_expressoes_ficam() {
        let texto = |t: &str| doc(&[("É o relatório.", t)]).2;
        for t in [
            "com o falecimento de Zenaide Exemplo Luz, em 2015",
            "a doação feita por Zenaide Exemplo Luz, em 2015",
            "uma doação para Zenaide Exemplo Luz, em 2015",
            "o valor recebido de Zenaide Exemplo Luz, em 2015",
            "a herança de sua madrinha, Zenaide Exemplo Luz, em 2015",
            "o transportador Zenaide Exemplo Luz, em 2015",
        ] {
            let sem = t.replace("Zenaide Exemplo Luz", NOME_OMITIDO);
            assert!(texto(t).contains(&sem), "{t}");
        }
        assert!(
            texto(
                "os herdeiros Zenaide Exemplo Luz, Zózimo Exemplo Luz e Zélia Exemplo Vaz receberam"
            )
            .contains("os herdeiros [NOME OMITIDO], [NOME OMITIDO] e [NOME OMITIDO] receberam")
        );
        assert!(texto("para: Zélia Exemplo Vaz/CPF nº 1").contains("para: [NOME OMITIDO]/CPF"));
        for t in [
            "a informação foi recebida pela Receita Federal, em 2015",
            "da partilha do ICMS DIFAL entre os estados",
            "o registro no Projeto Fictício, o transportador seguiu",
        ] {
            assert!(texto(t).contains(t), "{t}");
        }
    }

    #[test]
    fn a_ementa_sem_o_rotulo_sem_o_titulo_do_relatorio_ou_que_nao_existe() {
        let inteira = doc(&[]).0;
        assert_eq!(doc(&[("EMENTA: ICMS", "ICMS")]).0, inteira);
        assert_eq!(doc(&[("EMENTA: ICMS", "EMENTA\nEMENTA : ICMS")]).0, inteira);
        // Sem o título do relatório: até a 1ª linha que não está em maiúsculas.
        let (ementa, _, corpo) = doc(&[("RELATÓRIO\n\nA empresa", "A empresa")]);
        assert_eq!(ementa, inteira);
        assert!(corpo.contains("AÇÃO FISCAL.\n\nA empresa, representada"));
        assert_eq!(
            doc(&[("RELATÓRIO\n\nA empresa", "Relatório:\n\nA EMPRESA")]).0,
            inteira
        );
        // Outro título antes da ementa: fica no corpo, e não na ementa.
        let (ementa, _, corpo) = doc(&[("EMENTA: ICMS", "VOTO EM SEPARADO\nICMS")]);
        assert_eq!(ementa, inteira);
        assert!(corpo.contains("\n\nVOTO EM SEPARADO\nEMENTA: ICMS."));
        // Sem ementa: a decisão no lugar dela.
        let i = PDF.find("EMENTA:").unwrap();
        let f = PDF.find("RELATÓRIO").unwrap();
        let (ementa, resumo, corpo) = doc(&[(&PDF[i..f], "")]);
        assert!(
            ementa.starts_with(
                "Acórdão publicado sem ementa. Decisão: acordaram os membros da SEGUNDA"
            )
        );
        assert!(!resumo.contains("Ementa:") && !corpo.contains("EMENTA:"));
        assert!(corpo.contains("de 2022.\n\nRELATÓRIO\n"));
    }

    #[test]
    fn o_pedido_de_reconsideracao_que_o_sistema_imprime_cortado() {
        let (_, resumo, corpo) = doc(&[(
            "REEXAME NECESSÁRIO\n\nCertificamos",
            "PEDIDO DE\n\nCertificamos",
        )]);
        assert!(resumo.contains("Recurso: pedido de reconsideração. "));
        assert!(corpo.contains("o contribuinte\nPEDIDO DE RECONSIDERAÇÃO\n\nCertificamos"));
    }

    #[test]
    fn o_nome_de_pessoa_sai_do_documento_inteiro_e_o_de_quem_julga_fica() {
        let (ementa, resumo, corpo) = doc(&[
            (
                "COMERCIAL FICTÍCIA DE PRODUTOS\nALIMENTÍCIOS LTDA",
                "ZENILDA EXEMPLO DE\nPRADO",
            ),
            (
                "EMENTA: ICMS.",
                "Nº Processo: 2021000001 - ZENILDA EXEMPLO DE PRADO\nEMENTA: ICMS. ZENILDA EXEMPLO PRADO. FULANO DE TAL.",
            ),
            (
                "confirmando o julgamento anterior.",
                "confirmando o julgamento anterior, contra Zenilda Exemplo de Prado.",
            ),
            (
                "É o relatório.",
                "A autuada, Zenilda Exemplo Prado, irmã de outro autuado, comprou da Fictícia Comércio Ltda no \
                 inventário de sua tia Zoraide\nExemplo Rocha; no de Zélia Exemplo Vaz, mãe da autuada, são herdeiros: \
                 a) Zenaide Exemplo Luz; b) Zózimo Exemplo Luz. O veículo de placa ABC-1234 parou.",
            ),
        ]);
        assert!(ementa.starts_with("ICMS. [NOME OMITIDO]. [NOME OMITIDO]. FALTA"));
        assert!(resumo.contains("julgamento anterior, contra [NOME OMITIDO].\n\nEmenta: ICMS. ["));
        assert!(corpo.contains("RECORRIDA: o contribuinte\nREEXAME"));
        assert!(corpo.contains("\n\nNº Processo: 2021000001 - [NOME OMITIDO]\nEMENTA"));
        assert!(corpo.contains(
            "A autuada, [NOME OMITIDO], irmã de outro autuado, comprou da Fictícia Comércio Ltda no inventário de sua \
             tia [NOME OMITIDO]; no de [NOME OMITIDO], mãe da autuada, são herdeiros: a) [NOME OMITIDO]; b) [NOME \
             OMITIDO]. O veículo de placa [PLACA OMITIDA] parou."
        ));
        assert!(corpo.contains("a conselheira Beltrana de Tal"));
    }

    #[test]
    fn a_linha_da_parte_diz_o_papel_e_so_o_nome_que_pode_ser_de_pessoa_sai_do_texto() {
        let nomes = |linhas: &[&str]| {
            let ls: Vec<String> = linhas.iter().map(|l| l.to_string()).collect();
            sem_partes(&ls)
        };
        assert_eq!(
            nomes(&[
                "ACÓRDÃO Nº 202220001",
                "RECORRENTE: FAZENDA PEDRA FICTÍCIA",
                "AGROPECUÁRIA S/A",
                "RECORRIDA: FAZENDA PÚBLICA ESTADUAL",
            ]),
            (
                vec![
                    "ACÓRDÃO Nº 202220001".into(),
                    "RECORRENTE: o contribuinte".into(),
                    "RECORRIDA: a Fazenda Pública Estadual".into(),
                ],
                vec!["FAZENDA PÚBLICA ESTADUAL".into()]
            )
        );
        // A empresa com o "e" no nome fica inteira no texto; a firma individual sai sem o ramo.
        let corpo = |parte: &str, texto: &str| {
            doc(&[
                ("COMERCIAL FICTÍCIA DE PRODUTOS\nALIMENTÍCIOS LTDA", parte),
                ("É o relatório.", texto),
            ])
            .2
        };
        let empresa = "A Fictícia Peças e Serviços Ltda recorre.";
        assert!(corpo("FICTÍCIA PEÇAS E SERVIÇOS LTDA", empresa).contains(empresa));
        assert!(
            corpo(
                "ZENILDA EXEMPLO PRADO TRANSPORTES ME",
                "A Zenilda Exemplo Prado Transportes recorre."
            )
            .contains("A [NOME OMITIDO] Transportes recorre.")
        );
    }

    #[test]
    fn o_orgao_e_a_votacao_por_extenso() {
        assert_eq!(
            orgao("Primeira Câmara de Recursos Fiscais"),
            "1ª Câmara de Recursos Fiscais"
        );
        assert_eq!(
            orgao("TERCEIRA CAMARA DE RECURSOS FISCAIS"),
            "3ª Câmara de Recursos Fiscais"
        );
        assert_eq!(orgao("CONSELHO PLENO"), "Conselho Pleno");
        assert_eq!(
            orgao("CONSELHO SUPERIOR DE RECURSOS FISCAIS"),
            "Conselho Superior de Recursos Fiscais (o Pleno)"
        );
        let v = "acordaram os membros, por Maioria de Votos, após voto de qualidade exercido pelo Presidente";
        assert_eq!(
            votacao(v).unwrap(),
            "por maioria, com voto de qualidade do presidente"
        );
        assert_eq!(votacao("acordaram os membros em conhecer"), None);
    }

    #[test]
    fn a_votacao_e_a_decisao_sao_as_do_resultado_e_nao_as_da_preliminar() {
        let d = "acordaram os membros: o Recurso foi conhecido por maioria de votos. O Relator trouxe o seu voto por \
                 julgar NULO o auto. No mérito, por Unanimidade de Votos, julgam PROCEDENTE o auto. Presente o \
                 Procurador, por maioria.";
        assert_eq!(resultado(d), Some(Resultado::Mantida));
        assert_eq!(votacao(d).unwrap(), "por unanimidade");
        assert!(frase_do_resultado(d).ends_with("julgam PROCEDENTE o auto."));
        // Sem resultado, a 1ª frase e a 1ª votação.
        let d = "acordaram os membros, por maioria, em não conhecer do recurso. Por unanimidade, registram.";
        assert_eq!(votacao(d).unwrap(), "por maioria");
        assert!(frase_do_resultado(d).ends_with("não conhecer do recurso."));
    }

    #[test]
    fn o_pdf_sem_as_marcas_do_acordao_nao_se_le() {
        for (de, falta) in [
            ("ACÓRDÃO Nº 202220001", "ACÓRDÃO Nº"),
            ("Certificamos que", "Certificamos que"),
            ("Aracaju, 27", "data da certidão"),
            ("VOTO DO RELATOR", "VOTO DO RELATOR"),
        ] {
            let e = ler(&PDF.replace(de, "outra coisa"))
                .unwrap_err()
                .to_string();
            assert!(e.contains(falta), "{e}");
        }
        assert!(
            ler(" \n\u{c}")
                .unwrap_err()
                .to_string()
                .contains("sem texto")
        );
        // O número com outra série não é do CONTRIB/SE.
        assert!(ler(&PDF.replace("202220001", "202240001")).is_err());
    }

    #[test]
    fn um_acordao_por_numero_fica_o_de_id_maior() {
        let (velho, novo) = (
            arquivo(10, "202220001", "2021000001", 2022),
            arquivo(20, "202220005", "2021000001", 2022),
        );
        let outro_auto = arquivo(5, "202220001", "2021000009", 2022);
        let ac = || ler(PDF).unwrap();
        let (unicos, avisos) = unicos(vec![(&velho, ac()), (&novo, ac()), (&outro_auto, ac())]);
        assert_eq!(unicos.len(), 1);
        assert_eq!(unicos[0].0.id, 20);
        assert!(avisos[0].contains("a lista diz 202220005, e o PDF, 202220001; vale o PDF"));
        assert!(avisos[1].contains("em dois arquivos") && !avisos[1].contains("DIFERENTES"));
        assert!(avisos[2].contains("OS AUTOS SÃO DIFERENTES"));
    }

    #[test]
    fn a_lista_para_na_pagina_conhecida_ou_na_segunda_velha_seguida() {
        let pagina = |ids: &[u32], criado: u32| -> Vec<Arquivo> {
            ids.iter()
                .map(|id| arquivo(*id, "202220001", "x", criado))
                .collect()
        };
        // A 1ª coleta: uma página velha sozinha não basta.
        let mut p = Parada::nova(&[]);
        assert!(!p.chega(&pagina(&[90, 89], 2020)));
        assert!(!p.chega(&pagina(&[88, 87], 2019)));
        assert!(!p.chega(&pagina(&[86, 85], 2020)));
        assert!(!p.chega(&pagina(&[84, 83], 2019)));
        assert!(!p.chegou);
        assert!(p.chega(&pagina(&[82, 81], 2018)) && p.chegou);
        // A atualização: só a página com todos conhecidos, e a lista guardada completa a nova.
        let guardada = pagina(&[90, 89, 88, 87], 2020);
        let mut p = Parada::nova(&guardada);
        assert!(!p.chega(&pagina(&[91, 90], 2020)));
        assert!(p.chega(&pagina(&[89, 88], 2020)));
        let lista = juntar(pagina(&[91, 90, 89, 88], 2021), guardada);
        assert_eq!(
            lista.iter().map(|a| a.id).collect::<Vec<_>>(),
            [91, 90, 89, 88, 87]
        );
        assert_eq!(lista[1].criado, Some(2021));
    }

    #[test]
    fn a_lista_curta_ou_so_de_antigos_nao_passa() {
        let n = MIN_ARQUIVOS as u32;
        let mut lista: Vec<Arquivo> = (0..n)
            .map(|id| arquivo(id, "202010001", "x", 2020))
            .collect();
        assert!(conferir(&lista).is_ok());
        lista[0].numero = "201910001".into();
        assert!(conferir(&lista).is_err());
        assert_eq!(ano_do_numero("202530041"), Some(2025));
        assert_eq!(ano_do_numero("2020039789"), None);
    }
}
