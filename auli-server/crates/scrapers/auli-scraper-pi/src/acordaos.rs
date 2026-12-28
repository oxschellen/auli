//! acordaos — os acórdãos do TARF/PI, o Tribunal Administrativo de Recursos Fiscais do Piauí, a segunda instância
//! administrativa do PI (o par do TARF do RS e do DF, do TAT de SC e do MS, do CCRF do PR, do TIT de SP, do CCMG de MG,
//! do TATE de PE, do CCMT de MT, do CERF do ES e do CONSEF da BA). Estudo e decisões D-TARFPI-1..12:
//! `docs/ESTUDO-PI-Consultas-Acordaos.md`.
//!
//! FONTE (D-TARFPI-2) — a busca do Portal da Legislação ([`crate::busca`]), em janelas de 4 meses, que dá o título, a data,
//! a ementa e o endereço do PDF. Vai à rede em toda rodada; o PDF é pedido uma vez, e o cache guarda o texto.
//!
//! RECORTE (D-TARFPI-1, D-TARFPI-5) — o ano do número, de 2020 em diante, com todos os tipos de recurso.
//!
//! IDENTIDADE (D-TARFPI-3, D-TARFPI-4) — (número, ano) da linha "ACÓRDÃO Nº 159/2020" do PDF, conferida com o título da
//! lista; sem PDF legível, a do título. Dois arquivos do mesmo julgamento são cópias, e fica um; quando o tribunal deu o
//! mesmo número a dois julgamentos, entram os dois, e o mais novo leva o órgão no título. Ver [`unicos`].
//!
//! DOCUMENTO (D-TARFPI-6, D-TARFPI-7) — `ementa` = os temas em maiúsculas, até o item "I."; `## resumo` = o resultado, o
//! recurso, o órgão, a sessão, a votação e a ementa inteira, sem LLM; `## corpo` = da identificação do processo à decisão,
//! sem o cabeçalho e o número das páginas e sem os participantes e as assinaturas. O resultado é o que a ementa (ou, se ela
//! não diz, a decisão) diz do auto de infração, nunca o "provido", que fala do recurso.
//!
//! SEM INTEIRO TEOR (D-TARFPI-9, D-TARFPI-10) — os PDFs em imagem e as decisões sem arquivo entram com a ementa e a data
//! da lista e um aviso no corpo; o `link` das que não têm arquivo é a busca pelo número.
//!
//! PARTES (D-TARFPI-8, a regra do DF) — o nome da parte não é gravado, seja de pessoa ou de empresa: a linha dela diz o
//! papel ("RECORRENTE: o contribuinte"). O nome de pessoa que a ementa e o texto repetem vira "[NOME OMITIDO]", e a placa de
//! um veículo, "[PLACA OMITIDA]"; o CPF e o CNPJ, `[CPF 1]` e `[CNPJ 1]` ([`Marcas`]); o nome de empresa, no meio do texto,
//! fica. O endereço do PDF traz o nome da parte: quando ela é uma pessoa, o `link` é a busca pelo número.
//!
//! GUARDAS — param a rodada sem gravar nada: a janela que não mostra o que diz ter; a soma das janelas diferente do total
//! do período, ou menor que [`MIN_ENTRADAS`]; [`MAX_FALHAS_SEGUIDAS`] PDFs seguidos que não baixam; mais de [`MAX_FORA`] em
//! 100 sem as marcas do acórdão. O PDF com texto que não se lê fica de fora, com o motivo na saída, e o que não baixou
//! volta na rodada seguinte.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use std::sync::LazyLock;

use anyhow::{Context, Result, anyhow, bail};
use regex::Regex;

use auli_contract::mddoc::{self, DocHeader};
use auli_scraper_kit::clean;
use auli_scraper_kit::pessoais::{
    Marcas, juntar_partidos, pessoas, pessoas_do_texto, sem_dados_pessoais, sem_marca_partida,
};

use crate::busca::{Entrada, Fonte, Janela, ano_corrente, pasta, url_da_busca};

const TIPO: &str = "Acórdão";
const DOCS_DIR: &str = "../data/pi/docs/acordaos";
/// O corte de ano (D-TARFPI-1), no ano do número do acórdão.
const ANO_MINIMO: u32 = 2020;
/// Guarda contra lista truncada: 2.177 entradas em 25/12/2026.
const MIN_ENTRADAS: usize = 2_100;
const MAX_FALHAS_SEGUIDAS: usize = 5;
/// Mais PDFs sem as marcas do acórdão que isto, em 100: o formato mudou.
const MAX_FORA: usize = 5;
/// Com menos caracteres por página que isto, o PDF é imagem: só há a assinatura digital e o logotipo em texto (até 157 nos
/// 25 da medição; o acórdão com texto tem mais de 900).
const MIN_POR_PAGINA: usize = 300;
const AVISO_IMAGEM: &str = "O inteiro teor deste acórdão está só no PDF do Portal da Legislação da SEFAZ/PI, que é imagem escaneada, sem texto.";
const AVISO_SEM_ARQUIVO: &str =
    "O Portal da Legislação da SEFAZ/PI não traz o arquivo com o inteiro teor deste acórdão.";

type Doc = (DocHeader, Option<String>, String);
/// (ano, número).
type Chave = (u32, u32);
/// O que [`unicos`] devolve: (título, acórdão), os avisos e os que ficam de fora (rótulo, motivo).
type Unicos = (Vec<(String, Lido)>, Vec<String>, Vec<(String, String)>);

pub fn run(data_dir: &str, use_cache: bool) -> Result<()> {
    let fonte = Fonte::nova(data_dir, "acordaos", use_cache);
    let periodo = Janela::anos(ANO_MINIMO, ano_corrente());
    let lista = fonte.listar(TIPO, periodo.quadrimestres())?;
    conferir(lista.len(), fonte.total(TIPO, periodo)?)?;
    println!(
        "📇 Portal da Legislação: {} acórdãos publicados de {ANO_MINIMO} em diante.",
        lista.len()
    );

    let Leitura {
        lidos,
        mut fora,
        falhas,
    } = ler_todos(lista, |url| fonte.texto_do_pdf(url))?;
    let total = lidos.len();
    let (imagens, sem_arquivo) = (
        lidos.iter().filter(|l| l.em_imagem()).count(),
        lidos.iter().filter(|l| l.e.url.is_none()).count(),
    );
    let nao_baixou: Vec<&Entrada> = falhas.iter().map(|(e, _)| e).collect();
    let (unicos, avisos, sem_titulo) = unicos(lidos, &nao_baixou);
    fora.extend(sem_titulo);
    let partes: BTreeSet<&str> = unicos.iter().map(|(_, l)| nome_da_parte(&l.e)).collect();
    let pessoas = nomes_das_partes(partes);
    let docs: Vec<Doc> = unicos
        .iter()
        .map(|(t, l)| documento(t, l, &pessoas))
        .collect();
    for a in &avisos {
        println!("⚠️  {a}");
    }
    for (rotulo, motivo) in &fora {
        eprintln!("⤫  {rotulo}: {motivo}");
    }
    println!(
        "📚 {total} entradas lidas ({imagens} em imagem, {sem_arquivo} sem arquivo) → {} acórdãos; {} fora.",
        docs.len(),
        fora.len()
    );

    let dir = Path::new(DOCS_DIR);
    std::fs::create_dir_all(dir).with_context(|| format!("criar {DOCS_DIR}"))?;
    for t in agora_com_texto(dir, &unicos) {
        println!(
            "⚠️  {t}: o .md só tem a ementa, e o texto já está no portal; apague o .md e rode de novo"
        );
    }
    let (criados, pulados) = mddoc::escrever_lote_se_ausente_com_resumo(dir, &docs)?;
    println!(
        "✅ árvore {}: {criados} novo(s), {pulados} já existente(s) (pulados). Rode `scripts/build-packs.sh pi \
         acordaos` para indexar.",
        dir.display()
    );
    if !falhas.is_empty() {
        mostrar_falhas(&falhas);
        bail!(
            "{} PDF(s) não baixaram; a próxima rodada tenta só eles",
            falhas.len()
        );
    }
    Ok(())
}

/// A soma das janelas é o total que a busca diz ter no período inteiro, e não encolheu.
fn conferir(soma: usize, total: usize) -> Result<()> {
    if soma != total {
        bail!(
            "as janelas somam {soma} acórdãos, e a busca diz ter {total} no período: nada foi gravado"
        );
    }
    if soma < MIN_ENTRADAS {
        bail!("a busca traz {soma} acórdãos (< {MIN_ENTRADAS}): veio truncada? Nada foi gravado");
    }
    Ok(())
}

fn mostrar_falhas(falhas: &[(Entrada, String)]) {
    for (e, erro) in falhas {
        eprintln!("❌ {}/{}: {erro}", e.numero, e.ano);
    }
}

/// O que a rodada leu.
#[derive(Debug, Default)]
struct Leitura {
    lidos: Vec<Lido>,
    /// (rótulo, motivo).
    fora: Vec<(String, String)>,
    falhas: Vec<(Entrada, String)>,
}

/// Uma entrada da lista, com o inteiro teor quando há PDF com texto.
#[derive(Debug, Clone, PartialEq)]
struct Lido {
    e: Entrada,
    chave: Chave,
    teor: Option<Teor>,
}

impl Lido {
    fn em_imagem(&self) -> bool {
        self.teor.is_none() && self.e.url.is_some()
    }

    fn chave_da_lista(&self) -> Chave {
        (self.e.ano, self.e.numero)
    }

    /// Os dois são o mesmo julgamento: o mesmo auto de infração ou, sem o texto de um deles, a mesma parte.
    fn mesmo_julgamento(&self, o: &Lido) -> bool {
        match (&self.teor, &o.teor) {
            (Some(a), Some(b)) if !a.auto.is_empty() && !b.auto.is_empty() => a.auto == b.auto,
            _ => parte(&self.e) == parte(&o.e),
        }
    }
}

/// A parte, do título da lista ("Acórdão n. 159/2020 - EMPRESA FICTÍCIA LTDA").
fn nome_da_parte(e: &Entrada) -> &str {
    let nome = e.titulo.split_once('/').map_or("", |(_, n)| n);
    nome.trim_start_matches(|c: char| !c.is_alphabetic())
}

/// A parte, só com as letras e os algarismos.
fn parte(e: &Entrada) -> String {
    compacto(nome_da_parte(e))
}

/// Lê as entradas; `texto` baixa um PDF (ou o tira do cache). Para com [`MAX_FALHAS_SEGUIDAS`] sem baixar em sequência ou
/// com mais de [`MAX_FORA`] em 100 sem as marcas do acórdão.
fn ler_todos(
    lista: Vec<Result<Entrada, String>>,
    texto: impl Fn(&str) -> Result<String>,
) -> Result<Leitura> {
    let mut l = Leitura::default();
    let total = lista.len();
    let mut seguidas = 0usize;
    for entrada in lista {
        let e = match entrada {
            Ok(e) if e.ano >= ANO_MINIMO => e,
            Ok(_) => continue,
            Err(motivo) => {
                l.fora.push(("lista".to_string(), motivo));
                continue;
            }
        };
        let rotulo = format!("{}/{}", e.numero, e.ano);
        let teor = match e.url.as_deref().map(&texto) {
            None => Ok(None),
            Some(Ok(t)) => {
                seguidas = 0;
                ler(&t)
            }
            Some(Err(erro)) => {
                l.falhas.push((e, format!("{erro:#}")));
                seguidas += 1;
                if seguidas == MAX_FALHAS_SEGUIDAS {
                    mostrar_falhas(&l.falhas);
                    bail!(
                        "{MAX_FALHAS_SEGUIDAS} PDFs falharam em sequência: nada foi gravado. O texto dos que já vieram \
                         está no cache, e a próxima rodada continua dele"
                    );
                }
                continue;
            }
        };
        match teor {
            Ok(None) if e.ementa.is_empty() => l.fora.push((
                rotulo,
                "sem o inteiro teor em texto e sem a ementa na lista".into(),
            )),
            Ok(teor) => l.lidos.push(Lido {
                chave: teor.as_ref().map_or((e.ano, e.numero), |t| t.chave),
                e,
                teor,
            }),
            Err(erro) => l.fora.push((rotulo, format!("{erro:#}"))),
        }
    }
    if l.fora.len() * 100 > total * MAX_FORA {
        for (rotulo, motivo) in &l.fora {
            eprintln!("⤫  {rotulo}: {motivo}");
        }
        bail!(
            "{} de {total} acórdãos sem as marcas esperadas: o formato mudou? Nada foi gravado",
            l.fora.len()
        );
    }
    Ok(l)
}

// ───────────────────────────── o PDF ─────────────────────────────

/// O que se lê de um PDF com texto.
#[derive(Debug, Clone, PartialEq)]
struct Teor {
    chave: Chave,
    /// Do tipo do recurso à data da sessão, com o papel no lugar do nome das partes.
    identificacao: Vec<String>,
    /// As partes, com o nome, que não vai para o documento.
    partes: Vec<String>,
    ementa: String,
    /// Do RELATÓRIO até antes da DECISÃO.
    texto: Vec<String>,
    /// O parágrafo da DECISÃO, até "Participaram do julgamento".
    decisao: String,
    /// Os algarismos do auto de infração.
    auto: String,
}

/// O cabeçalho das páginas e o número delas.
static TIMBRE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"^(?:\d{1,3}|(?:GOVERNO DO )?ESTADO DO PIAU[ÍI]|SECRETARIA DA FAZENDA(?: DO ESTADO DO PIAU[ÍI])?|TRIBUNAL ADMINISTRATIVO DE RECURSOS FISCAIS\s*[–-]?\s*(?:TARF)?|(?:PRIMEIRA|SEGUNDA|1ª|2ª) C[ÂA]MARA(?: RECURSAL)?|(?:TRIBUNAL )?PLENO)$",
    )
    .unwrap()
});

/// As páginas do PDF, em linhas com os espaços colapsados, sem o cabeçalho e sem o número de cada uma.
/// Um parágrafo pode continuar na página seguinte, e um CPF também.
fn paginas(texto: &str) -> Vec<Vec<String>> {
    static NUMERO: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^\d{1,3}$").unwrap());
    // Os marcadores de lista vêm na fonte Wingdings.
    let texto = texto
        .replace('\u{ad}', "")
        .replace(|c| ('\u{e000}'..='\u{f8ff}').contains(&c), "•");
    // Os dois últimos algarismos, sozinhos na linha, seriam tomados pelo número da página.
    juntar_partidos(&texto)
        .split('\u{c}')
        .map(|pagina| {
            let mut ls: Vec<String> = pagina.lines().map(clean).collect();
            while ls
                .last()
                .is_some_and(|l| l.is_empty() || NUMERO.is_match(l))
            {
                ls.pop();
            }
            let ini = ls
                .iter()
                .position(|l| !l.is_empty() && !TIMBRE.is_match(l))
                .unwrap_or(ls.len());
            ls.split_off(ini)
        })
        .collect()
}

/// Lê o texto de um PDF: `None` se ele é imagem. Erro, com o motivo, se há texto e falta uma das marcas do acórdão.
fn ler(texto_do_pdf: &str) -> Result<Option<Teor>> {
    // Também "Nº 1//2021" e "Nº 1/25".
    static TITULO: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"^\W*AC[ÓO]RD[ÃA]O\s+N[º°o.]*\s*:?\s*(\d{1,4})\s*/{1,2}\s*(\d{4}|\d{2})\b")
            .unwrap()
    });
    // Também "I. EMENTA:".
    static EMENTA: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"^(?:I\s*\.\s*)?(?:EMENTA\s*[:.–-]?\s*)+").unwrap());
    // O relatório sem o título começa por "Contra a empresa …".
    static RELATORIO: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"^\W*RELAT[ÓO]RIO\W*$|^Contra a empresa\b").unwrap());
    // Com uma vírgula solta num (",DECISÃO").
    static DECISAO: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^\W*DECIS[ÃA]O\W*$").unwrap());
    static PARTICIPARAM: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"(?i)\bParticiparam\b|\bSala\s+(?:Virtual\s+)?das\s+Sess").unwrap()
    });
    static AUTO: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"(?i)\bAUTOS?\s+DE\s+INFRA\S+\s*(?:N[º°o.]*)?\s*:?\s*(\d[\d./-]*)").unwrap()
    });

    let n_paginas = texto_do_pdf.matches('\u{c}').count().max(1);
    let caracteres = texto_do_pdf.chars().filter(|c| !c.is_whitespace()).count();
    if caracteres / n_paginas < MIN_POR_PAGINA {
        return Ok(None);
    }
    // O acórdão começa na página do título: um PDF traz antes dela o formulário do débito e da ciência.
    let ls: Vec<String> = paginas(texto_do_pdf)
        .into_iter()
        .skip_while(|p| !p.iter().any(|l| TITULO.is_match(l)))
        .flatten()
        .collect();
    let (i_titulo, c) = ls
        .iter()
        .enumerate()
        .find_map(|(i, l)| TITULO.captures(l).map(|c| (i, c)))
        .ok_or_else(|| anyhow!("sem a linha \"ACÓRDÃO Nº n/aaaa\""))?;
    let ano: u32 = c[2].parse()?;
    let chave = (if ano < 100 { 2000 + ano } else { ano }, c[1].parse()?);
    let (identificacao, partes) = separar_partes(&ls[..i_titulo]);

    let depois = &ls[i_titulo + 1..];
    let i_relatorio = depois
        .iter()
        .position(|l| RELATORIO.is_match(l))
        .ok_or_else(|| anyhow!("sem o RELATÓRIO"))?;
    let ementa = junto(&depois[..i_relatorio]);
    // A ementa sem o rótulo (13 em 2.151) começa em maiúsculas.
    let comeco = trecho(&ementa);
    if !EMENTA.is_match(&ementa) && (ementa.is_empty() || comeco != comeco.to_uppercase()) {
        bail!("depois do título vem \"{comeco}\", não a ementa");
    }
    // A decisão é a última: o relatório pode transcrever outra.
    let texto = &depois[i_relatorio..];
    let i_decisao = texto
        .iter()
        .rposition(|l| DECISAO.is_match(l))
        .ok_or_else(|| anyhow!("sem a DECISÃO"))?;
    let decisao = junto(&texto[i_decisao + 1..]);
    let fim = PARTICIPARAM
        .find(&decisao)
        .ok_or_else(|| {
            anyhow!(
                "sem o \"Participaram do julgamento\" nem a \"Sala das Sessões\" depois da decisão"
            )
        })?
        .start();
    let decisao = decisao[..fim].trim_end().to_string();
    if decisao.is_empty() {
        bail!("a decisão está vazia");
    }
    Ok(Some(Teor {
        chave,
        auto: AUTO
            .captures(&identificacao.join(" "))
            .map(|c| c[1].chars().filter(char::is_ascii_digit).collect())
            .unwrap_or_default(),
        identificacao,
        partes,
        ementa: EMENTA.replace(&ementa, "").into_owned(),
        texto: sem_linhas_vazias_repetidas(&texto[..i_decisao]),
        decisao,
    }))
}

/// A identificação com o papel no lugar do nome das partes, e os nomes (D-TARFPI-8). O que vem depois do nome até o campo
/// seguinte (o resto do nome, o endereço, a inscrição) sai com ele; a linha do advogado sai inteira.
fn separar_partes(linhas: &[String]) -> (Vec<String>, Vec<String>) {
    static PARTE: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"^(RECORR(?:ENTE|ID[OA])S?|CONTRIBUINTES?|INTERESSAD[OA]S?|AUTUAD[OA]S?|ADVOGAD[OA]S?)\b\s*:?\s*(.*)$")
            .unwrap()
    });
    static OUTRO_CAMPO: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(
            r"^(?:RECURSOS?|AUTOS?|PROCESSO|RELATORA?|PROLATORA?|REDATORA?|(?i:sess[ãa]o))\b",
        )
        .unwrap()
    });
    let mut campos: Vec<String> = Vec::new();
    let mut partes: Vec<(usize, String, String)> = Vec::new();
    let mut na_parte = false;
    for l in linhas.iter().filter(|l| !l.is_empty()) {
        if let Some(c) = PARTE.captures(l) {
            partes.push((campos.len(), c[1].to_string(), c[2].to_string()));
            na_parte = true;
        } else if na_parte && !OUTRO_CAMPO.is_match(l) {
            let nome = &mut partes.last_mut().unwrap().2;
            *nome = format!("{nome} {l}");
        } else {
            campos.push(l.clone());
            na_parte = false;
        }
    }
    for (i, rotulo, nome) in partes.iter().rev() {
        if !rotulo.starts_with("ADVOGAD") {
            campos.insert(*i, format!("{rotulo}: {}", papel(nome)));
        }
    }
    (
        campos,
        partes.into_iter().map(|(_, _, nome)| nome).collect(),
    )
}

/// O papel de quem está na linha da parte, sem o nome: a Fazenda, o contribuinte ou os dois. O órgão que julgou fica escrito.
fn papel(nome: &str) -> &str {
    static ORGAO: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"\b(?:CAMARA|PLENO|TRIBUNAL|COJUL|JULGADORES|INSTANCIA|UNATRI)\b").unwrap()
    });
    static FAZENDA: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"\b(?:FAZENDA PUBLICA|SECRETARIA DA FAZENDA|PROCURADORIA GERAL|SEFAZ|ESTADO DO PIAUI|ESTADUAL|DO ESTADO|DO PIAUI)\b")
            .unwrap()
    });
    let n = normal(nome);
    let resto = FAZENDA.replace_all(&n, "");
    let ha_outro = resto
        .split(|c: char| !c.is_alphanumeric())
        .any(|p| p.len() > 3);
    match (resto != n, ha_outro) {
        _ if ORGAO.is_match(&n) => nome,
        (true, false) => "a Fazenda Pública Estadual",
        (true, true) => "a Fazenda Pública Estadual e o contribuinte",
        (false, _) => "o contribuinte",
    }
}

/// Os nomes de pessoa das partes. Cada linha é uma parte só: o "LTDA" ou o "S/A" diz que ela é empresa, mesmo que o começo
/// pareça nome ("FICTÍCIA MECÂNICA E ENGENHARIA LTDA"). A firma de uma pessoa leva o ramo ou a forma depois do nome dela
/// ("FULANO DE TAL RESTAURANTE ME", "FULANO DE TAL EIRELI", "FULANO DE TAL E CIA LTDA").
fn nomes_das_partes<'a>(partes: impl IntoIterator<Item = &'a str>) -> Vec<Regex> {
    static EMPRESA: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"\b(?:LTDA|LIMITADA|S[ /.]{1,2}A)\b|(?:[^EA]|[^D][EA]) SA\b").unwrap()
    });
    static DEPOIS_DO_NOME: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(
            r"(?i)\s+(?:e\s+cia|eirel+i|me[ei]|restaurante|papelaria|tecidos|mercadorias|com[ée]rcio|ativid)\b.*",
        )
        .unwrap()
    });
    let nomes: Vec<_> = partes
        .into_iter()
        .flat_map(|p| p.split(['(', ')']))
        .filter(|p| {
            let n = normal(p);
            n.contains(" E CIA") || !EMPRESA.is_match(&n)
        })
        .map(|p| DEPOIS_DO_NOME.replace(p, ""))
        .collect();
    pessoas(nomes.iter().map(AsRef::as_ref))
}

/// As linhas num parágrafo só.
fn junto(ls: &[String]) -> String {
    clean(&ls.join(" "))
}

fn sem_linhas_vazias_repetidas(ls: &[String]) -> Vec<String> {
    let mut out: Vec<String> = Vec::with_capacity(ls.len());
    for l in ls {
        if !l.is_empty() || out.last().is_some_and(|u| !u.is_empty()) {
            out.push(l.clone());
        }
    }
    out
}

fn trecho(s: &str) -> String {
    s.chars().take(80).collect()
}

/// `s` em maiúsculas e sem acentos, para comparar ("IMPROCEDÊNTE", "infraçao").
fn normal(s: &str) -> String {
    s.to_uppercase()
        .chars()
        .map(|c| match c {
            'Á' | 'À' | 'Â' | 'Ã' => 'A',
            'É' | 'Ê' => 'E',
            'Í' => 'I',
            'Ó' | 'Ô' | 'Õ' => 'O',
            'Ú' | 'Ü' => 'U',
            'Ç' => 'C',
            c => c,
        })
        .collect()
}

/// Só as letras e os algarismos de `s`, normalizados: a mesma ementa na lista e no PDF, com quebras e espaços diferentes.
fn compacto(s: &str) -> String {
    normal(s).chars().filter(|c| c.is_alphanumeric()).collect()
}

// ───────────────────────────── a identidade ─────────────────────────────

/// Um acórdão por julgamento, com o título (D-TARFPI-3, D-TARFPI-4); os avisos; e os que ficam de fora, com o motivo.
///
/// - Quando o PDF e a lista dizem números diferentes, vale o do PDF; a exceção é o número do PDF que já é, na lista, de
///   outro julgamento, ou é de antes de [`ANO_MINIMO`]: aí o PDF errou, e vale o da lista.
/// - Entre as cópias do mesmo julgamento, fica a que tem o número certo também na lista, depois a que tem texto, depois a
///   que tem arquivo, e por fim a da pasta de menor número.
/// - Dois julgamentos com o mesmo número: o publicado primeiro fica com o título simples, e o outro leva o órgão. Se um PDF
///   de outra parte com esse número não baixou (`nao_baixou`), eles esperam a próxima rodada, que saberá a ordem.
fn unicos(mut lidos: Vec<Lido>, nao_baixou: &[&Entrada]) -> Unicos {
    let mut avisos = Vec::new();
    let mut fora = Vec::new();
    let numero = |(ano, n): Chave| format!("{n}/{ano}");

    let trocas: Vec<(usize, Chave)> = lidos
        .iter()
        .enumerate()
        .filter(|(_, l)| l.chave != l.chave_da_lista())
        .map(|(i, l)| {
            let de_outro = lidos.iter().any(|o| {
                o.chave_da_lista() == l.chave && o.chave == l.chave && !o.mesmo_julgamento(l)
            });
            let fica = if de_outro || l.chave.0 < ANO_MINIMO {
                l.chave_da_lista()
            } else {
                l.chave
            };
            avisos.push(format!(
                "a lista diz {}, e o PDF diz {}: fica {}",
                numero(l.chave_da_lista()),
                numero(l.chave),
                numero(fica)
            ));
            (i, fica)
        })
        .collect();
    for (i, chave) in trocas {
        lidos[i].chave = chave;
    }

    let mut grupos: BTreeMap<Chave, Vec<Lido>> = BTreeMap::new();
    for l in lidos {
        grupos.entry(l.chave).or_default().push(l);
    }
    let mut out = Vec::new();
    for (chave, mut grupo) in grupos {
        let titulo = format!("Acórdão TARF/PI nº {}", numero(chave));
        if nao_baixou
            .iter()
            .any(|e| (e.ano, e.numero) == chave && grupo.iter().all(|l| parte(&l.e) != parte(e)))
        {
            fora.push((
                numero(chave),
                "outro PDF com este número não baixou; espera a próxima rodada".to_string(),
            ));
            continue;
        }
        grupo.sort_by_key(|l| {
            (
                l.chave_da_lista() != chave,
                l.teor.is_none(),
                l.e.url.is_none(),
                l.e.url.as_deref().and_then(pasta),
            )
        });
        let mut julgamentos: Vec<Lido> = Vec::new();
        for l in grupo {
            if !julgamentos.iter().any(|j| j.mesmo_julgamento(&l)) {
                julgamentos.push(l);
            }
        }
        julgamentos.sort_by(|a, b| a.e.publicacao.cmp(&b.e.publicacao));
        let mut julgamentos = julgamentos.into_iter();
        out.extend(julgamentos.next().map(|l| (titulo.clone(), l)));
        let mut usados = Vec::new();
        for l in julgamentos {
            match l.teor.as_ref().and_then(|t| orgao(&t.decisao)) {
                Some(o) if !usados.contains(&o) => {
                    usados.push(o);
                    let com_orgao = format!("{titulo} ({o})");
                    avisos.push(format!(
                        "o {} é de dois julgamentos: o mais novo entra como \"{com_orgao}\"",
                        numero(chave)
                    ));
                    out.push((com_orgao, l));
                }
                _ => fora.push((
                    numero(chave),
                    format!(
                        "outro julgamento com o mesmo número, publicado em {}, sem um órgão que os distinga",
                        l.e.publicacao
                    ),
                )),
            }
        }
    }
    (out, avisos, fora)
}

/// Os títulos cujo `.md` foi gravado só com a ementa e que agora têm o texto no portal.
fn agora_com_texto<'a>(dir: &Path, unicos: &'a [(String, Lido)]) -> Vec<&'a str> {
    unicos
        .iter()
        .filter(|(_, l)| l.teor.is_some())
        .filter(|(t, _)| {
            std::fs::read_to_string(dir.join(format!("{}.md", mddoc::slug(t))))
                .is_ok_and(|md| md.contains(AVISO_IMAGEM) || md.contains(AVISO_SEM_ARQUIVO))
        })
        .map(|(t, _)| t.as_str())
        .collect()
}

// ───────────────────────────── um documento por acórdão ─────────────────────────────

/// O documento de um acórdão (D-TARFPI-7). `pessoas` são as partes da lista inteira que são pessoas: as que estão no título
/// ou no endereço deste (o de "FULANO DE TAL LTDA" também) saem do texto, e o `link` passa a ser a busca (D-TARFPI-8).
/// As marcas do CPF e do CNPJ entram depois de a ementa da lista e a do PDF ([`ementa`]) e os autos de infração
/// ([`Lido::mesmo_julgamento`]) se compararem, pelos algarismos, e antes do resumo, que corta o texto.
fn documento(titulo: &str, l: &Lido, pessoas: &[Regex]) -> Doc {
    let url = l.e.url.as_deref().unwrap_or_default();
    let arquivo = url.replace(|c: char| !c.is_alphabetic(), " ");
    let nomes: Vec<Regex> = pessoas
        .iter()
        .filter(|n| n.is_match(nome_da_parte(&l.e)) || n.is_match(&arquivo))
        .cloned()
        .collect();
    let link = if url.is_empty() || !nomes.is_empty() {
        url_da_busca(
            &format!("tipo:{TIPO} AND \"{}/{}\"", l.e.numero, l.e.ano),
            false,
        )
    } else {
        url.to_string()
    };
    let mut l = sem_nomes(l, nomes);
    let mut marcas = Marcas::default();
    let ementa = marcas.tirar(&ementa(&l));
    if let Some(t) = &mut l.teor {
        t.decisao = marcas.tirar(&t.decisao);
    }
    let l = &l;
    let numero = format!("{}/{}", l.chave.1, l.chave.0);
    let publicacao = data_da_lista(&l.e.publicacao);
    let mut corpo = match &l.teor {
        Some(t) => {
            let mut corpo = t.identificacao.clone();
            corpo.push(format!("ACÓRDÃO Nº {numero}"));
            corpo.push(format!("EMENTA: {ementa}"));
            corpo.push(String::new());
            corpo.extend(t.texto.iter().cloned());
            corpo.push("DECISÃO".to_string());
            corpo.push(t.decisao.clone());
            corpo.join("\n")
        }
        None => {
            let aviso = if l.em_imagem() {
                AVISO_IMAGEM
            } else {
                AVISO_SEM_ARQUIVO
            };
            format!(
                "{aviso}\n\nACÓRDÃO Nº {numero}\nData no portal: {publicacao}\nEMENTA: {ementa}"
            )
        }
    };
    let mut resumo = format!("{}\n\n{ementa}", primeira_linha(l, &ementa));
    let mut h = mddoc::cabecalho_jurisprudencia(titulo, temas(&ementa), &link);
    marcas.fechar(&mut [&mut h.ementa, &mut resumo, &mut corpo]);
    (h, Some(resumo), corpo)
}

/// O acórdão sem o nome de pessoas e sem a placa de veículos (D-TARFPI-8): `nomes`, os da lista, e quem o PDF diz que é parte
/// ou apresenta no texto.
fn sem_nomes(l: &Lido, mut nomes: Vec<Regex>) -> Lido {
    let mut l = l.clone();
    if let Some(t) = &mut l.teor {
        let texto = t.texto.join("\n");
        nomes.extend(nomes_das_partes(t.partes.iter().map(String::as_str)));
        nomes.extend(pessoas_do_texto(&texto));
        let limpo = |s: &str| sem_dados_pessoais(s, &nomes);
        t.texto = limpo(&texto).lines().map(str::to_string).collect();
        t.identificacao = t.identificacao.iter().map(|s| limpo(s)).collect();
        t.ementa = limpo(&t.ementa);
        t.decisao = limpo(&t.decisao);
    }
    l.e.ementa = sem_dados_pessoais(&l.e.ementa, &nomes);
    l
}

/// A ementa da lista, que não traz o cabeçalho das páginas no meio; a do PDF, se a da lista não está nele (o título errado,
/// a entrada sem ementa).
fn ementa(l: &Lido) -> String {
    let da_lista = &l.e.ementa;
    match &l.teor {
        Some(t) if da_lista.is_empty() || !compacto(&t.ementa).contains(&compacto(da_lista)) => {
            t.ementa.clone()
        }
        _ => da_lista.clone(),
    }
}

/// "2020/03/17" → "17/03/2020".
fn data_da_lista(s: &str) -> String {
    s.split('/').rev().collect::<Vec<_>>().join("/")
}

/// "Resultado: cobrança mantida em parte (auto de infração procedente em parte). Recurso Voluntário, julgado pela Segunda
/// Câmara Recursal em 17/03/2020. Votação: por unanimidade."
fn primeira_linha(l: &Lido, ementa: &str) -> String {
    let itens = itens(ementa).map_or("", |i| &ementa[i..]);
    let texto = if itens.is_empty() { ementa } else { itens };
    let decisao = l.teor.as_ref().map_or("", |t| &t.decisao);
    let identificacao = l.teor.as_ref().map(|t| t.identificacao.as_slice());
    let recurso = identificacao
        .and_then(|i| i.iter().find(|l| l.starts_with("RECURSO")))
        .and_then(|l| recurso(l))
        .or_else(|| recurso(ementa));
    let mut partes = Vec::new();
    // Quando a ementa e a decisão dizem resultados diferentes, valem as palavras da decisão, sem tradução. Também na que
    // diz "PROCEDENTE EM PARTE" e manda o processo para novo julgamento.
    let (da_ementa, da_decisao) = (
        resultado(texto, !itens.is_empty()),
        resultado(decisao, true),
    );
    let divergem = da_decisao.is_some()
        && (da_ementa.is_some_and(|r| Some(r) != da_decisao)
            || normal(decisao).contains("NOVO JULGAMENTO"));
    let resultado = da_ementa
        .or(da_decisao)
        .filter(|r| !divergem && !desmentido(recurso, texto, r));
    match resultado {
        Some(r) => partes.push(format!("Resultado: {r}.")),
        None => {
            let d = dito(if divergem { "" } else { itens }, decisao);
            if !d.is_empty() {
                let ponto = if d.ends_with('…') { "" } else { "." };
                partes.push(format!("Decisão: {d}{ponto}"));
            }
        }
    }

    if let Some(t) = &l.teor {
        let recurso = recurso.unwrap_or("Processo");
        // Quem recorreu não vai aqui: o campo "RECORRENTE" erra (D-TARFPI-5).
        let mut julgado = recurso.to_string();
        julgado.push_str(if recurso.starts_with("Recursos") {
            ", julgados"
        } else {
            ", julgado"
        });
        if let Some(o) = orgao(&t.decisao) {
            julgado.push_str(if o.ends_with("Pleno") {
                " pelo "
            } else {
                " pela "
            });
            julgado.push_str(o);
        }
        if let Some(d) = sessao(&t.identificacao) {
            julgado.push_str(&format!(" em {d}"));
        }
        partes.push(format!("{julgado}."));
    } else {
        partes.extend(recurso.map(|r| format!("{r}.")));
        partes.push(format!(
            "Data no portal: {}.",
            data_da_lista(&l.e.publicacao)
        ));
    }
    if let Some(v) = votacao(texto).or_else(|| votacao(decisao)) {
        partes.push(format!("Votação: {v}."));
    }
    partes.join(" ")
}

/// Onde começam os itens da ementa ("I. Recurso Voluntário conhecido e provido…"); às vezes sem o ponto ("I Recurso"),
/// sem o item I ("II. Recurso") ou com algarismos ("1. Trata-se…"). Quando só a votação tem o numeral, ou nada tem, a
/// frase do recurso é o começo.
fn itens(ementa: &str) -> Option<usize> {
    static ITEM: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(
            r#"(?:^|[.;:,)"”]\s*)(?:(I{1,2})\s*[.–)-]|(1)\s*[.–)-]\s)\s*\p{L}|\s(I{1,2})\s*[.–)-]?\s*(?i:recurso|preliminar|decis|por\s|no\s+m[ée]rito)"#,
        )
        .unwrap()
    });
    static DO_RECURSO: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"(?i)\brecursos?\b.*\b(?:conhecid|provid|improvid|desprovid)").unwrap()
    });
    let numeral = ITEM
        .captures(ementa)
        .and_then(|c| (1..=3).find_map(|g| c.get(g)))
        .map(|m| m.start());
    if numeral.is_some_and(|i| !dito_dos_itens(&ementa[i..]).is_empty()) {
        return numeral;
    }
    let antes = ementa[..numeral.unwrap_or(ementa.len())].trim_end_matches(['.', ' ']);
    let frase = antes.rfind(". ").map_or(0, |i| i + 2);
    if DO_RECURSO.is_match(&antes[frase..]) || numeral.is_some() {
        Some(frase)
    } else {
        None
    }
}

/// Os temas da ementa, até o item "I."; a ementa inteira, quando ela não tem itens ou começa por eles.
fn temas(ementa: &str) -> &str {
    let temas = itens(ementa).map_or(ementa, |i| ementa[..i].trim());
    if temas.chars().count() < 12 {
        ementa
    } else {
        temas
    }
}

/// O que o texto diz do auto de infração (D-TARFPI-6): o último dito, que é o do tribunal. `None` se ele não o diz, ou se a
/// mesma frase diz duas coisas ("o auto nº 1 PROCEDENTE e o auto nº 2 IMPROCEDENTE"). Só valem as formas conhecidas: na
/// dúvida, calado. `itens` diz se o texto são os itens da ementa ou a decisão; nos temas, "NULIDADE DO AUTO DE INFRAÇÃO"
/// costuma ser o pedido, e não o resultado.
fn resultado(texto: &str, itens: bool) -> Option<&'static str> {
    const AUTO: &str = r"(?:AUTOS? DE INFRACAO|LANCAMENTOS?(?: TRIBUTARIOS?)?|AVISO DE DEBITO|ACAO FISCAL|AUTUACAO(?: FISCAL)?)(?:,? (?:N[º°O.]* ?)?\d(?:[\d./-]*\d)?,?)?";
    const DITO: &str = r"(?:(?:TOTALMENTE|INTEGRALMENTE|PARCIALMENTE) )?(?:IMPROCEDENTES?(?: EM PARTE)?|PROCEDENTES?,?(?: EM PARTE| PARCIALMENTE)?|NUL[OA]S?|INSUBSISTENTES?)";
    // "considerar o Auto de Infração PROCEDENTE EM PARTE", "julgar IMPROCEDENTE o auto de infração", "declarado NULO por
    // vício formal o auto de infração".
    static DEPOIS: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(&format!(
            r"\b{AUTO} (?:(?:JULGAD[OA]|DECLARAD[OA]|CONSIDERAD[OA]|MANTID[OA]|COMO) )?({DITO})\b"
        ))
        .unwrap()
    });
    static ANTES: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(&format!(
            r"\b(?:CONSIDERA|JULGA|DECLARA|DECRETA|MANT|RECONHEC)\w*(?:-SE)?,? (?:COMO |A |O )?({DITO}),? (?:POR VICIO(?: \w+){{0,3}},? )?(?:[OA]S? )?{AUTO}\b"
        ))
        .unwrap()
    });
    // "a IMPROCEDÊNCIA do auto de infração", "anular o auto de infração".
    static SUBSTANTIVO: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(&format!(
            r"\b((?:IM)?PROCEDENCIA(?: PARCIAL| EM PARTE)?|NULIDADE|ANULAR|ANULANDO),? (?:D[OA]S? |[OA]S? ){AUTO}\b"
        ))
        .unwrap()
    });
    let t = normal(&clean(texto));
    let mut ditos: Vec<(usize, &str)> = Vec::new();
    for (forma, vale) in [(&DEPOIS, true), (&ANTES, true), (&SUBSTANTIVO, itens)] {
        for c in forma.captures_iter(&t).filter(|_| vale) {
            let (todo, dito) = (c.get(0).unwrap(), c.get(1).unwrap().as_str());
            if do_tribunal(&t[..todo.start()], dito, &t[todo.end()..]) {
                ditos.push((todo.start(), dito));
            }
        }
    }
    let (i, dito) = *ditos.iter().max_by_key(|(i, _)| *i)?;
    let frase = t[..i].rfind(['.', ';']).unwrap_or(0);
    ditos
        .iter()
        .all(|(j, d)| *j < frase || cobranca(d) == cobranca(dito))
        .then(|| cobranca(dito))
}

/// O que o dito sobre o auto quer dizer da cobrança.
fn cobranca(dito: &str) -> &'static str {
    if dito.contains("PARTE") || dito.contains("PARCIAL") {
        "cobrança mantida em parte (auto de infração procedente em parte)"
    } else if dito.contains("NUL") {
        "cobrança anulada (auto de infração nulo)"
    } else if dito.contains("IMPROC") || dito.contains("INSUBS") {
        "cobrança cancelada (auto de infração improcedente)"
    } else {
        "cobrança mantida (auto de infração procedente)"
    }
}

/// O dito é a conclusão do tribunal: não é negado, nem o voto vencido ou o pedido de alguém, nem o de uma decisão anterior
/// que o tribunal não manteve ("reformar o acórdão que considerou o auto PROCEDENTE"), nem só de uma parte do auto.
fn do_tribunal(antes: &str, dito: &str, depois: &str) -> bool {
    static NEGADO: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(
            r"\bNAO (?:(?:SE|HA|E|FOI|CONSIDER|JULG|DECLAR|DECRET|RECONHEC|MANT)\w*\b[^,]*)?$",
        )
        .unwrap()
    });
    static DE_OUTRO: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"\b(?:VENCID|VOTOU|VOTAVA|VOTARAM|DIVERG|OPIN|PEDIDO|PLEITE|PRETEN|ALEG|SUSTENT|REQUER)")
            .unwrap()
    });
    static ANTERIOR: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"\bQUE (?:HAVIA )?(?:(?:JULG|CONSIDER|DECLAR|DECRET|DECID|ENTEND|RECONHEC|MANT)\w*\b.*)?$")
            .unwrap()
    });
    static MANTIDA: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"\b(?:MANT|MANUTEN|CONFIRM|RATIFIC)\w* (?:[OA] |D[OA] )?(?:TEOR D[OA] )?(?:DECISAO|ACORDAO)\b")
            .unwrap()
    });
    // "considerar a NULIDADE do auto", "declarou a IMPROCEDÊNCIA do auto", "– PROCEDÊNCIA DO AUTO DE INFRAÇÃO", mas não
    // "superada a NULIDADE do auto".
    static AFIRMADO: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(
            r"\b(?:DECLAR|RECONHEC|DECRET|CONSIDER|ACOLH|ACAT|MANT|CONFIRM|RESTABELEC)\w* A $",
        )
        .unwrap()
    });
    static EM_PARTE: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"^,? (?:EM PARTE|PARCIAL|QUANTO|(?:EM|COM) RELACAO|APENAS|SOMENTE|NO TOCANTE|SALVO|EXCETO)")
            .unwrap()
    });
    let frase = antes.rsplit(['.', ';']).next().unwrap_or_default();
    let solto = frase.trim().is_empty() || frase.trim_end().ends_with(['-', '–']);
    let afirmado = match dito {
        "NULIDADE" => AFIRMADO.is_match(frase),
        d if d.contains("PROCEDENCIA") => solto || AFIRMADO.is_match(frase),
        _ => true,
    };
    afirmado
        && !NEGADO.is_match(frase)
        && !DE_OUTRO.is_match(frase)
        && ANTERIOR
            .find(frase)
            .is_none_or(|m| MANTIDA.is_match(&frase[..m.start()]))
        && !EM_PARTE.is_match(depois)
}

/// O recurso desmente o resultado ("Recurso Voluntário não provido … Auto de Infração IMPROCEDENTE"): o tribunal errou uma
/// das duas palavras, e o coletor não escolhe qual.
fn desmentido(recurso: Option<&str>, texto: &str, resultado: &str) -> bool {
    static NEGADO: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"\b(?:NAO PROVI|NEG\w+ PROVI|IMPROVI|DESPROVI)(?:D|MENTO)").unwrap()
    });
    let t = normal(texto);
    let negado = NEGADO.is_match(&t);
    let provido = NEGADO.replace_all(&t, "").contains("PROVI");
    let mantida = resultado.starts_with("cobrança mantida (");
    let desfeita = resultado.contains("cancelada") || resultado.contains("anulada");
    match recurso {
        _ if negado == provido => false,
        Some("Recurso Voluntário") => (negado && desfeita) || (provido && mantida),
        Some("Recurso de Ofício") => (negado && mantida) || (provido && desfeita),
        _ => false,
    }
}

/// As palavras do tribunal nos itens da ementa, sem os algarismos e sem a votação.
fn dito_dos_itens(itens: &str) -> String {
    static NUMERAL: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"(^|[.;]\s*)(?:[IVX]{1,4}|\d{1,2})(?:\s*[.–)-]\s*|\s+)").unwrap()
    });
    static VOTOS: LazyLock<Regex> = LazyLock::new(|| {
        // "Decisão por unanimidade", "Por maioria dos votos, vencido o conselheiro…", mas não "Por unanimidade, conhecido o…".
        Regex::new(
            r"(?i)^(?:decis[ãa]o\s+)?(?:tomada\s+)?(?:por|un[âa]nime)\b(?:[^,]*$|.*\bvencid)",
        )
        .unwrap()
    });
    NUMERAL
        .replace_all(itens, "$1")
        .replace("; ", ". ")
        .split(". ")
        .map(|f| f.trim().trim_end_matches(['.', ';', ',']))
        .filter(|f| !f.is_empty() && !VOTOS.is_match(f))
        .collect::<Vec<_>>()
        .join(". ")
}

/// As palavras do tribunal, quando ele não fala do auto: as dos itens da ementa ou, sem itens, o que a decisão decidiu.
fn dito(itens: &str, decisao: &str) -> String {
    static DECIDIU: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"(?i)\bdecid\w+\s*,?\s*(?:por\s+\w+\s*,\s*)?").unwrap());
    // Os itens às vezes começam pela tese ("I. O AUTO FOI LAVRADO POR…"); o que o tribunal decidiu vem depois.
    static DECIDIDO: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"(?i)^(?:em sede|preliminar|acolhid|afastad|no m[ée]rito)|\brecursos?\b.*\b(?:conhec|recebid|provi|improvi|desprovi|prejudicad)")
            .unwrap()
    });
    let itens = dito_dos_itens(itens);
    let frases: Vec<&str> = itens.split(". ").collect();
    let i = frases
        .iter()
        .position(|f| DECIDIDO.is_match(f))
        .unwrap_or(0);
    let mut dito = frases[i..].join(". ");
    if dito.is_empty() {
        let de = DECIDIU.find(decisao).map_or(0, |m| m.end());
        dito = decisao[de..].trim_end_matches('.').to_string();
    }
    // O que passa disto está na ementa, logo abaixo no resumo.
    match dito.char_indices().nth(400) {
        Some((i, _)) => {
            let fim = dito[..i].rfind(". ").or(dito[..i].rfind(' ')).unwrap_or(i);
            format!("{}…", sem_marca_partida(&dito[..fim]))
        }
        None => dito,
    }
}

/// O tipo do recurso, na linha "RECURSO VOLUNTÁRIO: 296/2016" ou na ementa.
fn recurso(texto: &str) -> Option<&'static str> {
    static OFICIO: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"\bRECURSOS?\b[^.;:]{0,30}?\bOFICIO\b").unwrap());
    static VOLUNTARIO: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"\bRECURSOS?\b[^.;:]{0,30}?\bVOLUNTARIO\b").unwrap());
    let t = normal(texto);
    if t.contains("RECURSO DE REVISTA") {
        return Some("Recurso de Revista");
    }
    match (OFICIO.is_match(&t), VOLUNTARIO.is_match(&t)) {
        (true, true) => Some("Recursos de Ofício e Voluntário"),
        (true, false) => Some("Recurso de Ofício"),
        (false, true) => Some("Recurso Voluntário"),
        (false, false) => None,
    }
}

/// O órgão que julgou, no começo da decisão ("A Segunda Câmara Recursal do Tribunal…", "O Pleno do Tribunal…").
fn orgao(decisao: &str) -> Option<&'static str> {
    let comeco: String = normal(decisao).chars().take(80).collect();
    [
        ("PRIMEIRA CAMARA", "Primeira Câmara Recursal"),
        ("SEGUNDA CAMARA", "Segunda Câmara Recursal"),
        ("PLENO", "Tribunal Pleno"),
    ]
    .iter()
    .find(|(marca, _)| comeco.contains(marca))
    .map(|(_, nome)| *nome)
}

/// "Sessão realizada em 1º de março de 2020." → "01/03/2020".
fn sessao(identificacao: &[String]) -> Option<String> {
    static SESSAO: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(
            r"(?i)\bsess[ãa]o\b.{0,40}?\b(\d{1,2})\s*[º°ªo]?\s*(?:de\s+(\p{L}+)\s+de\s+|[/.](\d{1,2})[/.])(\d{4})\b",
        )
        .unwrap()
    });
    const MESES: [&str; 12] = [
        "JANEIRO",
        "FEVEREIRO",
        "MARCO",
        "ABRIL",
        "MAIO",
        "JUNHO",
        "JULHO",
        "AGOSTO",
        "SETEMBRO",
        "OUTUBRO",
        "NOVEMBRO",
        "DEZEMBRO",
    ];
    let texto = identificacao.join(" ");
    let c = SESSAO.captures(&texto)?;
    let dia: usize = c[1].parse().ok()?;
    let mes = match c.get(2) {
        Some(m) => MESES.iter().position(|x| *x == normal(m.as_str()))? + 1,
        None => c[3].parse().ok()?,
    };
    ((1..=31).contains(&dia) && (1..=12).contains(&mes))
        .then(|| format!("{dia:02}/{mes:02}/{}", &c[4]))
}

/// "por unanimidade", "por maioria", "por voto de qualidade", e mais de um quando o texto diz.
fn votacao(texto: &str) -> Option<String> {
    let t = normal(texto);
    let votos: Vec<&str> = [
        (["UNANIMIDADE", "UNANIME"].as_slice(), "por unanimidade"),
        (&["MAIORIA"], "por maioria"),
        (
            &["VOTO DE QUALIDADE", "VOTO DE DESEMPATE", "VOTO DE MINERVA"],
            "por voto de qualidade",
        ),
    ]
    .iter()
    .filter(|(marcas, _)| marcas.iter().any(|m| t.contains(m)))
    .map(|(_, voto)| *voto)
    .collect();
    (!votos.is_empty()).then(|| votos.join(" e "))
}

#[cfg(test)]
mod tests {
    use super::*;

    // Um acórdão no formato dos PDFs (`pdftotext -layout`), cortado, com os nomes, os números e o CPF trocados por
    // fictícios; e o que há de texto num PDF em imagem.
    const ACORDAO: &str = include_str!("../tests/fixtures/pi-tarf-ofvol.txt");
    const IMAGEM: &str = include_str!("../tests/fixtures/pi-tarf-imagem.txt");
    const EMENTA_DA_LISTA: &str = "OBRIGAÇÃO PRINCIPAL E MULTA – ICMS – FALTA DE REGISTRO DE NOTAS FISCAIS DE COMPRAS – \
        NULIDADE DA DECISÃO – RECURSO DE OFÍCIO PREJUDICADO - IMPROCEDÊNCIA DO AUTO DE INFRAÇÃO. I. Recurso Voluntário \
        conhecido e provido para modificar a Decisão de Primeira Instância e considerar o Auto de Infração IMPROCEDÊNTE, \
        restando prejudicado o Recurso de Ofício. II. Decisão por unanimidade.";

    /// A entrada da lista; `pasta` 0 é a decisão sem arquivo.
    fn entrada(numero: u32, parte: &str, publicacao: &str, pasta: u32) -> Entrada {
        Entrada {
            numero,
            ano: 2020,
            titulo: format!("Acórdão n. {numero}/2020 - {parte}"),
            url: (pasta > 0).then(|| {
                format!("https://exemplo.invalid/ARQUIVO_PRINCIPAL_LEGISLACAO/{pasta}/ACORDAO.pdf")
            }),
            publicacao: publicacao.to_string(),
            ementa: EMENTA_DA_LISTA.to_string(),
        }
    }

    fn lido(e: Entrada, texto: Option<&str>) -> Lido {
        let teor = texto.and_then(|t| ler(t).unwrap());
        Lido {
            chave: teor.as_ref().map_or((e.ano, e.numero), |t| t.chave),
            e,
            teor,
        }
    }

    /// O acórdão da fixture com outro número, auto de infração e órgão.
    fn acordao(numero: &str, auto: &str, orgao: &str) -> String {
        ACORDAO
            .replace("Nº 0922/2020", &format!("Nº {numero}"))
            .replace("1500000000179", auto)
            .replace("A Segunda Câmara Recursal", orgao)
    }

    fn titulos(u: &[(String, Lido)]) -> Vec<(&str, Option<u32>)> {
        u.iter()
            .map(|(t, l)| (t.as_str(), l.e.url.as_deref().and_then(pasta)))
            .collect()
    }

    // ───────────── o PDF ─────────────

    #[test]
    fn le_a_identificacao_a_ementa_e_a_decisao() {
        let t = ler(ACORDAO).unwrap().unwrap();
        assert_eq!(t.chave, (2020, 922));
        assert_eq!(t.auto, "1500000000179");
        assert_eq!(t.identificacao.len(), 6);
        assert_eq!(
            t.identificacao[0],
            "RECURSOS DE OFÍCIO/VOLUNTÁRIO: 999/2017"
        );
        assert_eq!(sessao(&t.identificacao).as_deref(), Some("03/03/2020"));
        assert_eq!(compacto(&t.ementa), compacto(EMENTA_DA_LISTA));
        assert_eq!(orgao(&t.decisao), Some("Segunda Câmara Recursal"));
    }

    #[test]
    fn o_cabecalho_das_paginas_e_as_assinaturas_saem() {
        let t = ler(ACORDAO).unwrap().unwrap();
        // O parágrafo continua na página seguinte, sem o número e o cabeçalho no meio.
        assert!(
            t.texto
                .join("\n")
                .contains("estoque paralelo de\nmercadorias. Esse procedimento"),
            "{:?}",
            t.texto
        );
        assert!(
            t.decisao.ends_with(
                "modificar a Decisão de Primeira Instância e considerar o Auto de Infração IMPROCEDENTE, restando \
                 prejudicado o Recurso de Ofício."
            ),
            "{}",
            t.decisao
        );
    }

    #[test]
    fn o_formulario_antes_do_acordao_fica_de_fora() {
        let form = "ESTADO DO PIAUÍ\nNº 999\nACÓRDÃO\nNome Empresarial: FULANA DE TAL\nCientifico que recebi o ACÓRDÃO \
                    Nº 999 como resultado\nAssinado por SICRANA:12345678909\n\u{c}";
        assert_eq!(
            ler(&format!("{form}{ACORDAO}")).unwrap(),
            ler(ACORDAO).unwrap()
        );
    }

    #[test]
    fn a_decisao_e_a_ultima_e_o_titulo_dela_aceita_pontuacao() {
        let transcrita = ACORDAO.replace(
            "VOTO\n",
            "DECISÃO\n\nA 1ª instância julgou o auto PROCEDENTE.\n\nVOTO\n",
        );
        let t = ler(&transcrita).unwrap().unwrap();
        assert!(t.decisao.starts_with("A Segunda Câmara"), "{}", t.decisao);
        let torta = ACORDAO
            .replace("\nDECISÃO\n", "\n,DECISÃO\n")
            .replace("EMENTA: ", "EMENTA: EMENTA: ");
        assert_eq!(ler(&torta).unwrap(), ler(ACORDAO).unwrap());
    }

    #[test]
    fn o_pdf_em_imagem_nao_tem_teor_e_o_texto_sem_marcas_e_erro() {
        assert_eq!(ler(IMAGEM).unwrap(), None);
        assert_eq!(ler("(PDF sem texto)").unwrap(), None);
        for (de, para, falta) in [
            ("ACÓRDÃO Nº 0922/2020", "", "ACÓRDÃO Nº"),
            ("\nRELATÓRIO\n", "\n", "RELATÓRIO"),
            ("\nDECISÃO\n", "\n", "DECISÃO"),
            ("EMENTA: ", "Contra a referida empresa. ", "não a ementa"),
        ] {
            let e = ler(&ACORDAO.replace(de, para)).unwrap_err().to_string();
            assert!(e.contains(falta), "{e}");
        }
        let sem_fim = ACORDAO
            .replace("Participaram", "Presentes")
            .replace("Sala das Sessões", "Local");
        assert!(ler(&sem_fim).is_err());
        let sem_participantes = ler(&ACORDAO.replace("Participaram\ndo julgamento", "")).unwrap();
        assert!(!sem_participantes.unwrap().decisao.contains("Sala das"));
    }

    #[test]
    fn as_marcas_escritas_de_outro_jeito_tambem_se_leem() {
        let inteiro = ler(ACORDAO).unwrap().unwrap();
        for (de, para) in [
            ("Nº 0922/2020", "Nº 922//2020"),
            ("Nº 0922/2020", "Nº 922/20"),
            ("EMENTA: ", "I. EMENTA: "),
            ("EMENTA: ", ""),
        ] {
            assert!(ACORDAO.contains(de));
            let t = ler(&ACORDAO.replace(de, para)).unwrap().unwrap();
            assert_eq!(t, inteiro, "{para}");
        }
        // Sem o título do relatório, a ementa acaba onde ele começa.
        let i = ACORDAO.find("\nRELATÓRIO\n").unwrap();
        let (antes, depois) = ACORDAO.split_at(i);
        let sem_titulo =
            depois.replacen("\nRELATÓRIO\n", "\nContra a empresa autuada, segue.\n", 1);
        let t = ler(&format!("{antes}{sem_titulo}")).unwrap().unwrap();
        assert_eq!(t.ementa, inteiro.ementa);
        assert_eq!(t.texto[0], "Contra a empresa autuada, segue.");
    }

    #[test]
    fn o_marcador_de_lista_da_fonte_vira_um_ponto() {
        let t = ler(&ACORDAO.replacen("\nRELATÓRIO\n", "\nRELATÓRIO\n\u{f0b7} O auto\n", 1));
        assert_eq!(t.unwrap().unwrap().texto[1], "• O auto");
    }

    #[test]
    fn o_cpf_o_cnpj_e_a_chave_tem_uma_marca_so_no_documento_inteiro() {
        // Os números do PDF vêm sem pontuação, e a ementa dele tem uma vírgula que a da lista não tem.
        let texto = ACORDAO
            .replacen("0000179.", "0000179, do CNPJ 11.444.777/0001-61.", 1)
            .replacen(
                "COMPRAS      –",
                "COMPRAS DO CNPJ 11222333000181, AO CPF 52998224725 –",
                1,
            )
            .replacen(
                "Recurso de Ofício.",
                "Recurso de Ofício do CPF 111.222.333-44.",
                1,
            )
            .replace(
                "o auto de infração em epígrafe",
                "o auto da nota 43260111222333000181550010000012341123456780",
            );
        let mut e = entrada(922, "FULANA", "2020/03/03", 1);
        e.ementa = EMENTA_DA_LISTA
            .replace(
                "COMPRAS –",
                "COMPRAS DO CNPJ 11.222.333/0001-81 AO CPF 529.982.247-25 –",
            )
            .replace("Ofício. II.", "Ofício do CPF 111.222.333-44. II.");
        let temas = "FISCAIS DE COMPRAS DO CNPJ [CNPJ 1] AO CPF [CPF 1] – NULIDADE";
        let item = "restando prejudicado o Recurso de Ofício do CPF [CPF 2]. II.";

        let (h, resumo, corpo) = documento("T", &lido(e.clone(), Some(&texto)), &[]);
        let resumo = resumo.unwrap();
        assert!(h.ementa.contains(temas), "{}", h.ementa);
        for parte in [&resumo, &corpo] {
            assert!(parte.contains(temas) && parte.contains(item), "{parte}");
        }
        for trecho in [
            "AUTO DE INFRAÇÃO: 1500000000179, do CNPJ [CNPJ 2].",
            "Contra a referida empresa, CPF [CPF 3], relativo",
            "o auto da nota [CHAVE_NFE 1],",
        ] {
            assert!(corpo.contains(trecho), "{trecho}: {corpo}");
        }

        // Sem o texto, o corpo repete a ementa da lista.
        let (_, _, corpo) = documento("T", &lido(e, None), &[]);
        assert!(corpo.contains(temas) && corpo.contains(item), "{corpo}");
    }

    /// Os dois últimos algarismos, sozinhos no pé ou no alto da página, parecem o número dela.
    #[test]
    fn o_cpf_partido_na_virada_da_pagina_sai() {
        for virada in [
            "CPF 529.982.247-\n25\n    1\n\u{c}",
            "CPF 529.982.247-\n\u{c}25\n",
            "CPF 529982247-\n25\n    1\n\u{c}",
            // O 12 é o número da página.
            "CPF 529.982.247-\n    12\n\u{c}25 ",
        ] {
            let texto = ACORDAO.replacen(
                "transcrita, constituiu",
                &format!("transcrita, {virada}constituiu"),
                1,
            );
            let (_, _, corpo) = documento(
                "T",
                &lido(entrada(922, "FULANA", "2020/03/03", 1), Some(&texto)),
                &[],
            );
            assert!(corpo.contains("transcrita, CPF [CPF 2]"), "{corpo}");
            assert!(!corpo.contains("529.982"), "{corpo}");
        }
    }

    #[test]
    fn o_corte_do_resumo_nao_parte_a_marca() {
        // O 400º caractere cai depois do espaço de dentro da marca.
        let dito = dito(
            "",
            &format!("{}pago tudo ao CPF [CPF 1] tal", "palavra ".repeat(47)),
        );
        assert!(dito.ends_with("pago tudo ao CPF…"), "{dito}");
    }

    /// A numeração dos itens também é um ponto e dois algarismos.
    #[test]
    fn o_resumo_da_decisao_nao_corta_o_cpf() {
        let mut e = entrada(922, "FULANA", "2020/03/03", 1);
        e.ementa = "ICMS – VENDA. I. A VENDA AO CPF 529.982.247.25 FOI PROVADA. II. Decisão por unanimidade.".into();
        let (_, resumo, _) = documento("T", &lido(e, None), &[]);
        let resumo = resumo.unwrap();
        assert!(
            resumo.starts_with("Decisão: A VENDA AO CPF [CPF 1] FOI PROVADA"),
            "{resumo}"
        );
    }

    #[test]
    fn o_auto_de_infracao_e_lido_antes_das_marcas() {
        // Também quando os algarismos dele passam na conta do CPF.
        let t = ler(&acordao(
            "922/2020",
            "12345678909",
            "A Segunda Câmara Recursal",
        ));
        assert_eq!(t.unwrap().unwrap().auto, "12345678909");
    }

    // ───────────── os nomes ─────────────

    #[test]
    fn o_nome_da_parte_que_e_pessoa_nao_fica_em_lugar_nenhum() {
        // O advogado que o relatório apresenta sai também da decisão, onde ele vem sem apresentação.
        let texto = ACORDAO
            .replace(
                "Contra a referida empresa,",
                "Contra Fulana de Tal\nFictícia, dona do veículo de placa ABC-1234, defendida pelo advogado Beltrano de Tal Exemplo,",
            )
            .replace(
                "o Recurso de Ofício. Participaram",
                "o pedido de Beltrano de Tal Exemplo. Participaram",
            );
        let mut e = entrada(922, "FULANA DE TAL FICTÍCIA ME", "2020/03/03", 1);
        e.ementa = EMENTA_DA_LISTA.replace("COMPRAS –", "COMPRAS DE FULANA DE TAL FICTÍCIA –");
        let pessoas = nomes_das_partes([nome_da_parte(&e)]);
        for l in [lido(e.clone(), Some(&texto)), lido(e, None)] {
            let (h, resumo, corpo) = documento("Acórdão TARF/PI nº 922/2020", &l, &pessoas);
            let tudo =
                format!("{} {} {} {corpo}", h.ementa, h.link, resumo.unwrap()).to_uppercase();
            for nome in ["FULANA", "FICT", "ABC-1234", "BELTRANO DE TAL"] {
                assert!(!tudo.contains(nome), "{nome}: {tudo}");
            }
            assert!(h.link.contains("query-meta"), "{}", h.link);
            // A ementa da lista só vale quando está no PDF, e a deste não traz o nome.
            assert_eq!(h.ementa.contains("DE [NOME OMITIDO] –"), l.teor.is_none());
        }
        let (_, _, corpo) = documento(
            "T",
            &lido(entrada(922, "X", "2020/03/03", 1), Some(&texto)),
            &[],
        );
        assert!(
            corpo.contains(
                "\nRECORRENTE: o contribuinte\nRECORRIDA: a Fazenda Pública Estadual\nRELATOR: BELTRANO CONSELHEIRO \
                 EXEMPLO\n"
            ),
            "{corpo}"
        );
        assert!(
            corpo.contains(
                "Contra [NOME OMITIDO], dona do veículo de placa [PLACA OMITIDA], defendida pelo"
            ),
            "{corpo}"
        );
    }

    #[test]
    fn a_empresa_fica_no_texto_e_no_link_salvo_a_que_tem_o_nome_de_uma_pessoa_da_lista() {
        let texto = ACORDAO
            .replace(
                "FULANA DE TAL FICTÍCIA 12345678909",
                "FICTÍCIA MECÂNICA E ENGENHARIA LTDA",
            )
            .replace(
                "Contra a referida empresa",
                "Contra a FICTÍCIA MECÂNICA E ENGENHARIA LTDA",
            );
        let mut e = entrada(922, "FICTÍCIA MECÂNICA E ENGENHARIA LTDA", "2020/03/03", 1);
        let pessoas = nomes_das_partes([nome_da_parte(&e), "SICRANO DE TAL FICTÍCIO"]);
        let (h, _, corpo) = documento("T", &lido(e.clone(), Some(&texto)), &pessoas);
        assert_eq!(Some(h.link), e.url);
        assert!(corpo.contains("RECORRENTE: o contribuinte"));
        assert!(
            corpo.contains("Contra a FICTÍCIA MECÂNICA E ENGENHARIA LTDA, CPF"),
            "{corpo}"
        );
        e.titulo = "Acórdão n. 922/2020 - BAR FICTÍCIO LTDA".to_string();
        e.url = e
            .url
            .map(|u| u.replace("ACORDAO", "ACORDAO_922_SICRANO_DE_TAL_FICTICIO_LTDA"));
        let (h, _, _) = documento("T", &lido(e, Some(&texto)), &pessoas);
        assert!(h.link.contains("query-meta"), "{}", h.link);
    }

    #[test]
    fn quais_partes_sao_pessoas() {
        let texto = "FULANO DE TAL";
        for parte in [
            "Fulano de Tal",
            "FULANO DE TAL ME",
            "FULANO DE TAL MEE",
            "FULANO DE TAL RESTAURANTE ME",
            "FULANO DE TAL COMERCIO DE PESCADOS EIRELI ME",
            "FULANO DE TAL E CIA LTDA",
            "Óticas Fictícias LTDA (Fulano de Tal MEE)",
        ] {
            assert!(
                nomes_das_partes([parte]).iter().any(|n| n.is_match(texto)),
                "{parte}"
            );
        }
        for parte in [
            "FICTÍCIA MECÂNICA E ENGENHARIA LTDA",
            "Lojas Fictícias S A",
            "FICTÍCIA PAPEL E CELULOSE SA",
            "125000000000000",
        ] {
            assert!(nomes_das_partes([parte]).is_empty(), "{parte}");
        }
        assert_eq!(nomes_das_partes(["FULANO PEREIRA DE SÁ"]).len(), 1);
    }

    #[test]
    fn a_identificacao_diz_o_papel_e_nao_o_nome() {
        let de =
            |ls: &[&str]| separar_partes(&ls.iter().map(|l| l.to_string()).collect::<Vec<_>>());
        let (campos, partes) = de(&[
            "RECURSO VOLUNTÁRIO",
            "RECORRENTE: FULANA DE TAL COMÉRCIO DE",
            "ALIMENTOS FICTÍCIOS LTDA.",
            "CNPJ: 99.999.999/9999-99, Rua Fictícia, 10",
            "ADVOGADO: BELTRANO DE TAL",
            "RECORRIDA: SECRETARIA DA FAZENDA.",
            "RELATORA: SICRANA CONSELHEIRA",
            "Sessão realizada em 3 de março de 2020.",
        ]);
        assert_eq!(
            campos,
            [
                "RECURSO VOLUNTÁRIO",
                "RECORRENTE: o contribuinte",
                "RECORRIDA: a Fazenda Pública Estadual",
                "RELATORA: SICRANA CONSELHEIRA",
                "Sessão realizada em 3 de março de 2020.",
            ]
        );
        assert!(partes[0].starts_with("FULANA DE TAL COMÉRCIO DE ALIMENTOS"));
        for (nome, esperado) in [
            ("FAZENDA PÚBLICA ESTADUAL.", "a Fazenda Pública Estadual"),
            ("ESTADO DO PIAUÍ", "a Fazenda Pública Estadual"),
            ("FAZENDA FICTÍCIA AGROPECUÁRIA LTDA", "o contribuinte"),
            (
                "FAZENDA PÚBLICA ESTADUAL E FICTÍCIA LTDA",
                "a Fazenda Pública Estadual e o contribuinte",
            ),
            (
                "SEGUNDA CÂMARA RECURSAL DO TARF",
                "SEGUNDA CÂMARA RECURSAL DO TARF",
            ),
        ] {
            assert_eq!(papel(nome), esperado, "{nome}");
        }
    }

    // ───────────── o resultado ─────────────

    #[test]
    fn o_resultado_e_o_que_se_diz_do_auto() {
        let r = |t: &str| {
            resultado(t, true).map(|r| {
                r.trim_start_matches("cobrança ")
                    .split(" (")
                    .next()
                    .unwrap()
            })
        };
        for (texto, esperado) in [
            (
                "I. Recurso conhecido e não provido para manter a Decisão e considerar o Auto de Infração PROCEDENTE.",
                "mantida",
            ),
            (
                "I. Recurso provido em parte para considerar o auto de infração PROCEDENTE EM PARTE.",
                "mantida em parte",
            ),
            (
                "I. Recurso provido para declarar o Auto de Infração PARCIALMENTE PROCEDENTE.",
                "mantida em parte",
            ),
            (
                "I. Recurso provido para considerar o Auto de Infração IMPROCEDÊNTE, restando prejudicado o Recurso.",
                "cancelada",
            ),
            (
                "I. Recurso provido para julgar improcedente o auto de infração.",
                "cancelada",
            ),
            (
                "I. Recurso provido para considerar o Auto de Infração NULO.",
                "anulada",
            ),
            (
                "I. Recurso provido a fim de que seja declarado NULO por vicio formal insanável o auto de infração.",
                "anulada",
            ),
            (
                "I. Recurso provido para considerar a NULIDADE do auto de infração.",
                "anulada",
            ),
            (
                "I. Recurso provido no sentido de anular o auto de infração.",
                "anulada",
            ),
            (
                "I. Recurso provido para ANULAR o lançamento tributário.",
                "anulada",
            ),
            (
                "I. Recurso de Ofício não provido, para manter IMPROCEDENTE o lançamento de 2019. II. Recurso Voluntário não \
                 provido, para considerar o Auto de Infração PROCEDENTE EM PARTE.",
                "mantida em parte",
            ),
            // A decisão anterior que o tribunal manteve.
            (
                "I. Recurso de Revista não conhecido para manter o Acórdão nº 999/2020 que considerou o Auto de Infração \
                 PROCEDENTE EM PARTE.",
                "mantida em parte",
            ),
            (
                "I. Considerar o Auto de Infração nº 1500000000179 PROCEDENTE, vencido o conselheiro que julgava o auto de \
                 infração IMPROCEDENTE.",
                "mantida",
            ),
            // A preliminar afastada não é o resultado; o último dito é.
            (
                "I. Afastada a preliminar de nulidade do auto de infração. II. Considerar o Auto de Infração PROCEDENTE.",
                "mantida",
            ),
        ] {
            assert_eq!(r(texto), Some(esperado), "{texto}");
        }
    }

    #[test]
    fn o_que_nao_e_sobre_a_cobranca_nao_tem_resultado() {
        for texto in [
            "I. Recurso de Revista não conhecido para manter o teor do acórdão 999/2020.",
            "I. Recurso Voluntário conhecido e provido para anular a Decisão de Primeira Instância.",
            "I. Recurso provido para reformar a Decisão de Primeira Instância que considerou o Auto de Infração PROCEDENTE.",
            "I. Recurso provido para modificar a decisão, considerando a DECISÃO NULA, a fim de que os autos voltem.",
            "I. Preliminar de nulidade do auto de infração rejeitada.",
            "I. Recurso conhecido, para devolver o auto de infração, sendo a DECISÃO NULA.",
            // A decisão anterior, que o tribunal não manteve.
            "I. Recurso provido para reformar o Acórdão nº 999/2020, exarado pela Primeira Câmara, que considerou o Auto de \
             Infração PROCEDENTE.",
            "I. Cassar a decisão que julgou o auto de infração PROCEDENTE.",
            "I. Dar provimento ao Recurso de Ofício da decisão que considerou o Auto de Infração IMPROCEDENTE.",
            // O voto vencido, o negado e o afastado.
            "I. Recurso não provido, vencido o Conselheiro Exemplo, que considerava o Auto de Infração IMPROCEDENTE.",
            "I. Recurso não provido, vencido o Conselheiro Exemplo, por considerar o Auto de Infração IMPROCEDENTE.",
            "I. Não considerar NULO o auto de infração.",
            "I. Considerar o Auto de Infração não procedente.",
            "I. Superada a nulidade do auto de infração, negar provimento.",
            "I. Afastar a improcedência do auto de infração.",
            // O dito é de outra coisa, ou só de uma parte do auto.
            "I. Julgar procedente o recurso para cancelar o auto de infração.",
            "I. Julgar improcedente a impugnação ao auto de infração.",
            "I. Declarar nulo o termo de revelia do auto de infração.",
            "I. Considerar a notificação do contribuinte NULA.",
            "I. Considerar o Auto de Infração NULO EM PARTE.",
            "I. Considerar o Auto de Infração PROCEDENTE quanto ao item 1 e improcedente quanto ao item 2.",
            "I. Considerar o Auto de Infração nº 1 PROCEDENTE e o Auto de Infração nº 2 IMPROCEDENTE.",
        ] {
            assert_eq!(resultado(texto, true), None, "{texto}");
        }
        // Nos temas, a nulidade do auto costuma ser o pedido.
        assert_eq!(
            resultado("ICMS. NULIDADE DO AUTO DE INFRAÇÃO. INOCORRÊNCIA.", false),
            None
        );
    }

    #[test]
    fn os_temas_vao_ate_o_primeiro_item() {
        for (ementa, esperado) in [
            (
                "ICMS. IMPOSTO E MULTA DEVIDOS. I. Recurso não provido. II. Por unanimidade.",
                "ICMS. IMPOSTO E MULTA DEVIDOS.",
            ),
            (
                "ICMS. MULTA DEVIDA I Recurso não provido. II Por unanimidade.",
                "ICMS. MULTA DEVIDA",
            ),
            (
                "ICMS. AUTUAÇÃO IMPROCEDENTE. II. Recurso provido. III. Por unanimidade.",
                "ICMS. AUTUAÇÃO IMPROCEDENTE.",
            ),
            (
                "ICMS. IMPOSTO DEVIDO. 1. Trata-se de recurso de revista.",
                "ICMS. IMPOSTO DEVIDO.",
            ),
            // Só a votação tem numeral, ou nada tem: os itens começam na frase do recurso.
            (
                "ICMS. IMPOSTO DEVIDO. Recurso não provido. I. Por unanimidade.",
                "ICMS. IMPOSTO DEVIDO.",
            ),
            (
                "ICMS. PARADIGMA AUSENTE. RECURSO DE REVISTA NÃO CONHECIDO.",
                "ICMS. PARADIGMA AUSENTE.",
            ),
            (
                "ICMS. ART. 1.571 DO DECRETO, INCISO I. ARGUMENTAÇÃO INAPTA.",
                "ICMS. ART. 1.571 DO DECRETO, INCISO I. ARGUMENTAÇÃO INAPTA.",
            ),
            ("I. Recurso não provido.", "I. Recurso não provido."),
        ] {
            assert_eq!(temas(ementa), esperado);
        }
    }

    fn primeira(e: Entrada, texto: Option<&str>) -> String {
        let l = lido(e, texto);
        primeira_linha(&l, &ementa(&l))
    }

    #[test]
    fn a_primeira_linha_do_resumo() {
        assert_eq!(
            primeira(entrada(922, "FULANA", "2020/03/03", 1), Some(ACORDAO)),
            "Resultado: cobrança cancelada (auto de infração improcedente). Recursos de Ofício e Voluntário, julgados pela \
             Segunda Câmara Recursal em 03/03/2020. Votação: por unanimidade."
        );
        // Em imagem: a data é a da lista, e o recurso, o da ementa.
        assert_eq!(
            primeira(entrada(922, "FULANA", "2020/03/17", 1), None),
            "Resultado: cobrança cancelada (auto de infração improcedente). Recursos de Ofício e Voluntário. Data no \
             portal: 17/03/2020. Votação: por unanimidade."
        );
    }

    #[test]
    fn sem_resultado_a_decisao_usa_as_palavras_do_tribunal_e_nao_diz_quem_recorreu() {
        let mut e = entrada(922, "FULANA", "2020/03/03", 1);
        e.ementa = "ICMS. PARADIGMA AUSENTE. I. Recurso de Revista não conhecido, para manter o acórdão. II. Decisão por \
                    maioria dos votos, vencido o conselheiro Exemplo."
            .to_string();
        let texto = ACORDAO
            .replace("RECURSOS DE OFÍCIO/VOLUNTÁRIO:", "RECURSO DE REVISTA:")
            .replace(
                "RECORRENTE: FULANA DE TAL FICTÍCIA 12345678909",
                "RECORRENTE: FAZENDA PÚBLICA ESTADUAL",
            )
            .replace("A Segunda Câmara Recursal", "O Pleno")
            .replace(
                "considerar o Auto de Infração IMPROCEDENTE",
                "manter o acórdão",
            );
        // A ementa da lista não está neste PDF: põe a dele.
        let mut l = lido(e.clone(), Some(&texto));
        l.teor.as_mut().unwrap().ementa = e.ementa.clone();
        assert_eq!(
            primeira_linha(&l, &ementa(&l)),
            "Decisão: Recurso de Revista não conhecido, para manter o acórdão. Recurso de Revista, julgado pelo \
             Tribunal Pleno em 03/03/2020. Votação: por maioria."
        );
    }

    #[test]
    fn a_decisao_comeca_no_recurso_e_nao_na_tese() {
        let mut e = entrada(922, "FULANA", "2020/03/17", 0);
        e.ementa = "ICMS. CRÉDITO. I. O AUTO FOI LAVRADO POR PRESUNÇÃO. O JULGADOR NÃO ANALISOU A PROVA. II. Recurso \
                    Voluntário conhecido e provido para ANULAR a decisão, a fim de que os autos voltem. III. Por unanimidade."
            .to_string();
        let l = primeira(e, None);
        assert!(
            l.starts_with("Decisão: Recurso Voluntário conhecido e provido para ANULAR a decisão"),
            "{l}"
        );
    }

    #[test]
    fn o_resultado_que_o_recurso_ou_a_decisao_desmente_nao_e_traduzido() {
        let mut e = entrada(922, "FULANA", "2020/03/17", 0);
        for (recurso, provido, auto) in [
            ("Voluntário", "não provido", "IMPROCEDENTE"),
            ("Voluntário", "provido", "PROCEDENTE"),
            ("de Ofício", "não provido", "PROCEDENTE"),
            ("de Ofício", "provido", "IMPROCEDENTE"),
        ] {
            e.ementa = format!(
                "ICMS. IMPOSTO DEVIDO. I. Recurso {recurso} conhecido e {provido} para considerar o Auto de Infração {auto}."
            );
            let l = primeira(e.clone(), None);
            assert!(
                l.starts_with(&format!("Decisão: Recurso {recurso} conhecido e {provido}")),
                "{l}"
            );
        }
        // A ementa cancela, e a decisão mantém em parte: valem as palavras da decisão.
        let texto = ACORDAO.replace("Infração IMPROCEDENTE", "Infração PROCEDENTE EM PARTE");
        let l = primeira(entrada(922, "FULANA", "2020/03/03", 1), Some(&texto));
        assert!(
            l.starts_with("Decisão: pelo conhecimento e provimento"),
            "{l}"
        );
        assert!(
            l.contains("PROCEDENTE EM PARTE") && !l.contains("cobrança"),
            "{l}"
        );
        // O auto "em parte" que volta para novo julgamento não está decidido.
        let em_parte = |t: &str| t.replace("IMPROCEDÊNTE", "PROCEDENTE EM PARTE");
        let texto = em_parte(ACORDAO).replace(
            "Infração IMPROCEDENTE",
            "Infração PROCEDENTE EM PARTE a fim de que se profira novo julgamento",
        );
        let mut e = entrada(922, "FULANA", "2020/03/03", 1);
        e.ementa = em_parte(&e.ementa);
        let l = primeira(e, Some(&texto));
        assert!(
            l.starts_with("Decisão: ") && l.contains("novo julgamento") && !l.contains("cobrança"),
            "{l}"
        );
    }

    #[test]
    fn a_decisao_diz_o_resultado_que_a_ementa_nao_diz() {
        let mut e = entrada(922, "FULANA", "2020/03/03", 1);
        e.ementa.clear();
        let texto = ACORDAO.replace("IMPROCEDÊNTE", "conforme o voto");
        assert!(primeira(e, Some(&texto)).starts_with("Resultado: cobrança cancelada"));
    }

    #[test]
    fn a_data_da_sessao() {
        let s = |t: &str| sessao(&[t.to_string()]);
        assert_eq!(
            s("Sessão realizada em 1º de março de 2023.").as_deref(),
            Some("01/03/2023")
        );
        assert_eq!(
            s("Sessão realizada em 06.02.2023").as_deref(),
            Some("06/02/2023")
        );
        assert_eq!(
            s("Sessão realizada em 3 de Marco de 2023").as_deref(),
            Some("03/03/2023")
        );
        assert_eq!(s("Sessão realizada em 3 de brumário de 2023"), None);
    }

    // ───────────── o documento ─────────────

    #[test]
    fn o_documento_com_o_inteiro_teor() {
        let l = lido(entrada(922, "FULANA", "2020/03/03", 1), Some(ACORDAO));
        let (h, resumo, corpo) = documento("Acórdão TARF/PI nº 922/2020", &l, &[]);
        assert!(
            h.ementa.ends_with("IMPROCEDÊNCIA DO AUTO DE INFRAÇÃO."),
            "{}",
            h.ementa
        );
        assert_eq!(Some(h.link), l.e.url);
        assert!(resumo.unwrap().ends_with(EMENTA_DA_LISTA));
        assert!(
            corpo.starts_with("RECURSOS DE OFÍCIO/VOLUNTÁRIO: 999/2017\nAUTO"),
            "{corpo}"
        );
        assert!(
            corpo.contains("\nACÓRDÃO Nº 922/2020\nEMENTA: OBRIGAÇÃO PRINCIPAL"),
            "{corpo}"
        );
        assert!(corpo.contains("\nDECISÃO\nA Segunda Câmara"), "{corpo}");
        for sobra in [
            "TRIBUNAL ADMINISTRATIVO DE RECURSOS",
            "SECRETARIA",
            "Participaram",
            "Assinado",
            "Teresina,",
            "\n1\n",
            "\n2\n",
        ] {
            assert!(!corpo.contains(sobra), "{sobra}");
        }
    }

    #[test]
    fn a_ementa_e_a_do_pdf_quando_a_da_lista_nao_esta_nele() {
        let mut e = entrada(922, "FULANA", "2020/03/03", 1);
        e.ementa = "ICMS. EMENTA DE OUTRO ACÓRDÃO. I. Recurso provido.".to_string();
        assert!(ementa(&lido(e.clone(), Some(ACORDAO))).starts_with("OBRIGAÇÃO PRINCIPAL"));
        e.ementa.clear();
        assert!(ementa(&lido(e, Some(ACORDAO))).starts_with("OBRIGAÇÃO PRINCIPAL"));
    }

    #[test]
    fn a_imagem_e_a_decisao_sem_arquivo_tem_aviso_e_link() {
        let (h, _, corpo) = documento(
            "T",
            &lido(entrada(922, "FULANA", "2020/03/17", 1), Some(IMAGEM)),
            &[],
        );
        assert!(corpo.starts_with(AVISO_IMAGEM), "{corpo}");
        assert!(corpo.contains("ACÓRDÃO Nº 922/2020\nData no portal: 17/03/2020\nEMENTA: "));
        assert!(!corpo.contains("SICRANA"));
        assert!(h.link.contains("/ARQUIVO_PRINCIPAL_LEGISLACAO/1/"));
        let (h, _, corpo) = documento(
            "T",
            &lido(entrada(922, "FULANA", "2020/03/17", 0), None),
            &[],
        );
        assert!(corpo.starts_with(AVISO_SEM_ARQUIVO), "{corpo}");
        assert_eq!(
            h.link,
            "https://portaldalegislacao.sefaz.pi.gov.br/vivisimo/cgi-bin/query-meta?v%3Aproject=Legislacao\
             &query=tipo%3AAc%C3%B3rd%C3%A3o%20AND%20%22922%2F2020%22"
        );
    }

    // ───────────── a identidade ─────────────

    #[test]
    fn as_copias_do_mesmo_julgamento_sao_um_acordao() {
        let v = vec![
            lido(entrada(922, "FULANA", "2020/03/03", 0), None),
            lido(entrada(922, "FULANA", "2020/03/03", 5), None),
            lido(entrada(922, "FULANA", "2020/03/03", 9), Some(ACORDAO)),
            lido(entrada(922, "FULANA", "2020/03/03", 7), Some(ACORDAO)),
        ];
        // Com texto antes de sem texto, e a pasta de menor número entre as que o têm.
        let (u, avisos, fora) = unicos(v.clone(), &[]);
        assert_eq!(titulos(&u), [("Acórdão TARF/PI nº 922/2020", Some(7))]);
        assert!(avisos.is_empty() && fora.is_empty());
        let (u, _, _) = unicos(v[..2].to_vec(), &[]);
        assert_eq!(titulos(&u), [("Acórdão TARF/PI nº 922/2020", Some(5))]);
    }

    #[test]
    fn o_titulo_errado_da_lista_vale_o_do_pdf() {
        // A lista diz 946, e o PDF é o 922, que também está na lista, numa pasta de número maior.
        let v = vec![
            lido(entrada(946, "FULANA", "2020/05/03", 1), Some(ACORDAO)),
            lido(entrada(922, "FULANA", "2020/03/03", 9), Some(ACORDAO)),
        ];
        let (u, avisos, _) = unicos(v, &[]);
        assert_eq!(titulos(&u), [("Acórdão TARF/PI nº 922/2020", Some(9))]);
        assert_eq!(avisos.len(), 1);
        assert!(avisos[0].contains("fica 922/2020"), "{}", avisos[0]);
    }

    #[test]
    fn o_numero_errado_do_pdf_que_e_de_outro_vale_o_da_lista() {
        let de_outro = acordao("0922/2020", "1500000000777", "A Primeira Câmara");
        let antigo = acordao("0950/2019", "1500000000888", "O Pleno");
        let v = vec![
            lido(entrada(922, "FULANA", "2020/03/03", 1), Some(ACORDAO)),
            lido(entrada(946, "BELTRANO", "2020/05/03", 2), Some(&de_outro)),
            lido(entrada(950, "SICRANO", "2020/06/03", 3), Some(&antigo)),
        ];
        let (u, avisos, _) = unicos(v, &[]);
        assert_eq!(
            titulos(&u),
            [
                ("Acórdão TARF/PI nº 922/2020", Some(1)),
                ("Acórdão TARF/PI nº 946/2020", Some(2)),
                ("Acórdão TARF/PI nº 950/2020", Some(3)),
            ]
        );
        assert_eq!(avisos.len(), 2);
    }

    #[test]
    fn dois_julgamentos_com_o_mesmo_numero_entram_os_dois() {
        let pleno = acordao("0922/2020", "1500000000777", "O Tribunal Pleno");
        let v = vec![
            lido(entrada(922, "BELTRANO", "2020/06/03", 1), Some(&pleno)),
            lido(entrada(922, "FULANA", "2020/03/03", 9), Some(ACORDAO)),
        ];
        let (u, avisos, fora) = unicos(v.clone(), &[]);
        assert_eq!(
            titulos(&u),
            [
                ("Acórdão TARF/PI nº 922/2020", Some(9)),
                ("Acórdão TARF/PI nº 922/2020 (Tribunal Pleno)", Some(1)),
            ]
        );
        assert_eq!(avisos.len(), 1);
        assert!(fora.is_empty());
        // Um terceiro, em imagem, não tem o órgão que o distinga.
        let mut tres = v.clone();
        tres.push(lido(entrada(922, "SICRANO", "2020/09/03", 3), None));
        assert_eq!(unicos(tres, &[]).2.len(), 1);
        // Se um dos dois não baixou, o outro espera; a cópia que não baixou não segura ninguém.
        let falta = entrada(922, "FULANA", "2020/03/03", 9);
        let (u, _, fora) = unicos(v[..1].to_vec(), &[&falta]);
        assert!(u.is_empty() && fora.len() == 1);
        assert_eq!(unicos(v[1..].to_vec(), &[&falta]).0.len(), 1);
    }

    // ───────────── a rodada ─────────────

    #[test]
    fn a_soma_das_janelas_tem_de_ser_o_total() {
        assert!(conferir(MIN_ENTRADAS, MIN_ENTRADAS).is_ok());
        assert!(conferir(MIN_ENTRADAS, MIN_ENTRADAS + 1).is_err());
        assert!(conferir(MIN_ENTRADAS - 1, MIN_ENTRADAS - 1).is_err());
    }

    fn lista(n: u32) -> Vec<Result<Entrada, String>> {
        (1..=n)
            .map(|i| Ok(entrada(i, "FULANA", "2020/03/03", i)))
            .collect()
    }

    #[test]
    fn cinco_falhas_seguidas_param_e_as_isoladas_voltam_depois() {
        let e = ler_todos(lista(12), |_| Err(anyhow!("fora do ar"))).unwrap_err();
        assert!(e.to_string().contains("nada foi gravado"), "{e}");
        let l = ler_todos(lista(12), |u| {
            if pasta(u).unwrap().is_multiple_of(5) {
                Ok(ACORDAO.to_string())
            } else {
                Err(anyhow!("fora do ar"))
            }
        })
        .unwrap();
        assert_eq!((l.lidos.len(), l.falhas.len()), (2, 10));
    }

    #[test]
    fn muitos_pdfs_sem_as_marcas_param() {
        let torto = ACORDAO.replace("\nDECISÃO\n", "\n");
        let com = |n: u32| {
            ler_todos(lista(100), |u| {
                Ok(if pasta(u).unwrap() <= n {
                    torto.clone()
                } else {
                    ACORDAO.to_string()
                })
            })
        };
        assert_eq!(com(5).unwrap().fora.len(), 5);
        assert!(com(6).unwrap_err().to_string().contains("Nada foi gravado"));
    }

    #[test]
    fn sem_texto_e_sem_ementa_fica_de_fora_e_o_de_antes_do_corte_nem_e_lido() {
        let mut v = lista(60);
        v[0].as_mut().unwrap().ementa.clear();
        v[1].as_mut().unwrap().ano = 2019;
        v[2] = Err("título fora do formato".to_string());
        let l = ler_todos(v, |u| {
            assert_ne!(pasta(u), Some(2));
            Ok(IMAGEM.to_string())
        })
        .unwrap();
        assert_eq!((l.lidos.len(), l.fora.len()), (57, 2));
    }

    #[test]
    fn avisa_quando_o_md_so_com_a_ementa_ja_tem_texto_no_portal() {
        let dir = std::env::temp_dir().join(format!("auli-pi-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let t = "Acórdão TARF/PI nº 922/2020".to_string();
        let sem = lido(entrada(922, "FULANA", "2020/03/03", 1), None);
        let com = lido(entrada(922, "FULANA", "2020/03/03", 1), Some(ACORDAO));
        mddoc::escrever_lote_se_ausente_com_resumo(&dir, &[documento(&t, &sem, &[])]).unwrap();
        let (sem, com) = ([(t.clone(), sem)], [(t.clone(), com)]);
        let r = (
            agora_com_texto(&dir, &sem).len(),
            agora_com_texto(&dir, &com),
        );
        std::fs::remove_dir_all(&dir).unwrap();
        assert_eq!(r, (0, vec![t.as_str()]));
    }
}
