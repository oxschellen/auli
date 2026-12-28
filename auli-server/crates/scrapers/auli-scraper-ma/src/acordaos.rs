//! acordaos — os acórdãos do TARF/MA, o Tribunal Administrativo de Recursos Fiscais do Maranhão, a segunda instância
//! administrativa do MA (o par do TARF do RS e do DF, do TAT de SC e do MS, do CCRF do PR, do TIT de SP, do CCMG de MG,
//! do TATE de PE, do CCMT de MT, do CERF do ES e do CONSEF da BA). Estudo e decisões D-TARFMA-1..11:
//! `docs/ESTUDO-MA-Consultas-Acordaos.md`.
//!
//! FONTE (D-TARFMA-2) — o caderno do Executivo do Diário Oficial do Estado ([`crate::diario`]): as edições que a busca
//! acha com a frase da decisão ([`FRASE`]), um pedido por ano, sempre da rede. É o acórdão como sai no Diário: o
//! cabeçalho, a ementa, o fundamento e a decisão, sem o relatório e o voto.
//!
//! RECORTE (D-TARFMA-1) — o ano do número, de 2020 em diante.
//!
//! IDENTIDADE (D-TARFMA-3, D-TARFMA-5) — (número, ano, dossiê anterior). O número de seis algarismos já separa o processo
//! em papel (`600001/2026`) do eletrônico (`000050/2026-TARF-PAF-e`); só os "Dossiê Anterior", numerados `001/2022`, têm
//! o número de outro acórdão. O ano impresso erra às vezes, e é conferido com o 1º algarismo e com a sessão ([`ano`]).
//!
//! REPUBLICAÇÃO (D-TARFMA-4) — vale a edição mais recente, também quando ela corrige o número (o dossiê `000/2025` saiu
//! de novo como `002/2025`). O `.md` que já existe não é regravado: a rodada avisa quais ficaram com a publicação antiga.
//!
//! DOCUMENTO (D-TARFMA-7, D-TARFMA-8, D-TARFMA-10) — título `Acórdão TARF/MA nº 50/2026`; `ementa` = a ementa; `##
//! resumo` = o resultado, o recurso, o órgão, a sessão, a votação e a edição, sem LLM; `## corpo` = o cabeçalho, a
//! ementa, o fundamento, a decisão e a data, sem as assinaturas; `link` = a edição do Diário, na página do acórdão. O
//! resultado é o que a decisão ou a ementa dizem do lançamento (D-TARFMA-6), nunca o "provido", que fala do recurso.
//!
//! PARTES (D-TARFMA-9) — os nomes não são gravados: o cabeçalho e o "Vistos" dizem "o contribuinte", e a inscrição
//! estadual sai. O nome de uma pessoa que o resto do texto repete vira "[NOME OMITIDO]" ([`auli_scraper_kit::pessoais`]);
//! o de empresa fica no texto. O CPF e o CNPJ viram `[CPF 1]` e `[CNPJ 1]` ([`Marcas`]). O relator e os conselheiros da votação ficam, como agentes públicos.
//!
//! GUARDAS — param a rodada sem gravar nada: a busca com menos de [`MIN_EDICOES`] edições ou sem as de um ano; as
//! edições que falham em sequência; mais de [`MAX_FORA`] acórdãos em 100 que não se leem; e um buraco de mais de
//! [`MAX_BURACO`] números que segue aberto há mais de [`DIAS_DO_BURACO`] dias. O acórdão que não se lê fica de fora, com
//! o motivo na saída, e a edição que não baixou volta na rodada seguinte.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use std::sync::LazyLock;

use anyhow::{Context, Result, anyhow, bail};
use auli_contract::mddoc::{self, DocHeader};
use auli_scraper_kit::pessoais::{
    Marcas, NOME_OMITIDO, pessoas, pessoas_do_texto, sem_dados_pessoais,
};
use regex::Regex;

use crate::diario::{
    self, ANO_MINIMO, Diario, Edicao, Linha, data_curta, data_da_edicao, junto, mostrar, trecho,
};

/// A frase que abre a decisão de todo acórdão: acha 203 edições em 25/12/2026.
const FRASE: &str = "ACORDAM os membros do Tribunal Administrativo de Recursos Fiscais";
const DOCS_DIR: &str = "../data/ma/docs/acordaos";
/// Guarda contra busca truncada: 203 edições em 25/12/2026.
const MIN_EDICOES: usize = 195;
/// Mais acórdãos sem as partes esperadas que isto, em 100: o formato mudou.
const MAX_FORA: usize = 2;
const MAX_BURACO: u32 = 5;
/// O Diário publica fora de ordem, e os buracos se fecham: o que mais demorou, o dos nº 46 a 53/2023, levou 209 dias.
const DIAS_DO_BURACO: i64 = 240;

type Doc = (DocHeader, Option<String>, String);

pub fn run(data_dir: &str, use_cache: bool) -> Result<()> {
    let diario = Diario::novo(data_dir, use_cache);
    let codigos = diario.buscar(FRASE)?;
    conferir(&codigos)?;
    println!(
        "📇 Diário Oficial do MA: {} edições com acórdãos do TARF.",
        codigos.len()
    );
    let (edicoes, falhas) = diario.ler(&codigos)?;

    let (mut lidas, mut fora, mut avisos) = (Vec::new(), Vec::new(), Vec::new());
    for e in &edicoes {
        let l = ler_edicao(e);
        lidas.extend(l.publicacoes);
        fora.extend(l.fora);
        avisos.extend(l.avisos);
    }
    if fora.len() * 100 > lidas.len() * MAX_FORA {
        mostrar("⤫ ", &fora);
        bail!(
            "{} publicações sem as partes de um acórdão, contra {} lidas: o formato mudou? Nada foi gravado",
            fora.len(),
            lidas.len()
        );
    }
    let publicacoes = lidas.len();
    lidas.retain(|p| p.chave.ano >= ANO_MINIMO);
    let antigas = publicacoes - lidas.len();
    let (unicos, repetidos) = unicos(lidas);
    avisos.extend(repetidos);
    let buracos = buracos(&unicos);
    for b in &buracos {
        avisos.push(format!("faltam na numeração: {b}"));
    }
    for a in &avisos {
        println!("⚠️  {a}");
    }
    mostrar("⤫ ", &fora);
    println!(
        "📚 {publicacoes} publicações lidas → {} acórdãos ({antigas} publicações de antes de {ANO_MINIMO}, {} que não se \
         leem).",
        unicos.len(),
        fora.len()
    );
    // A edição que não baixou explica o buraco.
    if falhas.is_empty()
        && let Some(b) = buracos.iter().find(|b| b.parado())
    {
        bail!(
            "faltam {b} há mais de {DIAS_DO_BURACO} dias: a busca do Diário deixou de achar uma edição? Nada foi gravado"
        );
    }

    let docs: Vec<Doc> = unicos.iter().map(documento).collect();
    let dir = Path::new(DOCS_DIR);
    std::fs::create_dir_all(dir).with_context(|| format!("criar {DOCS_DIR}"))?;
    let superados = superados(dir, &docs)?;
    let (criados, pulados) = mddoc::escrever_lote_se_ausente_com_resumo(dir, &docs)?;
    if !superados.is_empty() {
        println!(
            "⚠️  {} acórdão(s) republicados depois da coleta: apague o .md e rode de novo para trocar o texto: {}",
            superados.len(),
            superados.join(", ")
        );
    }
    println!(
        "✅ árvore {}: {criados} novo(s), {pulados} já existente(s) (pulados). Rode `scripts/build-packs.sh ma \
         acordaos` para indexar.",
        dir.display()
    );
    if !falhas.is_empty() {
        mostrar("❌", &falhas);
        bail!(
            "{} edição(ões) não baixaram; a próxima rodada tenta só elas",
            falhas.len()
        );
    }
    Ok(())
}

/// A busca inteira tem [`MIN_EDICOES`] edições e ao menos uma de cada ano, de [`ANO_MINIMO`] ao ano passado.
fn conferir(codigos: &BTreeSet<String>) -> Result<()> {
    if codigos.len() < MIN_EDICOES {
        bail!(
            "a busca do Diário achou {} edições (< {MIN_EDICOES}): veio truncada?",
            codigos.len()
        );
    }
    let anos: BTreeSet<i32> = codigos.iter().map(|c| data_da_edicao(c).0).collect();
    let ultimo = anos.last().copied().unwrap_or(ANO_MINIMO);
    if let Some(ano) = (ANO_MINIMO..ultimo).find(|a| !anos.contains(a)) {
        bail!("a busca do Diário não achou nenhuma edição de {ano}");
    }
    Ok(())
}

/// Os títulos dos `.md` da árvore cuja publicação não é mais a que vale (D-TARFMA-4).
fn superados(dir: &Path, docs: &[Doc]) -> Result<Vec<String>> {
    let mut out = Vec::new();
    for (h, _, _) in docs {
        let caminho = dir.join(format!("{}.md", mddoc::slug(&h.titulo)));
        if !caminho.exists() {
            continue;
        }
        let (gravado, _, _) = mddoc::parse_doc(&std::fs::read_to_string(&caminho)?)
            .with_context(|| format!("{} ilegível", caminho.display()))?;
        if gravado.link != h.link {
            out.push(h.titulo.clone());
        }
    }
    Ok(out)
}

// ───────────────────────────── a edição ─────────────────────────────

/// A identidade de um acórdão.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
struct Chave {
    ano: i32,
    dossie: bool,
    numero: u32,
}

impl Chave {
    fn titulo(&self) -> String {
        let dossie = if self.dossie {
            " (Dossiê anterior)"
        } else {
            ""
        };
        format!("Acórdão TARF/MA nº {}/{}{dossie}", self.numero, self.ano)
    }
}

/// Um acórdão numa edição, já sem os nomes das partes.
#[derive(Debug, Clone, PartialEq)]
struct Publicacao {
    edicao: String,
    pagina: usize,
    chave: Chave,
    /// "000084/2024", quando o ano impresso não é o da chave.
    impresso: Option<String>,
    /// "(Republicado por incorreção)" ou "(substituído por incorreção)", ao lado do título.
    republicado: bool,
    recurso: String,
    /// Os algarismos do processo, para comparar duas publicações.
    processo: String,
    cabecalho: Vec<String>,
    ementa: String,
    /// O "Vistos" e os "Considerando".
    fundamento: Vec<String>,
    decisao: String,
    /// "São Luís, 15 de outubro de 2026", como publicado.
    fecho: String,
    sessao: Option<(u32, u32, i32)>,
}

#[derive(Debug, Default)]
struct Leitura {
    publicacoes: Vec<Publicacao>,
    fora: Vec<(String, String)>,
    avisos: Vec<String>,
}

/// "ACÓRDÃO Nº 000050/2026-TARF-PAF-e", "ACORDÃO N° 200136/202-TARF", "ACÓRDÃO N o 900345/2019-TARF".
static TITULO: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^AC[ÓO]RD[ÃA]O\s*N?\s*[°ºo]?\s*(\d{3,7})\s*/\s*(\d{3,4})\s*-?\s*TARF\b(.*)$")
        .unwrap()
});
/// O começo da decisão, que sai errado em 3 das 2.699 publicações ("SACORDAM os", "CORDAM os", "ACORDAMos").
static ACORDAM: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^S?A?CORDAM\s*os\s+membros").unwrap());

/// Lê os acórdãos de uma edição.
fn ler_edicao(e: &Edicao) -> Leitura {
    let ls = diario::linhas(&e.texto);
    let titulos: Vec<usize> = (0..ls.len())
        .filter(|&i| TITULO.is_match(&ls[i].texto))
        .collect();
    let decisoes = ls.iter().filter(|l| ACORDAM.is_match(&l.texto)).count();
    let mut out = Leitura::default();
    if decisoes > titulos.len() || titulos.is_empty() {
        out.avisos.push(format!(
            "{}: {decisoes} decisões do TARF e {} títulos de acórdão",
            e.codigo,
            titulos.len()
        ));
    }
    for (k, &i) in titulos.iter().enumerate() {
        let antes = &ls[if k == 0 { 0 } else { titulos[k - 1] + 1 }..i];
        let depois = &ls[i..titulos.get(k + 1).copied().unwrap_or(ls.len())];
        match ler(&e.codigo, antes, depois) {
            Ok((p, aviso)) => {
                out.publicacoes.push(p);
                out.avisos.extend(aviso);
            }
            Err(motivo) => out
                .fora
                .push((format!("{} {}", e.codigo, ls[i].texto), motivo.to_string())),
        }
    }
    out
}

/// Lê um acórdão: `antes` são as linhas entre o título anterior e o dele; `depois`, do título em diante. O aviso é o do ano
/// corrigido.
fn ler(codigo: &str, antes: &[Linha], depois: &[Linha]) -> Result<(Publicacao, Option<String>)> {
    static EMENTA: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^-?\s*E?MENTA\b").unwrap());
    static NOTA: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"(?i)\b(?:republica|substitu[íi])").unwrap());
    let t = TITULO
        .captures(&depois[0].texto)
        .ok_or_else(|| anyhow!("sem título"))?;
    let textos: Vec<&str> = depois.iter().map(|l| l.texto.as_str()).collect();
    let acha = |re: &Regex, de: usize| (de..textos.len()).find(|&i| re.is_match(textos[i]));

    let i_acordam = acha(&ACORDAM, 1).ok_or_else(|| anyhow!("sem o \"ACORDAM\""))?;
    let i_vistos = (1..i_acordam)
        .find(|&i| textos[i].starts_with("Vistos"))
        .ok_or_else(|| anyhow!("sem o \"Vistos\""))?;
    // A ementa sem a palavra "EMENTA" (o 100078/2021) começa logo depois do título.
    let i_ementa = (1..i_vistos).find(|&i| EMENTA.is_match(textos[i]));
    let nota = junto(
        [&t[3]]
            .into_iter()
            .chain(textos[1..i_ementa.unwrap_or(1)].iter().copied()),
    );
    let ementa = junto(textos[i_ementa.unwrap_or(1)..i_vistos].iter().copied());
    let ementa = EMENTA
        .replace(&ementa, "")
        .trim_start_matches([':', '.', '-', '–', ' '])
        .to_string();
    if ementa.is_empty() {
        bail!("a ementa está vazia");
    }
    let resto = junto(textos[i_acordam..].iter().copied());
    let fecho = diario::fecho(&resto).ok_or_else(|| anyhow!("sem a data da sessão"))?;
    let decisao = resto[..fecho.inicio].trim_end();
    let decisao = format!(
        "ACORDAM {}",
        decisao[decisao.find("CORDAM").unwrap() + 6..].trim_start()
    );

    let cab = cabecalho(antes);
    let fundamento = fundamento(&textos[i_vistos..i_acordam])?;
    let mut nomes = pessoas(cab.partes.iter().map(String::as_str));
    // Quem um trecho apresenta sai também dos outros.
    nomes.extend(pessoas_do_texto(&format!(
        "{}\n{ementa}\n{}\n{decisao}",
        cab.linhas.join("\n"),
        fundamento.join("\n")
    )));
    let limpo = |s: &str| sem_dados_pessoais(s, &nomes);

    let edicao = data_da_edicao(codigo);
    let (numero, impresso) = (&t[1], &t[2]);
    let dossie = nota.to_lowercase().contains("dossi");
    let ano = if dossie {
        impresso.parse()?
    } else {
        ano(
            numero,
            impresso.parse()?,
            fecho.data.map(|(_, _, a)| a),
            edicao.0,
        )
    };
    let chave = Chave {
        ano,
        dossie,
        numero: numero.parse()?,
    };
    let errado = (impresso != ano.to_string()).then(|| format!("{numero}/{impresso}"));
    let aviso = errado
        .as_ref()
        .map(|n| format!("{codigo}: o Diário imprimiu {n}; fica {}", chave.titulo()));
    let recurso = Some(cab.recurso)
        .filter(|r| !r.is_empty())
        .or_else(|| recurso(&ementa))
        .unwrap_or_default();
    Ok((
        Publicacao {
            edicao: codigo.to_string(),
            pagina: depois[0].pagina,
            chave,
            impresso: errado,
            republicado: NOTA.is_match(&nota),
            recurso,
            processo: cab.processo,
            cabecalho: cab
                .linhas
                .into_iter()
                .chain([junto(textos[..i_ementa.unwrap_or(1)].iter().copied())])
                .collect(),
            ementa: limpo(&ementa),
            fundamento: fundamento.iter().map(|p| limpo(p)).collect(),
            decisao: sem_advogado(&limpo(&decisao)),
            fecho: fecho.texto,
            sessao: fecho.data,
        },
        aviso,
    ))
}

/// O ano de um acórdão (D-TARFMA-5). O 1º algarismo do número do processo em papel repete o fim do ano (`200136` é de
/// 2022): vale o último ano, até o da edição, que acaba nele. O número que começa em 0 (o processo eletrônico e o papel de
/// 2020) não diz o ano, e vale o da sessão; sem ela, o impresso.
fn ano(numero: &str, impresso: i32, sessao: Option<i32>, edicao: i32) -> i32 {
    match numero.chars().next().and_then(|c| c.to_digit(10)) {
        Some(d) if d > 0 => edicao - (edicao - d as i32).rem_euclid(10),
        _ => sessao.unwrap_or(impresso),
    }
}

// ───────────────────────────── as partes do acórdão ─────────────────────────────

#[derive(Debug, Default)]
struct Cabecalho {
    recurso: String,
    processo: String,
    /// As linhas como saem no corpo, com os papéis no lugar dos nomes.
    linhas: Vec<String>,
    /// O valor das linhas das partes, como publicado: só para achar os nomes no resto do texto.
    partes: Vec<String>,
}

/// O cabeçalho do acórdão, no fim das linhas que vêm antes do título: do tipo de recurso, ou do processo, em diante.
fn cabecalho(antes: &[Linha]) -> Cabecalho {
    static PROCESSO: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"^Processos?\s*(?:[nN]|:|\d)").unwrap());
    static CAMPO: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(
            r"(?x)^(?: Processos?\s*(?:[nN]|:|\d) | Au[tr]os?\ de\ [Ii]nfra | Notifica[çc]\p{L}+\ de\ Lan | Lan[çc]amento\ por
              | (?:Recorrente|Recorrid[ao]|Interessad[ao]s?|Proced[êe]ncia|Relatora?|Redatora?|Inscri[çc][ãa]o\ Estadual)
                (?:\s*[/:]|\s+\p{Lu}) )",
        )
        .unwrap()
    });
    static PARTE: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(
            r"(?i)^((?:Recorrente|Recorrid[ao]|Interessad[ao]s?)(?:\s*/\s*(?:Recorrente|Recorrid[ao]|Interessad[ao]s?))?)(?:\s*:\s*|\s+)(.*)$",
        )
        .unwrap()
    });
    // Os rótulos que o PDF colou no fim da linha de cima ("Fulana LtdaRecorrida: …", "Recurso Voluntário Processo nº …").
    static COLADO: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(
            r"([^/\s])\s*((?:Recorrente|Recorrid[ao]|Interessad[ao]|Proced[êe]ncia|Relatora?)\s*(?:/\s*\w+\s*)?:|Processo\s+[nN])",
        )
        .unwrap()
    });
    let mut ls: Vec<String> = Vec::new();
    for l in &antes[antes.len().saturating_sub(30)..] {
        ls.extend(
            COLADO
                .replace_all(&l.texto, "$1\n$2")
                .lines()
                .map(str::to_string),
        );
    }
    let mut c = Cabecalho::default();
    let Some(i) = ls.iter().rposition(|l| PROCESSO.is_match(l)) else {
        return c;
    };
    // O tipo do recurso está na linha de cima do processo, às vezes em duas ("Recurso de" / "Ofício").
    let tipo = (1..=2)
        .filter(|n| *n <= i)
        .map(|n| ls[i - n..i].join(" "))
        .find_map(|t| recurso(&t));
    if let Some(t) = tipo {
        c.linhas.push(t.clone());
        c.recurso = t;
    }
    let mut campos: Vec<String> = Vec::new();
    for l in &ls[i..] {
        match campos.last_mut() {
            Some(campo) if !CAMPO.is_match(l) => {
                // O número da decisão recorrida partido no fim da linha ("nº 462349001" / "090/2023").
                let numero = campo.ends_with(|c: char| c.is_ascii_digit())
                    && l.starts_with(|c: char| c.is_ascii_digit());
                if !numero && !campo.ends_with('/') {
                    campo.push(' ');
                }
                campo.push_str(l);
            }
            _ => campos.push(l.clone()),
        }
    }
    c.processo = campos[0].chars().filter(char::is_ascii_digit).collect();
    for campo in campos {
        if let Some(p) = PARTE.captures(&campo) {
            c.linhas.push(format!("{}: {}", &p[1], papel(&p[2])));
            c.partes.push(p[2].to_string());
        } else if !campo.starts_with("Inscri") {
            c.linhas.push(campo);
        }
    }
    c
}

/// "Recurso de Ofício e Voluntário", "RecursoVoluntário", "Revisão de Ofício": o tipo do recurso, com o nome por extenso.
fn recurso(texto: &str) -> Option<String> {
    static TIPO: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(
            r"(?i)Recursos?\s*(?:de\s*)?(?:Volunt[áa]rio|Of[íi]cio|Revista)(?:\s*(?:/|e)\s*(?:Recurso\s*)?(?:Revis[ãa]o\s*)?(?:de\s*)?(?:Volunt[áa]rio|Of[íi]cio))?|Revis[ãa]o\s+de\s+Of[íi]cio",
        )
        .unwrap()
    });
    let t = TIPO.find(texto)?.as_str().to_lowercase();
    let mut tipos = Vec::new();
    if t.contains("revista") {
        tipos.push("de Revista");
    }
    if t.contains("fício") || t.contains("ficio") {
        if t.contains("revis") && t.contains("ão") {
            return Some(if tipos.is_empty() {
                "Revisão de Ofício".to_string()
            } else {
                "Recurso de Revista e Revisão de Ofício".to_string()
            });
        }
        tipos.push("de Ofício");
    }
    if t.contains("volunt") {
        tipos.push("Voluntário");
    }
    Some(format!(
        "Recurso{} {}",
        if tipos.len() > 1 { "s" } else { "" },
        tipos.join(" e ")
    ))
}

/// Uma instância do TARF, com a decisão recorrida ("Primeira Instância do TARF / Decisão nº 512649000376/2026"), como o PDF
/// a escreve ("PrimeiraInstânciadoTARF/Decisãonº …", "Primeira do TARF / …").
static INSTANCIA: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"(?i)\b(Primeira|Segunda)\s*(?:I\s*nst[âa]ncia)?\s*(?:do\s*TARF)?\s*(?:/?\s*((?:Decis[ãa]o|Ac[óo]rd[ãa]o))\s*(?:n?\s*[º°.o]*)?\s*(\d[\d./ ]*\d(?:-TARF)?(?:-PAF-e)?))?",
    )
    .unwrap()
});

/// O que fica na linha de uma parte (D-TARFMA-9): a instância do TARF, como publicada, a Fazenda Pública ou "o
/// contribuinte".
fn papel(valor: &str) -> String {
    static FAZENDA: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"(?i)^(?:a\s+)?Fazenda\s+P[úu]blica\b").unwrap());
    if let Some(c) = INSTANCIA
        .captures(valor)
        .filter(|c| c.get(0).unwrap().start() == 0)
    {
        let instancia = format!("{} Instância do TARF", &c[1]);
        return match (c.get(2), c.get(3)) {
            // O número partido entre duas linhas, às vezes com o espaço no meio.
            (Some(peca), Some(n)) => {
                let n: String = n.as_str().split_whitespace().collect();
                format!("{instancia} / {} nº {n}", peca.as_str())
            }
            _ => instancia,
        };
    }
    if FAZENDA.is_match(valor) {
        return "a Fazenda Pública Estadual".to_string();
    }
    "o contribuinte".to_string()
}

/// O "Vistos" e os "Considerando", um parágrafo por item, com os papéis no lugar dos nomes das partes.
fn fundamento(linhas: &[&str]) -> Result<Vec<String>> {
    let mut paragrafos: Vec<Vec<&str>> = Vec::new();
    for l in linhas {
        match paragrafos.last_mut() {
            Some(p) if !l.starts_with("Considerando") && !l.starts_with("- ") => p.push(l),
            _ => paragrafos.push(vec![l]),
        }
    }
    let mut out: Vec<String> = paragrafos
        .into_iter()
        .map(|p| junto(p.iter().copied()))
        .collect();
    out[0] = vistos(&out[0])?;
    Ok(out)
}

/// "Vistos, relatados e discutidos os autos deste processo em que são partes a Primeira Instância Julgadora como recorrente
/// e o contribuinte como interessada; e,": o trecho das partes, do "em que" até o ";" ou o "considerando", sem os nomes.
fn vistos(texto: &str) -> Result<String> {
    static PARTES: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"(?i)^(Vistos.{0,60}?\bem\s+que\b)(.*?)(;|,?\s*(?:e,?\s*)?considerando\b|$)")
            .unwrap()
    });
    // O que fica entre os nomes.
    static FICA: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(
            r"(?i)\bs[ãa]o\s+partes?\b|\b(?:a\s+)?(?:Primeira|Segunda)\s*Inst[âa]ncia(?:\s+Julgadora|\s+do\s+TARF)*|\b(?:a\s+)?Fazenda\s+P[úu]blica(?:\s+(?:do\s+)?Estad\w+(?:\s+do\s+Maranh[ãa]o)?)?|\bcomo\s+(?:recorrente|recorrid[ao]|interessad[ao])s?(?:\s*(?:/|e)\s*(?:recorrente|recorrid[ao]|interessad[ao])s?)?",
        )
        .unwrap()
    });
    let c = PARTES
        .captures(texto)
        .ok_or_else(|| anyhow!("o \"Vistos\" não diz as partes: {}", trecho(texto)))?;
    let partes = &c[2];
    let mut out = c[1].to_string();
    let mut de = 0;
    let fim = partes.len();
    for (ini, ate) in FICA
        .find_iter(partes)
        .map(|m| (m.start(), m.end()))
        .chain([(fim, fim)])
    {
        out.push_str(&sem_nome(&partes[de..ini]));
        out.push_str(&partes[ini..ate]);
        de = ate;
    }
    out.push_str(&texto[c.get(3).unwrap().start()..]);
    Ok(out)
}

/// O trecho entre as palavras que ficam, com "o contribuinte" no lugar do nome; o que é só ligação (" e ", ", e a ") fica.
fn sem_nome(entre: &str) -> String {
    // As letras soltas em maiúscula são do nome ("A M Fictício Ltda").
    static NOME: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(
            r"^([\s,:–-]*(?:e[\s,]+)?)(?:[ao]\s+)?(\S.*?)((?:[\s,–-]+e?)?(?:\s+a)?[\s,–-]*)$",
        )
        .unwrap()
    });
    static LIGACAO: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"^(?:[\s,–-]|[eao]\b)*$").unwrap());
    if LIGACAO.is_match(entre) {
        return entre.to_string();
    }
    NOME.replace(entre, "${1}o contribuinte${3}").into_owned()
}

/// "Presente na sessão de julgamento o representante legal do contribuinte, Dr. Fulano de Tal.": o nome de quem fala pela
/// parte sai (D-TARFMA-9). O `kit::pessoais` só o acha logo depois do "representante legal" ou do "advogado".
fn sem_advogado(decisao: &str) -> String {
    static ADVOGADO: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(
            r"\b((?:contribuinte|empresa|recorrente|representante\s+legal|advogad[oa])(?:,\s*(?:[oa]\s+)?(?:(?:Dra?|Sra?)\b\.?\s*)?|\s+(?:Dra?|Sra?)\b\.?\s*))\p{Lu}[\p{L}']*(?:\s+(?:d[aeo]s?|e|\p{Lu}(?:\.|[\p{L}']*)))+",
        )
        .unwrap()
    });
    ADVOGADO
        .replace_all(decisao, format!("${{1}}{NOME_OMITIDO}"))
        .into_owned()
}

// ───────────────────────────── um documento por acórdão ─────────────────────────────

/// Um acórdão por identidade, na edição mais recente (D-TARFMA-4), e os avisos: as publicações do mesmo número com
/// processos diferentes, sem a nota de republicação, e a republicação que corrige o número, que tira a do número errado.
fn unicos(lidas: Vec<Publicacao>) -> (Vec<Publicacao>, Vec<String>) {
    let mut avisos = Vec::new();
    let mut out: BTreeMap<Chave, Publicacao> = BTreeMap::new();
    // `lidas` vem em ordem de edição.
    for p in lidas {
        let republicado = p.republicado;
        let (processo, edicao) = (p.processo.clone(), p.edicao.clone());
        // O mesmo acórdão, de uma edição anterior, com outro número.
        let errado = out.values().find(|a| {
            republicado
                && a.chave != p.chave
                && a.edicao < p.edicao
                && (&a.processo, a.sessao, &a.ementa, &a.decisao)
                    == (&p.processo, p.sessao, &p.ementa, &p.decisao)
        });
        if let Some(chave) = errado.map(|a| a.chave) {
            avisos.push(format!(
                "{} foi republicado em {edicao} como {}, e sai (se o .md já existe, apague-o)",
                chave.titulo(),
                p.chave.titulo()
            ));
            out.remove(&chave);
        }
        if let Some(antes) = out.insert(p.chave, p)
            && antes.processo != processo
            && !republicado
        {
            avisos.push(format!(
                "{} saiu em {} e em {edicao} com processos diferentes e sem a nota de republicação; vale o de {edicao}",
                antes.chave.titulo(),
                antes.edicao
            ));
        }
    }
    (out.into_values().collect(), avisos)
}

/// Números seguidos que faltam numa série de um ano, com o dia da edição que mostrou o buraco e o da mais recente.
#[derive(Debug, PartialEq)]
struct Buraco {
    de: u32,
    ate: u32,
    ano: i32,
    visto: i64,
    hoje: i64,
}

impl Buraco {
    fn parado(&self) -> bool {
        self.ate - self.de + 1 > MAX_BURACO && self.hoje - self.visto > DIAS_DO_BURACO
    }
}

impl std::fmt::Display for Buraco {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        if self.de == self.ate {
            write!(f, "{:06}/{}", self.de, self.ano)
        } else {
            write!(f, "{:06} a {:06}/{}", self.de, self.ate, self.ano)
        }
    }
}

/// Os buracos da numeração, por série (o 1º algarismo do número) e ano; os dossiês ficam de fora.
fn buracos(unicos: &[Publicacao]) -> Vec<Buraco> {
    let hoje = unicos
        .iter()
        .map(|p| diario::dia_da_edicao(&p.edicao))
        .max()
        .unwrap_or(0);
    let mut series: BTreeMap<(i32, u32), Vec<(u32, i64)>> = BTreeMap::new();
    for p in unicos.iter().filter(|p| !p.chave.dossie) {
        series
            .entry((p.chave.ano, p.chave.numero / 100_000))
            .or_default()
            .push((p.chave.numero, diario::dia_da_edicao(&p.edicao)));
    }
    let mut out = Vec::new();
    for ((ano, serie), numeros) in series {
        let mut anterior = serie * 100_000;
        for (i, (n, _)) in numeros.iter().enumerate() {
            if *n > anterior + 1 {
                out.push(Buraco {
                    de: anterior + 1,
                    ate: n - 1,
                    ano,
                    visto: numeros[i..].iter().map(|(_, d)| *d).min().unwrap(),
                    hoje,
                });
            }
            anterior = *n;
        }
    }
    out
}

/// O documento de um acórdão (D-TARFMA-8).
fn documento(p: &Publicacao) -> Doc {
    // Antes do resultado: os pontos do número cortariam a frase.
    let mut marcas = Marcas::default();
    let p = &Publicacao {
        ementa: marcas.tirar(&p.ementa),
        decisao: marcas.tirar(&p.decisao),
        ..p.clone()
    };
    let mut corpo = p.cabecalho.clone();
    corpo.push(format!("EMENTA: {}", p.ementa));
    let mut corpo = vec![corpo.join("\n")];
    corpo.extend(p.fundamento.iter().cloned());
    corpo.push(p.decisao.clone());
    corpo.push(format!("{}.", p.fecho));
    let (mut resumo, mut corpo) = (resumo(p), corpo.join("\n\n"));
    let mut h = mddoc::cabecalho_jurisprudencia(
        &p.chave.titulo(),
        &p.ementa,
        &diario::link(&p.edicao, p.pagina),
    );
    marcas.fechar(&mut [&mut h.ementa, &mut resumo, &mut corpo]);
    (h, Some(resumo), corpo)
}

/// "Resultado: cobrança mantida (lançamento procedente). Recurso Voluntário, julgado pela Terceira Câmara Julgadora em
/// 15/10/2026. Votação: por unanimidade. Publicação: Diário Oficial do Estado de 22/12/2026, página 14."
fn resumo(p: &Publicacao) -> String {
    let mut partes = vec![
        match resultado(&p.decisao).or_else(|| resultado(&p.ementa)) {
            Some(r) => format!("Resultado: {r}."),
            None => format!("Decisão: {}.", decisao(&p.decisao)),
        },
    ];
    let mut julgado = if p.recurso.is_empty() {
        "Processo".to_string()
    } else {
        p.recurso.clone()
    };
    julgado.push_str(if julgado.starts_with("Recursos") {
        ", julgados"
    } else if julgado.starts_with("Revis") {
        ", julgada"
    } else {
        ", julgado"
    });
    if let Some(o) = orgao(&p.decisao) {
        julgado.push_str(&format!(" {o}"));
    }
    if let Some(d) = p.sessao {
        julgado.push_str(&format!(" em {}", data_curta(d)));
    }
    partes.push(format!("{julgado}."));
    if let Some(v) = votacao(&p.decisao) {
        partes.push(format!("Votação: {v}."));
    }
    let (ano, mes, dia) = data_da_edicao(&p.edicao);
    partes.push(format!(
        "{}: Diário Oficial do Estado de {}, página {}.",
        if p.republicado {
            "Republicação, por incorreção na primeira"
        } else {
            "Publicação"
        },
        data_curta((dia, mes, ano)),
        p.pagina
    ));
    if let Some(n) = &p.impresso {
        partes.push(format!("O Diário imprimiu o número como {n}."));
    }
    partes.join(" ")
}

/// O que o texto diz do lançamento (D-TARFMA-6): a última menção à procedência, à improcedência ou à nulidade dele
/// ("declarou a improcedência do lançamento", "Lançamento improcedente."). Não vale a da decisão que o acórdão reforma ou
/// anula ("para modificar parcialmente a decisão … que declarou a procedência do lançamento"), a que ele troca por outra
/// ("para substituir a nulidade do lançamento por improcedência"), nem a que ele recusa ou só discute ("rejeitar a
/// preliminar de nulidade do lançamento", "Nulidade do lançamento não configurada").
fn resultado(texto: &str) -> Option<&'static str> {
    const JUIZO: &str = r"proced[êe]ncia\s+(?:parcial|em\s+parte)|parcial(?:mente)?\s+proced\p{L}+|procedente\s+em\s+parte|improced\p{L}+|proced[êe]n\p{L}+|nulidade|nul[oa]\b";
    const PECA: &str = r"(?:lan[çc]amento|autos?\s+de\s+infra|notifica[çc]|exig[êe]ncia\s+fiscal|procedimento\s+fiscal|a[çc][ãa]o\s+fiscal)";
    static DITO: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(
            &format!(r"(?i)\b(?:({JUIZO})\s+(?:(?:d[aeo]s?|o|a|os|as)\s+)?{PECA}|(?:lan[çc]amento|auto\s+de\s+infra[çc][ãa]o)\s+({JUIZO}))"),
        )
        .unwrap()
    });
    static DA_OUTRA: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(
            r"(?i)(?:\b(?:reform|modific|alter|anul|cass|revog)\w*[^.;]{0,40}?|\bnul(?:a|idade)\s+(?:d?a\s+)?)decis[ãa]o[^.;]{0,80}?\bque(?:\s*,[^.;,]{0,60},)?\s+(?:\w+\s+){1,3}$|\bsubstituir\s+a\s+(?:declara[çc][ãa]o\s+de\s+)?$",
        )
        .unwrap()
    });
    static RECUSADA_ANTES: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(
            r"(?i)\b(?:(?:rejeit|afast|indefer|inexist)\w*[^.;,]{0,40}|(?:preliminar(?:es)?|argu[ií]\w*|alega\w*|deix\w*|pedido|aus[êe]ncia|n[ãa]o|sem|parcialmente)\s+(?:\w+\s+){0,3})$",
        )
        .unwrap()
    });
    // O começo é o resto da palavra em que a menção parou ("auto de infra" / "ção não configurada").
    static RECUSADA_DEPOIS: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(
            r"(?i)^\p{L}*,?\s+(?:rejeitad|afastad|indeferid|inexistente|em\s+parte|parcial|n[ãa]o\s+(?:configurad|caracterizad|reconhecid|acolhid|comprovad|verificad|demonstrad))",
        )
        .unwrap()
    });
    let c = DITO
        .captures_iter(texto)
        .filter(|c| {
            let m = c.get(0).unwrap();
            let (antes, depois) = (&texto[..m.start()], &texto[m.end()..]);
            !DA_OUTRA.is_match(antes)
                && !RECUSADA_ANTES.is_match(antes)
                && !RECUSADA_DEPOIS.is_match(depois)
        })
        .last()?;
    let dito = c.get(1).or(c.get(2))?.as_str().to_lowercase();
    Some(if dito.contains("parc") || dito.contains("parte") {
        "cobrança mantida em parte (lançamento procedente em parte)"
    } else if dito.starts_with("improced") {
        "cobrança cancelada (lançamento improcedente)"
    } else if dito.starts_with("proced") {
        "cobrança mantida (lançamento procedente)"
    } else {
        "lançamento anulado"
    })
}

/// As palavras da decisão, sem o começo de praxe ("ACORDAM os membros … e extrato da ata da sessão de julgamento,").
fn decisao(decisao: &str) -> String {
    static PRAXE: LazyLock<[Regex; 3]> = LazyLock::new(|| {
        [
            r"(?i)^ACORDAM.*?sess[ãa]o\s+de\s+julgamento\s*,\s*(?:reduzid[ao]\s+a\s+termo\b(?:\s+e\s+extrato[^,]*)?\s*,\s*)?",
            r"(?i)^ACORDAM.*?Geral\s+do\s+Estado\s*,\s*(?:reduzid[ao]\s+a\s+termo\s*,\s*)?",
            r"(?i)^ACORDAM.*?de\s+votos\s*,\s*",
        ]
        .map(|r| Regex::new(r).unwrap())
    });
    let ini = PRAXE
        .iter()
        .find_map(|r| r.find(decisao))
        .map_or(0, |m| m.end());
    decisao[ini..].trim_end_matches(['.', ' ']).to_string()
}

/// "pela Terceira Câmara Julgadora", "pelo Tribunal Pleno".
fn orgao(decisao: &str) -> Option<String> {
    static CAMARA: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"(?i)\b(Primeira|Segunda|Terceira)\s+C[âa]mara|Tribunal\s+Pleno").unwrap()
    });
    let c = CAMARA.captures(decisao)?;
    Some(match c.get(1) {
        Some(n) => format!("pela {} Câmara Julgadora", n.as_str()),
        None => "pelo Tribunal Pleno".to_string(),
    })
}

/// "por unanimidade" ou "por maioria", com o voto de desempate ou de qualidade quando houve.
fn votacao(decisao: &str) -> Option<String> {
    let d = decisao.to_lowercase();
    let votos: Vec<&str> = [
        ("unanimidade", "por unanimidade"),
        ("maioria", "por maioria"),
        ("voto de desempate", "com voto de desempate"),
        ("voto de qualidade", "com voto de qualidade"),
    ]
    .into_iter()
    .filter_map(|(dito, sai)| d.contains(dito).then_some(sai))
    .collect();
    (!votos.is_empty()).then(|| votos.join(", "))
}

#[cfg(test)]
mod tests {
    use super::*;

    // Recortes do Diário (o texto em faixas), com os nomes, as empresas e os números trocados por fictícios: um acórdão que
    // passa de uma página para a outra, um republicado com o ano errado e um dossiê anterior.
    const EDICAO: &str = include_str!("../tests/fixtures/ma-diario-tarf.txt");

    fn edicao(codigo: &str, texto: &str) -> Edicao {
        Edicao {
            codigo: codigo.to_string(),
            texto: texto.to_string(),
        }
    }

    fn lidas() -> Vec<Publicacao> {
        let l = ler_edicao(&edicao("EX20261222", EDICAO));
        assert_eq!(l.fora, []);
        l.publicacoes
    }

    #[test]
    fn o_documento_de_um_acordao() {
        let (h, resumo, corpo) = documento(&lidas()[0]);
        assert_eq!(h.titulo, "Acórdão TARF/MA nº 901/2026");
        assert_eq!(
            h.ementa,
            "ICMS. Auto de Infração. Falta de pagamento do imposto. Infringência aos arts. 321-M, 24-A da Lei nº \
             7.799/2002. Recurso Voluntário conhecido e não provido."
        );
        assert_eq!(
            h.link,
            "https://www.diariooficial.ma.gov.br/download.php?arqv=1&arq=EX20261222#page=1"
        );
        assert_eq!(
            resumo.unwrap(),
            "Resultado: cobrança mantida (lançamento procedente). Recurso Voluntário, julgado pela Segunda Câmara Julgadora \
             em 15/10/2026. Votação: por unanimidade. Publicação: Diário Oficial do Estado de 22/12/2026, página 1."
        );
        assert_eq!(
            corpo,
            "Recurso Voluntário\n\
             Processo nº 999900000901\n\
             Auto de Infração: 999900000801\n\
             Recorrente: o contribuinte\n\
             Recorrida: Primeira Instância do TARF / Decisão nº 999900000701/2025\n\
             Procedência: Paço Fictício/MA\n\
             Relator: Conselheiro Beltrano Exemplar\n\
             ACÓRDÃO N° 000901/2026-TARF-PAF-e\n\
             EMENTA: ICMS. Auto de Infração. Falta de pagamento do imposto. Infringência aos arts. 321-M, 24-A da Lei nº \
             7.799/2002. Recurso Voluntário conhecido e não provido.\n\n\
             Vistos, relatados e discutidos os autos deste processo em que são partes o contribuinte como recorrente e a \
             Primeira Instância Julgadora como recorrida; e,\n\n\
             Considerando que a autoridade julgadora de Primeira Instância acertadamente decidiu.\n\n\
             ACORDAM os membros do Tribunal Administrativo de Recursos Fiscais, em Segunda Câmara Julgadora, por \
             unanimidade de votos, de acordo com a manifestação do representante da Procuradoria Geral do Estado, reduzida a \
             termo e extrato da ata da sessão de julgamento, conhecer do recurso, negar-lhe provimento, para manter a decisão \
             de Primeira Instância que declarou a procedência do lançamento.\n\n\
             São Luís, 15 de outubro de 2026."
        );
    }

    #[test]
    fn o_republicado_com_dois_recursos_e_o_nome_da_pessoa_no_texto() {
        let p = &lidas()[1];
        let (h, resumo, corpo) = documento(p);
        // O papel começa em 6: é de 2026, e não do ano impresso.
        assert_eq!(h.titulo, "Acórdão TARF/MA nº 600902/2026");
        assert!(h.link.ends_with("#page=3"));
        assert_eq!(
            resumo.unwrap(),
            "Resultado: lançamento anulado. Recursos de Ofício e Voluntário, julgados pelo Tribunal Pleno em 03/03/2026. \
             Votação: por maioria, com voto de desempate. Republicação, por incorreção na primeira: Diário Oficial do Estado \
             de 22/12/2026, página 3. O Diário imprimiu o número como 600902/2025."
        );
        assert!(corpo.starts_with(
            "Recursos de Ofício e Voluntário\n\
             Processo Nº 99902/2018\n\
             Notificação de Lançamento nº 999900000802-1\n\
             Recorrente/Recorrida: Primeira Instância do TARF / Decisão nº 000702/2019\n\
             Recorrente/Interessada: o contribuinte\n\
             Procedência: São Luís/MA\n"
        ));
        assert!(corpo.contains("\nACORDÃO Nº 600902/2025-TARF (Republicado por incorreção)\n"));
        assert!(corpo.contains(
            "em que são partes a Primeira Instância Julgadora, como recorrente, e o contribuinte, como interessada; e, \
             considerando que:\n\n- a Primeira Instância acertadamente reduziu o valor; e,\n\n- [NOME OMITIDO] comprovou o \
             pagamento.\n\n"
        ));
        assert!(corpo.contains(
            "o representante legal do contribuinte, Dr. [NOME OMITIDO].\n\nSão Luís, 3 de março"
        ));
        for nome in ["Fulano", "F T S", "Advogado de Tal", "Sicrana", "99999902"] {
            assert!(!corpo.contains(nome), "{nome}");
        }
    }

    #[test]
    fn o_dossie_anterior_tem_titulo_proprio_e_a_decisao_reformada_nao_e_o_resultado() {
        let p = &lidas()[2];
        let (h, resumo, corpo) = documento(p);
        assert_eq!(h.titulo, "Acórdão TARF/MA nº 1/2025 (Dossiê anterior)");
        assert_eq!(
            h.ementa,
            "MULTA. Lançamento improcedente. Recurso Voluntário conhecido e provido."
        );
        // A decisão só diz a procedência que reformou; a ementa diz o resultado.
        assert!(
            resumo
                .unwrap()
                .starts_with("Resultado: cobrança cancelada (lançamento improcedente).")
        );
        // O rótulo sem os dois-pontos e a instância com as palavras coladas.
        assert!(corpo.contains(
            "\nRecorrente: o contribuinte\nRecorrida: Primeira Instância do TARF / Decisão nº 000703/2022\n"
        ));
        assert!(corpo.contains("são partes o contribuinte e a Primeira Instância Julgadora; e,"));
        assert!(corpo.ends_with("São Luís (MA), 1º de outubro de 2025."));
    }

    #[test]
    fn a_publicacao_que_nao_se_le_fica_de_fora_com_o_motivo() {
        let sem_data = EDICAO.replace("São Luís, 15 de outubro de 2026.", "");
        let l = ler_edicao(&edicao("EX20261222", &sem_data));
        assert_eq!(l.publicacoes.len(), 2);
        assert_eq!(l.fora[0].1, "sem a data da sessão");
        // A decisão sem o título ficaria perdida sem aviso.
        let sem_titulo = EDICAO.replace("ACÓRDÃO N° 000901/2026-TARF-PAF-e", "");
        let l = ler_edicao(&edicao("EX20261222", &sem_titulo));
        assert_eq!(l.publicacoes.len(), 2);
        assert_eq!(
            l.avisos[0],
            "EX20261222: 3 decisões do TARF e 2 títulos de acórdão"
        );
        assert_eq!(ler_edicao(&edicao("EX20261222", "SUMÁRIO")).avisos.len(), 1);
    }

    #[test]
    fn o_ano_vem_do_numero_ou_da_sessao() {
        for (numero, impresso, sessao, edicao, esperado) in [
            ("200136", 202, Some(2022), 2022, 2022),
            // A sessão com o ano errado.
            ("200055", 2022, Some(2021), 2022, 2022),
            ("300163", 2023, None, 2024, 2023),
            ("900345", 2019, Some(2019), 2020, 2019),
            ("000084", 2024, Some(2025), 2025, 2025),
            ("000050", 2026, None, 2026, 2026),
        ] {
            assert_eq!(
                ano(numero, impresso, sessao, edicao),
                esperado,
                "{numero}/{impresso}"
            );
        }
    }

    #[test]
    fn o_resultado_e_o_que_se_diz_do_lancamento() {
        const MANTIDA: Option<&str> = Some("cobrança mantida (lançamento procedente)");
        const CANCELADA: Option<&str> = Some("cobrança cancelada (lançamento improcedente)");
        const PARTE: Option<&str> =
            Some("cobrança mantida em parte (lançamento procedente em parte)");
        const ANULADO: Option<&str> = Some("lançamento anulado");
        for (texto, esperado) in [
            (
                "para manter a decisão de Primeira Instância que declarou a procedência do lançamento.",
                MANTIDA,
            ),
            (
                "para manter a decisão de Primeira Instância que declarou a procedência das Notificações de Lançamento",
                MANTIDA,
            ),
            (
                "manter a decisão, que decidiu pela procedência parcial do lançamento.",
                PARTE,
            ),
            ("restando procedente em parte o Auto de Infração.", PARTE),
            (
                "reformar a decisão de Primeira Instância e declarar a improcedência do lançamento.",
                CANCELADA,
            ),
            (
                "reformar a decisão de Primeira Instância e tornar nulo o lançamento.",
                ANULADO,
            ),
            // O que se reforma ou se troca não é o resultado.
            (
                "para modificar parcialmente a decisão de Primeira Instância que declarou a procedência do lançamento.",
                None,
            ),
            (
                "para substituir a nulidade do lançamento por improcedência, determinando a exigência",
                None,
            ),
            (
                "apenas para substituir a improcedência determinada em primeira instância por nulidade do lançamento.",
                ANULADO,
            ),
            (
                "declarar a nulidade da decisão de Primeira Instância que julgou procedente o lançamento.",
                None,
            ),
            (
                "para anular a decisão de Primeira Instância que declarou a procedência do lançamento.",
                None,
            ),
            (
                "para reformar a Decisão de Primeira Instância nº 999900000701/2025, de 10 de maio de 2025, que, em \
                 revisão, declarou a improcedência do lançamento.",
                None,
            ),
            (
                "para reformar a decisão de Primeira Instância que julgou improcedente o lançamento e declarar a \
                 procedência do lançamento.",
                MANTIDA,
            ),
            // O que se recusa, ou que só se discute, também não.
            (
                "rejeitar a preliminar de nulidade do lançamento, negar-lhe provimento, para manter a decisão.",
                None,
            ),
            (
                "rejeitar a preliminar de nulidade do lançamento, para manter a decisão de Primeira Instância que \
                 declarou a procedência do lançamento.",
                MANTIDA,
            ),
            (
                "afastar a improcedência do lançamento e restabelecer a exigência.",
                None,
            ),
            ("não reconhecer a nulidade do lançamento.", None),
            ("não procedente o lançamento.", None),
            ("declarar parcialmente nulo o lançamento.", None),
            ("Lançamento improcedente em parte.", None),
            ("Nulidade do auto de infração não configurada.", None),
            ("Alegação de nulidade do lançamento.", None),
            // Nem o "provido", nem a nulidade de outra coisa.
            (
                "conhecer do recurso, negar-lhe provimento, para manter a decisão de Primeira Instância.",
                None,
            ),
            (
                "declarar a nulidade da decisão de Primeira Instância.",
                None,
            ),
            (
                "Lançamento procedente em parte. Recurso de Ofício conhecido e não provido.",
                PARTE,
            ),
            (
                "Recurso de Ofício conhecido e não provido. Improcedência do lançamento.",
                CANCELADA,
            ),
        ] {
            assert_eq!(resultado(texto), esperado, "{texto}");
        }
    }

    #[test]
    fn a_decisao_sai_sem_o_comeco_de_praxe() {
        const INICIO: &str = "ACORDAM os membros do Tribunal Administrativo de Recursos Fiscais, em Primeira Câmara \
                              Julgadora, por unanimidade de votos, de acordo com o parecer do representante da \
                              Procuradoria Geral do Estado,";
        for meio in [
            "",
            " reduzida a termo e extrato da ata da sessão de julgamento,",
            " e extrato da ata da sessão de julgamento, reduzida a termo e extrato da ata da sessão de julgamento,",
        ] {
            assert_eq!(
                decisao(&format!("{INICIO}{meio} conhecer do recurso.")),
                "conhecer do recurso",
                "{meio}"
            );
        }
    }

    #[test]
    fn o_tipo_do_recurso() {
        for (linha, esperado) in [
            ("RecursoVoluntário", Some("Recurso Voluntário")),
            ("R Recurso Voluntario", Some("Recurso Voluntário")),
            ("Recurso de Oficio", Some("Recurso de Ofício")),
            (
                "Recurso de Ofício e Voluntário",
                Some("Recursos de Ofício e Voluntário"),
            ),
            ("Recurso de Revista", Some("Recurso de Revista")),
            (
                "Recurso de Revista/Revisão de Ofício",
                Some("Recurso de Revista e Revisão de Ofício"),
            ),
            ("Revisão de Ofício", Some("Revisão de Ofício")),
            ("Segunda Câmara Julgadora", None),
        ] {
            assert_eq!(recurso(linha).as_deref(), esperado, "{linha}");
        }
    }

    #[test]
    fn na_linha_da_parte_fica_o_papel() {
        for (valor, esperado) in [
            ("Primeira Instância do TARF", "Primeira Instância do TARF"),
            (
                "Primeira do TARF / Decisão nº 000703/2021",
                "Primeira Instância do TARF / Decisão nº 000703/2021",
            ),
            (
                "Segunda Instância do TARF / Acórdão nº 900703/2019-TARF",
                "Segunda Instância do TARF / Acórdão nº 900703/2019-TARF",
            ),
            ("Fazenda Pública Estadual", "a Fazenda Pública Estadual"),
            // Nome de empresa.
            ("Fazenda Fictícia Ltda.", "o contribuinte"),
            ("Fulano de Tal", "o contribuinte"),
        ] {
            assert_eq!(papel(valor), esperado, "{valor}");
        }
    }

    #[test]
    fn no_vistos_o_nome_inteiro_vira_o_papel() {
        for (partes, esperado) in [
            // As iniciais e o "E" em maiúscula são do nome.
            (
                "E M Fictícia Ltda e a Primeira Instância Julgadora",
                "o contribuinte e a Primeira Instância Julgadora",
            ),
            (
                "a Fazenda Pública Estadual, como recorrente, e a A B Comércio Fictício e Cia, como recorrida",
                "a Fazenda Pública Estadual, como recorrente, e o contribuinte, como recorrida",
            ),
            // O rótulo do cabeçalho no meio da frase.
            (
                "a Primeira Instância Julgadora como recorrente e Interessada: Fictícia Ltda. EPP (Exemplo Ltda.) como interessada",
                "a Primeira Instância Julgadora como recorrente e Interessada: o contribuinte como interessada",
            ),
        ] {
            let vistos_de =
                |p: &str| vistos(&format!("Vistos os autos em que são partes {p}; e,")).unwrap();
            assert_eq!(
                vistos_de(partes),
                format!("Vistos os autos em que são partes {esperado}; e,")
            );
        }
    }

    #[test]
    fn o_titulo_com_o_ordinal_solto_e_a_pessoa_que_o_texto_apresenta() {
        // O PDF separa o "o" de "Nº" em algumas edições.
        let texto = EDICAO
            .replace(
                "ACÓRDÃO N° 000901/2026-TARF-PAF-e",
                "ACÓRDÃO N o 000901/2026-TARF-PAF-e",
            )
            .replace(
                "Falta de pagamento do",
                "Doação de Zulmira Exemplar ao CNPJ 11.222.333/0001-81. Falta de pagamento do",
            )
            .replace(
                "acertadamente decidiu",
                "ouviu a sócia Zulmira Exemplar, CPF 999.999.999-99",
            );
        let mut l = ler_edicao(&edicao("EX20261222", &texto));
        assert_eq!(l.publicacoes.len(), 3);
        // A decisão sem um resultado conhecido vai para o resumo.
        l.publicacoes[0].decisao = "ACORDAM ouvir o CNPJ 11.444.777/0001-61.".to_string();
        let (h, resumo, corpo) = documento(&l.publicacoes[0]);
        assert!(resumo.unwrap().contains("ouvir o CNPJ [CNPJ 2]."));
        for campo in [&h.ementa, &corpo] {
            assert!(
                campo.contains("Doação de [NOME OMITIDO] ao CNPJ [CNPJ 1]. Falta"),
                "{campo}"
            );
        }
        assert!(
            corpo.contains("a sócia [NOME OMITIDO], CPF [CPF 1]."),
            "{corpo}"
        );
    }

    #[test]
    fn o_ponto_do_cpf_nao_corta_a_leitura_do_resultado() {
        let texto = EDICAO
            .replace(
                "negar-\nlhe provimento, para manter",
                "dar-\nlhe provimento, para reformar",
            )
            .replace(
                "Instância que declarou",
                "Instância, em nome do CPF 529.982.247-25, que declarou",
            );
        let l = ler_edicao(&edicao("EX20261222", &texto));
        let resumo = documento(&l.publicacoes[0]).1.unwrap();
        assert!(
            resumo.starts_with("Decisão: conhecer do recurso, dar-lhe provimento, para reformar"),
            "{resumo}"
        );
        assert!(
            resumo.contains("em nome do CPF [CPF 1], que declarou"),
            "{resumo}"
        );
        // A decisão não diz o resultado, e a ementa só diz a nulidade que afastou.
        let mut p = l.publicacoes[0].clone();
        p.ementa = "ICMS. AFASTADA PELO CPF 529.982.247-25 A NULIDADE DO LANÇAMENTO.".into();
        let resumo = documento(&p).1.unwrap();
        assert!(resumo.starts_with("Decisão: conhecer"), "{resumo}");
    }

    #[test]
    fn o_nome_de_quem_fala_pela_parte_sai_da_decisao() {
        for (dito, esperado) in [
            (
                "o representante legal do contribuinte, Dr. Fulano de Tal.",
                "o representante legal do contribuinte, Dr. [NOME OMITIDO].",
            ),
            (
                "a representante legal da empresa, Sicrana T. Exemplo, que falou.",
                "a representante legal da empresa, [NOME OMITIDO], que falou.",
            ),
            (
                "pelo contribuinte, o Dr. Fulano de Tal",
                "pelo contribuinte, o Dr. [NOME OMITIDO]",
            ),
            (
                "o representante legal do contribuinte, que falou.",
                "o representante legal do contribuinte, que falou.",
            ),
        ] {
            assert_eq!(sem_advogado(dito), esperado);
        }
    }

    #[test]
    fn vale_a_edicao_mais_recente_e_a_troca_de_processo_sem_nota_avisa() {
        let velha = lidas()[0].clone();
        let nova = Publicacao {
            edicao: "EX20261223".to_string(),
            ementa: "ICMS. Corrigida.".to_string(),
            ..velha.clone()
        };
        let (u, avisos) = unicos(vec![velha.clone(), nova.clone()]);
        assert_eq!((u.len(), u[0].ementa.as_str()), (1, "ICMS. Corrigida."));
        assert_eq!(avisos.len(), 0);

        let outro = Publicacao {
            processo: "1".to_string(),
            ..nova
        };
        assert_eq!(unicos(vec![velha.clone(), outro.clone()]).1.len(), 1);
        let com_nota = Publicacao {
            republicado: true,
            ..outro
        };
        assert_eq!(unicos(vec![velha, com_nota]).1.len(), 0);
    }

    #[test]
    fn a_republicacao_que_corrige_o_numero_tira_a_do_numero_errado() {
        let errada = lidas()[2].clone();
        let certa = Publicacao {
            edicao: "EX20261229".to_string(),
            chave: Chave {
                numero: 2,
                ..errada.chave
            },
            republicado: true,
            ..errada.clone()
        };
        let (u, avisos) = unicos(vec![errada.clone(), certa.clone()]);
        assert_eq!((u.len(), u[0].chave.numero), (1, 2));
        assert_eq!(
            avisos,
            [
                "Acórdão TARF/MA nº 1/2025 (Dossiê anterior) foi republicado em EX20261229 como Acórdão TARF/MA nº 2/2025 \
                 (Dossiê anterior), e sai (se o .md já existe, apague-o)"
            ]
        );
        // O mesmo número, sem mudar o texto, não é uma correção.
        let mesmo = Publicacao {
            chave: errada.chave,
            ..certa.clone()
        };
        let (u, avisos) = unicos(vec![errada.clone(), mesmo]);
        assert_eq!((u.len(), avisos.len()), (1, 0));
        // Ficam os dois quando não há a nota, quando são da mesma edição e quando a decisão é outra.
        for outra in [
            Publicacao {
                republicado: false,
                ..certa.clone()
            },
            Publicacao {
                edicao: errada.edicao.clone(),
                ..certa.clone()
            },
            Publicacao {
                decisao: "ACORDAM outra coisa.".to_string(),
                ..certa
            },
        ] {
            assert_eq!(unicos(vec![errada.clone(), outra]).0.len(), 2);
        }
    }

    #[test]
    fn o_buraco_grande_so_para_a_rodada_quando_nao_se_fecha() {
        let p = |numero: u32, dossie: bool, edicao: &str| Publicacao {
            edicao: edicao.to_string(),
            chave: Chave {
                ano: 2025,
                dossie,
                numero,
            },
            ..lidas()[0].clone()
        };
        let mut ps = vec![
            p(1, false, "EX20250110"),
            p(3, false, "EX20250110"),
            p(500_001, false, "EX20250110"),
            p(40, true, "EX20250110"),
            p(10, false, "EX20250601"),
        ];
        let textos = |b: &[Buraco]| b.iter().map(|b| b.to_string()).collect::<Vec<_>>();
        ps.sort_by_key(|p| p.chave);
        let b = buracos(&ps);
        assert_eq!(textos(&b), ["000002/2025", "000004 a 000009/2025"]);
        assert!(!b.iter().any(Buraco::parado));
        // Quatro meses depois ainda pode fechar: os números saem fora de ordem.
        ps.push(p(500_003, false, "EX20251001"));
        assert!(!buracos(&ps).iter().any(Buraco::parado));
        ps.pop();
        // Oito meses depois, o buraco de 6 números segue aberto; o de 1 é tolerado.
        ps.push(p(500_002, false, "EX20260301"));
        let b = buracos(&ps);
        assert_eq!(textos(&b), ["000002/2025", "000004 a 000009/2025"]);
        assert_eq!(
            b.iter().map(Buraco::parado).collect::<Vec<_>>(),
            [false, true]
        );
    }

    #[test]
    fn a_busca_truncada_ou_sem_um_ano_para_a_rodada() {
        let codigos = |anos: &[i32]| -> BTreeSet<String> {
            anos.iter()
                .flat_map(|a| {
                    (1..=99).map(move |d| format!("EX{a}{:02}{:02}", d / 28 + 1, d % 28 + 1))
                })
                .collect()
        };
        assert!(conferir(&codigos(&[2020, 2021, 2022])).is_ok());
        assert!(conferir(&codigos(&[2020])).is_err());
        assert!(
            conferir(&codigos(&[2020, 2022, 2023]))
                .unwrap_err()
                .to_string()
                .contains("2021")
        );
    }

    #[test]
    fn o_republicado_depois_da_coleta_e_avisado() {
        let dir = std::env::temp_dir().join(format!("auli-ma-superados-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let p = lidas()[0].clone();
        let docs = [documento(&p)];
        assert!(superados(&dir, &docs).unwrap().is_empty());
        mddoc::escrever_lote_se_ausente_com_resumo(&dir, &docs).unwrap();
        assert!(superados(&dir, &docs).unwrap().is_empty());
        let nova = Publicacao {
            edicao: "EX20261223".to_string(),
            ..p
        };
        assert_eq!(
            superados(&dir, &[documento(&nova)]).unwrap(),
            ["Acórdão TARF/MA nº 901/2026"]
        );
        let _ = std::fs::remove_dir_all(&dir);
    }
}
