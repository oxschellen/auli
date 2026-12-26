//! Os dados pessoais fora do texto dos acórdãos (D-TARFDF-9, decisão do mantenedor para todos os estados em 25/12/2026):
//! o nome de pessoa, a placa do veículo, o RG e o CPF.
//!
//! Quem coleta dá as linhas das partes a [`pessoas`] e passa cada texto por [`sem_dados_pessoais`] e por [`sem_cpf`]. O
//! nome da empresa fica, e também o de quem fala pelo Estado (conselheiro, julgador, procurador, auditor).

use std::sync::LazyLock;

use regex::Regex;

/// O que fica no lugar do nome de uma pessoa. Em maiúsculas, para não encerrar a manchete que para na 1ª frase com
/// minúsculas.
pub const NOME_OMITIDO: &str = "[NOME OMITIDO]";
/// O que fica no lugar de um CPF.
pub const CPF_OMITIDO: &str = "[CPF omitido]";

// ───────────────────────────── as partes ─────────────────────────────

/// O que separa os nomes nas linhas das partes, fora o "e": a pontuação (o travessão às vezes vem como caractere de
/// controle), a Fazenda e as palavras que dizem o papel de cada um ("VIA S/A - Solidária a FULANO DE TAL").
static ENTRE_NOMES: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r#"(?i)[;,:()\[\]"?\u{80}-\u{9f}]|\s[-–]|\b(?:resp|sol)\.|\b(?:fazenda\s+p[úu]blica(?:\s+do\s+(?:distrito\s+federal|df))?|magazine\s+luiza|(?:atual|nova)\s+denomina[çc][ãa]o|(?:nova\s+)?raz[ãa]o(?:\s+social)?|de\s+cujus|senhora?|inventariante|revel|principal|empresa|epp|me|devedora?|sujeito\s+passivo|curadora?|autuad[oa]|(?:benefici[áa]|subsidi[áa]|solid[áa])ri[oa]s?|solidariamente|herdeir[oa]s?|esp[óo]lio|respons[áa]ve(?:l|is)|represent(?:ante(?:\s+legal)?|ad[oa]\s+por))\b"#,
    )
    .unwrap()
});
/// A palavra que mostra que o trecho não é o nome de uma pessoa: é empresa, entidade, órgão ou expressão comum. A
/// empresa que não tem nenhuma sai do texto como se fosse pessoa; por isso a lista não tenta ser completa.
static NAO_E_PESSOA: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"(?i)\b(?:\w*ltda?|limitada|s\s?[/.]\s?a|eirell?i|cia|com(?:[ée]rcio|ercia(?:l|is))?|ind(?:l|[úu]strias?)?|dist(?:rib)?|imp|exp|servi[çc]os?|produtos|distribui(?:dora|[çc][ãa]o)|(?:im|ex)por(?:ta(?:dora|[çc][ãa]o))?|log[íi]stica|atacad(?:o|ista)|representa[çc](?:[ãa]o|[õo]es)|ve[íi]culos|transp(?:ortes?|ortadora)?|energias?|petr[óo]leo|combust[íi]veis|m[óo]veis|materiais|varejo|(?:super)?mercado|mercantil|lojas?|restaurante|cervejaria|viagens|drogaria|laborat[óo]rio|alimentos|bebidas|equip(?:amentos)?|m[áa]quinas|inform[áa]tica|engenharia|constru(?:tora|[çc][ãa]o|[çc][õo]es)|empreendimentos|advogados|associa[çc][ãa]o|coop(?:erativa)?|companhia|sindicato|institui[çc][ãa]o|instituto|sociedade|funda[çc][ãa]o|igreja|uni[ãa]o|centro|caixa|banco|[dn]o\s+brasil|registro|estado|estadual|fazenda|fpe|munic[íi]pio|secretaria|subsecretaria|procuradoria|auditoria|conselho|inst[âa]ncia|tate|sefin|divis[ãa]o|ger[êe]ncia|distrito|tarf|assist[êe]ncia|recupera[çc][ãa]o|judicial|foods|caf[ée]|cereais|cerealista|agr[íi]cola|agro\w*|consultoria|assessoria|panificadora|nutri[çc][ãa]o|metais|parts|pe[çc]as|bar|posto|doces|express|hiper|magazine|g[áa]s|suprimentos|participa[çc][õo]es|nordeste|tecnologia|franchising|borrachas?|fibras|armazenadora|fundos?|correios|icms|fiscaliza[çc][ãa]o|telecom(?:unica[çc][õo]es)?|via[çc][ãa]o|minera[çc][ãa]o|av[íi]cola|hotel|perfumaria|cosm[ée]ticos?|pneus|recebedoria|executiva|p[úu]blica|obriga[çc][ãa]o|contribui[çc][ãa]o|apresenta[çc][ãa]o|execu[çc][ãa]o|ementa|baixada|conectividade|energisa|fretamento|t[ée]rmicos|pronta|keijo|refrigeradores|condicionado|convention|esgotos|loc(?:a[çc](?:[ãa]o|[õo]es))?|laboratorial|cer[âa]micos|metropolitana|acess[óo]rios|empresarial|industrial|verdade\s+material|constitu[íi]do|omitido|(?:identific|inform|encontr)ad[oa])\b|[^e]\s+s\s?a\.?$|^(?:armaz[ée]m|casa|mercearia|tintas|bairro|pb)\b",
    )
    .unwrap()
});

/// Os nomes de pessoa das linhas das partes (o valor de cada uma, com ou sem o rótulo), como expressões que acham o nome
/// no texto. O advogado não precisa vir aqui: o texto o apresenta ([`sem_dados_pessoais`]).
pub fn pessoas<'a>(partes: impl IntoIterator<Item = &'a str>) -> Vec<Regex> {
    // Uma palavra comum, que o nome não tem: a linha não é a de uma parte ("Recorrente: por ser tempestivo").
    static COMUM: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"(?:^|\s)(?:\p{Ll}{4,}|os?|por|sua?)\s").unwrap());
    let mut nomes: Vec<String> = Vec::new();
    for linha in partes {
        // O voto traz parágrafos que começam como a linha de uma parte; a mais comprida delas tem cinco palavras comuns.
        if COMUM.find_iter(linha).count() > 8 {
            continue;
        }
        for trecho in ENTRE_NOMES.split(linha) {
            // O "e" separa dois nomes, mesmo depois de uma empresa ("FICTÍCIA FOODS E FULANO DE TAL"); só a palavra solta continua
            // o nome dela ("FICTÍCIA COMÉRCIO E VARIEDADES E PRESENTES").
            for (i, parte) in E.split(trecho.trim()).enumerate() {
                match nomes.last_mut() {
                    Some(nome) if i > 0 && !parte.contains(' ') && NAO_E_PESSOA.is_match(nome) => {
                        *nome = format!("{nome} e {parte}")
                    }
                    ultimo => {
                        // "FULANO DA COSTA E SILVA" é um nome só; o inteiro é procurado antes do que vem antes do "e".
                        if let Some(nome) = ultimo.filter(|_| i > 0 && !parte.contains(' ')) {
                            let antes = std::mem::replace(nome, format!("{nome} e {parte}"));
                            nomes.push(antes);
                        }
                        nomes.push(parte.to_string());
                    }
                }
            }
        }
    }
    nomes
        .iter()
        .filter(|n| !NAO_E_PESSOA.is_match(n) && !COMUM.is_match(n))
        .filter_map(|n| nome_no_texto(n))
        .collect()
}

/// O que liga as palavras de um nome, e que um lado escreve e o outro não.
const LIGACAO: [&str; 9] = ["a", "à", "á", "e", "de", "da", "do", "das", "dos"];

static E: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)\s+e\s+").unwrap());

/// A expressão que acha o nome no texto, sem distinguir maiúsculas, acentos, pontuação e o "de" ("PAULO DE TAL" acha
/// "Paulo Tal"), com o CPF que o microempreendedor leva depois do nome; `None` quando não é um nome com sobrenome.
fn nome_no_texto(nome: &str) -> Option<Regex> {
    let palavras: Vec<String> = nome
        .to_lowercase()
        .split(|c: char| !c.is_alphanumeric())
        .filter(|p| !LIGACAO.contains(p) && p.contains(char::is_alphabetic))
        .map(|p| {
            p.chars()
                .map(|c| match c {
                    'a' | 'á' | 'à' | 'â' | 'ã' => "[aáàâã]".to_string(),
                    'e' | 'é' | 'ê' => "[eéê]".to_string(),
                    'i' | 'í' => "[ií]".to_string(),
                    'o' | 'ó' | 'ô' | 'õ' => "[oóôõ]".to_string(),
                    'u' | 'ú' | 'ü' => "[uúü]".to_string(),
                    'c' | 'ç' => "[cç]".to_string(),
                    c => c.to_string(),
                })
                .collect()
        })
        .collect();
    // "METRÔ-DF" é uma palavra só, e "C. L." são só iniciais.
    let so_iniciais = !nome
        .split(|c: char| !c.is_alphabetic())
        .any(|p| p.chars().count() > 2);
    if palavras.len() < 2 || !nome.trim().contains(char::is_whitespace) || so_iniciais {
        return None;
    }
    let nome = palavras.join(r"\W+(?:(?:d[eao]s?|a|e)\W+){0,2}");
    Some(Regex::new(&format!(r"(?i)\b{nome}\b(?:\s+\d{{11}}\b)?")).unwrap())
}

// ───────────────────────────── quem o texto apresenta ─────────────────────────────

/// Dois ou mais nomes próprios seguidos, todos em maiúsculas ou todos só com a inicial, na mesma linha ou na seguinte.
const NOMES: &str = r"(?:(?:\p{Lu}['’])?\p{Lu}\p{Ll}+(?:(?:[ \t]+|[ \t]*\n[ \t]*)(?:(?:[dD][eao]s?|e)\s+)?(?:S[/.]A\b|\p{Lu}\b\.?|(?:\p{Lu}['’])?\p{Lu}\p{Ll}+))+|(?:\p{Lu}\.|(?:\p{Lu}['’])?\p{Lu}+\b)(?:(?:[ \t]+|[ \t]*\n[ \t]*)(?:(?i:d[eao]s?|e)\s+)?(?:S[/.]A\b|\p{Lu}\.|(?:\p{Lu}['’])?\p{Lu}+\b))+)";
/// O tratamento antes do nome.
const TRATAMENTO: &str =
    r"(?:[oa]s?\s+)?(?:(?i:sra?s?|dra?s?|senhor(?:es|as?)?|doutor(?:es|as?)?)(?:[.ªº°]+|\b)\s*)?";
/// O cargo de quem fala pelo Estado, no começo da palavra.
const CARGO: &str = r"(?:cons\b|conselheir|julgador|relator|auditor|procurador|promotor|ministr|min\b|desembargador|ju[íi]z|president|autuante|servidor|secret[áa]ri|inspetor|supervisor|governador|delegad|fiscal|agente|superintendente|coordenador|chefe|assessor|professor|prof\b|exm|excelent[íi]ssim|af[rt]e\b)";

/// A palavra que não faz parte de um nome: o que está escrito ao lado dele.
static NAO_E_NOME: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(&format!(
        r"(?i)^(?:{CARGO}.*|gerente|diretor[a]?|cpf|cic|rg|oab|crc|cnpj|cgc|cad|ie|cadastro|pessoas?|f[íi]sicas?|dados|doa[çc][ãa]o|recebid[oa]|adquirentes?|doador[a]?|donat[áa]ri[oa]|herdeir[oa]s?|inventariante|esp[óo]lio|s[óo]ci[oa]s?|advogad[oa]s?|contador[a]?|titular|administrador[a]?|recorrentes?|recorrid[oa]s?|interessad[oa]s?|autuad[oa]s?|respons[áa]ve(?:l|is)|representante|sra?s?|dra?s?|senhor(?:es|as?)?|processo|recurso|autos?|infra[çc][ãa]o|ac[óo]rd[ãa]o|ementa|relat[óo]rio|voto|lei|decreto|artigo|art|c[óo]digo|termo|notas?|parecer|receita|tribunal|c[âa]mara|icms|impostos?|sujeito|princ[íi]pio|inscri[çc][ãa]o|apela[çc][ãa]o|exerc[íi]cio|controle|provimento|escrit[óo]rio|patron[oa]s?|avenida|rua|nome|tipo|outr[oa]s?|ou|pel[oa]s?|n[ºo°]?|com|por|para|que|foi|em|n[oa]s?|aos?|n[ãa]o|geral|ano|estabelecimento|requerimento|conforme|c[óo]pias?|cnae|motorista|placas?|produtos?|administradores|destinat[áa]ri[oa]s?|doad[oa]|efetuada|tem|nosso|conduzindo|havia|versus|cont[áa]bil|(?:afirm|confirm)ou)$"
    ))
    .unwrap()
});

/// As pessoas que o texto apresenta, estejam ou não nas linhas das partes: "o sócio Fulano de Tal", "a Sra. Fulana de
/// Tal", "Advogado: FULANO DE TAL", "Fulano de Tal, CPF nº". A que aparece em algum lugar com um cargo público fica.
pub fn pessoas_do_texto(texto: &str) -> Vec<Regex> {
    static ANTES: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(&format!(
            r"\b(?:(?i:sra?s?[.,ªº°]*|senhor(?:es|as?)?:?)\s+|(?:[Ss][óo]ci[oa]s?(?:[ -](?:[Aa]dministrador|[Gg]erente|[Pp]roprietári)\p{{L}}*)?|[Pp]roprietári[oa]s?|[Aa]dvogad[oa]s?|[Pp]atron[oa]s?|[Cc]ontador[a]?|[Cc]ontabilistas?|[Ss](?:eu|ua) [Pp]rocurador[a]?|[Tt]estemunhas?|[Cc]oobrigad[oa]s?|[Ss]olidári[oa]s?|[Rr]epresentantes? legal|[Mm]otorista|[Cc]ondutor[a]?|[Ii]nventariante|[Ee]spos[oa]|[Cc]ônjuge|[Pp]rodutor(?:a|es)? rura(?:l|is)|produtor(?:a|es)?|[Dd]oador[a]?|[Dd]onatári[oa]|[Ff]alecid[oa]|[Gg]enitor[a]?|[Ii]nventário de|[Ee]m nome d[eao]|(?:ADVOGAD|S[ÓO]CI|SOLID[ÁA]RI)[OA]S?(?:\([AS]+\))?\s*:)\s*[,:(]?\s*{TRATAMENTO}|(?i:pessoa física)(?: \p{{L}}+)? \(|[Pp]essoa física (?:\p{{Ll}}+ )?)({NOMES}(?:(?:,|\s+e)\s+{TRATAMENTO}{NOMES})*)"
        ))
        .unwrap()
    });
    static DEPOIS: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(&format!(
            r"({NOMES})[\s,(–-]{{1,4}}(?:(?:inscrit|portador)\p{{L}}*\s+(?:(?:n[oa]|d[oa])\s+)?)?(?:C\.?P\.?F|CIC|OAB)\b"
        ))
        .unwrap()
    });
    static SEPARA: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(&format!(r"(?:,|\s+[eE])\s+{TRATAMENTO}")).unwrap());
    // "Fulano da Costa e Silva" é um nome só.
    static E_SOBRENOME: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"\s[eE]\s+(\p{L}+)(\s+[eE]\s|,|$)").unwrap());
    // "em nome do Sócio Fulano de Tal", "o Senhor Contador Fulano de Tal".
    static PAPEL: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"(?i)^(?:s[óo]ci[oa]|contador[a]?|advogad[oa])$").unwrap());
    static E_CARGO: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(&format!("(?i)^{CARGO}")).unwrap());
    let mut nomes = Vec::new();
    let mut inicio = 0;
    while let Some(c) = ANTES.captures_at(texto, inicio) {
        // "a Sra. Fulana de Tal e Sr. Beltrano": os nomes engolem o "e Sr", e a busca seguinte começa nele.
        let engolido = c[1].rsplit(' ').next().filter(|p| p.starts_with("Sr"));
        inicio = c.get(1).unwrap().end() - engolido.map_or(0, str::len);
        // "os Cons. Srs. Fulano de Tal, Beltrano de Tal e Sicrano de Tal"
        if tem_cargo(&texto[..c.get(1).unwrap().start()], "") {
            continue;
        }
        let mut trecho = &c[1];
        // A linha seguinte pode ser outro rótulo ("Advogado: FULANO DE TAL\nPROCESSO DE ORIGEM: …").
        if texto[c.get(0).unwrap().end()..]
            .trim_start()
            .starts_with(':')
        {
            trecho = trecho.rsplit_once('\n').map_or(trecho, |(antes, _)| antes);
        }
        let trecho = E_SOBRENOME.replace_all(trecho, " $1$2");
        for nome in SEPARA.split(&trecho) {
            let palavras: Vec<&str> = nome
                .split_whitespace()
                .skip_while(|p| PAPEL.is_match(p))
                .collect();
            let n = palavras
                .iter()
                .take_while(|p| !NAO_E_NOME.is_match(p.trim_end_matches('.')))
                .count();
            // "a solidária FICTÍCIA EXEMPLO EM INFORMAÇÕES LTDA": o nome da empresa segue depois do "em".
            let segue = palavras
                .get(n)
                .is_some_and(|p| ["em", "para"].contains(&p.to_lowercase().as_str()));
            if segue && NAO_E_PESSOA.is_match(nome) {
                continue;
            }
            nomes.push(palavras[..n].join(" "));
            // "os Srs. Ministros Fulano de Tal, Beltrano de Tal e Sicrano de Tal"
            if palavras.get(n).is_some_and(|p| E_CARGO.is_match(p)) {
                break;
            }
        }
    }
    for c in DEPOIS.captures_iter(texto) {
        let trecho = E_SOBRENOME.replace_all(&c[1], " $1$2");
        let nome = SEPARA.split(&trecho).last().unwrap_or_default();
        let mut palavras: Vec<&str> = nome
            .split_whitespace()
            .rev()
            // "FULANO DE TAL E OUTROS, CPF nº"
            .skip_while(|p| p.eq_ignore_ascii_case("outros"))
            .take_while(|p| !NAO_E_NOME.is_match(p.trim_end_matches('.')))
            .collect();
        palavras.reverse();
        // "OMISSÃO DE INFORMAÇÃO DO CPF" não acaba num nome.
        if palavras
            .last()
            .is_some_and(|p| !LIGACAO.contains(&p.to_lowercase().as_str()))
        {
            nomes.push(palavras.join(" "));
        }
    }
    nomes.sort_by_key(|n| std::cmp::Reverse(n.len()));
    nomes.dedup();
    nomes
        .iter()
        .filter(|n| !NAO_E_PESSOA.is_match(n))
        .filter_map(|n| nome_no_texto(n))
        .filter(|n| {
            !n.find_iter(texto)
                .any(|m| tem_cargo(&texto[..m.start()], &texto[m.end()..]))
        })
        .collect()
}

/// O nome entre estes dois textos é o de quem ocupa um cargo público ("o Conselheiro Fulano de Tal", "Fulano de Tal,
/// Auditor Fiscal", a assinatura com o cargo na linha de baixo).
fn tem_cargo(antes: &str, depois: &str) -> bool {
    static ANTES: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(&format!(
            r"(?i)\b{CARGO}\p{{L}}*(?:\([as]+\))?[.ªº°]*(?:\s+(?-i:respons[áa]vel))?(?:\s+(?:{CARGO}\p{{L}}*|d[aeo]s?|estado|estadua(?:l|is)|fazenda|p[úu]blica|geral|tribut\p{{L}}*|titular|suplente|singular|substitut\p{{L}}*|designad\p{{L}}*|monocr[áa]tic[oa]|dest[ae]|primeira|inst[âa]ncia|c[âa]mara|recursos|fiscais))*[\s,:(–-]*{TRATAMENTO}$|\b{CARGO}\p{{L}}*s(?:\s+fiscais)?[\s,:]+(?:{TRATAMENTO}(?-i:{NOMES})(?:,|\s+e)\s+)+$"
        ))
        .unwrap()
    });
    static DEPOIS: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(&format!(
            r"(?i)^(?:[\s,(–-]{{1,4}}(?:[oa]\s+)?{CARGO}|\s\(matr[íi]cula)[^\n]*"
        ))
        .unwrap()
    });
    // O procurador da empresa, a nota fiscal de alguém e quem vem com o CPF ("os autuantes, o senhor Fulano de Tal, CPF nº").
    static PARTICULAR: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(&format!(
            r"(?i)\b(?:(?:seu|sua)\s+procurador[a]?|nota\s+fiscal)[\s,:]*{TRATAMENTO}$"
        ))
        .unwrap()
    });
    static CPF: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"^[\s,(–-]{1,4}C\.?P\.?F\b").unwrap());
    if PARTICULAR.is_match(antes) || CPF.is_match(depois) {
        return false;
    }
    let inicio = antes.char_indices().rev().nth(200).map_or(0, |(i, _)| i);
    // "Advogado: FULANO DE TAL\nConselheiro relator: BELTRANO": o cargo é o rótulo da linha seguinte.
    ANTES.is_match(&antes[inicio..])
        || DEPOIS
            .find(depois)
            .is_some_and(|m| !(m.as_str().starts_with('\n') && m.as_str().contains(':')))
}

/// O texto sem os nomes de pessoa (os de [`pessoas`] e os de quem o próprio texto apresenta) e sem a placa do veículo ("o
/// veículo de placa ABC-1234", "ABC1D23") e o número da carteira de identidade ("RG - 1234567, SSP/XX").
pub fn sem_dados_pessoais(texto: &str, nomes: &[Regex]) -> String {
    static PLACA: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"(?i)\b(placas?\s+(?:n[º°o.]*\s*)?)[a-z]{3}[\s-]?\d[a-z\d]\d{2}\b").unwrap()
    });
    // "RE-RG 123.456" e "Tema RG 1.234" são a repercussão geral, no STF.
    static RG: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"(?i)\b((?:re|are|agr?|resp|tema)\W{1,3})?((?:rg|(?:carteira|c[ée]dula|documento|t[íi]tulo)\s+de\s+identidade)\b(?:\s*\(rg\))?[\s:.–-]*(?:n[\s.º°o]*)?)\d[\d.]{4,}\d(?:-[\dx]{1,2}\b)?")
            .unwrap()
    });
    let t = PLACA.replace_all(texto, "${1}[PLACA OMITIDA]");
    let mut t = RG
        .replace_all(&t, |c: &regex::Captures| match c.get(1) {
            Some(_) => c[0].to_string(),
            None => format!("{}[RG omitido]", &c[2]),
        })
        .into_owned();
    for n in nomes.iter().chain(&pessoas_do_texto(texto)) {
        t = n.replace_all(&t, NOME_OMITIDO).into_owned();
    }
    t
}

// ───────────────────────────── o CPF ─────────────────────────────

/// Os 11 dígitos com os dígitos verificadores certos.
fn e_cpf(numero: &str) -> bool {
    let d: Vec<u32> = numero.chars().filter_map(|c| c.to_digit(10)).collect();
    let verificador = |n: usize| {
        let soma: u32 = (0..n).map(|i| d[i] * (n + 1 - i) as u32).sum();
        soma * 10 % 11 % 10
    };
    d.len() == 11
        && d.iter().any(|x| *x != d[0])
        && verificador(9) == d[9]
        && verificador(10) == d[10]
}

/// O texto sem CPF nenhum: o escrito com pontos e hífen, mesmo partido no fim da linha e, com os dígitos verificadores
/// certos, o de outro separador e o sem pontuação, que vem na razão social do MEI ("FULANO DE TAL 12345678909"). O número
/// do processo também tem 11 dígitos, e fica.
pub fn sem_cpf(texto: &str) -> String {
    static NUMERO: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(
            r"(?:\d{3}\.\d{3}\.?|\d{6}\.)\d{3}(?:\s*[-–/]\s*|[. ]?)\d{2}|\d{9}\s*[-–/]\s*\d{2}|\d+",
        )
        .unwrap()
    });
    static COM_PONTOS: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"^\d{3}\.\d{3}\.\d{3}\s?[-–]").unwrap());
    static DE_PROCESSO: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"(?i)(?:process[oa]s?|PAT|protocolos?)[^\d\n]{0,25}$").unwrap()
    });
    NUMERO
        .replace_all(texto, |c: &regex::Captures| {
            let m = c.get(0).unwrap();
            let antes = &texto[..m.start()];
            let mut fim = antes.chars().rev();
            let solto = match (fim.next(), fim.next()) {
                // O fim de um número maior com pontos.
                (Some('.'), Some(d)) => !d.is_ascii_digit(),
                (Some(d), _) => !d.is_ascii_digit(),
                _ => true,
            };
            let acaba = !texto[m.end()..].starts_with(|d: char| d.is_ascii_digit());
            let de_processo = !m.as_str().contains('.') && DE_PROCESSO.is_match(antes);
            if solto
                && acaba
                && !de_processo
                && (COM_PONTOS.is_match(m.as_str()) || e_cpf(m.as_str()))
            {
                CPF_OMITIDO.to_string()
            } else {
                m.as_str().to_string()
            }
        })
        .into_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// O texto depois da retirada dos nomes, com o valor dado numa linha das partes.
    fn limpo(valor: &str, texto: &str) -> String {
        sem_dados_pessoais(texto, &pessoas([valor]))
    }

    #[test]
    fn o_nome_da_pessoa_do_cabecalho_sai_do_texto() {
        let casos = [
            // O nome entre outros nomes e papéis; a empresa fica.
            (
                "FULANO DE TAL EXEMPLO e VIA FICTÍCIA S/A (Atual denominação de Fictícia Varejo S/A) - Solidária a \
                 FULANO DE TAL EXEMPLO",
                "Recurso do contribuinte FULANO DE TAL EXEMPLO conhecido. Excluída a VIA FICTÍCIA S/A.",
                "Recurso do contribuinte [NOME OMITIDO] conhecido. Excluída a VIA FICTÍCIA S/A.",
            ),
            (
                "Responsável Solidária Fictícia S.A. ; Autuada Revel: Cecília Exemplo Vaz",
                "em relação à autuada (CECÍLIA EXEMPLO VAZ), nos termos",
                "em relação à autuada ([NOME OMITIDO]), nos termos",
            ),
            (
                "VIA FICTÍCIA S/A. Resp. solidariamente Ênio Exemplo Luz",
                "Recorrente Enio Exemplo Luz, no sentido",
                "Recorrente [NOME OMITIDO], no sentido",
            ),
            // O acento e o "de" mudam de um lado para o outro.
            (
                "JOAO ANDRE EXEMPLO DE PRADO",
                "contra a PF João André Exemplo Prado, com as alterações",
                "contra a PF [NOME OMITIDO], com as alterações",
            ),
            // O travessão que o site manda como caractere de controle.
            (
                "SICRANO EXEMPLO (ESPÓLIO DE BELTRANO EXEMPLO \u{96} OFÉLIA EXEMPLO PAZ)",
                "sucessão (falecimento de OFÉLIA EXEMPLO PAZ), de BELTRANO EXEMPLO",
                "sucessão (falecimento de [NOME OMITIDO]), de [NOME OMITIDO]",
            ),
            (
                "VIA FICTÍCIA S/A - Solidária a ANTÔNIO CÉSAR EXEMPLO.",
                "o Sr. Antonio Cesar Exemplo comprou",
                "o Sr. [NOME OMITIDO] comprou",
            ),
            (
                "Autuado Revel NILO EXEMPLO SERPA",
                "NILO EXEMPLO SERPA não recorreu",
                "[NOME OMITIDO] não recorreu",
            ),
            (
                "VIA FICTÍCIA S/A (atual denominação de FICTÍCIA VAREJO S/A) e BEATRIZ EXEMPLO NUNES",
                "contra a Recorrente BEATRIZ EXEMPLO NUNES.",
                "contra a Recorrente [NOME OMITIDO].",
            ),
            (
                "FAZENDA PÚBLICA DO DISTRITO FEDERAL e JAIR D. EXEMPLO (Resp. Sol. RUI EXEMPLO SÁ)",
                "Jair D. Exemplo e Rui Exemplo Sá, da Fazenda Pública do Distrito Federal",
                "[NOME OMITIDO] e [NOME OMITIDO], da Fazenda Pública do Distrito Federal",
            ),
            (
                "HERDEIROS DE BELTRANA EXEMPLO E OUTROS",
                "de Beltrana Exemplo, com celulares e outros eletrônicos",
                "de [NOME OMITIDO], com celulares e outros eletrônicos",
            ),
            (
                "SICRANA EXEMPLO DE CUJUS TITO EXEMPLO BRAGA",
                "os bens de TITO EXEMPLO BRAGA",
                "os bens de [NOME OMITIDO]",
            ),
            (
                "SICRANO EXEMPLO - OTÁVIO EXEMPLO LAGO",
                "o falecido OTÁVIO EXEMPLO LAGO",
                "o falecido [NOME OMITIDO]",
            ),
            (
                "ANA EXEMPLO LIMA, representada por JAIR EXEMPLO ROCHA",
                "ANA EXEMPLO LIMA e JAIR EXEMPLO ROCHA",
                "[NOME OMITIDO] e [NOME OMITIDO]",
            ),
            // O empresário individual tem o nome da pessoa.
            (
                "FICTÍCIA ALIMENTOS LTDA (atual denominação de Lúcia Exemplo Teles - ME)",
                "a sucedida LUCIA EXEMPLO TELES ME",
                "a sucedida [NOME OMITIDO] ME",
            ),
            (
                "Fulana Motors Comércio e Administração de Veículos Ltda e Ivan Exemplo Moura - EPP",
                "a Administração de Veículos Ltda e o sujeito passivo (IVAN EXEMPLO MOURA - EPP)",
                "a Administração de Veículos Ltda e o sujeito passivo ([NOME OMITIDO] - EPP)",
            ),
            (
                "JOSÉ EXEMPLO DE SOUZA-ME",
                "A empresa José Exemplo de Souza vendeu",
                "A empresa [NOME OMITIDO] vendeu",
            ),
            (
                "JOSÉ EXEMPLO DE SOUZA 01234567890",
                "a autuada JOSÉ EXEMPLO DE SOUZA 01234567890 não emitiu",
                "a autuada [NOME OMITIDO] não emitiu",
            ),
        ];
        for (valor, texto, esperado) in casos {
            assert_eq!(limpo(valor, texto), esperado);
        }
    }

    #[test]
    fn o_que_nao_e_nome_de_pessoa_fica_no_texto() {
        for (valor, texto) in [
            // O "e" de dentro do nome da entidade não separa dois nomes.
            (
                "SINDICATO DOS EXEMPLOS DE FORTALEZA E REGIÃO METROPOLITANA",
                "o SINDICATO DOS EXEMPLOS DE FORTALEZA E REGIÃO METROPOLITANA",
            ),
            (
                "INSTITUIÇÃO FICTÍCIA DE EDUCAÇÃO E ASSISTÊNCIA SOCIAL",
                "LEI ORGÂNICA DA ASSISTÊNCIA SOCIAL",
            ),
            (
                "FICTÍCIA S.A - EM RECUPERAÇÃO JUDICIAL",
                "a FICTÍCIA S.A, em recuperação judicial,",
            ),
            (
                "Companhia Exemplo do Distrito Federal - METRÔ-DF",
                "prerrogativas da Fazenda Pública ao METRÔ-DF",
            ),
            ("Pleno do TARF", "Acorda o Pleno do TARF, à unanimidade,"),
            ("Não identificado.", "PAGAMENTO NÃO IDENTIFICADO. MULTA."),
            (
                "Comunidade Exemplo do Núcleo - Assistência Social - CEN",
                "entidade beneficente de assistência social",
            ),
            (
                "Secretaria da Receita",
                "apresentado à Secretaria da Receita Federal",
            ),
            // O sobrenome ou o fim do nome do conselheiro, iguais aos de uma parte.
            (
                "AMARO DOS EXEMPLOS JÚNIOR",
                "o Conselheiro Marcos dos Exemplos Júnior",
            ),
            ("ANA EXEMPLO", "a Conselheira Juliana Exemplo"),
            // Uma palavra só não é um nome completo.
            (
                "VIA FICTÍCIA S/A - Solidária a EXEMPLO",
                "por exemplo, a multa",
            ),
            (
                "JAIR EXEMPLO ROCHA e MAGAZINE LUIZA",
                "No tocante à MAGAZINE LUIZA S.A, a multa",
            ),
            (
                "null",
                "do contribuinte FICTÍCIA MOTORES LTDA e do contribuinte Substituto Tributário",
            ),
        ] {
            assert_eq!(limpo(valor, texto), texto);
        }
    }

    #[test]
    fn a_pessoa_que_so_o_texto_nomeia_tambem_sai() {
        for (texto, esperado) in [
            (
                "refere-se a outro contribuinte Sr. Ciro E. Exemplo, documento este que",
                "refere-se a outro contribuinte Sr. [NOME OMITIDO], documento este que",
            ),
            (
                "à pessoa física autuada (DALVA EXEMPLO), e à pessoa física solidária (Caio Exemplo dos Anjos), bem",
                "à pessoa física autuada ([NOME OMITIDO]), e à pessoa física solidária ([NOME OMITIDO]), bem",
            ),
        ] {
            assert_eq!(limpo("null", texto), esperado);
        }
    }

    #[test]
    fn a_placa_do_veiculo_sai_do_texto() {
        for (texto, esperado) in [
            (
                "do veículo de placa ABC-1234, com fulcro",
                "do veículo de placa [PLACA OMITIDA], com fulcro",
            ),
            (
                "ao veículo de Placa nº ABC1D23, exercício 2022",
                "ao veículo de Placa nº [PLACA OMITIDA], exercício 2022",
            ),
        ] {
            assert_eq!(limpo("null", texto), esperado);
        }
        // Uma lei, um código e a placa de um jazigo não são a placa de um veículo.
        let texto =
            "LEI 4567. NCM 8703. RECEITAS DE SERVIÇOS (PLACAS VENDIDAS COMO PARTE DE JAZIGOS)";
        assert_eq!(limpo("null", texto), texto);
    }

    #[test]
    fn o_numero_da_carteira_de_identidade_sai_do_texto() {
        for (texto, esperado) in [
            (
                "RG - 1234567, SSP/XX, condutor",
                "RG - [RG omitido], SSP/XX, condutor",
            ),
            (
                "RG: 1.234.567 SSP-XX Emissão: 1/1/2011",
                "RG: [RG omitido] SSP-XX Emissão: 1/1/2011",
            ),
            (
                "portador do\nRG n.º 123456, funcionário",
                "portador do\nRG n.º [RG omitido], funcionário",
            ),
            (
                "portadora da Carteira de Identidade n. 1234567-6-SESEG, de",
                "portadora da Carteira de Identidade n. [RG omitido]-SESEG, de",
            ),
            (
                "Cédula de\nIdentidade (RG) nº 12.345.678-X.",
                "Cédula de\nIdentidade (RG) nº [RG omitido].",
            ),
            (
                "documento de identidade n° 1234567 e título de identidade 1234567",
                "documento de identidade n° [RG omitido] e título de identidade [RG omitido]",
            ),
        ] {
            assert_eq!(limpo("null", texto), esperado);
        }
        // A repercussão geral no STF, o agravo regimental e o documento sem número.
        for texto in [
            "o RE-RG 123.456, o ARE-RG nº 1.234.567 e o RE (RG) 123.456",
            "o RE 123.456 RG e o ARE 1234567 RG/XX",
            "no Tema RG 1.234, na RG 1.234 e no tema RG nº 123.456",
            "AG.RG. NO RESP 123.456/XX, AG.RG. 123.456",
            "Requerimento; RG; NF-e n. 123456",
            "por falta de identidade. 1234567",
        ] {
            assert_eq!(limpo("null", texto), texto);
        }
    }

    #[test]
    fn a_empresa_e_o_estado_das_linhas_das_partes_ficam() {
        for (valor, texto) in [
            // Sem barra nem ponto, abreviada e colada, como as listas dos estados escrevem.
            ("FICTICIA SA", "a FICTICIA SA recorreu"),
            (
                "FICTICIA DISTRIBUICAO S A.",
                "a FICTICIA DISTRIBUICAO S A recorreu",
            ),
            (
                "PESCA FICTICIA IND E COM DE PESCADOS LTDA",
                "a PESCA FICTICIA IND E COM DE PESCADOS LTDA",
            ),
            (
                "FICTICIA COMERCIALIMPORTADORAEEXPORTADORALTDA",
                "a FICTICIA COMERCIALIMPORTADORAEEXPORTADORALTDA",
            ),
            ("CERVEJARIA FICTICIA", "a CERVEJARIA FICTICIA"),
            // O Estado, em cada jeito de escrever.
            ("FAZENDA PÚBLICA ESTADUAL", "a FAZENDA PÚBLICA ESTADUAL"),
            ("FAZ. PÚB. ESTADUAL", "a FAZ. PÚB. ESTADUAL"),
            ("Fazenda Pública do Estado de Goiás", "o Estado de Goiás"),
            ("2ª INSTÂNCIA/TATE/SEFIN", "a 2ª INSTÂNCIA/TATE/SEFIN"),
            ("F. P. E.", "a F. P. E."),
            ("F. P. ESTADUAL", "a F. P. ESTADUAL"),
            // A linha do texto que começa como a de uma parte.
            (
                "por ser tempestivo o Recurso Especial",
                "por ser tempestivo o Recurso Especial",
            ),
        ] {
            assert_eq!(limpo(valor, texto), texto);
        }
    }

    #[test]
    fn a_pessoa_ao_lado_da_empresa_ou_do_estado_sai() {
        for (valor, texto, esperado) in [
            (
                "ESTADO DE GOIÁS E FULANO DE TAL EXEMPLO",
                "o Estado de Goiás e Fulano de Tal Exemplo",
                "o Estado de Goiás e [NOME OMITIDO]",
            ),
            (
                "FAZ. PÚB. ESTADUAL E FULANO DE TAL EXEMPLO",
                "a FAZ. PÚB. ESTADUAL e Fulano de Tal Exemplo",
                "a FAZ. PÚB. ESTADUAL e [NOME OMITIDO]",
            ),
            (
                "SUPERMERCADO FICTICIO SA E BELTRANA EXEMPLO LUZ",
                "o SUPERMERCADO FICTICIO SA e BELTRANA EXEMPLO LUZ",
                "o SUPERMERCADO FICTICIO SA e [NOME OMITIDO]",
            ),
            (
                "FICTICIA LTDA - SOLIDÁRIOS: CAIO EXEMPLO LAGO, ANA EXEMPLO PAZ",
                "a exclusão de Caio Exemplo Lago e Ana Exemplo Paz",
                "a exclusão de [NOME OMITIDO] e [NOME OMITIDO]",
            ),
            // O CPF que o coletor já mascarou não faz parte do nome.
            (
                "GIL EXEMPLO SERPA [CPF omitido]",
                "GIL EXEMPLO SERPA não informou o CPF [CPF omitido]",
                "[NOME OMITIDO] não informou o CPF [CPF omitido]",
            ),
            // O "e" de dentro do nome, e o nome sem o que vem depois do "e".
            (
                "RUI EXEMPLO DA COSTA E SILVA",
                "Rui Exemplo da Costa e Silva, ou Rui Exemplo da Costa",
                "[NOME OMITIDO], ou [NOME OMITIDO]",
            ),
            // As iniciais que o "de" e o "a" engolem.
            (
                "JOSÉ A. E. EXEMPLO",
                "o José A. E. Exemplo",
                "o [NOME OMITIDO]",
            ),
        ] {
            assert_eq!(limpo(valor, texto), esperado);
        }
    }

    #[test]
    fn quem_o_texto_apresenta_sai() {
        for (texto, esperado) in [
            (
                "a responsabilidade do sócio administrador Sr. Fulano de Tal Exemplo e da sócia Beltrana Exemplo.",
                "a responsabilidade do sócio administrador Sr. [NOME OMITIDO] e da sócia [NOME OMITIDO].",
            ),
            (
                "aos sócios Fulano de Tal, CPF (...), Beltrano Exemplo, CPF (...) e Sicrana Exemplo Luz, CPF (...)",
                "aos sócios [NOME OMITIDO], CPF (...), [NOME OMITIDO], CPF (...) e [NOME OMITIDO], CPF (...)",
            ),
            (
                "solidária dos Srs. Fulano de Tal, Caio Exemplo da Costa e Silva e Ana Exemplo. Infração",
                "solidária dos Srs. [NOME OMITIDO], [NOME OMITIDO] e [NOME OMITIDO]. Infração",
            ),
            // O nome depois sai mesmo sem quem o apresente, com outra caixa e outro acento.
            (
                "do contabilista Cecília Exemplo Vaz. A defesa de CECILIA EXEMPLO VAZ",
                "do contabilista [NOME OMITIDO]. A defesa de [NOME OMITIDO]",
            ),
            (
                "em nome do advogado Dr. Hugo Exemplo Sá, inscrito na OAB/XX sob o nº 1",
                "em nome do advogado Dr. [NOME OMITIDO], inscrito na OAB/XX sob o nº 1",
            ),
            (
                "pela Dra. Lara Exemplo Reis – OAB/XX nº 1",
                "pela Dra. [NOME OMITIDO] – OAB/XX nº 1",
            ),
            (
                "Advogado: Sr.º HUGO EXEMPLO SÁ, inscrito\nRepartição Preparadora: X",
                "Advogado: Sr.º [NOME OMITIDO], inscrito\nRepartição Preparadora: X",
            ),
            // A linha seguinte é outro rótulo.
            (
                "Advogado: HUGO EXEMPLO SÁ\nConselheiro relator: NILO EXEMPLO SERPA\nVoto de HUGO EXEMPLO SÁ",
                "Advogado: [NOME OMITIDO]\nConselheiro relator: NILO EXEMPLO SERPA\nVoto de [NOME OMITIDO]",
            ),
            (
                "SOLIDÁRIO : HUGO EXEMPLO SÁ\nÓRGÃO JULGADOR : 1ª Câmara",
                "SOLIDÁRIO : [NOME OMITIDO]\nÓRGÃO JULGADOR : 1ª Câmara",
            ),
            (
                "contra FULANO DE TAL EXEMPLO, CPF nº [CPF omitido], doador",
                "contra [NOME OMITIDO], CPF nº [CPF omitido], doador",
            ),
            (
                "a pessoa física Maria Exemplo Luz, e o inventário de Tito Exemplo Braga",
                "a pessoa física [NOME OMITIDO], e o inventário de [NOME OMITIDO]",
            ),
            (
                "o produtor rural Caio\nExemplo Lago (fl. 2) vendeu",
                "o produtor rural [NOME OMITIDO] (fl. 2) vendeu",
            ),
        ] {
            assert_eq!(limpo("", texto), esperado);
        }
    }

    #[test]
    fn quem_fala_pelo_estado_o_autor_citado_e_a_lei_ficam() {
        for texto in [
            "o Sr. Conselheiro Fulano de Tal pediu vista",
            "os Cons. Srs. Fulano de Tal, Beltrano Exemplo e Sicrano Exemplo votaram",
            "Os Srs. Ministros Fulano de Tal, Beltrano Exemplo e Sicrano Exemplo votaram com o Sr. Ministro Relator",
            "o voto vencido do relator (Sr. Fulano de Tal)",
            "o parecer do Procurador do Estado, Dr. Fulano de Tal",
            "o Auditor Fiscal de Tributos Estaduais, Sr. Fulano de Tal, relata",
            "ouvido o Sr. Fulano de Tal, Auditor Fiscal, matrícula 1",
            // O cargo em outro lugar do texto.
            "o Sr. Fulano de Tal informou. Assina:\nFULANO DE TAL\nJulgador de Primeira Instância",
            "na lição de Hugo Exemplo Machado (Curso de Direito Tributário)",
            "(REsp 1.000/XX, Rel. Min. Fulano de Tal, Primeira Turma)",
            "a Lei Fulano de Tal, o Código Tributário Nacional e a Fazenda Pública",
        ] {
            assert_eq!(limpo("", texto), texto);
        }
    }

    /// Os jeitos de apresentar achados nas coleções: sem o ponto, com o grau e com a letra ordinal.
    #[test]
    fn quem_o_tratamento_sem_ponto_ou_o_produtor_apresentam_sai() {
        for (texto, esperado) in [
            (
                "o Sr Fulano de Tal intermediou as vendas",
                "o Sr [NOME OMITIDO] intermediou as vendas",
            ),
            (
                "cópia da CNH do Sr° FULANO DE TAL; ",
                "cópia da CNH do Sr° [NOME OMITIDO]; ",
            ),
            (
                "recebera da Srª Beltrana Exemplo a mercadoria",
                "recebera da Srª [NOME OMITIDO] a mercadoria",
            ),
            (
                "a favor do produtor FULANO DE TAL, o qual",
                "a favor do produtor [NOME OMITIDO], o qual",
            ),
            // O "e Sr" não faz parte do primeiro nome.
            (
                "solidária da Srª Beltrana Exemplo e Sr. Fulano de Tal. Infração",
                "solidária da Srª [NOME OMITIDO] e Sr. [NOME OMITIDO]. Infração",
            ),
        ] {
            assert_eq!(limpo("", texto), esperado);
        }
    }

    #[test]
    fn a_autoridade_apresentada_pelo_tratamento_fica() {
        for texto in [
            "contato com um Auditor responsável o Sr. Fulano de Tal; d)",
            "a julgador monocrático Sr. FULANO DE TAL verifica",
            "o eminente julgador desta Câmara, Sr. Fulano de Tal, no documento",
            "o Julgador de Primeira Instancia, sr. Fulano de Tal, expõe",
            "pela Conselheira da Primeira Câmara de Recursos Fiscais Sra. Beltrana Exemplo, conforme",
            "A relatora, Srª Beltrana Exemplo vota pela procedência",
            "Auditor Fiscal Srº.\nFulano de Tal com a chefia",
            "o Exm°. Sr°. Fulano de Tal, pois entendia",
            "pelo Sr. Fulano de Tal - AFTE/XX",
            "em 1º.2.2021, sr. Fulano de Tal (matrícula 1), decidiu",
            // A lista de cargos no plural, com o nome apresentado em outro lugar do texto.
            "aos auditores Fulano de Tal e Beltrana Exemplo. A Sra. Beltrana Exemplo informou",
            "os julgadores Fulano de Tal Exemplo da Silva Fictício, Sicrano Exemplo dos Santos Fictício e Beltrana \
             Exemplo. A Sra. Beltrana Exemplo votou",
        ] {
            assert_eq!(limpo("", texto), texto);
        }
        // O rótulo da parte depois do cargo, e quem não está na lista.
        for (texto, esperado) in [
            (
                "Auditor Fiscal\nResponsável: Sr. Fulano de Tal",
                "Auditor Fiscal\nResponsável: Sr. [NOME OMITIDO]",
            ),
            (
                "o domicílio fiscal do responsável, Sr. Fulano de Tal",
                "o domicílio fiscal do responsável, Sr. [NOME OMITIDO]",
            ),
            (
                "os auditores Sicrano Exemplo, Caio Exemplo e o Sr. Fulano de Tal, sócio",
                "os auditores Sicrano Exemplo, Caio Exemplo e o Sr. [NOME OMITIDO], sócio",
            ),
        ] {
            assert_eq!(limpo("", texto), esperado);
        }
    }

    /// As palavras que só as coleções mostraram: o nome da empresa que não tem nenhuma outra.
    #[test]
    fn a_palavra_de_empresa_mantem_o_nome() {
        for palavra in [
            "Foods",
            "Café",
            "Cereais",
            "Cerealista",
            "Agrícola",
            "Agro",
            "Agronegócios",
            "Consultoria",
            "Assessoria",
            "Panificadora",
            "Nutrição",
            "Metais",
            "Parts",
            "Peças",
            "Bar",
            "Posto",
            "Doces",
            "Express",
            "Hiper",
            "Magazine",
            "Gás",
            "Suprimentos",
            "Participações",
            "Nordeste",
            "Tecnologia",
            "Franchising",
            "Borracha",
            "Fibras",
            "Armazenadora",
            "Fundo",
            "Correios",
            "ICMS",
            "Fiscalização",
            "Telecom",
            "Telecomunicações",
            "Viação",
            "Mineração",
            "Avícola",
            "Hotel",
            "Perfumaria",
            "Cosméticos",
            "Pneus",
            "Recebedoria",
            "Executiva",
            "Pública",
            "Obrigação",
            "Contribuição",
            "Apresentação",
            "Execução",
            "Ementa",
            "Baixada",
            "Conectividade",
            "Energias",
            "no Brasil",
            "Energisa",
            "Fretamento",
            "Térmicos",
            "Pronta",
            "Keijo",
            "Refrigeradores",
            "Condicionado",
            "Convention",
            "Esgotos",
            "Locação",
            "Loc.",
            "Laboratorial",
            "Cerâmicos",
            "Metropolitana",
            "Acessórios",
            "Empresarial",
            "Industrial",
            "Comerciais",
            "Indl.",
            "Distrib.",
            "Impor.",
            "Equip.",
            "Ltd",
        ] {
            let texto = format!("o solidário Fictícia {palavra} Exemplo recorreu");
            assert_eq!(limpo(&format!("Fictícia {palavra} Exemplo"), &texto), texto);
        }
        // O ramo no começo é de uma empresa; no fim, vem depois do nome do dono.
        for ramo in ["ARMAZÉM", "CASA", "MERCEARIA", "TINTAS", "PB"] {
            let nome = format!("{ramo} EXEMPLO FICTÍCIO");
            assert_eq!(limpo(&nome, &nome), nome);
            let nome = format!("FULANO DE TAL {ramo}");
            assert_eq!(limpo(&nome, &nome), NOME_OMITIDO);
        }
    }

    /// A linha das partes não diz onde acaba a empresa e começa a pessoa: na dúvida, o nome sai.
    #[test]
    fn a_pessoa_que_divide_a_linha_com_a_empresa_sai() {
        for (valor, nome) in [
            (
                "FICTÍCIA LTDA - CAIO EXEMPLO LAGO - VIA EXEMPLO LTDA",
                "CAIO EXEMPLO LAGO",
            ),
            (
                "NILO SERPA E CAIO EXEMPLO LAGO E VIA EXEMPLO LTDA",
                "CAIO EXEMPLO LAGO",
            ),
            ("JOSÉ DA SILVA E VIA FICTÍCIA LTDA", "JOSÉ DA SILVA"),
            ("JOSÉ DA SILVA E OUTROS - VIA FICTÍCIA S/A", "JOSÉ DA SILVA"),
            ("NILO SERPA E FICTÍCIA COMERCIO LTDA", "NILO SERPA"),
            (
                "FULANO DE TAL EXEMPLO E COMÉRCIO DE ALIMENTOS FICTÍCIA LTDA",
                "FULANO DE TAL EXEMPLO",
            ),
            (
                "FICTÍCIA FOODS E FULANO DE TAL EXEMPLO",
                "FULANO DE TAL EXEMPLO",
            ),
            ("POSTO FICTÍCIO e NILO SERPA", "NILO SERPA"),
            (
                "FICTÍCIA TRANSPORTES E FULANO DA COSTA E SILVA",
                "FULANO DA COSTA E SILVA",
            ),
        ] {
            assert_eq!(
                limpo(valor, &format!("a exclusão de {nome}")),
                "a exclusão de [NOME OMITIDO]"
            );
        }
        // A que dá o nome à empresa sai, e o resto do nome fica.
        for (valor, esperado) in [
            ("NILO SERPA E CIA LTDA", "[NOME OMITIDO] E CIA LTDA"),
            ("NILO SERPA E FILHOS LTDA", "[NOME OMITIDO] E FILHOS LTDA"),
        ] {
            assert_eq!(limpo(valor, valor), esperado);
        }
        // O "e" de dentro do nome da empresa, e o nome novo dela.
        for (valor, texto) in [
            (
                "FICTÍCIA COMÉRCIO E VARIEDADES E PRESENTES",
                "a FICTÍCIA COMÉRCIO E VARIEDADES E PRESENTES",
            ),
            (
                "FICTÍCIA PETRÓLEO LTDA (NOVA RAZÃO SOCIAL - EXEMPLO ENERGIA S/A)",
                "a FICTÍCIA PETRÓLEO LTDA (Nova Razão Social: EXEMPLO ENERGIA S/A)",
            ),
        ] {
            assert_eq!(limpo(valor, texto), texto);
        }
    }

    #[test]
    fn quem_o_papel_ou_o_cpf_apresentam_sai() {
        for (texto, esperado) in [
            (
                "pertencentes ao Sr, Fulano de Tal, foi",
                "pertencentes ao Sr, [NOME OMITIDO], foi",
            ),
            (
                "são Fulano Exemplo de Tal (C.P.F. nº 1) e",
                "são [NOME OMITIDO] (C.P.F. nº 1) e",
            ),
            (
                "como emitente FULANO DE TAL E OUTROS, CPF nº 1",
                "como emitente [NOME OMITIDO] E OUTROS, CPF nº 1",
            ),
            (
                "em nome do Sócio Fulano de Tal, com data",
                "em nome do Sócio [NOME OMITIDO], com data",
            ),
            (
                "para o Senhor Contador Fulano de Tal, porém",
                "para o Senhor Contador [NOME OMITIDO], porém",
            ),
            // A palavra de um cargo que aqui não é um cargo.
            (
                "representada pelo seu procurador Fulano de Tal. Em seguida",
                "representada pelo seu procurador [NOME OMITIDO]. Em seguida",
            ),
            (
                "representante e procurador: FULANO DE TAL -\nCPF nº 1",
                "representante e procurador: [NOME OMITIDO] -\nCPF nº 1",
            ),
            (
                "pelos autuantes, o senhor Fulano de Tal, CPF 1, irmão",
                "pelos autuantes, o senhor [NOME OMITIDO], CPF 1, irmão",
            ),
            (
                "O destinatário da nota fiscal, Fulano de Tal, era funcionário. O Sr. FULANO DE TAL assinou",
                "O destinatário da nota fiscal, [NOME OMITIDO], era funcionário. O Sr. [NOME OMITIDO] assinou",
            ),
        ] {
            assert_eq!(limpo("", texto), esperado);
        }
        for texto in [
            "PROCURADOR: Fulano de Tal (OAB/XX 1).",
            "o Procurador do Estado, Dr. Fulano de Tal, OAB/XX 1",
            "MALHA FISCAL DIMP VERSUS CPF DE SÓCIOS",
            "CONTADOR OU ORGANIZAÇÃO CONTÁBIL\nC.P.F / C.N.P.J Nr. CRC:",
        ] {
            assert_eq!(limpo("", texto), texto);
        }
    }

    #[test]
    fn o_paragrafo_que_comeca_como_a_linha_de_uma_parte_nao_da_nomes() {
        let texto = "a própria embargante, na Infração nº 1, disse que a nota fiscal foi emitida com erro de forma, uma \
                     vez que a lei anterior, em regra, ainda valia para aquele período, ou seja, antes da mudança que veio depois";
        assert_eq!(limpo(texto, texto), texto);
    }

    #[test]
    fn a_expressao_escrita_como_nome_fica() {
        for texto in [
            "declaração da pessoa física Ano Base 2015",
            "Em nome da Verdade Material, solicito",
            "em nome do ESTABELECIMENTO DEPOSITANTE, sem destaque",
            "o Inventário do Estoque Inicial e Final e o inventário da Fictícia Matriz",
            "documentos do motorista, Requerimento de Fiel Depositário",
            "pelo sócio, CONFORME REQUERIDO NA FL. 1",
            "o Sr. Fictício, residente na Rua X, em nome de Bairro Exemplo",
            "o advogado, Cópia Carteira",
            "pessoa física, produtor rural, CNAE PRINCIPAL: 1",
            "o motorista, Placa do Veículo",
            "Pessoa física Produto Exemplo CPF",
            "Sócios Administradores Contabilista",
            "o sócio, Tem Fabricação de Azulejos",
            "AOS SRS\n\nNosso Número: 1",
            "O SR. FULANO HAVIA SE CONFUNDIDO",
            "O SR FULANO AFIRMOU E A SRA BELTRANA CONFIRMOU AS HIPÓTESES",
        ] {
            assert_eq!(limpo("", texto), texto);
        }
        // Tais também é nome, e Verdade e Bairro, sobrenome.
        for nome in [
            "Maria Tais Exemplo da Silva",
            "Fulana Verdade da Silva",
            "Fulana Bairro da Silva",
        ] {
            assert_eq!(
                limpo("", &format!("a sócia {nome} comprou")),
                "a sócia [NOME OMITIDO] comprou"
            );
        }
        for depois in ["TAIS NOTAS ACOMPANHAM A CARGA", "CONDUZINDO O VEÍCULO"] {
            assert_eq!(
                limpo("", &format!("O SR. FULANO DE TAL, {depois}")),
                format!("O SR. [NOME OMITIDO], {depois}")
            );
        }
        // O rótulo escrito antes do nome fica, e o nome sai.
        for rotulo in ["CNH MOTORISTA", "DESTINATÁRIO", "DOADO A", "EFETUADA A"] {
            assert_eq!(
                limpo("", &format!("{rotulo} FULANO DE TAL, CPF nº 1")),
                format!("{rotulo} [NOME OMITIDO], CPF nº 1")
            );
        }
    }

    #[test]
    fn a_expressao_ao_lado_de_quem_apresenta_fica() {
        for texto in [
            "inscrito no Cadastro de Pessoas Físicas (CPF)",
            "o Sr. Sujeito Passivo foi intimado",
            "AQUISIÇÃO POR PESSOA FÍSICA EMPRESÁRIO INDIVIDUAL. IDENTIFICAÇÃO POR CPF",
            "OBRIGAÇÃO ACESSÓRIA. OMISSÃO DE INFORMAÇÃO DO CPF",
            "o Contador Geral de Operação do equipamento",
            "a exclusão da solidária FICTÍCIA PLUS S/A, e da sócia Fictícia Exemplo Ltda",
            "a solidária Exemplo Representação e Comércio de Bijuterias",
            "a solidária FICTÍCIA EXEMPLO EM INFORMAÇÕES LTDA",
            "o solidário Adquirente do Veículo",
        ] {
            assert_eq!(limpo("", texto), texto);
        }
    }

    #[test]
    fn quem_um_trecho_apresenta_sai_do_outro() {
        let corpo = "a exclusão do sócio Fulano de Tal Exemplo, por falta de provas";
        assert_eq!(
            sem_dados_pessoais(
                "SOLIDARIEDADE DE FULANO DE TAL EXEMPLO AFASTADA.",
                &pessoas_do_texto(corpo)
            ),
            "SOLIDARIEDADE DE [NOME OMITIDO] AFASTADA."
        );
    }

    /// Os casos de todos os coletores que tinham uma cópia da regra.
    #[test]
    fn o_cpf_sai_em_qualquer_forma() {
        for (texto, esperado) in [
            ("CPF n. 111.222.333-44.", "CPF n. [CPF omitido]."),
            // Com pontos e hífen é CPF mesmo com um dígito digitado errado, e mesmo partido no fim da linha.
            ("CPF nº 123.456.789-00,", "CPF nº [CPF omitido],"),
            ("CPF nº 123.456.789-\n   00,", "CPF nº [CPF omitido],"),
            ("CPF 111.222.333-\n     44,foi", "CPF [CPF omitido],foi"),
            ("CPF nº 111.222.333 – 44,", "CPF nº [CPF omitido],"),
            (
                "CPF 111.222.333-44, 111.222.333-55",
                "CPF [CPF omitido], [CPF omitido]",
            ),
            ("Sr. Fulano.123.456.789 - 09", "Sr. Fulano.[CPF omitido]"),
            // Com outro separador ou sem nenhum, só com os dígitos verificadores certos.
            ("CPF 123456789-09,", "CPF [CPF omitido],"),
            ("CPF 123.456.789/09,", "CPF [CPF omitido],"),
            ("CPF 123.456.789.09,", "CPF [CPF omitido],"),
            ("CPF 123.456.789 09,", "CPF [CPF omitido],"),
            ("CPF 123.456.789–09,", "CPF [CPF omitido],"),
            (
                "CPF 123.456789-09 e 123456.789-09",
                "CPF [CPF omitido] e [CPF omitido]",
            ),
            ("CPF 123.456.789-09e outro", "CPF [CPF omitido]e outro"),
            ("CPF 123.456.789\n   -09,", "CPF [CPF omitido],"),
            (
                "CPF 111444777-35 e 111.444.777/35",
                "CPF [CPF omitido] e [CPF omitido]",
            ),
            // A razão social da firma individual.
            (
                "contra FULANO DE TAL 11144477735, já",
                "contra FULANO DE TAL [CPF omitido], já",
            ),
            (
                "“FULANO DE TAL 12345678909 (CNPJ",
                "“FULANO DE TAL [CPF omitido] (CNPJ",
            ),
        ] {
            assert_eq!(sem_cpf(texto), esperado);
        }
    }

    #[test]
    fn o_numero_que_nao_e_cpf_fica() {
        for fica in [
            "PROCESSO Nº 12345678909 - e-processo nº 2024.000012345-6",
            "ACÓRDÃO Nº 1/2024 Processo nº 12345678909",
            "o nº 12345678900 não é um CPF",
            "processos 12345678900, 12345678917 e 11111111111",
            "auto 1500000000179, processo 00009.000000/2024-35 e 12345678900",
            "chave 5111444777350000",
            "chave 2912345678909",
            "chave 123456789-0912",
            "chave 2812345678909000",
            "Auto nº 93300008.09.00000001/2024-00, IE 16.000.000-0, CNPJ 00.000.000/0001-00",
            "CNPJ 12.345.678/0001-90, processo 4010000000011",
            "CNPJ 11.222.333/0001-81",
            "IE 123456789.09",
            "notas 123456789-00 e 123456789/17",
            "protocolo 1.111.444.777-35",
            "protocolo 016000.111.222.333-44",
            "processo 6.123.456.789/09",
            "AIRO 000.046.028.202.051.100-10/2021",
            "auto nº 20212345678",
            "01.01.014101.012345/2019-00",
            "NCM 1234.56.78",
            "R$ 1.606.000.000,00",
        ] {
            assert_eq!(sem_cpf(fica), fica);
        }
    }
}
