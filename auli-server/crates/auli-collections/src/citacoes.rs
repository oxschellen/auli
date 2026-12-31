//! Citações legais de um texto corrido → chaves canônicas (D-GRF-8). **Determinístico, sem LLM.**
//!
//! O [`crate::canonizar`] recebe uma citação já recortada pelo LLM. Aqui o texto é o do documento
//! inteiro, então o trabalho é outro: achar o artigo e descobrir de que norma ele é. A chave tem a
//! gramática do `canonizar` (`ricms-rs:lI:art23:incXXXV`), com três diferenças: o inciso vale sem a
//! palavra "inciso" (`art. 23, XXXV`), o ano tem sempre dois dígitos e os apelidos de cada estado vêm
//! do `config/assuntos/<id>.toml`, não do código.
//!
//! Na dúvida, não há citação: artigo sem norma identificável é descartado, nunca chutado.

use std::collections::BTreeMap;
use std::sync::LazyLock;

use regex::Regex;

/// Um dispositivo citado: a chave e o trecho do texto que a prova.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Citacao {
    pub chave: String,
    pub trecho: String,
}

/// Como as normas são chamadas num estado. As nacionais (CF, CTN, leis numeradas) não precisam disto.
pub(crate) struct Normas {
    /// `decreto:37699/97` → `ricms-rs`.
    pub apelidos: BTreeMap<String, String>,
    /// Nomes por extenso (`regulamento do itcd`) → chave, já compilados.
    nomes: Vec<(Regex, String)>,
    /// A norma dividida em Livros. O artigo dela só tem chave com o Livro, porque a numeração recomeça.
    livros: Option<String>,
}

impl Normas {
    pub fn new(
        mut apelidos: BTreeMap<String, String>,
        nomes: &BTreeMap<String, String>,
        livros: Option<String>,
    ) -> Self {
        // O CTN é uma lei numerada, e é o mesmo em todo estado.
        apelidos.insert("lei:5172/66".into(), "ctn".into());
        let nomes = nomes
            .iter()
            .map(|(nome, chave)| {
                let re = Regex::new(&format!(r"(?i)\b{}\b", regex::escape(nome)));
                (re.expect("nome escapado é regex válida"), chave.clone())
            })
            .collect();
        Normas {
            apelidos,
            nomes,
            livros,
        }
    }
}

const ROMANO: &str = "[IVXLCDM]+";

static URL: LazyLock<Regex> = LazyLock::new(|| Regex::new(r#""?https?://[^\s"]+"?"#).unwrap());
static CF: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)constitui[çc][ãa]o\s+federal|\bCF(?:/\d+)?\b").unwrap());
static CTN: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)\bCTN\b|c[óo]digo\s+tribut[áa]rio\s+nacional").unwrap());
/// Norma com número. Sem o ano, serve só de fronteira: diz que o artigo NÃO é da norma vizinha.
static NUMERADA: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"(?ix)\b(emenda\s+constitucional|ec|lei\s+complementar|lc|lei|decreto|conv[êe]nios?|protocolos?
          |instru[çc][ãa]o\s+normativa|in|resolu[çc][ãa]o|portaria)
          (?:\s+(?:estadual|federal|icms|sinief|drp|re|cat|cgsn))*\s*(?:n[º°.o]*)?\s*
          (\d[\d.]*)(?:\s*[/-]\s*(\d{2,4})\b|,?\s+de\s+(?:\d{1,2}[º°]?\s+de\s+\p{L}+\s+de\s+|[\d.]+[./])(\d{2,4})\b)?",
    )
    .unwrap()
});
static LIVRO: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(&format!(r"\b(?i:livro)\s+({ROMANO})\b")).unwrap());
static ARTIGO: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)\bart(igos|s\.?|igo|\.)?\s*(\d+)\s*[º°.ª]*(?:\s*[-–‑]\s*([A-Z])\b)?").unwrap()
});
/// Os demais números de um plural: `arts. 37, 44 e 46`.
static MAIS_ARTIGOS: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^\s*(?:,|e|a)\s*(\d+)\s*[º°.ª]*(?:\s*[-–‑]\s*([A-Z])\b)?").unwrap()
});
/// `arts. 1º; 3º, 4º do Livro IV` é uma lista só. Cortada no `;`, o art. 1º iria para a norma de antes.
static LISTA_PARTIDA: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)(\bart(?:igos|s\.?)\s*\d+\s*[º°])\s*;\s*(\d+\s*[º°])").unwrap()
});
/// O que vem depois do artigo, um nível por vez.
static DEPOIS: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(&format!(
        r#"^\s*,?\s*(?:["“]?(?i:caput)["”]?\s*,\s*)?(?:(?:§+|(?i:par[áa]grafos?))\s*(\d+(?:[º°.]*-[A-Z])?|(?i:[úu]nico))[º°.]*|(?i:inc(?:isos?|\.)\s*)?({ROMANO})\b|(?i:al[íi]neas?\s+)?["“'‘]([a-z])["”'’])"#
    ))
    .unwrap()
});
/// Os irmãos de um inciso: `XXX e LXII`.
static MAIS_INCISOS: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(&format!(r"^\s*(?:,|e|ou)\s*({ROMANO})\b")).unwrap());
/// O que vem antes: `alínea "b" do inciso CLXXII do § 1º do`.
static ANTES: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(&format!(
        r#"(?:(?i:al[íi]neas?)\s+["“'‘]?([a-z])["”'’]?\s+d[oa]\s+)?(?:(?i:inc(?:isos?|\.))\s*({ROMANO}(?:\s*(?:,|e|ou)\s*{ROMANO})*)\s+d[oa]\s+)?(?:(?:§|(?i:par[áa]grafo))\s*(\d+(?:[º°.]*-[A-Z])?|(?i:[úu]nico))\s*[º°.]*\s+d[oa]\s+)?$"#
    ))
    .unwrap()
});
/// Entre a norma e o artigo, quando a norma vem antes e colada: `Lei 8.115/85, Título I, art. 4º`.
static COLADA: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)^[\s,:()–-]*(?:(?:t[íi]tulo|cap[íi]tulo|se[çc][ãa]o|subse[çc][ãa]o)\s+[\w.-]+[\s,–-]*)*$").unwrap()
});
/// Entre o artigo e a norma, quando a norma vem depois: `art. 23, XXX, do Livro I`, `art. 142, CTN`.
static LIGADA: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)(?:^[\s,(]*|\b(?:d[aeo]s?|n[ao]s?)\s+(?:\w+\s+)?)$").unwrap()
});
/// O ponto de `inc. I` e de `al. A` não termina período.
static ABREVIADA: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)\b(?:inc|al|art|arts)$").unwrap());
/// Fim de período. Exige a maiúscula para não cortar em `n.º` nem em `art. 5`.
static PERIODO: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"[.!?]\s+[A-ZÀ-Ú]").unwrap());

#[derive(Debug)]
struct Mencao {
    ini: usize,
    fim: usize,
    chave: Option<String>,
    livro: Option<String>,
}

fn dois_digitos(ano: &str) -> &str {
    &ano[ano.len() - 2..]
}

/// O romano na forma única, ou `None` se não for um número romano (`LC`, `CDC`).
fn romano(s: &str) -> Option<String> {
    const V: [(u32, &str); 13] = [
        (1000, "M"),
        (900, "CM"),
        (500, "D"),
        (400, "CD"),
        (100, "C"),
        (90, "XC"),
        (50, "L"),
        (40, "XL"),
        (10, "X"),
        (9, "IX"),
        (5, "V"),
        (4, "IV"),
        (1, "I"),
    ];
    let (mut resto, mut n) = (s, 0);
    for (valor, letras) in V {
        while let Some(r) = resto.strip_prefix(letras) {
            (resto, n) = (r, n + valor);
        }
    }
    let mut volta = String::new();
    for (valor, letras) in V {
        while n >= valor {
            volta += letras;
            n -= valor;
        }
    }
    (!s.is_empty() && resto.is_empty() && volta == s).then_some(volta)
}

/// As normas citadas no trecho, em ordem, com o Livro já juntado à norma vizinha.
fn mencoes(t: &str, normas: &Normas) -> Vec<Mencao> {
    let mut v: Vec<Mencao> = Vec::new();
    let mut nova = |ini, fim, chave: Option<String>, livro| {
        v.push(Mencao {
            ini,
            fim,
            chave,
            livro,
        })
    };
    for m in CF.find_iter(t) {
        nova(m.start(), m.end(), Some("cf".into()), None);
    }
    for m in CTN.find_iter(t) {
        nova(m.start(), m.end(), Some("ctn".into()), None);
    }
    for (re, chave) in &normas.nomes {
        for m in re.find_iter(t) {
            nova(m.start(), m.end(), Some(chave.clone()), None);
        }
    }
    for c in NUMERADA.captures_iter(t) {
        let m = c.get(0).unwrap();
        let ano = c
            .get(3)
            .or_else(|| c.get(4))
            .map(|a| dois_digitos(a.as_str()));
        let chave = ano.map(|ano| {
            let tipo = c[1].to_lowercase();
            let tipo = match tipo.split_whitespace().last().unwrap_or_default() {
                "constitucional" | "ec" => "ec",
                "complementar" | "lc" => "lc",
                "normativa" | "in" => "in",
                "convênio" | "convenio" | "convênios" | "convenios" => "convenio",
                "protocolos" => "protocolo",
                "resolução" | "resoluçao" | "resolucão" | "resolucao" => "resolucao",
                outro => outro,
            };
            let numero = c[2].replace('.', "");
            let chave = format!("{tipo}:{numero}/{ano}");
            normas.apelidos.get(&chave).cloned().unwrap_or(chave)
        });
        nova(m.start(), m.end(), chave, None);
    }
    if let Some(norma) = &normas.livros {
        for c in LIVRO.captures_iter(t) {
            let m = c.get(0).unwrap();
            nova(
                m.start(),
                m.end(),
                Some(norma.clone()),
                Some(c[1].to_string()),
            );
        }
    }
    v.sort_by_key(|m| (m.ini, m.fim));

    // `RICMS, Livro I`, `Livro I do Regulamento do ICMS (RICMS)`: uma menção só.
    let mut juntas: Vec<Mencao> = Vec::new();
    for m in v {
        if let Some(a) = juntas.last_mut() {
            let perto =
                m.ini <= a.fim + 40 && !t[a.fim.min(m.ini)..m.ini].to_lowercase().contains("art");
            if perto
                && a.chave == m.chave
                && a.chave.is_some()
                && (a.livro.is_none() || m.livro.is_none())
            {
                a.fim = a.fim.max(m.fim);
                a.livro = a.livro.take().or(m.livro);
                continue;
            }
        }
        juntas.push(m);
    }
    juntas
}

/// Todas as citações do texto, sem repetição, na ordem em que aparecem.
pub(crate) fn citacoes(texto: &str, normas: &Normas) -> Vec<Citacao> {
    let texto = URL
        .replace_all(texto, " ")
        .replace(['\u{a0}', '\u{202f}'], " ");
    let texto = LISTA_PARTIDA.replace_all(&texto, "$1, $2");
    let mut out: Vec<Citacao> = Vec::new();
    for linha in texto.split(['\n', ';']) {
        let mut ini = 0;
        let cortes: Vec<usize> = PERIODO
            .find_iter(linha)
            .filter(|m| !ABREVIADA.is_match(&linha[..m.start()]))
            .map(|m| m.start() + 1)
            .collect();
        for fim in cortes.into_iter().chain([linha.len()]) {
            do_periodo(&linha[ini..fim], normas, &mut out);
            ini = fim;
        }
    }
    out
}

fn do_periodo(t: &str, normas: &Normas, out: &mut Vec<Citacao>) {
    let mencoes = mencoes(t, normas);
    if mencoes.is_empty() {
        return;
    }
    // O fim do artigo anterior e a norma dele, para `RICMS, Livro I, art. 23, VI, e art. 27, V`.
    let mut anterior: Option<(usize, usize)> = None;
    for c in ARTIGO.captures_iter(t) {
        let m = c.get(0).unwrap();
        let mut fim = m.end();
        let numero = |n: &str, letra: Option<&str>| match letra {
            Some(l) => format!("{n}-{}", l.to_uppercase()),
            None => n.to_string(),
        };
        let mut artigos = vec![numero(&c[2], c.get(3).map(|l| l.as_str()))];
        // `art. 22 e 23` também aparece no singular; aí só o "e" vale.
        let plural = c
            .get(1)
            .is_some_and(|p| p.as_str().to_lowercase().contains('s'));
        while let Some(mais) = MAIS_ARTIGOS.captures(&t[fim..]) {
            if !plural && !mais[0].trim_start().starts_with('e') {
                break;
            }
            artigos.push(numero(&mais[1], mais.get(2).map(|l| l.as_str())));
            fim += mais.get(0).unwrap().end();
        }
        let (niveis, antes, depois) = subdispositivos(&t[..m.start()], &t[fim..]);
        fim += depois;

        let Some(i) = norma_do_artigo(t, &mencoes, m.start(), fim, anterior) else {
            continue;
        };
        anterior = Some((fim, i));
        let norma = &mencoes[i];
        let Some(chave) = &norma.chave else { continue };
        let livro = if normas.livros.as_ref() != Some(chave) {
            String::new()
        } else {
            // O Livro pode vir só no fim: `RICMS (art. 187 e art. 9º, VI, todos do Livro III)`.
            let mut seguintes = mencoes[i..].iter().filter(|m| m.chave == norma.chave);
            match seguintes.find_map(|m| m.livro.as_ref()) {
                Some(l) => format!(":l{l}"),
                // Sem o Livro não há chave: existe um art. 23 em cada um.
                None => continue,
            }
        };
        let (a, z) = (antes.min(norma.ini), fim.max(norma.fim));
        // `arts. 124 e 135, III`: o inciso é do 135. O que vem antes da lista é do primeiro.
        let dono = if antes < m.start() {
            0
        } else {
            artigos.len() - 1
        };
        for (n, artigo) in artigos.iter().enumerate() {
            let so_o_artigo = [String::new()];
            for nivel in if n == dono { &niveis[..] } else { &so_o_artigo } {
                let chave = format!("{chave}{livro}:art{artigo}{nivel}");
                if !out.iter().any(|c| c.chave == chave) {
                    let trecho = t[a..z].split_whitespace().collect::<Vec<_>>().join(" ");
                    out.push(Citacao { chave, trecho });
                }
            }
        }
    }
}

/// Parágrafo, inciso e alínea do artigo, venham antes ou depois dele, com o começo do "antes" e o
/// tamanho do "depois".
/// Vários incisos dão várias chaves; sem nenhum, a do próprio artigo.
fn subdispositivos(antes: &str, depois: &str) -> (Vec<String>, usize, usize) {
    let (mut par, mut incisos, mut alinea) = (None, Vec::new(), None);
    let a = ANTES.captures(antes).expect("ANTES aceita o vazio");
    let comeco = a.get(0).unwrap().start();
    let texto = |i| a.get(i).map(|m| m.as_str().to_string());
    alinea = alinea.or(texto(1));
    if let Some(lista) = texto(2) {
        let r = lista.split(|c: char| !c.is_ascii_uppercase());
        incisos.extend(r.filter_map(romano));
    }
    par = par.or(texto(3));

    let mut lido = 0;
    while let Some(c) = DEPOIS.captures(&depois[lido..]) {
        let fim = c.get(0).unwrap().end();
        if let Some(p) = c.get(1).filter(|_| par.is_none() && incisos.is_empty()) {
            par = Some(p.as_str().to_string());
        } else if let Some(r) = c.get(2).filter(|_| incisos.is_empty()) {
            let Some(r) = romano(r.as_str()) else { break };
            incisos.push(r);
            lido += fim;
            while let Some(mais) = MAIS_INCISOS.captures(&depois[lido..]) {
                let Some(r) = romano(&mais[1]) else { break };
                incisos.push(r);
                lido += mais.get(0).unwrap().end();
            }
            continue;
        } else if let Some(l) = c.get(3).filter(|_| alinea.is_none()) {
            alinea = Some(l.as_str().to_string());
        } else {
            break;
        }
        lido += fim;
    }

    let mut base = String::new();
    if let Some(p) = par {
        let p = p.replace(['º', '°', '.'], "");
        let unico = p.to_lowercase().ends_with("nico");
        base = format!(":§{}", if unico { "unico" } else { &p });
    }
    let alinea = alinea.map(|l| format!(":al{l}")).unwrap_or_default();
    if incisos.is_empty() {
        return (vec![format!("{base}{alinea}")], comeco, lido);
    }
    // A alínea é do último inciso escrito: em `III e IV, "a"` não há como saber se é dos dois.
    let ultimo = incisos.len() - 1;
    let niveis = incisos.iter().enumerate().map(|(i, r)| {
        let alinea = if i == ultimo { alinea.as_str() } else { "" };
        format!("{base}:inc{r}{alinea}")
    });
    (niveis.collect(), comeco, lido)
}

/// De que norma é o artigo que ocupa `ini..fim`. A ordem das regras é a da certeza.
fn norma_do_artigo(
    t: &str,
    mencoes: &[Mencao],
    ini: usize,
    fim: usize,
    anterior: Option<(usize, usize)>,
) -> Option<usize> {
    let antes = mencoes.iter().rposition(|m| m.fim <= ini);
    // 1. Entre parênteses abertos logo depois da norma: `Lei 8.820/89 (art. 33, I, "g")`.
    if let Some(abre) = t[..ini].rfind('(').filter(|&p| !t[p..ini].contains(')')) {
        let dona = mencoes.iter().rposition(|m| m.fim <= abre);
        if let Some(i) = dona.filter(|&i| t[mencoes[i].fim..abre].trim().is_empty()) {
            return Some(i);
        }
    }
    // 2. Norma colada antes: `Lei 8.115/85, Art. 4º`.
    if let Some(i) = antes.filter(|&i| COLADA.is_match(&t[mencoes[i].fim..ini])) {
        return Some(i);
    }
    // 3. Norma ligada depois: `art. 23, XXX, do Livro I do RICMS`.
    let depois = mencoes.iter().position(|m| m.ini >= fim);
    if let Some(i) = depois {
        let meio = &t[fim..mencoes[i].ini];
        if meio.chars().count() <= 120 && LIGADA.is_match(meio) {
            return Some(i);
        }
    }
    // 4. A mesma do artigo anterior, em sequência: `art. 23, VI, e art. 27, V`.
    if let Some((fim_ant, i)) = anterior {
        let meio = t[fim_ant..ini].trim_matches([' ', ',']).to_lowercase();
        if matches!(meio.as_str(), "" | "e" | "c/c" | "ou" | "e no" | "e do") {
            return Some(i);
        }
    }
    // 5. A última citada, se estiver perto: `a Lei 6.537/73 prevê, no art. 28, ...`.
    antes.filter(|&i| t[mencoes[i].fim..ini].chars().count() <= 100)
}

#[cfg(test)]
mod tests {
    use super::*;

    pub(crate) fn rs() -> Normas {
        let par = |(a, b): (&str, &str)| (a.to_string(), b.to_string());
        Normas::new(
            [("decreto:37699/97", "ricms-rs")].map(par).into(),
            &[
                ("RICMS", "ricms-rs"),
                ("Regulamento do ICMS", "ricms-rs"),
                ("Regulamento do ITCD", "decreto:33156/89"),
                ("Lei do IPVA", "lei:8115/85"),
            ]
            .map(par)
            .into(),
            Some("ricms-rs".into()),
        )
    }

    fn chaves(t: &str) -> Vec<String> {
        citacoes(t, &rs()).into_iter().map(|c| c.chave).collect()
    }

    #[test]
    fn grafias_do_mesmo_inciso_dao_a_mesma_chave() {
        // As três formas estão no acervo: legislação e acórdão, parecer, e serviço.
        for t in [
            "RICMS, Livro I, art. 23, XXXV",
            "artigo 23, XXXV, Livro I do RICMS",
            "inciso XXXV do art. 23 do Livro I do Regulamento do ICMS",
            "DECRETO N.º 37.699/97 \"http://x.gov.br/a?b=1\" (Regulamento do ICMS), Livro I, art. 23, Inciso XXXV",
            "Decreto nº 37.699/1997, Livro I, art. 23, XXXV",
        ] {
            assert_eq!(chaves(t), ["ricms-rs:lI:art23:incXXXV"], "{t}");
        }
    }

    #[test]
    fn varios_incisos_e_varios_artigos() {
        assert_eq!(
            chaves("incisos XIV e XXXV do art. 23 do Livro I do RICMS"),
            ["ricms-rs:lI:art23:incXIV", "ricms-rs:lI:art23:incXXXV"]
        );
        assert_eq!(
            chaves(
                "Artigos 37, 44 e 46 do Regulamento do ITCD, aprovado pelo Decreto nº 33.156/89"
            ),
            [
                "decreto:33156/89:art37",
                "decreto:33156/89:art44",
                "decreto:33156/89:art46"
            ]
        );
        assert_eq!(
            chaves("nos art. 22 e 23, Livro III do RICMS"),
            ["ricms-rs:lIII:art22", "ricms-rs:lIII:art23"]
        );
        assert_eq!(
            chaves("artigos 25-B e 25-C do Livro III"),
            ["ricms-rs:lIII:art25-B", "ricms-rs:lIII:art25-C"]
        );
        assert_eq!(
            chaves("arts. 124 e 135, III, do CTN"),
            ["ctn:art124", "ctn:art135:incIII"]
        );
        assert_eq!(
            chaves("inciso I do art. 22 e 23 do Livro III do RICMS"),
            ["ricms-rs:lIII:art22:incI", "ricms-rs:lIII:art23"]
        );
    }

    #[test]
    fn niveis_abaixo_do_artigo() {
        assert_eq!(
            chaves("alínea “b” do inciso CLXXII do art. 32, Livro I do RICMS"),
            ["ricms-rs:lI:art32:incCLXXII:alb"]
        );
        assert_eq!(
            chaves("inciso VII do § 2º do artigo 155 da Constituição Federal"),
            ["cf:art155:§2:incVII"]
        );
        assert_eq!(
            chaves("art. 2º, parágrafo único, inciso IV da Lei do IPVA"),
            ["lei:8115/85:art2:§unico:incIV"]
        );
        assert_eq!(
            chaves("Lei 5172-1966 — Código Tributário Nacional (CTN), Art. 173, I"),
            ["ctn:art173:incI"]
        );
        assert_eq!(
            chaves("com base no art. 173, inc. I, do CTN"),
            ["ctn:art173:incI"]
        );
        assert_eq!(
            chaves("Lei nº 6537/73, art.27-A, §1º"),
            ["lei:6537/73:art27-A:§1"]
        );
    }

    #[test]
    fn cada_artigo_fica_com_a_sua_norma() {
        // O caso que o protótipo errava: o art. 33 é da lei, não do RICMS que vem depois.
        assert_eq!(
            chaves(
                "Lei nº 8.820/89 (art. 33, I, “g”), o RICMS (art. 187, combinado com o art. 9º, \
                 inciso VI, todos do Livro III) determinou"
            ),
            [
                "lei:8820/89:art33:incI:alg",
                "ricms-rs:lIII:art187",
                "ricms-rs:lIII:art9:incVI"
            ]
        );
        // O segundo artigo do parêntese também é da lei que o abriu.
        assert_eq!(
            chaves(
                "a Lei nº 8.820/89 (art. 33, que trata da ST, e o art. 34), no RICMS, Livro III"
            ),
            ["lei:8820/89:art33", "lei:8820/89:art34"]
        );
        assert_eq!(
            chaves("art. 142 do CTN e art. 17 da Lei nº 6.537/73"),
            ["ctn:art142", "lei:6537/73:art17"]
        );
        assert_eq!(
            chaves(
                "CONSTITUIÇÃO FEDERAL, Art. 150, Inciso VI; LEI ESTADUAL 8.115/85 Art. 3º, Inciso I."
            ),
            ["cf:art150:incVI", "lei:8115/85:art3:incI"]
        );
    }

    #[test]
    fn a_lista_de_artigos_atravessa_o_ponto_e_virgula() {
        // Dos serviços de autorregularização: o art. 1º é do Livro IV, e não do II que vem antes.
        assert_eq!(
            chaves("RICMS, arts. 212, IV e V do Livro II e arts. 1º; 3º, 4º, I e III do Livro IV;"),
            [
                "ricms-rs:lII:art212:incIV",
                "ricms-rs:lII:art212:incV",
                "ricms-rs:lIV:art1",
                "ricms-rs:lIV:art3",
                "ricms-rs:lIV:art4:incI",
                "ricms-rs:lIV:art4:incIII"
            ]
        );
    }

    #[test]
    fn na_duvida_nao_ha_citacao() {
        // Sem norma; RICMS sem o Livro; norma sem o ano (não dá para montar a chave).
        assert!(chaves("previsto no art. 25").is_empty());
        assert!(chaves("art. 23, VI, do RICMS").is_empty());
        assert!(chaves("art. 5º da Lei nº 1.234").is_empty());
        // O artigo é do convênio, e não do Livro citado antes.
        assert_eq!(
            chaves("no RICMS, Livro I, e nos Convênios SINIEF 06/89 (art. 58-A)"),
            ["convenio:06/89:art58-A"]
        );
        // `LC` parece romano e não é.
        assert_eq!(chaves("art. 8º, LC 87/96"), ["lc:87/96:art8"]);
    }

    #[test]
    fn o_trecho_prova_a_chave() {
        let c = citacoes(
            "Vale o inciso II do art. 28 da Lei nº 6.537/73, sempre.",
            &rs(),
        );
        assert_eq!(c[0].trecho, "inciso II do art. 28 da Lei nº 6.537/73");
    }
}
