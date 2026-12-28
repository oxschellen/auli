//! Acha, confere e marca **CPF**, **CNPJ** e a **chave de nota fiscal**, que traz um CNPJ: a regra única,
//! para o chat e para os coletores.
//!
//! Todo achado diz o que o prova ([`Prova`]) e se é **duvidoso**, isto é, se o mesmo número também
//! pode ser de um processo, de um código ou de um endereço da internet. Quem chama decide o que
//! esconder. Na dúvida, o chat esconde, porque o número sairia para um serviço externo; o documento
//! deixa, porque quem lê não teria como saber o que foi tirado.
//!
//! São duas marcas, que nunca se confundem: `[CPF 1]` nos documentos e `[CPF omitido 1]` na pergunta
//! do chat ([`Marcas`]).
//!
//! Nos padrões o algarismo é `[0-9]`, e não `\d`: entender todo o Unicode deixou um deles cerca de 40
//! vezes mais lento.

use regex::{Captures, Match, Regex};
use std::collections::{BTreeMap, HashMap};
use std::ops::Range;
use std::sync::LazyLock;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tipo {
    Cpf,
    Cnpj,
    /// A chave de acesso de um documento fiscal eletrônico (NF-e, NFC-e, CT-e…): 44 algarismos.
    ChaveNfe,
}

/// O que garante que o número é o que o [`Tipo`] diz, da prova mais forte à mais fraca.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Prova {
    /// Os dígitos verificadores estão certos.
    Digitos,
    /// A pontuação é a oficial, que nada mais usa; os dígitos estão errados (número mal digitado). Na
    /// chave de nota, o tamanho, o começo ou a palavra "chave" antes.
    Forma,
    /// Só a palavra "CPF" ou "CNPJ" logo antes.
    Rotulo,
}

/// Um CPF, um CNPJ ou uma chave no texto: `texto[ini..fim]` é o número, com a pontuação que tiver.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Achado {
    pub tipo: Tipo,
    pub prova: Prova,
    pub ini: usize,
    pub fim: usize,
    /// Também pode ser processo, código ou pedaço de um endereço da internet.
    pub duvidoso: bool,
}

macro_rules! padroes {
    ($($(#[$doc:meta])* $vis:vis $nome:ident = $re:expr;)*) => {
        $($(#[$doc])* $vis static $nome: LazyLock<Regex> =
            LazyLock::new(|| Regex::new($re).expect(concat!("padrão ", stringify!($nome), " é válido")));)*
    };
}

/// O que pode vir entre a palavra e o número sem que ele seja de outra coisa.
macro_rules! ligacao {
    () => {
        r"(?:/MF|\(MF\)|/CPF|/CNPJ|sob|de|nr|n[úu]mero|é|[ \t\r:nºo°.,(\x22–-])*"
    };
}

/// A palavra e o que pode vir entre ela e o número: até 25 caracteres na mesma linha; ou o fim da linha,
/// se entre os dois só houver "/MF sob o nº" e parecidos. Com outra palavra ali, o número é dela:
/// "CNPJ e IE" e, na linha seguinte, a inscrição.
macro_rules! rotulo {
    ($palavra:ident) => {
        concat!(
            r"\b",
            $palavra!(),
            r"\b(?:[^\d\n]{0,25}|",
            ligacao!(),
            r"\n",
            ligacao!(),
            ")"
        )
    };
}

/// O mesmo, sem outra palavra nem na mesma linha: o que vem depois é o CPF ou o CNPJ, tenha a forma que tiver.
macro_rules! rotulo_colado {
    ($palavra:ident) => {
        concat!(
            r"(?i)\b",
            $palavra!(),
            r"\b",
            ligacao!(),
            r"(?:\n",
            ligacao!(),
            ")?"
        )
    };
}

/// As palavras "CPF" e "CNPJ" como os documentos as escrevem: no plural, com pontos ou com as letras trocadas.
macro_rules! cpf {
    () => {
        r"(?:CPFs?|C\.\s?P\.\s?F)"
    };
}
macro_rules! cnpj {
    () => {
        r"(?:CNPJs?|C\.\s?N\.\s?P\.\s?J|CPNJ|CNJP|CGC/MF)"
    };
}

/// O que pode vir entre dois algarismos de uma chave de nota: ela aparece corrida, em grupos de 4, partida
/// na linha e como `43-2601-11.222.333/0001-81-55-001-000.001.234-1-12345678-5`.
macro_rules! junta {
    () => {
        r"[\s./‐‑–−-]{0,3}"
    };
}

padroes! {
    /// No lugar do CNPJ cabem letras (Nota Técnica Conjunta 2025.001). Com menos de 44 algarismos, a chave
    /// mal copiada.
    CHAVE = concat!(
        r"((?:[0-9]", junta!(), r"){6}(?:[0-9A-Za-z]", junta!(), r"){12}(?:[0-9]", junta!(), r"){17,25}[0-9])(?:[^0-9]|$)",
    );
    /// Corrida, com qualquer tamanho.
    CHAVE_CORRIDA = r"[0-9]{6}[0-9A-Za-z]{12}[0-9]{2,}";
    CHAVE_ANTES = r"(?i)\bchaves?\b[^\n]{0,40}$";
    /// O fim de uma chave que, partida na célula de uma tabela, se completou com o dia e o mês da coluna ao
    /// lado: `999.999.999- 999999 05/10` e, depois dela, `/2024`.
    DIA_E_MES = r"\s[0-9]{2}/[0-9]{2}$";
    DEPOIS_O_ANO = r"^/[0-9]{4}";

    /// `11.222.333/0001-81`, com letras ou não, partido na linha ou com qualquer hífen. A filial pode
    /// vir com 3 algarismos, e o número com um zero a mais na frente.
    CNPJ_FORMA = r"0?[0-9A-Za-z]{2}\.[0-9A-Za-z]{3}\.[0-9A-Za-z]{3}\s*/\s*(?:[0-9A-Za-z]{4}|[0-9]{3})\s*[-‐‑–−]\s*[0-9]{2}";
    /// Só até a filial, `11.222.333/0001`: nada mais tem essa forma. Os dois últimos algarismos ficaram noutra
    /// linha ou noutra célula, ou são um a menos ou a mais. A filial começa por zero; o ano de um processo, não.
    CNPJ_CORTADO = r"[0-9]{2}\.[0-9]{3}\.[0-9]{3}\s*/\s*0[0-9]{3}(?:[-‐‑–−](?:[0-9]|[0-9]{3})\b)?";
    /// O que vem depois do hífen quando a célula foi partida: o valor, com um espaço antes, `0001- 45.234,56`, ou
    /// a inscrição estadual, colada, `0001-16.999.999-9`.
    VALOR_AO_LADO = r"^[0-9]{2}[.,][0-9]";
    INSCRICAO_AO_LADO = r"^[0-9]{2}\.[0-9]{3}\.[0-9]{3}\b";
    /// `529.982.247-25`, partido na linha ou com qualquer hífen.
    CPF_FORMA = r"[0-9]{3}\.[0-9]{3}\.[0-9]{3}\s*[-‐‑–−]\s*[0-9]{2}";

    /// O carimbo da assinatura digital, até o fuso da hora: `Assinado de forma digital por … Dados: 2024.03.05
    /// 10:11:12 -03'00'`.
    CARIMBO = r"(?i)\bAssinad[oa]\s+(?:de\s+)?(?:forma\s+)?digital(?s:.{0,2000}?)[-+][0-9]{2}'[0-9]{2}'";
    CPF_PARTIDO = r"\b([0-9]{3}\.?[0-9]{3}\.?[0-9]{3}\s?[-‐‑–−])\s*\n\s*([0-9]{2})\b";

    /// Com barra, mas com os pontos ou o hífen fora do lugar.
    CNPJ_LARGO = r"[0-9]{2}(?:\s?\.\s?)?[0-9]{3}(?:\s?\.\s?)?[0-9]{3}\s?\.?\s*/\s*[0-9]{4}\s*[-‐‑–−.]?\s*[0-9]{2}";
    /// Com outro separador: `529982247-25`, `529.982.247/25`.
    CPF_LARGO = r"(?:[0-9]{3}\s?\.\s?[0-9]{3}(?:\s?\.\s?)?|[0-9]{6}\.)[0-9]{3}(?:\s*[-‐‑–−/]\s*|[. ]?)[0-9]{2}|[0-9]{9}\s*[-‐‑–−/]\s*[0-9]{2}";

    /// Com espaço, ponto, vírgula, barra ou hífen entre as partes, ou sem ele em alguma: `529 982 247 25`.
    CPF_SOLTO = r"(?:[0-9]{3}(?:[.,]|\s?[-‐‑–−/]?\s?)){3}[0-9]{2}";
    CNPJ_SOLTO = r"[0-9]{2}(?:(?:[.,]|\s?[-‐‑–−/]?\s?)[0-9]{3}){2}(?:[.,]|\s?[-‐‑–−/]?\s?)[0-9]{4}(?:[.,]|\s?[-‐‑–−/]?\s?)[0-9]{2}";
    /// O CNPJ com letras, com parte da pontuação ou sem ela: `12ABC345/01DE-35`. Sem espaços, para não
    /// juntar palavras.
    CNPJ_LETRAS = r"[0-9A-Za-z]{2}\.?[0-9A-Za-z]{3}\.?[0-9A-Za-z]{3}[./-]?[0-9A-Za-z]{4}[-/]?[0-9]{2}";

    /// Tudo o que vem corrido: interessam os de 11, os de 14 e os que podem ser uma chave de nota.
    CORRIDO = r"[0-9]+";

    /// Logo depois da palavra, mesmo que o número esteja na linha seguinte, vale o dígito errado, o
    /// espaço no lugar da pontuação e um algarismo a menos, ou a mais na filial.
    CPF_ROTULO = concat!(
        r"(?i)", rotulo!(cpf),
        r"([0-9]{3}[.,\s]?[0-9]{3}[.,\s]?[0-9]{3}\s?[-‐‑–−/.]?\s?[0-9]{2})",
    );
    CNPJ_ROTULO = concat!(
        r"(?i)", rotulo!(cnpj),
        r"(0?[0-9]{2}[.,\s]?[0-9]{3}[.,\s]?[0-9]{3}\s?/?\s?[0-9]{4}\s?[-‐‑–−]?\s?[0-9]{2}",
        r"|0?[0-9]{2}\.[0-9]{2,3}\.?[0-9]{2,3}\s?/\s?[0-9]{3,5}\s?[-‐‑–−]?\s?[0-9]{2})",
    );
    /// Colado à palavra: com algarismos a mais ou a menos, e a pontuação em qualquer lugar. O CPF, de 10 a 12, ou com
    /// três zeros na frente, ou cortado antes dos dois últimos; o CNPJ, de 10 a 17.
    CPF_TORTO = concat!(
        rotulo_colado!(cpf),
        r"((?:000)?[0-9](?:[./‐‑–−-]{0,2}[0-9]){9,11}|[0-9][0-9.]{7,10}-[0-9]{2}|[0-9]{3}\.[0-9]{3}\.[0-9]{3})",
    );
    CNPJ_TORTO = concat!(rotulo_colado!(cnpj), r"([0-9](?:[./‐‑–−-]{0,2}[0-9]){9,16})");
    /// Também com espaços no meio, só com os dígitos certos: `11.2 22.333/0001-81`.
    CPF_ESPACADO = concat!(rotulo_colado!(cpf), r"([0-9](?:[./‐‑–−-]?\s?[0-9]){10})");
    CNPJ_ESPACADO = concat!(rotulo_colado!(cnpj), r"([0-9](?:[./‐‑–−-]?\s?[0-9]){13})");
    /// A inscrição estadual de São Paulo, `111.222.333.444`, e a do Rio Grande do Sul, `111/2223334`.
    INSCRICAO_ESTADUAL = r"^[0-9]{3}(?:(?:\.[0-9]{3}){3}|/[0-9]{7})$";

    /// Entre "CPF" ou "CNPJ" e o número, a palavra de quem o número é.
    DE_OUTRO_DADO = r"(?i)\b(?:tel|telefone|fone|celular|whatsapp|zap|contato|ligar|ligue|renavam|protocolo|proc|processo|guia|GA|GNRE)\b";

    // O que vem antes do número. Terminam em `$`: são lidos no trecho que acaba onde ele começa.
    COM_ROTULO = concat!(r"(?i)(?:", rotulo!(cpf), "|", rotulo!(cnpj), ")$");
    DE_PROCESSO = r"(?i)\b(?:process[oa]s?|PAT|protocolos?|agravos?|recursos?|apela[çc](?:[ãa]o|[õo]es))\b[^\d\n]{0,25}$";
    /// Regime especial, resolução, auto de infração e guias também têm 14 algarismos, e alguns passam
    /// na conta.
    DE_OUTRA_NUMERACAO = r"(?i)\b(?:TTD|diferenciad[oa]|concess[ãa]o|regime\s+especial|resolu[çc][ãa]o|infra[çc][ãa]o|ITCMD|GNRE)\b[^\d]{0,25}$";
    /// A inscrição estadual do DF tem a forma de um CNPJ com 3 algarismos na filial.
    DO_DF = r"(?i)\bCF\s?/\s?DF\b[^\d\n]{0,25}$";

    /// Do começo do endereço da internet até o próximo espaço.
    ENDERECO = r"(?:://|www\.)\S*";

    MARCA = r"\[(CPF|CNPJ|CHAVE_NFE) ([0-9]{1,6})\]";
    /// Com qualquer espaço: o modelo costuma pôr o estreito, U+202F, antes do número, e às vezes um
    /// invisível, U+200B, depois do colchete.
    pub(crate) MARCA_DA_PERGUNTA = r"\[[\s\x{200B}]*(CPF|CNPJ|CHAVE_NFE)[\s\x{200B}]+omitid[oa][\s\x{200B}]+([0-9]{1,6})\]";
}

/// Só os algarismos e as letras do número, em maiúsculas, e sem o zero a mais que alguns põem no CNPJ: na
/// frente, `011.222.333/0001-81`, ou na filial, `11.222.333/00001-81`.
fn limpo(numero: &str) -> String {
    let so = |s: &str| -> String { s.chars().filter(char::is_ascii_alphanumeric).collect() };
    let mut n = so(numero).to_ascii_uppercase();
    let na_filial = numero
        .split_once('/')
        .is_some_and(|(_, d)| so(d).len() == 7);
    let zero = if na_filial { 8 } else { 0 };
    if n.len() == 15 && n.as_bytes()[zero] == b'0' {
        n.remove(zero);
    }
    n
}

/// Quanto vale cada caractere na conta dos dígitos: a letra, o código ASCII menos 48 (IN RFB 2.229/2024).
fn valores(numero: &str) -> Vec<u32> {
    limpo(numero).bytes().map(|b| u32::from(b) - 48).collect()
}

/// O dígito verificador dos que vêm em `d`. Os pesos, da direita para a esquerda, são 2, 3, 4…, e recomeçam
/// depois de `ciclo`.
fn digito(d: &[u32], ciclo: usize) -> u32 {
    let soma: u32 = d
        .iter()
        .rev()
        .enumerate()
        .map(|(i, d)| d * (2 + i % ciclo) as u32)
        .sum();
    soma * 10 % 11 % 10
}

/// Se o dígito verificador da posição `ate` confere com os que vêm antes.
fn confere(d: &[u32], ate: usize, ciclo: usize) -> bool {
    digito(&d[..ate], ciclo) == d[ate]
}

/// O número, só algarismos, com os zeros da frente que faltam ou sem os que sobram.
fn com_os_zeros(tipo: Tipo, numero: &str) -> String {
    let tamanho = if tipo == Tipo::Cpf { 11 } else { 14 };
    format!("{:0>tamanho$}", numero.trim_start_matches('0'))
}

/// Se os dígitos verificadores de um CPF ou de um CNPJ, com ou sem pontuação e letras, estão certos.
pub fn valido(numero: &str) -> bool {
    let d = valores(numero);
    let n = d.len();
    let cpf_com_letra = n == 11 && d.iter().any(|x| *x > 9);
    if !matches!(n, 11 | 14) || cpf_com_letra || d.iter().all(|x| *x == d[0]) {
        return false;
    }
    // Os pesos vão até 11 no CPF e até 9 no CNPJ.
    let ciclo = if n == 11 { 10 } else { 8 };
    confere(&d, n - 2, ciclo) && confere(&d, n - 1, ciclo)
}

/// Se um número sem pontuação começa como uma chave de nota: depois do estado e do ano, o mês e o CNPJ de
/// quem a emitiu, ou o CPF, com três zeros na frente.
fn comeco_de_chave(numero: &str) -> bool {
    let emitente = &numero[6..20];
    ("01"..="12").contains(&&numero[4..6])
        && (valido(emitente) || emitente.strip_prefix("000").is_some_and(valido))
}

/// Os CPF, os CNPJ e as chaves de nota do texto, na ordem em que aparecem, sem sobreposição.
pub fn achar(texto: &str) -> Vec<Achado> {
    let mut leitura = Leitura {
        texto,
        enderecos: ENDERECO.find_iter(texto).map(|m| m.range()).collect(),
        achados: Vec::new(),
    };
    leitura.chaves();
    leitura.forma_oficial();
    leitura.outro_separador();
    leitura.soltos();
    leitura.corridos();
    leitura.depois_do_rotulo();
    leitura.tortos();
    let (mut chaves, numeros): (Vec<_>, Vec<_>) = leitura
        .achados
        .into_iter()
        .partition(|a| a.tipo == Tipo::ChaveNfe);
    let numeros = sem_sobreposicao(numeros);
    // A chave duvidosa não leva um número certo que está dentro dela. Sai antes de as chaves se compararem:
    // a que levou o CPF seguinte venceria a que acaba antes dele.
    chaves.retain(|c| {
        let depois = &numeros[numeros.partition_point(|n| n.ini < c.ini)..];
        let mut dentro = depois.iter().take_while(|n| n.fim <= c.fim);
        !(c.duvidoso && dentro.any(|n| !n.duvidoso))
    });
    com_chaves(numeros, sem_sobreposicao(chaves))
}

/// Junta ao CPF os dois últimos algarismos que caíram na linha seguinte, se a conta fecha, e os pedaços do CPF de
/// quem assinou, que o carimbo da assinatura digital quebra. Para o texto de um PDF, antes de saírem as linhas só
/// com o número da página: sozinhos na linha, sairiam com elas.
pub fn juntar_partidos(texto: &str) -> String {
    CPF_PARTIDO
        .replace_all(&juntar_no_carimbo(texto), |c: &Captures| {
            let junto = format!("{}{}", &c[1], &c[2]);
            if valido(&junto) {
                junto
            } else {
                c[0].to_string()
            }
        })
        .into_owned()
}

/// O carimbo tem duas colunas estreitas, cada uma com o nome e o CPF: `FULANO:5299822`, na linha de baixo
/// `FULANO: 4725` e, às vezes depois da hora, o número inteiro. O CPF vai todo para o lugar do 1º pedaço, que vem
/// depois dos dois-pontos do nome, e os outros pedaços saem.
fn juntar_no_carimbo(texto: &str) -> String {
    let n = |r: &Range<usize>| &texto[r.clone()];
    let mut trocas: BTreeMap<usize, (usize, String)> = BTreeMap::new();
    for m in CARIMBO.find_iter(texto) {
        // As colunas começam até 6 linhas acima do "Assinado" e acabam até 5 abaixo da hora.
        let acima = texto[..m.start()].rmatch_indices('\n').nth(6);
        let abaixo = texto[m.end()..].match_indices('\n').nth(5);
        let ini = acima.map_or(0, |(i, _)| i);
        let fim = abaixo.map_or(texto.len(), |(i, _)| m.end() + i);
        let soltos = soltos(texto, ini..fim);
        let do_nome: Vec<(usize, &Range<usize>)> = soltos
            .iter()
            .enumerate()
            .filter(|(_, p)| texto[..p.start].trim_end_matches(' ').ends_with(':'))
            .collect();
        let inteiros = soltos.iter().map(|p| n(p).to_string());
        let pares = do_nome.iter().flat_map(|(i, p)| {
            let depois = &soltos[i + 1..];
            depois.iter().map(|q| format!("{}{}", n(p), n(q)))
        });
        let cpfs: Vec<String> = inteiros.chain(pares).filter(|c| valido(c)).collect();
        for (i, p) in do_nome {
            for cpf in &cpfs {
                let Some(mut falta) = cpf.strip_prefix(n(p)) else {
                    continue;
                };
                let mut outros = Vec::new();
                for q in &soltos[i + 1..] {
                    if let Some(resto) = falta.strip_prefix(n(q)) {
                        falta = resto;
                        outros.push(q);
                    }
                }
                if falta.is_empty() && !outros.is_empty() {
                    trocas.extend(outros.iter().map(|q| (q.start, (q.end, String::new()))));
                    trocas.insert(p.start, (p.end, cpf.clone()));
                    break;
                }
            }
        }
    }
    let (mut saida, mut feito) = (String::with_capacity(texto.len()), 0);
    for (ini, (fim, novo)) in trocas {
        saida += &texto[feito..ini];
        saida += &novo;
        feito = fim;
    }
    saida + &texto[feito..]
}

/// Os números de um trecho que não são parte de data, hora, processo ou valor.
fn soltos(texto: &str, onde: Range<usize>) -> Vec<Range<usize>> {
    let algarismo = |c: Option<char>| c.is_some_and(|c| c.is_ascii_digit());
    let preso = |c: Option<char>, outro| {
        c.is_some_and(|c| "/-'’".contains(c) || ".,:".contains(c) && algarismo(outro))
    };
    CORRIDO
        .find_iter(&texto[onde.clone()])
        .map(|m| onde.start + m.start()..onde.start + m.end())
        .filter(|r| {
            let mut antes = texto[..r.start].chars().rev();
            let mut depois = texto[r.end..].chars();
            r.len() <= 11
                && !preso(antes.next(), antes.next())
                && !preso(depois.next(), depois.next())
        })
        .collect()
}

/// Se o texto traz um CPF que um documento esconderia.
pub fn tem_cpf(texto: &str) -> bool {
    achar(texto)
        .iter()
        .any(|a| a.tipo == Tipo::Cpf && !a.duvidoso)
}

struct Leitura<'t> {
    texto: &'t str,
    enderecos: Vec<Range<usize>>,
    achados: Vec<Achado>,
}

impl<'t> Leitura<'t> {
    /// O que o padrão acha e `aceita` confirma. Depois de uma recusa a busca recomeça um caractere
    /// adiante, e não no fim do trecho: o número pode começar dentro dele, como em `ramal 123 529 982
    /// 247 25`.
    fn candidatos(&self, re: &Regex, aceita: impl Fn(&Match) -> bool) -> Vec<Match<'t>> {
        let (mut aceitos, mut de) = (Vec::new(), 0);
        while let Some(m) = re.find_at(self.texto, de) {
            if aceita(&m) {
                de = m.end();
                aceitos.push(m);
            } else {
                // Todo padrão começa por um caractere ASCII, de um byte só.
                de = m.start() + 1;
            }
        }
        aceitos
    }

    /// Com o começo de uma chave, vale também a que tem dígito errado ou algarismos a menos. Esta pode
    /// levar o começo da seguinte: a busca recomeça logo depois do CNPJ dela, e, se outra começar ali, a
    /// anterior acaba onde essa começa.
    fn chaves(&mut self) {
        let mut de = 0;
        while let Some(m) = CHAVE.captures_at(self.texto, de).and_then(|c| c.get(1)) {
            if !comeco_de_chave(&limpo(m.as_str())) || !self.inteiro(&m, false) {
                de = m.start() + 1;
                continue;
            }
            if let Some(anterior) = self.achados.last_mut() {
                anterior.fim = anterior.fim.min(m.start());
            }
            let d = valores(m.as_str());
            let com_data =
                DIA_E_MES.is_match(m.as_str()) && DEPOIS_O_ANO.is_match(&self.texto[m.end()..]);
            let certa = d.len() == 44 && confere(&d, 43, 8) && !com_data;
            let prova = if certa { Prova::Digitos } else { Prova::Forma };
            self.por(Tipo::ChaveNfe, prova, &m, !certa);
            de = if certa {
                m.end()
            } else {
                let mut numero = m
                    .as_str()
                    .match_indices(|c: char| c.is_ascii_alphanumeric());
                m.start() + numero.nth(20).expect("tem 36 ou mais").0
            };
        }
    }

    /// Vale com qualquer dígito.
    fn forma_oficial(&mut self) {
        for (re, tipo) in [(&CNPJ_FORMA, Tipo::Cnpj), (&CPF_FORMA, Tipo::Cpf)] {
            for m in self.candidatos(re, |m| self.inteiro(m, false)) {
                let numero = limpo(m.as_str());
                let prova = if valido(&numero) {
                    Prova::Digitos
                } else {
                    Prova::Forma
                };
                // Fica o que a fonte já escondeu, `12.xxx.345/0001-67`, e o zero a mais na frente só vale
                // com os dígitos certos.
                let com_zero = tipo == Tipo::Cnpj && m.as_str().find('.') == Some(3);
                if prova == Prova::Forma && (com_zero || numero.contains("XX")) {
                    continue;
                }
                // Na célula partida de uma tabela, os dois últimos seriam da coluna ao lado: vale o cortado.
                let fim = m.end() - 2;
                let ao_lado = if self.texto[..fim].ends_with(char::is_whitespace) {
                    &VALOR_AO_LADO
                } else {
                    &INSCRICAO_AO_LADO
                };
                if tipo == Tipo::Cnpj
                    && prova == Prova::Forma
                    && ao_lado.is_match(&self.texto[fim..])
                {
                    continue;
                }
                let duvidoso = numero.len() == 13 && DO_DF.is_match(self.antes(&m));
                self.por(tipo, prova, &m, duvidoso);
            }
        }
        // Por último: no empate com o inteiro mal digitado, fica o que entrou antes.
        for m in self.candidatos(&CNPJ_CORTADO, |m| self.inteiro(m, false)) {
            self.por(Tipo::Cnpj, Prova::Forma, &m, false);
        }
    }

    /// Só com os dígitos certos.
    fn outro_separador(&mut self) {
        for (re, tipo) in [(&CNPJ_LARGO, Tipo::Cnpj), (&CPF_LARGO, Tipo::Cpf)] {
            for m in self.candidatos(re, |m| valido(m.as_str()) && self.inteiro(m, true)) {
                let sem_ponto = tipo == Tipo::Cpf && !m.as_str().contains('.');
                let duvidoso = sem_ponto && self.de_processo(&m);
                self.por(tipo, Prova::Digitos, &m, duvidoso);
            }
        }
    }

    /// Só com os dígitos certos, e duvidosos sem o rótulo: pode ser outro código. O corrido também cabe
    /// nestes padrões; se [`Self::corridos`] o der por certo, é isso que vale.
    fn soltos(&mut self) {
        // O de letras não pode ser pedaço de uma palavra.
        let em_palavra = |m: &Match| {
            let letra = |c: Option<char>| c.is_some_and(|c| c.is_ascii_alphanumeric());
            letra(self.texto[..m.start()].chars().next_back())
                || letra(self.texto[m.end()..].chars().next())
        };
        for (re, tipo, com_letras) in [
            (&CPF_SOLTO, Tipo::Cpf, false),
            (&CNPJ_SOLTO, Tipo::Cnpj, false),
            (&CNPJ_LETRAS, Tipo::Cnpj, true),
        ] {
            let aceita = |m: &Match| {
                valido(m.as_str()) && self.inteiro(m, !com_letras) && !(com_letras && em_palavra(m))
            };
            for m in self.candidatos(re, aceita) {
                let duvidoso = !self.com_rotulo(&m);
                if !(duvidoso && de_outra_coisa(m.as_str())) {
                    self.por(tipo, Prova::Digitos, &m, duvidoso);
                }
            }
        }
    }

    /// O CPF e o CNPJ, só com os dígitos certos. A chave de nota também com eles errados, se o tamanho, o
    /// começo ou a palavra antes a denunciar.
    fn corridos(&mut self) {
        // Cada fila uma vez só: experimentar todo começo, numa fila comprida, custaria demais.
        for m in CHAVE_CORRIDA.find_iter(self.texto) {
            if comeco_de_chave(&limpo(m.as_str())) {
                self.por(Tipo::ChaveNfe, Prova::Forma, &m, m.len() < 40);
            }
        }
        for m in CORRIDO.find_iter(self.texto) {
            let n = m.as_str();
            let anunciada = || n.len() >= 40 && CHAVE_ANTES.is_match(self.antes(&m));
            if n.len() == 44 || anunciada() {
                self.por(Tipo::ChaveNfe, Prova::Forma, &m, true);
                continue;
            }
            if !matches!(n.len(), 11 | 14) || !valido(n) || !self.inteiro(&m, false) {
                continue;
            }
            if n.len() == 11 {
                let duvidoso = self.de_processo(&m);
                self.por(Tipo::Cpf, Prova::Digitos, &m, duvidoso);
            } else {
                // Processo de 14 algarismos começa pelo ano; empresa cuja raiz começa por "20" quase
                // sempre tem filial 00xx.
                let parece_ano = n.starts_with("20") && &n[8..10] != "00";
                let duvidoso = self.de_processo(&m)
                    || !self.com_rotulo(&m)
                        && (parece_ano || DE_OUTRA_NUMERACAO.is_match(self.antes(&m)));
                self.por(Tipo::Cnpj, Prova::Digitos, &m, duvidoso);
            }
        }
    }

    /// Vale com qualquer dígito, e com um algarismo a menos, ou a mais na filial. Duvidoso se a palavra de
    /// outro dado estiver entre o rótulo mais perto e ele: `CPF e telefone 51998765432`.
    fn depois_do_rotulo(&mut self) {
        for (re, rotulo, tipo) in [
            (&CPF_ROTULO, "CPF", Tipo::Cpf),
            (&CNPJ_ROTULO, "CNPJ", Tipo::Cnpj),
        ] {
            for c in re.captures_iter(self.texto) {
                let m = c.get(1).expect("o número casa");
                // Com o rótulo na linha de cima, o número pode ser a primeira coluna de uma tabela:
                // `000.123.456 05/10/2024` não é um CPF.
                if self.inteiro(&m, c[0].contains('\n')) {
                    // Em `Qual CPF vai na guia? CPF 12345678900`, o achado começa no primeiro "CPF".
                    let entre = c[0][..c[0].len() - m.len()].to_ascii_uppercase();
                    let entre = entre.rsplit(rotulo).next().unwrap_or_default();
                    self.por(tipo, Prova::Rotulo, &m, DE_OUTRO_DADO.is_match(entre));
                }
            }
        }
    }

    /// Colado ao rótulo, vale o número mal digitado, de qualquer forma. Se o rótulo está na linha de cima, o
    /// número pode ser a primeira coluna de uma tabela: precisa do hífen, da barra ou da conta certa.
    fn tortos(&mut self) {
        for (re, tipo, com_espacos) in [
            // Antes: no empate com o pedaço que vem antes do espaço, fica o que entrou primeiro.
            (&CPF_ESPACADO, Tipo::Cpf, true),
            (&CNPJ_ESPACADO, Tipo::Cnpj, true),
            (&CPF_TORTO, Tipo::Cpf, false),
            (&CNPJ_TORTO, Tipo::Cnpj, false),
        ] {
            for c in re.captures_iter(self.texto) {
                let m = c.get(1).expect("o número casa");
                let certo = valido(&com_os_zeros(tipo, &limpo(m.as_str())));
                let na_linha = !c[0][..c[0].len() - m.len()].contains('\n');
                let com_forma = na_linha || m.as_str().contains(['/', '-', '‐', '‑', '–', '−']);
                let aceito =
                    certo || !com_espacos && com_forma && !INSCRICAO_ESTADUAL.is_match(m.as_str());
                if aceito && self.inteiro(&m, true) {
                    self.por(tipo, Prova::Rotulo, &m, false);
                }
            }
        }
    }

    /// Guarda o achado. O que está num endereço da internet é sempre duvidoso: trocá-lo quebraria o
    /// link.
    fn por(&mut self, tipo: Tipo, prova: Prova, m: &Match, duvidoso: bool) {
        let i = self.enderecos.partition_point(|e| e.start < m.start());
        let em_endereco = i > 0 && m.start() < self.enderecos[i - 1].end;
        self.achados.push(Achado {
            tipo,
            prova,
            ini: m.start(),
            fim: m.end(),
            duvidoso: duvidoso || em_endereco,
        });
    }

    /// Os 120 caracteres antes do número.
    fn antes(&self, m: &Match) -> &'t str {
        let antes = &self.texto[..m.start()];
        let ini = antes.char_indices().rev().nth(119).map_or(0, |(i, _)| i);
        &antes[ini..]
    }

    fn com_rotulo(&self, m: &Match) -> bool {
        COM_ROTULO.is_match(self.antes(m))
    }

    fn de_processo(&self, m: &Match) -> bool {
        DE_PROCESSO.is_match(self.antes(m)) && !self.com_rotulo(m)
    }

    /// Se o número não é pedaço de um maior. O `irregular`, fora da forma oficial, também não pode
    /// encostar em outro: antes, por hífen ou sublinhado; depois, por hífen, barra, ponto ou sublinhado.
    fn inteiro(&self, m: &Match, irregular: bool) -> bool {
        let algarismo = |c: Option<char>| c.is_some_and(|c| c.is_ascii_digit());
        let mut antes = self.texto[..m.start()].chars().rev();
        let mut depois = self.texto[m.end()..].chars();
        let (a1, a2) = (antes.next(), algarismo(antes.next()));
        let (d1, d2) = (depois.next(), algarismo(depois.next()));
        let colado = algarismo(a1) || algarismo(d1) || a1 == Some('.') && a2;
        let encostado =
            matches!(a1, Some('-' | '_')) && a2 || matches!(d1, Some('-' | '/' | '_' | '.')) && d2;
        !colado && !(irregular && encostado)
    }
}

/// Se um número sem rótulo, com os dígitos certos por acaso, é dinheiro, `R$ 529.982.247,25`, ou a
/// linha de uma nota, `02013000 6108 12%`: NCM, CFOP e alíquota. O CFOP nunca começa por 0; a filial,
/// quase sempre.
fn de_outra_coisa(numero: &str) -> bool {
    let linha_de_nota = numero.split_whitespace().map(str::len).eq([8, 4, 2])
        && limpo(numero).as_bytes()[8] != b'0';
    numero.contains(',') || linha_de_nota
}

/// Onde dois se sobrepõem, fica o de prova mais forte; no empate, o que não é duvidoso; depois, o que
/// começa antes.
fn sem_sobreposicao(mut achados: Vec<Achado>) -> Vec<Achado> {
    achados.sort_by_key(|a| (a.prova, a.duvidoso, a.ini));
    let mut fica: BTreeMap<usize, Achado> = BTreeMap::new();
    for a in achados {
        // Os que ficam não se cruzam: só o último a começar antes do fim deste pode cruzar com ele.
        let vizinho = fica.range(..a.fim).next_back();
        if vizinho.is_none_or(|(_, v)| v.fim <= a.ini) {
            fica.insert(a.ini, a);
        }
    }
    fica.into_values().collect()
}

/// Junta as chaves de nota aos CPF e CNPJ. O número que está dentro de uma chave é dela. O que passa de uma das pontas fica, e a chave perde aquela ponta: mal copiada, ela
/// levava o começo de um CPF que vem logo depois.
fn com_chaves(numeros: Vec<Achado>, chaves: Vec<Achado>) -> Vec<Achado> {
    let mut fica: BTreeMap<usize, Achado> = numeros.into_iter().map(|n| (n.ini, n)).collect();
    for mut chave in chaves {
        let cruzam: Vec<Achado> = fica
            .range(..chave.fim)
            .rev()
            .map(|(_, n)| *n)
            .take_while(|n| n.fim > chave.ini)
            .collect();
        for n in cruzam {
            if n.ini < chave.ini {
                chave.ini = n.fim;
            } else if n.fim > chave.fim {
                chave.fim = n.ini;
            } else {
                fica.remove(&n.ini);
            }
        }
        fica.insert(chave.ini, chave);
    }
    fica.into_values().collect()
}

/// As marcas de um documento, ou de uma pergunta. O mesmo número, com qualquer pontuação, tem sempre a
/// mesma marca.
///
/// Num documento, um `Marcas` só para todos os campos, e o [`Marcas::fechar`] no fim. O trecho que ainda
/// vai ser cortado, resumido ou lido por outra regra passa antes por [`Marcas::tirar`]: o número partido
/// ao meio não se acha mais. **Nunca persistir:** guarda os números.
#[derive(Default)]
pub struct Marcas {
    /// Os números já vistos de cada [`Tipo`], sem pontuação, e a posição de cada um.
    vistos: [HashMap<String, usize>; 3],
    /// De onde cada conta parte.
    base: [usize; 3],
    da_pergunta: bool,
}

impl Marcas {
    /// As marcas de uma pergunta do chat, `[CPF omitido 1]`. A conta segue da maior que o texto já
    /// traz, que é o caso de quem cola uma resposta anterior.
    pub fn da_pergunta(texto: &str) -> Self {
        let mut marcas = Self {
            da_pergunta: true,
            ..Self::default()
        };
        for c in MARCA_DA_PERGUNTA.captures_iter(texto) {
            let base = &mut marcas.base[qual(&c)];
            *base = (*base).max(c[2].parse().expect("até 6 algarismos"));
        }
        marcas
    }

    /// Põe a marca nos achados que `esconder` aceitar; ela recebe o achado e o número como está escrito.
    pub fn marcar(&mut self, texto: &str, esconder: impl Fn(&Achado, &str) -> bool) -> String {
        let (mut saida, mut fim) = (String::with_capacity(texto.len()), 0);
        for a in achar(texto) {
            let numero = &texto[a.ini..a.fim];
            if esconder(&a, numero) {
                saida.push_str(&texto[fim..a.ini]);
                saida.push_str(&self.marca(a.tipo, numero));
                fim = a.fim;
            }
        }
        saida.push_str(&texto[fim..]);
        saida
    }

    /// Tira de um documento os CPF, os CNPJ e as chaves de nota; deixa os duvidosos.
    pub fn tirar(&mut self, texto: &str) -> String {
        self.marcar(texto, |a, _| !a.duvidoso)
    }

    /// Tira os CPF de um documento; deixa os duvidosos e o que está numa chave de nota, que sai com ela, em
    /// [`Marcas::sem_cnpj`].
    pub fn sem_cpf(&mut self, texto: &str) -> String {
        self.marcar(texto, |a, _| a.tipo == Tipo::Cpf && !a.duvidoso)
    }

    /// Tira os CNPJ de um documento, e as chaves de nota, que trazem um; deixa os duvidosos.
    pub fn sem_cnpj(&mut self, texto: &str) -> String {
        self.marcar(texto, |a, _| a.tipo != Tipo::Cpf && !a.duvidoso)
    }

    /// A marca de um número que a regra própria de um coletor achou.
    pub fn marca(&mut self, tipo: Tipo, numero: &str) -> String {
        let (nome, omitido) = match tipo {
            Tipo::Cpf => ("CPF", "omitido"),
            Tipo::Cnpj => ("CNPJ", "omitido"),
            Tipo::ChaveNfe => ("CHAVE_NFE", "omitida"),
        };
        let mut n = limpo(numero);
        // O cortado é o mesmo número do inteiro: os dois últimos são conta dos outros.
        let filial_no_fim = || {
            let depois = numero.rsplit_once('/').map(|(_, d)| limpo(d).len());
            depois == Some(4)
        };
        let ciclo = match (tipo, n.len()) {
            (Tipo::Cpf, 9) => Some(10),
            (Tipo::Cnpj, 12) if filial_no_fim() => Some(8),
            _ => None,
        };
        if let Some(ciclo) = ciclo {
            for _ in 0..2 {
                n += &digito(&valores(&n), ciclo).to_string();
            }
        } else if tipo != Tipo::ChaveNfe && valido(&com_os_zeros(tipo, &n)) {
            n = com_os_zeros(tipo, &n);
        }
        let i = tipo as usize;
        let n = self.base[i] + posicao(&mut self.vistos[i], n);
        if self.da_pergunta {
            format!("[{nome} {omitido} {n}]")
        } else {
            format!("[{nome} {n}]")
        }
    }

    /// O último passo de um documento: [`Marcas::tirar`] em todos os `campos`, na ordem de leitura, e
    /// [`Marcas::em_ordem`].
    pub fn fechar(mut self, campos: &mut [&mut String]) {
        for campo in campos.iter_mut() {
            **campo = self.tirar(campo);
        }
        self.em_ordem(campos);
    }

    /// Renumera as marcas na ordem de leitura, sem buraco, para o caso de um trecho já marcado ter sido
    /// cortado. **Todos os campos vão na mesma chamada**, e nada se marca depois: por isso consome as
    /// `Marcas`.
    pub fn em_ordem(self, campos: &mut [&mut String]) {
        let mut vistas: [HashMap<String, usize>; 3] = Default::default();
        for campo in campos {
            let renumerado = MARCA.replace_all(campo, |c: &Captures| {
                format!(
                    "[{} {}]",
                    &c[1],
                    posicao(&mut vistas[qual(c)], c[2].to_string())
                )
            });
            **campo = renumerado.into_owned();
        }
    }
}

/// O [`Tipo`] da marca que um padrão casou, como índice.
fn qual(marca: &Captures) -> usize {
    let tipo = match &marca[1] {
        "CPF" => Tipo::Cpf,
        "CNPJ" => Tipo::Cnpj,
        _ => Tipo::ChaveNfe,
    };
    tipo as usize
}

/// A posição em que `item` apareceu, a partir de 1.
fn posicao(vistos: &mut HashMap<String, usize>, item: String) -> usize {
    let proxima = vistos.len() + 1;
    *vistos.entry(item).or_insert(proxima)
}

#[cfg(test)]
mod tests {
    use super::*;

    const CPF_1: &str = "529.982.247-25";
    const CPF_2: &str = "111.444.777-35";
    const CNPJ_1: &str = "11.222.333/0001-81";
    const CNPJ_2: &str = "11.444.777/0001-61";

    /// O texto com `#` no lugar de cada achado que passa no filtro.
    fn com_cerquilha(texto: &str, passa: impl Fn(&Achado) -> bool) -> String {
        let mut saida = texto.to_string();
        for a in achar(texto).iter().rev().filter(|a| passa(a)) {
            saida.replace_range(a.ini..a.fim, "#");
        }
        saida
    }

    #[test]
    fn cada_forma_no_chat_e_no_documento() {
        let longe = format!("https://exemplo.test/{}/", "a".repeat(150));
        let (longe_com, longe_sem) = (format!("{longe}52998224725"), format!("{longe}#"));
        // O texto, o que sai no chat (tudo) e o que sai no documento (tudo, menos o duvidoso). O `=`
        // quer dizer que o texto fica como está.
        let casos: &[(&str, &str, &str)] = &[
            // CPF na forma oficial: vale com o dígito errado, partido na linha e com qualquer hífen.
            ("CPF 529.982.247-25", "CPF #", "CPF #"),
            ("CPF 529.982.247-26", "CPF #", "CPF #"),
            ("111.222.333-44", "#", "#"),
            ("CPF nº529.982.247-25", "CPF nº#", "CPF nº#"),
            ("CPF 529.982.247-\n25", "CPF #", "CPF #"),
            ("CPF 529.982.247–25", "CPF #", "CPF #"),
            ("529.982.247\u{2010}26", "#", "#"),
            ("529.982.247\u{2011}26", "#", "#"),
            ("529.982.247\u{2212}26", "#", "#"),
            ("529.982.247–26", "#", "#"),
            ("processo 529.982.247-25", "processo #", "processo #"),
            (
                "CPF 529.982.247-25 2 filhos",
                "CPF # 2 filhos",
                "CPF # 2 filhos",
            ),
            ("art. 5 529.982.247-25", "art. 5 #", "art. 5 #"),
            // CPF com outro separador: só com os dígitos certos.
            (
                "529982247-25 e 529.982.247/25 e 529.982.247 25",
                "# e # e #",
                "# e # e #",
            ),
            ("529982247-26 e 529.982.247/26", "=", "="),
            ("529 .982.247 -25", "#", "#"),
            ("processo 529982247-25", "processo #", "="),
            ("processo 529.982.247/25", "processo #", "processo #"),
            ("processo 11222333/0001-81", "processo #", "processo #"),
            ("529982247\u{2011}25", "#", "#"),
            ("529.982.247.25", "#", "#"),
            ("FULANO-529982247-25.", "FULANO-#.", "FULANO-#."),
            ("20/529982247-25", "20/#", "20/#"),
            // CPF com qualquer separador: duvidoso sem o rótulo.
            ("CPF 529 982 247 25", "CPF #", "CPF #"),
            ("CPF 529-982-247-25", "CPF #", "CPF #"),
            ("cpf 529 982 247 25", "cpf #", "cpf #"),
            ("CPF529 982 247 25", "CPF#", "CPF#"),
            ("CPF 529 982 247 26", "CPF #", "CPF #"),
            ("CPF 529.982.247,25", "CPF #", "CPF #"),
            ("R$ 529.982.247,25", "=", "="),
            ("529982247 25", "#", "="),
            ("529 982 247 - 25 e 529 982 247/25", "# e #", "="),
            ("529 982 24725 e 529982 247 25", "# e #", "="),
            ("529\u{a0}982\u{a0}247\u{a0}25", "#", "="),
            ("529-982-247-25 e 529 982 247-25", "# e #", "="),
            ("529 982 247 26", "=", "="),
            // CPF corrido: duvidoso depois de "processo" e parecidos.
            ("52998224725", "#", "#"),
            ("52998224726", "=", "="),
            ("CPF 52998224726", "CPF #", "CPF #"),
            ("CPFL 52998224726", "=", "="),
            (
                "patrono FULANO 52998224725",
                "patrono FULANO #",
                "patrono FULANO #",
            ),
            ("PATO 52998224725", "PATO #", "PATO #"),
            ("SPAT 52998224725", "SPAT #", "SPAT #"),
            (
                "processo, CPF 52998224725",
                "processo, CPF #",
                "processo, CPF #",
            ),
            ("ref/52998224725x", "ref/#x", "ref/#x"),
            // O carimbo de assinatura emenda a hora no número.
            (
                "FULANO:52998224725-03'00'",
                "FULANO:#-03'00'",
                "FULANO:#-03'00'",
            ),
            ("CPF 52998224726-03'00'", "CPF #-03'00'", "CPF #-03'00'"),
            (
                "processo, CPF 52998224725-03'00'",
                "processo, CPF #-03'00'",
                "processo, CPF #-03'00'",
            ),
            // Um algarismo a menos, só com o rótulo.
            (
                "CPF 52.998.224-72 e CPF 5299822472",
                "CPF # e CPF #",
                "CPF # e CPF #",
            ),
            // O número vizinho não atrapalha.
            ("ramal 123 529 982 247 25", "ramal 123 #", "="),
            ("desde 2024 529 982 247 25", "desde 2024 #", "="),
            ("fls. 123. 529982247-25", "fls. 123. #", "fls. 123. #"),
            (
                "RG 100.200.300 529982247-25",
                "RG 100.200.300 #",
                "RG 100.200.300 #",
            ),
            (
                "auto 12345678/2020 11222333/0001-81",
                "auto 12345678/2020 #",
                "auto 12345678/2020 #",
            ),
            // O rótulo no fim da linha, e o número na seguinte.
            ("CPF nº\n  529 982 247 25", "CPF nº\n  #", "CPF nº\n  #"),
            ("CPF:\n52998224726", "CPF:\n#", "CPF:\n#"),
            (
                "CNPJ sob o nº\n11.222.333.0001-81",
                "CNPJ sob o nº\n#",
                "CNPJ sob o nº\n#",
            ),
            ("CNPJ\nnº 11222333000182", "CNPJ\nnº #", "CNPJ\nnº #"),
            (
                "CNPJ/MF sob o\nnº 11222333000182",
                "CNPJ/MF sob o\nnº #",
                "CNPJ/MF sob o\nnº #",
            ),
            ("CPF:\r\n52998224726", "CPF:\r\n#", "CPF:\r\n#"),
            ("CNPJ\nInscrição 11222333000182", "=", "="),
            ("CNPJ e IE\n00000001234567", "=", "="),
            ("sem CPF, telefone\n51987654321", "=", "="),
            ("NF Data CPF\n000.123.456 05/10/2024", "=", "="),
            (
                "CPF\n52998224726 05/10/2024",
                "CPF\n# 05/10/2024",
                "CPF\n# 05/10/2024",
            ),
            ("CNPJ\n\n11222333000182", "=", "="),
            // Pedaço de um número maior, ou número já mascarado: não é CPF.
            ("016000.529.982.247-25", "=", "="),
            ("11.529.982.247-25", "=", "="),
            ("1529.982.247-25", "=", "="),
            ("529.982.247-251", "=", "="),
            ("20-529982247-25", "=", "="),
            ("20_529982247-25", "=", "="),
            ("529982247-25/20", "=", "="),
            ("529 982 247 25/2024", "=", "="),
            ("20-529 982 247 25", "=", "="),
            ("016.52998224725", "=", "="),
            ("CPF 529.982.247-2601", "=", "="),
            ("529982247-25_20", "=", "="),
            ("529982247-25.20", "=", "="),
            ("529.982247.25-10", "=", "="),
            ("***.982.247-**", "=", "="),
            ("CNPJ 12.xxx.345/0001-67 e 12.XXX.XXX/XXXX-67", "=", "="),
            // CNPJ na forma oficial, inclusive com letras e com 3 algarismos na filial.
            ("CNPJ 11.222.333/0001-81", "CNPJ #", "CNPJ #"),
            ("CNPJ 11.222.333/0001-82", "CNPJ #", "CNPJ #"),
            ("nº11.222.333/0001-81", "nº#", "nº#"),
            ("11.222.333 / 0001 -\n81", "#", "#"),
            ("11.222.333/0001\u{2010}82", "#", "#"),
            ("11.222.333/0001\u{2011}82", "#", "#"),
            ("11.222.333/0001–82", "#", "#"),
            ("11.222.333/0001\u{2212}82", "#", "#"),
            ("11.222.333/001-81", "#", "#"),
            ("12.ABC.345/01DE-35", "#", "#"),
            ("12.ABC.345/01DE-36", "#", "#"),
            // A inscrição estadual do DF tem essa forma, com 3 algarismos na filial.
            ("CF/DF nº 07.111.222/001-33", "CF/DF nº #", "="),
            ("CF/DF nº 11.222.333/0001-82", "CF/DF nº #", "CF/DF nº #"),
            // CNPJ com a pontuação incompleta: só com os dígitos certos, ou com o rótulo.
            ("11.222333/0001-81 e 11222333/0001-81", "# e #", "# e #"),
            ("11.222333/0001-82 e 11222333/0001-82", "=", "="),
            ("CNPJ 11222333/0001-82", "CNPJ #", "CNPJ #"),
            ("CNPJ 11222333/0001–82", "CNPJ #", "CNPJ #"),
            ("11222333/0001–81", "#", "#"),
            ("CNPJ 11.22.333/001-81", "CNPJ #", "CNPJ #"),
            ("CNPJ 11.222.333/00001-81", "CNPJ #", "CNPJ #"),
            ("CNPJ 11.222.333.0001/81", "CNPJ #", "CNPJ #"),
            ("CNPJ 11.222.333/0001,81", "CNPJ #", "CNPJ #"),
            ("CNPJ 12.ABC.345.01DE-35", "CNPJ #", "CNPJ #"),
            ("CNPJ 12.ABC.345/01DE/35", "CNPJ #", "CNPJ #"),
            ("11222333 0001-81 e 11 222333/000181", "# e #", "="),
            ("11222333/0001-81/2024", "#/2024", "="),
            ("auto 123.11222333/0001-81", "=", "="),
            // NCM, CFOP e alíquota: 8, 4 e 2 algarismos, com os dígitos certos por acaso.
            ("02013000 6108 12%", "=", "="),
            ("02013000\t6108\t12,00", "=", "="),
            ("11 222 333 1001 35 e 112223331001 35", "# e #", "="),
            ("11222333 0001 81", "#", "="),
            ("20-11 222 333 0001 81", "=", "="),
            // O zero a mais na frente do CNPJ.
            ("011.222.333/0001-81", "#", "#"),
            ("011.222.333/0001-82", "=", "="),
            ("CNPJ 011.222.333/0001-82", "CNPJ #", "CNPJ #"),
            ("CNPJ 011222333000181", "CNPJ #", "CNPJ #"),
            ("CNPJ 011.22.333/0001-81", "CNPJ #", "CNPJ #"),
            ("111.222.333/0001-81", "=", "="),
            ("CNPJ 11.22.333/0001- 81", "CNPJ #", "CNPJ #"),
            ("CNPJ 11.222.333.0001-81", "CNPJ #", "CNPJ #"),
            ("11 222 333 0001 81 e 11.222.333.0001-81", "# e #", "="),
            ("CNPJ 12ABC345/01DE-35", "CNPJ #", "CNPJ #"),
            ("CNPJ 12.ABC.345/01DE35", "CNPJ #", "CNPJ #"),
            ("12ABC345/01DE-35", "#", "="),
            ("12ABC345/01DE-36", "=", "="),
            // CNPJ corrido.
            ("11222333000181", "#", "#"),
            ("nº11222333000181", "nº#", "nº#"),
            ("11222333000182", "=", "="),
            ("CNPJ 11222333000182", "CNPJ #", "CNPJ #"),
            (
                "CNPJ da firma autuada 11222333000182",
                "CNPJ da firma autuada #",
                "CNPJ da firma autuada #",
            ),
            ("CPF/CNPJ 11222333000182", "CPF/CNPJ #", "CPF/CNPJ #"),
            ("TTD\n11222333000181", "TTD\n#", "="),
            ("CNPJ 12ABC34501DE35", "CNPJ #", "CNPJ #"),
            ("12ABC34501DE35", "#", "="),
            ("CNPJ: _12ABC34501DE35_", "CNPJ: _#_", "CNPJ: _#_"),
            ("X12ABC34501DE35 e 12ABC34501DE35X", "=", "="),
            (
                "auto de infração, CNPJ 11222333000181",
                "auto de infração, CNPJ #",
                "auto de infração, CNPJ #",
            ),
            // Os 14 algarismos que começam pelo ano.
            ("guia 20180000112279", "guia #", "="),
            ("CNPJ 20180000112279", "CNPJ #", "CNPJ #"),
            ("guia 20180000009931", "guia #", "guia #"),
            ("20180001122334", "=", "="),
            // Endereço da internet, de qualquer comprimento, também com o rótulo dentro dele.
            (&longe_com, &longe_sem, "="),
            (
                "https://exemplo.test/consulta?cpf=52998224726",
                "https://exemplo.test/consulta?cpf=#",
                "=",
            ),
            (
                "www.exemplo.test/doc/11.222.333/0001-81 e 11.222.333/0001-81",
                "www.exemplo.test/doc/# e #",
                "www.exemplo.test/doc/11.222.333/0001-81 e #",
            ),
            (
                "https://a.test/x e https://b.test/doc/52998224725",
                "https://a.test/x e https://b.test/doc/#",
                "=",
            ),
            // Chave de nota fiscal: corrida, em grupos, pontuada ou partida na linha; com CNPJ de letras; com CPF.
            (
                "chave 43260111222333000181550010000012341123456780 10 notas",
                "chave # 10 notas",
                "chave # 10 notas",
            ),
            (
                "fls. 12 4326 0111 2223 3300 0181 5500 1000 0012 3411 2345 6780.",
                "fls. 12 #.",
                "fls. 12 #.",
            ),
            (
                "4326 0111 2223 3300 0181\n5500 1000 0012 3411 2345 6780",
                "#",
                "#",
            ),
            (
                "43-2601-11.222.333/0001-81-55-001-000.001.234-1-12345678-0",
                "#",
                "#",
            ),
            (
                "43-2601-11.222.333/0001-81-55-001-000.001.234-1-\n12345678-0",
                "#",
                "#",
            ),
            (
                "43260812ABC34501DE35550010000012341123456786 e 43260100052998224725559200000012341123456787",
                "# e #",
                "# e #",
            ),
            (
                "43260111222333000181550010000012341123456780 43260111222333000181550010000012341123456780\n4326 0111 2223 3300 0181 5500 1000 0012 3411 2345 6780 4326 0111 2223 3300 0181 5500 1000 0012 3411 2345 6780",
                "# #\n# #",
                "# #\n# #",
            ),
            (
                "NFe43260111222333000181550010000012341123456780-nfe.xml",
                "NFe#-nfe.xml",
                "NFe#-nfe.xml",
            ),
            (
                "chave 4326 0111 2223 3300 0181 5500 1000 0012 3411 2345 6780 10 notas",
                "chave # 10 notas",
                "chave # 10 notas",
            ),
            // Mal copiada: o começo ainda diz que é uma chave.
            ("35200111222333000181550010000000011000000012", "#", "#"),
            (
                "4326011122233300018155001000001234112345678 e 432601112223330001815500100000123411234567809",
                "# e #",
                "# e #",
            ),
            (
                "432601112223330001815500100000 e 4326011122233300018",
                "# e 4326011122233300018",
                "=",
            ),
            (
                "4326 0111 2223 3300 0181 5500 1000 0012 3411 2345 6781 4326 0111 2223 3300 0181 5500 1000 0012 3411 2345 6780",
                "# #",
                "4326 0111 2223 3300 0181 5500 1000 0012 3411 2345 6781 #",
            ),
            (
                "4326 0111 2223 3300 0181 5500 1000 0012 3411 2345 ",
                "# ",
                "=",
            ),
            (
                "43260111222333000181550010000012341123001 529.982.247-25",
                "##",
                "##",
            ),
            (
                "4326 0111 2223 3300 0181 5500 1000 0012 3411 529.982.247-25",
                "##",
                "4326 0111 2223 3300 0181 5500 1000 0012 3411 #",
            ),
            (
                "CNPJ 11.222.333 0001 43-2601-11.222.333/0001-81-55-001-000.001.234-1-12345678-0",
                "CNPJ ##",
                "CNPJ ##",
            ),
            (
                "CNPJ 11.222.333/0001 43-2601-11.222.333/0001-81-55-001-000.001.234-1-12345678-0",
                "CNPJ # #",
                "CNPJ # #",
            ),
            (
                "43-2601-11.222.333/0001-81-55-001-000.001.234-1-12345678-9",
                "43-2601-#-55-001-000.001.234-1-12345678-9",
                "43-2601-#-55-001-000.001.234-1-12345678-9",
            ),
            (
                "43 2601 11 222 333 0001 81 55 001 000001234 1 12345678 9",
                "#",
                "=",
            ),
            (
                "nota 123405 - 11.222.333/0001-81 - 4326 0111 2223 3300 0181 5500 1000 0012 3411 2345 6780",
                "nota 123405 - # - #",
                "nota 123405 - # - #",
            ),
            (
                "nota 123405 - 11.222.333/0001-81 - 43-2601-11.222.333/0001-81-55-001-000.001.234-1-12345678-0",
                "nota 123405 - # - #",
                "nota 123405 - # - #",
            ),
            (
                "4326 0111 2223 3300 0181 5500 1000 0012 3411 2345\n4326 0111 2223 3300 0181 5500 1000 0012 3411 2345 6780",
                "##",
                "4326 0111 2223 3300 0181 5500 1000 0012 3411 2345\n#",
            ),
            (
                "4326011122233300018155001000001234112345\n4326 0111 2223 3300 0181 5500 1000 0012 3411 2345 6780",
                "#\n#",
                "#\n#",
            ),
            (
                "432601112223330001815500100000 529.982.247-25",
                "# #",
                "432601112223330001815500100000 #",
            ),
            (
                "43260812ABC34501DE355500100000123411234567860 e 43260812ABC34501DE355500100",
                "# e #",
                "# e 43260812ABC34501DE355500100",
            ),
            (
                "4326 0112 ABC3 4501 DE35 5500 1000 0012 3411 2345 6780",
                "#",
                "#",
            ),
            ("nota 12.43260111222333000181550010", "nota 12.#", "="),
            (
                "43260111222 33300018155 00100000123 41123456780nada",
                "#nada",
                "#nada",
            ),
            // Com o CNPJ dela errado, vale o tamanho; ou a palavra "chave", que alcança a da NFS-e, de 50.
            ("43260111222333000182550010000012341123456780", "#", "="),
            (
                "chave de acesso: 4326011122233300018255001000001234112345678",
                "chave de acesso: #",
                "=",
            ),
            ("4326011122233300018255001000001234112345678", "=", "="),
            (
                "Chave da NFS-e 43149021211222333000181000000000000126010123456789",
                "Chave da NFS-e #",
                "=",
            ),
            (
                "43149021211222333000181000000000000126010123456789",
                "=",
                "=",
            ),
            (
                "https://exemplo.test/nfce?p=43260111222333000181550010000012341123456780|2|1|AB",
                "https://exemplo.test/nfce?p=#|2|1|AB",
                "=",
            ),
            ("palavra-chave 20261227", "=", "="),
            (
                "2015 2016 2017 2018 2019 2020 2021 2022 2023 2024 2025",
                "=",
                "=",
            ),
            ("4326991122233300018155001000001234112345678", "=", "="),
            // Outros números.
            ("16000.79.007349/2026-19", "=", "="),
            ("0123456-78.2020.8.21.0001", "=", "="),
            ("raiz 11.222.333", "=", "="),
        ];
        let mut erros = Vec::new();
        for (texto, chat, documento) in casos {
            let saiu = [
                com_cerquilha(texto, |_| true),
                com_cerquilha(texto, |a| !a.duvidoso),
            ];
            let esperado = [chat, documento].map(|e| if *e == "=" { texto } else { e });
            if saiu != esperado.map(|e| e.to_string()) {
                erros.push(format!("{texto:?}: saiu {saiu:?}, esperado {esperado:?}"));
            }
        }
        assert!(erros.is_empty(), "{}", erros.join("\n"));
    }

    /// Colado ao rótulo, o número mal digitado sai inteiro, tenha a forma que tiver; com outra palavra no meio, ou
    /// sem o rótulo, fica.
    #[test]
    fn o_mal_digitado_colado_ao_rotulo() {
        for texto in [
            // CNPJ com algarismo a mais, a menos, ou com a pontuação fora do lugar.
            "CNPJ 11.2222.333/0001-81",
            "CNPJ: 11.222.3333/0001-81",
            "CNPJ nº 1.222.333/0001-28",
            "CNPJ 1.222.333/0001-29",
            "(CNPJ 1222333000128)",
            "CNPJ (11.2222.333/0001-81)",
            "CNPJ nº\n1222333000128",
            "CNPJ nº 112.2233300.01-81",
            "CNPJ nº. 11.222.333.001-81",
            "CNPJ/MF sob nº 112223.3300/01-8",
            "CNPJ/MF nº 11.222.333/00/-81",
            "CNPJ 11.222.333//0001-81",
            "CNPJ 11.222..333/0001-82",
            "CNPJ: 11.222-333/0001-82",
            "CNPJ 11.222.333/0001111-81",
            "CNPJ nº 11.222.333/81",
            // Com um espaço no meio, só com os dígitos certos.
            "CNPJ 11.2 22.333/0001-81",
            "CNPJ 11.222.333/00 01-81",
            "CPF sob o nº5 29.982.247-25",
            // CPF.
            "CPF nº 529.982.247-2",
            "CPF,\n529982247-2",
            "CPF 529.982.2477-25",
            "CPF 529.982.247.-25",
            "CPF.52.998.224.725",
            "CPF:00052998224725",
            "CPF nº529.982.247",
            "CPF 529...247-25",
            // O rótulo escrito de outro jeito, e o que pode vir entre ele e o número.
            "C.P.F. nº 52998224726",
            "C. N. P. J.: 11222333000182",
            "CNPJs nºs 11222333000182",
            "CPFs nº 529.982.247-2",
            "CNJP 11222333000182",
            "CPNJ 11222333000182",
            "CGC/MF nº 11222333000182",
            "CNPJ (MF) nº 11.2222.333/0001-81",
            "CNPJ/CPF Nº : 11.2 22.333/0001-81",
            "CNPJ sob o\nnr. 11.222.333 0001-81",
            "CNPJ o\nnúmero 112223.330.001-82",
            "meu CPF é 529982247-2",
        ] {
            let i = texto.find("nº5 ").map_or_else(
                || texto.find(|c: char| c.is_ascii_digit()).unwrap(),
                |i| i + "nº".len(),
            );
            let fim = texto.trim_end_matches(')').len();
            let esperado = format!("{}#{}", &texto[..i], &texto[fim..]);
            assert_eq!(com_cerquilha(texto, |a| !a.duvidoso), esperado, "{texto:?}");
        }
        for fica in [
            // Sem o rótulo, ou com outra palavra entre ele e o número.
            "nota 11.2222.333/0001-81 e auto 529.982.247-2",
            "CNPJ e IE 1222333000128",
            "CNPJ (fls. 12345/67890)",
            "CPF e RG 529.982.247-2",
            // Com um espaço no meio e os dígitos errados.
            "CNPJ 11.2 22.333/0001-82",
            // A inscrição estadual no lugar do CPF ou do CNPJ, ou depois de "CGC".
            "CNPJ 111.222.333.444",
            "CNPJ 111/2223334",
            "CGC/TE 111/2223334",
            "CGC/TE 1112223334 e CGC 1112223334",
            "CCICMS/CPF/CNPJ: 11.222.333-4",
            // A atividade, a data, o dinheiro e a raiz.
            "CNPJ 4711-3/02",
            "CNPJ 05/10/2026",
            "CPF: 12.345.678,90",
            "CNPJ 11.222.333",
            // A primeira coluna de uma tabela, debaixo do título da última.
            "NF CNPJ\n1234567890 05/10/2026",
            "NF CPF\n111.222.333 05/10/2026",
        ] {
            assert_eq!(com_cerquilha(fica, |_| true), fica);
        }
    }

    /// O pedaço que vem antes do espaço, com dois zeros na frente, também passa na conta: vale o número inteiro.
    #[test]
    fn o_pedaco_certo_por_acaso_nao_vence_o_inteiro() {
        assert!(valido("00112223130001"));
        let texto = "CNPJ 11.222.313/0001- 99, via";
        assert_eq!(com_cerquilha(texto, |a| !a.duvidoso), "CNPJ #, via");
    }

    /// Os zeros da frente que faltam ou sobram, e os dois últimos que faltam, não fazem outro número.
    #[test]
    fn o_mal_digitado_tem_a_marca_do_certo() {
        let mut marcas = Marcas::default();
        assert_eq!(
            marcas
                .tirar("CPF 529.982.247-25, CPF 00052998224725, CPF 529.982.247, CPF 111.444.777"),
            "CPF [CPF 1], CPF [CPF 1], CPF [CPF 1], CPF [CPF 2]"
        );
        assert_eq!(
            marcas.tirar("01.222.333/0001-28, CNPJ 1.222.333/0001-28, CNPJ 1222333000128, CNPJ 1.222.333/0001-29"),
            "[CNPJ 1], CNPJ [CNPJ 1], CNPJ [CNPJ 1], CNPJ [CNPJ 2]"
        );
        assert_eq!(
            marcas.tirar("00.222.333/0001-65, CNPJ 222.333/0001-65"),
            "[CNPJ 3], CNPJ [CNPJ 3]"
        );
    }

    #[test]
    fn as_palavras_que_tornam_o_numero_duvidoso() {
        // Cada palavra, com o CNPJ corrido, e se ela também vale para o CPF.
        for (palavra, no_cpf) in [
            ("processo", true),
            ("PROCESSOS", true),
            ("processa", true),
            ("PAT", true),
            ("protocolo", true),
            ("agravo de instrumento", true),
            ("recursos", true),
            ("apelação", true),
            ("apelações", true),
            ("TTD", false),
            ("tratamento diferenciado", false),
            ("concessão", false),
            ("regime especial", false),
            ("resolução", false),
            ("auto de infração", false),
            ("ITCMD", false),
            ("GNRE", false),
        ] {
            let documento = |t: &str| com_cerquilha(t, |a| !a.duvidoso);
            let cnpj = format!("{palavra} nº 11222333000181");
            assert_eq!(documento(&cnpj), cnpj);
            assert_eq!(com_cerquilha(&cnpj, |_| true), format!("{palavra} nº #"));
            assert_eq!(Marcas::default().sem_cnpj(&cnpj), cnpj);
            // Com o rótulo entre a palavra e o número, não há dúvida.
            let rotulado = format!("{palavra}, CNPJ 11222333000181");
            assert_eq!(documento(&rotulado), format!("{palavra}, CNPJ #"));

            let cpf = format!("{palavra} nº 52998224725");
            let esperado = if no_cpf {
                cpf.clone()
            } else {
                format!("{palavra} nº #")
            };
            assert_eq!(documento(&cpf), esperado);
            assert_eq!(com_cerquilha(&cpf, |_| true), format!("{palavra} nº #"));
        }
    }

    /// Os casos que o kit dos coletores já cobria (`kit::pessoais`).
    #[test]
    fn o_cpf_do_documento_em_qualquer_forma() {
        for (texto, esperado) in [
            ("CPF n. 111.222.333-44.", "CPF n. #."),
            ("CPF nº 123.456.789-\n   00,", "CPF nº #,"),
            ("CPF 111.222.333-\n     44,foi", "CPF #,foi"),
            ("CPF nº 111.222.333 – 44,", "CPF nº #,"),
            ("CPF 111.222.333-44, 111.222.333-55", "CPF #, #"),
            ("Sr. Fulano.123.456.789 - 09", "Sr. Fulano.#"),
            ("CPF 123456789-09,", "CPF #,"),
            ("CPF 123.456.789/09,", "CPF #,"),
            ("CPF 123.456.789.09,", "CPF #,"),
            ("CPF 123.456.789 09,", "CPF #,"),
            ("CPF 123.456789-09 e 123456.789-09", "CPF # e #"),
            ("CPF 123.456.789-09e outro", "CPF #e outro"),
            ("CPF 123.456.789\n   -09,", "CPF #,"),
            ("CPF 111444777-35 e 111.444.777/35", "CPF # e #"),
            // A razão social da firma individual.
            ("FULANO DE TAL 11144477735, já", "FULANO DE TAL #, já"),
            ("“FULANO DE TAL 12345678909 (CNPJ", "“FULANO DE TAL # (CNPJ"),
        ] {
            assert!(tem_cpf(texto), "{texto:?}");
            let saiu = com_cerquilha(texto, |a| a.tipo == Tipo::Cpf && !a.duvidoso);
            assert_eq!(saiu, esperado, "{texto:?}");
        }
    }

    #[test]
    fn o_numero_que_nao_e_cpf_fica_no_documento() {
        for texto in [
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
            assert_eq!(Marcas::default().sem_cpf(texto), texto);
            assert!(!tem_cpf(texto), "{texto:?}");
        }
    }

    #[test]
    fn a_prova_mais_forte_vence() {
        let provas = |t: &str| achar(t).iter().map(|a| a.prova).collect::<Vec<_>>();
        assert_eq!(provas("CPF 529.982.247-25"), [Prova::Digitos]);
        assert_eq!(provas("CPF 529.982.247-26"), [Prova::Forma]);
        assert_eq!(provas("CPF 52998224726"), [Prova::Rotulo]);
        // O CNPJ, mais fraco, começa dentro do CPF; e o CPF, mais fraco, termina dentro do CNPJ.
        let tudo = |t: &str| com_cerquilha(t, |_| true);
        assert_eq!(tudo("529.982.247-25.222.333/0001-82"), "#.222.333/0001-82");
        assert_eq!(tudo("529.982.247-11.222.333/0001-81"), "529.982.247-#");
        // `100 200 300 88` também é um CPF, mas duvidoso.
        assert_eq!(tudo("100 200 300 88.ABC.345/01DE-05"), "100 200 300 #");
    }

    #[test]
    fn os_digitos_verificadores() {
        for certo in [CPF_1, "52998224725", CNPJ_1, "11222333000181"] {
            assert!(valido(certo), "{certo}");
        }
        assert!(valido("011.222.333/0001-81"), "o zero a mais na frente");
        // O exemplo da Receita para o CNPJ com letras; a letra minúscula vale o mesmo.
        assert!(valido("12.ABC.345/01DE-35") && valido("12abc34501de35"));
        for errado in [
            "529.982.247-26",
            "11.222.333/0001-82",
            "111.222.333/0001-81",
            "12.ABC.345/01DE-36",
            "11111111111",
            "00000000000000",
            "52998224A44",
            "529982247AB",
            "112223330001AB",
            "5299822472",
            "",
        ] {
            assert!(!valido(errado), "{errado}");
        }
    }

    /// A conta contra a de outra biblioteca: para cada começo sorteado, os cem finais possíveis.
    #[test]
    fn os_digitos_verificadores_contra_outra_biblioteca() {
        const LETRAS: &[u8] = b"0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZ";
        let mut semente: u64 = 20261227;
        let mut sorteio = |ate: usize| {
            semente = semente
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            (semente >> 33) as usize % ate
        };
        for _ in 0..300 {
            for (tamanho, simbolos) in [(9, 10), (12, 10), (12, 36)] {
                let comeco: String = (0..tamanho)
                    .map(|_| LETRAS[sorteio(simbolos)] as char)
                    .collect();
                let mut certos = 0;
                for dv in 0..100 {
                    let numero = format!("{comeco}{dv:02}");
                    let da_biblioteca = if tamanho == 9 {
                        cpf_cnpj::cpf::validate(&numero)
                    } else {
                        cpf_cnpj::cnpj::validate(&numero)
                    };
                    assert_eq!(valido(&numero), da_biblioteca, "{numero}");
                    certos += usize::from(da_biblioteca);
                }
                assert_eq!(certos, 1, "{comeco}");
            }
        }
    }

    #[test]
    fn o_mesmo_numero_tem_a_mesma_marca_no_documento_todo() {
        let mut marcas = Marcas::default();
        assert_eq!(marcas.sem_cpf(&format!("ementa {CPF_1}")), "ementa [CPF 1]");
        assert_eq!(
            marcas.sem_cpf(&format!("{CPF_2}, depois 52998224725 e 529982247/25")),
            "[CPF 2], depois [CPF 1] e [CPF 1]"
        );
        assert_eq!(
            marcas.sem_cnpj(&format!("{CPF_1} {CNPJ_1} {CNPJ_2} 11222333000181")),
            "529.982.247-25 [CNPJ 1] [CNPJ 2] [CNPJ 1]"
        );
        assert_eq!(
            marcas.sem_cnpj("CNPJ 12.ABC.345/01DE-35, 12.abc.345/01de-35 e 011.222.333/0001-81"),
            "CNPJ [CNPJ 3], [CNPJ 3] e [CNPJ 1]"
        );
    }

    /// A pergunta não tem tamanho máximo. Uma fila comprida de algarismos, lida outra vez a partir de cada
    /// um deles, levava 3 s com 40 mil, e o quádruplo a cada dobro.
    #[test]
    fn a_fila_comprida_e_lida_uma_vez_so() {
        let inicio = std::time::Instant::now();
        assert!(achar(&"1234567890".repeat(20_000)).is_empty());
        assert!(inicio.elapsed().as_secs() < 20, "{:?}", inicio.elapsed());
    }

    /// Na célula partida de uma tabela, a chave ou o CNPJ sem o fim se completaria com a coluna ao lado, e às
    /// vezes a conta dos dígitos fecha.
    #[test]
    fn o_numero_partido_na_tabela_nao_leva_a_coluna_ao_lado() {
        let tirar = |t: &str| Marcas::default().tirar(t);
        let chave = "43-2601-11.222.333/0001-81-55-001-000.001.234-";
        // Com o número da nota 100008, o dia e o mês, dá 44 algarismos e o dígito certo.
        assert_eq!(
            tirar(&format!("{chave} 100008 05/10/2026 1.234,56")),
            "43-2601-[CNPJ 1]-55-001-000.001.234- 100008 05/10/2026 1.234,56"
        );
        assert_eq!(tirar(&format!("{chave} 100008 05/10")), "[CHAVE_NFE 1]");
        for (texto, esperado) in [
            ("11.222.333/0001- 45.234,56 10%", "[CNPJ 1]- 45.234,56 10%"),
            // A inscrição estadual, colada; e o valor na linha de baixo.
            (
                "11.222.333/0001-16.999.999-\nabc 81",
                "[CNPJ 1]-16.999.999-\nabc 81",
            ),
            ("11.222.333/0001-\n45,00", "[CNPJ 1]-\n45,00"),
            (
                "CNPJ 11.222.333/0001- 45.234,56",
                "CNPJ [CNPJ 1]- 45.234,56",
            ),
            // O mal digitado, com outra coisa encostada, não é uma célula partida.
            (
                "a 11.222.333/0001-45, e a 11.222.333/0001-46.",
                "a [CNPJ 1], e a [CNPJ 2].",
            ),
            (
                "CNPJ 11.222.333/0001-82,11.444.777/0001-61",
                "CNPJ [CNPJ 1],[CNPJ 2]",
            ),
            ("CNPJ 11.222.333/0001-82,2ª Vara", "CNPJ [CNPJ 1],2ª Vara"),
            (
                "CNPJ nº 11.222.333/0001-82.2 Do mérito",
                "CNPJ nº [CNPJ 1].2 Do mérito",
            ),
        ] {
            assert_eq!(tirar(texto), esperado, "{texto:?}");
        }
    }

    /// Com a raiz e a filial já se sabe a empresa: sai mesmo sem os dois últimos, com a marca do inteiro.
    #[test]
    fn o_cnpj_cortado_e_a_mesma_empresa() {
        let cortado = |t: &str| Marcas::default().tirar(&format!("{CNPJ_2}, {CNPJ_1}, {t}"));
        for (texto, esperado) in [
            ("11.222.333/0001-\nEFD", "[CNPJ 2]-\nEFD"),
            ("11.222.333/0001, com", "[CNPJ 2], com"),
            ("11.222.333/\n0001-", "[CNPJ 2]-"),
            ("11.222.333/0001-sob", "[CNPJ 2]-sob"),
            // Um algarismo a menos ou a mais: não se sabe qual.
            ("11.222.333/0001-8, com", "[CNPJ 3], com"),
            ("11.222.333/0001–811 é", "[CNPJ 3] é"),
        ] {
            let esperado = format!("[CNPJ 1], [CNPJ 2], {esperado}");
            assert_eq!(cortado(texto), esperado, "{texto:?}");
        }
        for fica in [
            "processo 11.222.333/2021",
            "auto 1.222.333/0001",
            "nº 911.222.333/0001-8",
            "12.xxx.345/0001-67",
            "https://exemplo.test/11.222.333/0001-",
        ] {
            assert_eq!(Marcas::default().tirar(fica), fica);
        }
    }

    #[test]
    fn os_dois_ultimos_do_cpf_voltam_da_linha_seguinte() {
        for (texto, esperado) in [
            (
                "CPF 529.982.247-\n25\n   1\n\u{c}",
                "CPF 529.982.247-25\n   1\n\u{c}",
            ),
            ("CPF 529982247 –\n\n   25\n", "CPF 529982247 –25\n"),
            // O 12 é o número da página: a conta não fecha.
            (
                "CPF 529.982.247-\n   12\n\u{c}25, é",
                "CPF 529.982.247-\n   12\n\u{c}25, é",
            ),
            ("CPF 529.982.247- 25", "CPF 529.982.247- 25"),
        ] {
            assert_eq!(juntar_partidos(texto), esperado);
        }
    }

    /// As duas colunas do carimbo, com o nome e o CPF em cada uma, como o texto do PDF as traz.
    #[test]
    fn o_cpf_partido_no_carimbo_da_assinatura_volta_inteiro() {
        for (texto, esperado) in [
            // A coluna da direita em dois pedaços, e a da esquerda, inteira.
            (
                "FULANO DE Assinado de forma digital\n  TAL       por FULANO DE\n            TAL:5299822\n  TAL:      4725\n  52998224725 Dados: 2024.03.05\n            10:11:12 -03'00'\n",
                "FULANO DE Assinado de forma digital\n  TAL       por FULANO DE\n            TAL:52998224725\n  TAL:      \n  52998224725 Dados: 2024.03.05\n            10:11:12 -03'00'\n",
            ),
            // As duas em dois pedaços, e um deles depois da hora.
            (
                "Assinado de forma digital por\nTAL:529982 TAL:5299822\n24725\nDados: 2024.03.05 10:11:12 -03'00'\n\n4725\n",
                "Assinado de forma digital por\nTAL:52998224725 TAL:52998224725\n\nDados: 2024.03.05 10:11:12 -03'00'\n\n\n",
            ),
            // Três pedaços, um deles grudado no cargo, e o começo acima do "Assinado".
            (
                "TAL:5\nAssinado digitalmente por TAL:52998224725\n299822472\nDados: 2024.03.05 10:11:12\nJulgador5 -03'00'",
                "TAL:52998224725\nAssinado digitalmente por TAL:52998224725\n\nDados: 2024.03.05 10:11:12\nJulgador -03'00'",
            ),
        ] {
            assert_eq!(juntar_partidos(texto), esperado);
        }
        for fica in [
            // A conta não fecha.
            "Assinado de forma digital por\nTAL:5299822\n4726\nDados: 2024.03.05 10:11:12 -03'00'",
            // Sem o carimbo.
            "TAL:5299822\n4725\n",
            // O pedaço não vem depois do nome.
            "Assinado de forma digital por TAL\n5299822\n4725\nDados: 2024.03.05 10:11:12 -03'00'",
            // O resto do número é parte de uma data e de um processo.
            "Assinado de forma digital por TAL:529982247\nDados: 25.03.2024 10:11:12 -03'00'\nAuto 123/25",
        ] {
            assert_eq!(juntar_partidos(fica), fica);
        }
    }

    /// A chave traz o CNPJ: sai com ele, e com a marca dela.
    #[test]
    fn a_chave_de_nota_sai_com_o_cnpj() {
        let mut marcas = Marcas::default();
        let texto = "11.222.333/0001-81, chave 43260111222333000181550010000012341123456780, 11222333000181";
        assert_eq!(marcas.sem_cpf(texto), texto);
        assert_eq!(
            marcas.sem_cnpj(texto),
            "[CNPJ 1], chave [CHAVE_NFE 1], [CNPJ 1]"
        );
        let mut resto = marcas.sem_cnpj("43260100052998224725559200000012341123456787, 4326 0111 2223 3300 0181 5500 1000 0012 3411 2345 6780 e 43-2601-11.222.333/0001-81-55-001-000.001.234-1-12345678-0");
        assert_eq!(resto, "[CHAVE_NFE 2], [CHAVE_NFE 1] e [CHAVE_NFE 1]");
        marcas.em_ordem(&mut [&mut resto]);
        assert_eq!(resto, "[CHAVE_NFE 1], [CHAVE_NFE 2] e [CHAVE_NFE 2]");
    }

    /// O último passo tira o que falta em todos os campos e recomeça a conta do que sobrou de um corte; o
    /// duvidoso fica.
    #[test]
    fn fechar_tira_o_que_falta_e_poe_em_ordem() {
        let mut marcas = Marcas::default();
        let corpo = marcas
            .sem_cpf("CPF 111.222.333-44, cortado. CPF 529.982.247-25, CNPJ 11.222.333/0001-81");
        let mut corpo = corpo.split_once(". ").unwrap().1.to_string();
        let mut ementa =
            "Empresa 12345678000195, chave 43260111222333000181550010000012341123456780"
                .to_string();
        corpo.push_str(", processo 52998224725");
        marcas.fechar(&mut [&mut ementa, &mut corpo]);
        assert_eq!(ementa, "Empresa [CNPJ 1], chave [CHAVE_NFE 1]");
        assert_eq!(corpo, "CPF [CPF 1], CNPJ [CNPJ 2], processo 52998224725");
    }

    /// O zero a mais, na frente ou na filial, não faz outra empresa; nem junta duas.
    #[test]
    fn o_zero_a_mais_nao_muda_a_marca() {
        let mut marcas = Marcas::default();
        assert_eq!(
            marcas.sem_cnpj("CNPJ 01.222.333/0001-28, CNPJ 01.222.333/00001-28"),
            "CNPJ [CNPJ 1], CNPJ [CNPJ 1]"
        );
        assert_eq!(
            marcas.sem_cnpj("CNPJ 12.223.330/0001-25, CNPJ 001.222.333/0001-28"),
            "CNPJ [CNPJ 2], CNPJ [CNPJ 1]"
        );
    }

    /// A segunda passada, sobre texto já marcado, tem de usar as mesmas `Marcas`.
    #[test]
    fn a_segunda_passada_continua_a_conta() {
        let mut marcas = Marcas::default();
        let linha = marcas.sem_cpf(&format!("a {CPF_1}"));
        assert_eq!(
            marcas.sem_cpf(&format!("{linha} b {CPF_2} c {CPF_1}")),
            "a [CPF 1] b [CPF 2] c [CPF 1]"
        );
    }

    #[test]
    fn o_coletor_escolhe_o_que_esconder_e_marca_o_que_so_ele_acha() {
        let mut marcas = Marcas::default();
        let texto = marcas.sem_cpf("CPF 529.982.247-25, item 11222333000181 e 11.222.333/0001-81");
        let texto = marcas.marcar(&texto, |a, numero| {
            a.tipo == Tipo::Cnpj && numero.contains('/')
        });
        assert_eq!(texto, "CPF [CPF 1], item 11222333000181 e [CNPJ 1]");
        // O segundo CPF, mal digitado, só a regra do coletor acha; a marca sai da mesma conta.
        assert_eq!(marcas.marca(Tipo::Cpf, "111.222333-44"), "[CPF 2]");
        assert_eq!(marcas.marca(Tipo::Cpf, "111222333/44"), "[CPF 2]");
        assert_eq!(marcas.marca(Tipo::Cpf, CPF_1), "[CPF 1]");
    }

    #[test]
    fn em_ordem_de_leitura_depois_de_um_corte() {
        let mut marcas = Marcas::default();
        // A tabela é marcada e depois cortada.
        let _ = marcas.sem_cpf(&format!("tabela {CPF_1}"));
        let mut corpo = marcas.sem_cpf(&format!("corpo {CPF_2} {CPF_2}"));
        corpo = marcas.sem_cnpj(&format!("{corpo} {CNPJ_1} {CNPJ_2}"));
        let mut ementa = marcas.sem_cnpj(&format!("ementa {CNPJ_2}"));
        assert_eq!(corpo, "corpo [CPF 2] [CPF 2] [CNPJ 1] [CNPJ 2]");
        marcas.em_ordem(&mut [&mut ementa, &mut corpo]);
        assert_eq!(ementa, "ementa [CNPJ 1]");
        assert_eq!(corpo, "corpo [CPF 1] [CPF 1] [CNPJ 2] [CNPJ 1]");
    }

    #[test]
    fn em_ordem_so_mexe_na_marca_do_documento() {
        let mut texto = "[CPF 7], [CPF omitido 7], [CPF omitido] e [EMAIL 7]".to_string();
        Marcas::default().em_ordem(&mut [&mut texto]);
        assert_eq!(texto, "[CPF 1], [CPF omitido 7], [CPF omitido] e [EMAIL 7]");
    }

    #[test]
    fn a_marca_da_pergunta_nao_se_confunde_com_a_do_documento() {
        let marcada = |q: &str| Marcas::da_pergunta(q).marcar(q, |_, _| true);
        // Trecho de acórdão colado na pergunta.
        assert_eq!(
            marcada(&format!(
                "diz \"o sócio, CPF [CPF 1]\"; o meu é {CPF_1}, processo 52998224725, e o dele {CPF_2}"
            )),
            "diz \"o sócio, CPF [CPF 1]\"; o meu é [CPF omitido 1], processo [CPF omitido 1], \
             e o dele [CPF omitido 2]"
        );
        // Resposta anterior do chat colada: a conta segue dali, uma para cada tipo.
        assert_eq!(
            marcada(&format!(
                "antes: [CNPJ omitido 3], [CPF omitido 2] e [CPF omitido 1]; agora {CPF_1} e {CNPJ_1}"
            )),
            "antes: [CNPJ omitido 3], [CPF omitido 2] e [CPF omitido 1]; \
             agora [CPF omitido 3] e [CNPJ omitido 4]"
        );
        // A marca antiga dos documentos, sem número, não conta.
        assert_eq!(
            marcada(&format!("[CPF omitido] e {CPF_1}")),
            "[CPF omitido] e [CPF omitido 1]"
        );
    }
}
