//! acordaos — as resoluções do CRF, o Conselho de Recursos Fiscais de Roraima: a segunda instância administrativa do
//! estado (o par do TARF no RS e do TAT no MS), que chama de "Resolução" o que os outros chamam de acórdão.
//! Estudo e decisões D-CRFRR-1..11: `docs/ESTUDO-RR-Consultas-Acordaos.md`.
//!
//! FONTE (D-CRFRR-2) — a pasta `RESOLUÇÕES 2ª INSTÂNCIA` do Acervo Contencioso, um PDF por resolução, lida pelo
//! [`crate::acervo`].
//!
//! RECORTE (D-CRFRR-1, D-CRFRR-3) — as de 2020 em diante que têm texto. Cerca de 9 em 10 são pedidos de restituição de
//! imposto; o resto são recursos em auto de infração. O PDF em imagem fica de fora, e a rodada o lista.
//!
//! IDENTIDADE (D-CRFRR-4) — (ano, número) do cabeçalho do texto, conferido com o nome do arquivo. Quando divergem, vale o
//! do texto, a não ser que outro arquivo do mesmo ano já o tenha no nome, ou que só o ano seja outro e não seja o da
//! sessão. Título: `Resolução CRF/RR nº 190/2026`.
//!
//! DOCUMENTO (D-CRFRR-6, D-CRFRR-7) — `ementa` = o trecho de "EMENTA:"; `## resumo` = o resultado, o tipo, o tributo, a
//! data, a votação e a ementa, sem LLM; `## corpo` = as linhas do cabeçalho (sessão, processo, papel da parte e assunto),
//! a ementa, o relatório, o voto e a decisão, sem o timbre, as assinaturas e o termo da sessão por vídeo. Na restituição
//! o resultado é o da ementa ou, se o parágrafo da decisão a contradiz e o voto o confirma, o do parágrafo: um dos dois é
//! modelo copiado, e um aviso diz qual vale. No auto de infração, o da decisão.
//!
//! PARTES (D-CRFRR-8, D-CRFRR-9) — no cabeçalho, o nome da parte vira o papel dela ("o contribuinte"), e o CNPJ, a
//! inscrição, o endereço, o advogado e os autuantes não são gravados. No texto, o nome de pessoa vira "[NOME OMITIDO]", e
//! o da empresa fica. A placa, o RENAVAM e a conta bancária são mascarados, e o CPF e o CNPJ viram `[CPF 1]` e `[CNPJ 1]`
//! ([`Marcas`]). O PDF com uma pessoa no nome do arquivo tem como link a página da pasta.
//!
//! GUARDAS — param a rodada sem gravar nada: a página que não é do acervo; a pasta de um ano que falta; menos de
//! [`MIN_ARQUIVOS`] arquivos; 5 PDFs seguidos que não baixam; mais de [`MAX_FORA`] em 100 com texto e sem as marcas da
//! resolução. O que não se lê fica de fora, com o motivo na saída.

use std::path::Path;
use std::sync::LazyLock;

use anyhow::{Context, Result, anyhow, bail};
use auli_contract::mddoc::{self, DocHeader};
use auli_scraper_kit::pessoais::{Marcas, sem_dados_pessoais, tem_cpf};
use regex::{Captures, Regex};

use crate::acervo::{
    ANO_MINIMO, Arquivo, Colecao, Obtido, junto, letras, linhas, mostrar, pessoas_apresentadas,
    pessoas_das_partes, pessoas_no_papel_da_parte, sem_acento, sem_dados_de_pessoa,
    sem_linhas_vazias_repetidas, trecho,
};

const DOCS_DIR: &str = "../data/rr/docs/acordaos";
const PASTA: &str = "RESOLU%C3%87%C3%95ES%202%C2%AA%20INST%C3%82NCIA";
/// Guarda contra listagem truncada: 1.497 arquivos em 25/12/2026, com os 15 soltos na raiz.
const MIN_ARQUIVOS: usize = 1_400;
/// Mais PDFs com texto e sem as marcas da resolução que isto, em 100: o formato mudou.
const MAX_FORA: usize = 5;

type Doc = (DocHeader, Option<String>, String);

pub fn run(data_dir: &str, use_cache: bool) -> Result<()> {
    let colecao = Colecao::nova(data_dir, use_cache, "acordaos", PASTA);
    let (antigos, arquivos): (Vec<Arquivo>, Vec<Arquivo>) =
        colecao.listar(MIN_ARQUIVOS)?.into_iter().partition(antigo);
    println!(
        "📇 Acervo: {} arquivos de resoluções de {ANO_MINIMO} em diante ({} de antes, soltos na raiz).",
        arquivos.len(),
        antigos.len()
    );

    let (obtidos, falhas) = colecao.ler_todos(&arquivos)?;
    let mut sem_texto = Vec::new();
    let mut fora = Vec::new();
    let mut lidos = Vec::new();
    for (arquivo, obtido) in obtidos {
        match obtido {
            Obtido::Fora(motivo) => sem_texto.push((arquivo.rotulo(), motivo)),
            Obtido::Texto(t) => match ler(&t).and_then(|r| Ok((chave(arquivo, &r, &arquivos)?, r)))
            {
                Ok((c, _)) if c.ano < ANO_MINIMO => {
                    fora.push((
                        arquivo.rotulo(),
                        format!("é a {}, de antes de {ANO_MINIMO}", c.titulo()),
                    ));
                }
                Ok((chave, resolucao)) => lidos.push(Lido {
                    arquivo,
                    chave,
                    resolucao,
                }),
                Err(e) => fora.push((arquivo.rotulo(), format!("{e:#}"))),
            },
        }
    }
    mostrar("🖼 ", &sem_texto);
    mostrar("⤫ ", &fora);
    let com_texto = lidos.len() + fora.len();
    if fora.len() * 100 > com_texto * MAX_FORA {
        bail!(
            "{} de {com_texto} PDFs com texto e sem as marcas da resolução: o formato mudou? Nada foi gravado",
            fora.len()
        );
    }

    let mut avisos: Vec<String> = lidos.iter().filter_map(Lido::aviso_do_numero).collect();
    let (unicos, repetidos) = unicos(lidos);
    avisos.extend(repetidos);
    for a in &avisos {
        println!("⚠️  {a}");
    }
    println!(
        "📚 {com_texto} PDFs com texto → {} resoluções ({} fora por não ter as marcas; {} sem texto).",
        unicos.len(),
        fora.len(),
        sem_texto.len()
    );

    let docs: Vec<Doc> = unicos.iter().map(documento).collect();
    let dir = Path::new(DOCS_DIR);
    std::fs::create_dir_all(dir).with_context(|| format!("criar {DOCS_DIR}"))?;
    let (criados, pulados) = mddoc::escrever_lote_se_ausente_com_resumo(dir, &docs)?;
    println!(
        "✅ árvore {}: {criados} novo(s), {pulados} já existente(s) (pulados). Rode `scripts/build-packs.sh rr \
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

// ───────────────────────────── a identidade ─────────────────────────────

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
struct Chave {
    ano: u32,
    numero: u32,
}

impl Chave {
    fn titulo(&self) -> String {
        format!("Resolução CRF/RR nº {}/{}", self.numero, self.ano)
    }
}

/// O número e o ano no nome do arquivo: "16.22 FULANO", "R204.20 …", "R.327.19 …", "054_2024 …", "225 FULANO", "Resolu o
/// 40.pdf". O ano falta em muitos, e às vezes é o errado (o "R204.20" é o 204/2021).
fn numero_do_nome(nome: &str) -> Option<(u32, Option<u32>)> {
    static NOME: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"^\D{0,14}?(\d{1,4})(?:\s*[._]\s*(\d{4}|\d{2})(?:\D|$))?").unwrap()
    });
    let c = NOME.captures(nome)?;
    Some((
        c[1].parse().ok()?,
        c.get(2)
            .and_then(|a| a.as_str().parse().ok())
            .map(ano_inteiro),
    ))
}

fn ano_inteiro(ano: u32) -> u32 {
    if ano < 100 { 2000 + ano } else { ano }
}

/// O arquivo solto na raiz com o ano, no nome, de antes do corte (8 de 2019 em 25/12/2026).
fn antigo(a: &Arquivo) -> bool {
    a.pasta.is_none()
        && numero_do_nome(&a.nome)
            .and_then(|(_, ano)| ano)
            .is_some_and(|ano| ano < ANO_MINIMO)
}

/// A identidade da resolução (D-CRFRR-4): o número do texto, a não ser que o do nome seja outro e um segundo arquivo do
/// mesmo ano já tenha o do texto no nome. Sem número no texto, o do nome e o da pasta.
fn chave(arquivo: &Arquivo, r: &Resolucao, todos: &[Arquivo]) -> Result<Chave> {
    let nome = numero_do_nome(&arquivo.nome);
    let do_nome = nome.and_then(|(numero, ano)| {
        let ano = arquivo.pasta.or(ano)?;
        Some(Chave { ano, numero })
    });
    let Some(texto) = r.numero else {
        return do_nome.ok_or_else(|| anyhow!("sem número no texto nem no nome do arquivo"));
    };
    let de_outro = || {
        todos.iter().any(|a| {
            a.url != arquivo.url
                && a.pasta == Some(texto.ano)
                && numero_do_nome(&a.nome).is_some_and(|(n, _)| n == texto.numero)
        })
    };
    // O mesmo número com outro ano ("RESOLUÇÃO 17/2020" na pasta de 2021): o ano do texto só vale se for o da sessão.
    let ano_da_sessao = |ano: u32| {
        r.sessao
            .as_ref()
            .is_some_and(|d| d.ends_with(&ano.to_string()))
    };
    match (nome, do_nome) {
        (Some((numero, _)), Some(do_nome)) if numero != texto.numero && de_outro() => Ok(do_nome),
        (Some((numero, _)), Some(do_nome))
            if numero == texto.numero && !ano_da_sessao(texto.ano) =>
        {
            Ok(do_nome)
        }
        _ => Ok(texto),
    }
}

/// Uma resolução lida e o arquivo de onde veio.
#[derive(Debug)]
struct Lido<'a> {
    arquivo: &'a Arquivo,
    chave: Chave,
    resolucao: Resolucao,
}

impl Lido<'_> {
    /// O aviso do número que não confere entre o texto e o nome do arquivo ou a pasta.
    fn aviso_do_numero(&self) -> Option<String> {
        let nome = numero_do_nome(&self.arquivo.nome);
        let Some(texto) = self.resolucao.numero else {
            return Some(format!(
                "{}: o texto não diz o número; fica o do nome, {}",
                self.arquivo.rotulo(),
                self.chave.titulo()
            ));
        };
        let confere = nome.is_some_and(|(n, _)| n == texto.numero)
            && self.arquivo.pasta.is_none_or(|p| p == texto.ano);
        (!confere).then(|| {
            format!(
                "{}: o texto diz {}/{}; fica {}",
                self.arquivo.rotulo(),
                texto.numero,
                texto.ano,
                self.chave.titulo()
            )
        })
    }
}

/// Uma resolução por identidade. Dois arquivos do mesmo número com o mesmo texto são cópias; com textos diferentes, vale o
/// que o nome diz ser a versão nova ("131 FULANO - atualizada.pdf") ou, sem isso, o da pasta do ano, com aviso. O arquivo
/// com o texto inteiro de outra resolução, que está no acervo com o número que o texto diz, também é cópia, e sai com
/// aviso.
fn unicos(mut lidos: Vec<Lido>) -> (Vec<Lido>, Vec<String>) {
    let atualizado = |l: &Lido| {
        let n = letras(&l.arquivo.nome);
        ["ATUALIZAD", "RETIFICAD", "CORRIGID"]
            .iter()
            .any(|m| n.contains(m))
    };
    // A ordenação é estável: no empate, a ordem da listagem.
    lidos.sort_by_key(|l| (l.chave, !atualizado(l), l.arquivo.pasta.is_none()));
    let mut avisos = Vec::new();
    let mut out: Vec<Lido> = Vec::new();
    for l in lidos {
        match out.last() {
            Some(u) if u.chave == l.chave => {
                if u.resolucao != l.resolucao {
                    avisos.push(format!(
                        "{} tem dois textos: vale {}, e não {} (o .md que já está na árvore não muda)",
                        u.chave.titulo(),
                        u.arquivo.rotulo(),
                        l.arquivo.rotulo()
                    ));
                }
            }
            _ => out.push(l),
        }
    }
    let copias: Vec<Chave> = out
        .iter()
        .filter(|l| {
            l.resolucao.numero != Some(l.chave)
                && out
                    .iter()
                    .any(|o| l.resolucao.numero == Some(o.chave) && l.resolucao == o.resolucao)
        })
        .map(|l| l.chave)
        .collect();
    out.retain(|l| {
        let copia = copias.contains(&l.chave);
        if copia {
            avisos.push(format!(
                "{} fica de fora: o arquivo é cópia da resolução que o texto diz",
                l.arquivo.rotulo()
            ));
        }
        !copia
    });
    (out, avisos)
}

// ───────────────────────────── o PDF ─────────────────────────────

/// O que se lê de um PDF.
#[derive(Debug, PartialEq)]
struct Resolucao {
    numero: Option<Chave>,
    /// A sessão, o processo, o papel da parte e o assunto.
    cabecalho: Vec<String>,
    /// Os nomes das partes. Só servem para os tirar do texto: nunca são gravados.
    partes: Vec<String>,
    assunto: String,
    sessao: Option<String>,
    ementa: String,
    /// Do RELATÓRIO ao fim da decisão, sem a ementa.
    texto: Vec<String>,
    /// O parágrafo do "RESOLVEM os membros da CÂMARA…"; vazio quando o PDF não o tem legível.
    decisao: String,
}

/// "RESOLUÇÃO Nº 190/2026", "RESOLUÇÃO N° 35/22", "RESOLUÇÃO : 224/2025 de  de agosto de 2025.", "RESOLUÇÃO N° 1762022"; e,
/// no modelo do SEI, "RESOLUÇÃO 54, DE 18 DE março DE 2024." e "165/2023, DE 17 DE outubro DE 2023.".
fn numero(l: &str) -> Option<Chave> {
    static BARRA: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(
            r"^RESOLUCA[O0]\s*:?\s*(?:N\s*[º°O.]*)?\s*:?\s*(\d{1,4}?)\s*(/\s*\d{2}|/?\s*20\d{2})\s*\.?\s*(?:,?\s*DE\b.*)?$",
        )
        .unwrap()
    });
    static SEI: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(
            r"^(?:RESOLUCA[O0]\s*(?:N\s*[º°O.]*)?\s*)?(\d{1,4})(?:\s*/\s*\d{4})?\s*,?\s*DE\s+\d{1,2}\s+DE\s+\p{L}+\s+DE\s+(\d{4})\s*\.?$",
        )
        .unwrap()
    });
    let l = sem_acento(l);
    let c: Captures = SEI.captures(&l).or_else(|| BARRA.captures(&l))?;
    Some(Chave {
        numero: c[1].parse().ok()?,
        ano: ano_inteiro(c[2].trim_start_matches(['/', ' ']).parse().ok()?),
    })
}

/// O título da seção, sozinho na linha: "RELATÓRIO", "R E L A T Ó R IO", "I – RELATÓRIO", "RELATÓRIO 128 SEFAZ/CONAF/CAJ".
fn e_relatorio(l: &str) -> bool {
    static RELATORIO: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"^(?:I[-–.]*)?RELATORIOS?(?:[:.]|(?:N[º°O.]*)?\d+(?:/?SEFAZ.*)?)?$").unwrap()
    });
    RELATORIO.is_match(&sem_acento(l).replace(' ', ""))
}

/// O título que o `numero` não lê, na resolução em que a ementa vem antes do cabeçalho: "RESOLUÇÃO: 301 de 22 novembro de
/// 2024.", "ESOLUÇÃO : 010/2025", "RESOLUÇÃO DE 2024.", "242/2024, de 05 setembro de 2024.".
static SEGUNDO_TITULO: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^(?:R?ESOLUCAO\s*(?:[:,]|DE\s+20\d{2}\b)|\d{1,3}/20\d{2}\s*,\s*DE\s+\d)").unwrap()
});
static EMENTA: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^EMENTA\s*[:;.–-]?\s*").unwrap());
/// Uma linha do cabeçalho; o texto do scanner perde os dois-pontos de algumas.
static CAMPO: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"^(?:\d{1,3}\s*[ªA]\s+)?(?:SESSAO|JULGAD[AO]|PROCESS+OS?|REQUERENTE|RECORRENTE|RECORRID[AO]|INTERESSAD[AO]|ASSUNTO|(?:CONSELHEIR[AO]\s+)?RELATORA?|CNPJ|CPF|CGF)\b",
    )
    .unwrap()
});

/// Lê o texto de um PDF. Erro, com o motivo, se ele não é uma resolução: sem ementa e sem decisão (a folha de
/// "Retificação", D-CRFRR-10), ou sem o RELATÓRIO.
fn ler(texto: &str) -> Result<Resolucao> {
    // O `letras` pega a que o PDF separa em pedaços ("R E SO L V E M os membros da C Â M A R A").
    static DECISAO: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"\b(?:RESOLVEM|ACORDAM|DECIDEM?)\b").unwrap());
    let e_decisao = |l: &str| DECISAO.is_match(l) || letras(l).starts_with("RESOLVEMOSMEMBROS");
    let ls = linhas(&sem_dados_de_pessoa(texto));
    let i_ementa = ls.iter().position(|l| EMENTA.is_match(&sem_acento(l)));
    let i_decisao = ls.iter().rposition(|l| e_decisao(l));
    if i_ementa.is_none() && i_decisao.is_none() {
        bail!(
            "não é uma resolução: sem ementa e sem decisão (\"{}\")",
            trecho(&junto(&ls))
        );
    }
    // A linha da própria ementa pode começar por uma palavra do cabeçalho ("REQUERENTE-COMPROVAÇÃO NÃO EFETIVADA", na
    // 224/2025): a do cabeçalho tem os dois-pontos ou o número da sessão.
    let do_campo = |l: &str| {
        CAMPO.is_match(&sem_acento(l)) && (l.contains(':') || l.starts_with(char::is_numeric))
    };
    // Na 57/2025 há também um "RELATÓRIO" acima do cabeçalho: o título da seção não tem um campo logo abaixo.
    let do_relatorio: Vec<usize> = (0..ls.len()).filter(|&k| e_relatorio(&ls[k])).collect();
    // Sem o título (a 56/2022, a 234/2024), ele começa no parágrafo que vem depois da ementa, ou é o "VOTO".
    let sem_titulo = i_ementa.and_then(|i| {
        (i + 1..ls.len()).find(|&k| {
            letras(&ls[k]) == "VOTO"
                || ls[k - 1].is_empty() && ls[k].split(' ').filter(|p| minuscula(p)).count() >= 3
        })
    });
    let i_relatorio = *do_relatorio
        .iter()
        .find(|&&k| {
            !ls[k + 1..]
                .iter()
                .find(|l| !l.is_empty())
                .is_some_and(|l| do_campo(l))
        })
        .or(do_relatorio.first())
        .or(sem_titulo.as_ref())
        .ok_or_else(|| anyhow!("sem o RELATÓRIO"))?;

    // O número é o do último cabeçalho antes do relatório: antes dele podem vir o do modelo do SEI e uma errata.
    let (i_numero, numero) = ls[..i_relatorio]
        .iter()
        .enumerate()
        .rev()
        .find_map(|(i, l)| numero(l).map(|n| (i, Some(n))))
        .unwrap_or((0, None));

    // As assinaturas do SEI vêm no fim ou, em algumas de 2024 e 2025, entre a ementa e o relatório.
    let assinado = |l: &str| letras(l).starts_with("DOCUMENTOASSINADO");
    // A ementa vai até o relatório ou, na que vem antes do cabeçalho, até ele; na que vem depois do título do relatório
    // (a 182/2024), até a linha vazia.
    let fim_da_ementa = i_ementa.map(|i| {
        (i + 1..ls.len())
            .find(|&k| {
                e_relatorio(&ls[k])
                    || k == i_relatorio
                    || self::numero(&ls[k]).is_some()
                    || do_campo(&ls[k])
                    || SEGUNDO_TITULO.is_match(&sem_acento(&ls[k]))
                    || assinado(&ls[k])
                    || i > i_relatorio && ls[k].is_empty()
            })
            .unwrap_or(ls.len())
    });
    let da_ementa = match (i_ementa, fim_da_ementa) {
        (Some(i), Some(fim)) => i..fim,
        _ => 0..0,
    };

    let do_cabecalho: Vec<String> = (i_numero..i_relatorio)
        .take_while(|&k| !assinado(&ls[k]))
        .filter(|&k| {
            !da_ementa.contains(&k)
                && !ls[k].is_empty()
                && self::numero(&ls[k]).is_none()
                && !e_relatorio(&ls[k])
        })
        .map(|k| ls[k].clone())
        .collect();
    let assunto = campo(&do_cabecalho, "ASSUNTO");
    let ementa = junto(&ls[da_ementa.clone()]);
    let ementa = match EMENTA.find(&sem_acento(&ementa)) {
        // O `sem_acento` troca letra por letra: o que o rótulo ocupa em caracteres é o mesmo.
        Some(m) => {
            let rotulo = sem_acento(&ementa)[..m.end()].chars().count();
            ementa.chars().skip(rotulo).collect()
        }
        None => assunto.clone(),
    };
    if ementa.is_empty() {
        bail!("sem ementa e sem assunto");
    }

    let i_decisao = i_decisao.filter(|i| *i > i_relatorio);
    let fim = fim_da_decisao(&ls, i_decisao.unwrap_or(i_relatorio), i_decisao.is_some());
    // O parágrafo inteiro: numa das formas, a votação vem antes do verbo ("O CONSELHO …, por unanimidade de votos, DECIDE").
    let decisao = i_decisao.map_or(String::new(), |i| {
        let ini = (i_relatorio..i)
            .rev()
            .find(|&k| ls[k].is_empty())
            .map_or(i, |k| k + 1);
        junto(&ls[ini..fim])
    });
    let corpo: Vec<String> = (i_relatorio..fim)
        .filter(|k| !da_ementa.contains(k))
        .map(|k| ls[k].clone())
        .collect();
    let (cabecalho, partes) = sem_as_partes(&do_cabecalho);
    let sessao = do_cabecalho
        .iter()
        .find_map(|l| data(l))
        .or_else(|| data(&junto(&ls[fim..ls.len().min(fim + 4)])));
    Ok(Resolucao {
        numero,
        assunto,
        sessao,
        ementa,
        texto: sem_linhas_vazias_repetidas(&sem_assinatura_do_relator(
            sem_as_partes_no_voto(corpo),
            &campo(&do_cabecalho, "RELATOR"),
        )),
        decisao,
        cabecalho,
        partes,
    })
}

/// O que fazer com um campo do cabeçalho.
#[derive(Clone, Copy, PartialEq)]
enum Campo {
    Fica,
    /// Fica, e a linha seguinte só se tiver um número: a sessão, o processo e o valor.
    ComNumero,
    /// A parte, com o rótulo a gravar.
    Parte(&'static str),
    Sai,
}

/// O campo que a linha começa, ou `None` se ela continua o anterior. O rótulo que não se conhece sai, com o que traz.
fn que_campo(l: &str) -> Option<Campo> {
    const ROTULOS: [(&str, Campo); 29] = [
        ("ASSUNTO", Campo::Fica),
        ("AUTODE", Campo::Fica),
        ("SESSAO", Campo::ComNumero),
        ("ASESSAO", Campo::ComNumero), // "66A SESSÃO"
        ("JULGAD", Campo::ComNumero),
        ("RELATORIOJULGAD", Campo::ComNumero),
        ("PROCES", Campo::ComNumero),
        ("VALOR", Campo::ComNumero),
        ("REQUEREN", Campo::Parte("REQUERENTE")),
        ("RECORRENT", Campo::Parte("RECORRENTE")),
        ("RECORENT", Campo::Parte("RECORRENTE")),
        ("RECORRID", Campo::Parte("RECORRIDO")),
        ("RECORID", Campo::Parte("RECORRIDO")),
        ("INTERESSAD", Campo::Parte("INTERESSADO")),
        ("AUTUAD", Campo::Parte("AUTUADO")),
        ("CONTRIBUINTE", Campo::Parte("CONTRIBUINTE")),
        ("RESPONSAVE", Campo::Parte(SOLIDARIO)),
        ("SOLIDARI", Campo::Parte(SOLIDARIO)),
        ("CNPJ", Campo::Sai),
        ("CPF", Campo::Sai),
        ("CGF", Campo::Sai),
        ("INSCRICAO", Campo::Sai),
        ("ENDERECO", Campo::Sai),
        ("RELATOR", Campo::Sai),
        ("CONSELHEIR", Campo::Sai),
        ("AUTUANTE", Campo::Sai),
        ("AUTORIDADE", Campo::Sai),
        ("ADVOGAD", Campo::Sai),
        ("DESIGNAD", Campo::Sai),
    ];
    let so = letras(l);
    ROTULOS
        .iter()
        .find(|(rotulo, _)| so.starts_with(rotulo))
        .map(|(_, campo)| *campo)
        .or(l.contains(':').then_some(Campo::Sai))
}

const SOLIDARIO: &str = "RESPONSÁVEL SOLIDÁRIO";

/// O cabeçalho que se grava (D-CRFRR-7, D-CRFRR-8), com o papel no lugar do nome das partes, e os nomes delas.
fn sem_as_partes(cabecalho: &[String]) -> (Vec<String>, Vec<String>) {
    // O que vem antes do 1º campo sai: é o título que o PDF separou em letras (a 219/2021).
    let mut campos: Vec<(Campo, Vec<String>)> = Vec::new();
    for l in cabecalho {
        match (que_campo(l), campos.last_mut()) {
            (Some(campo), _) => campos.push((campo, vec![l.clone()])),
            (None, Some((_, ls))) => ls.push(l.clone()),
            (None, None) => {}
        }
    }
    let (mut ficam, mut nomes): (Vec<String>, Vec<String>) = (Vec::new(), Vec::new());
    for (campo, ls) in campos {
        match campo {
            Campo::Fica => ficam.extend(ls),
            Campo::ComNumero => ficam.extend(
                ls.into_iter()
                    .enumerate()
                    .filter(|(i, l)| *i == 0 || l.contains(char::is_numeric))
                    .map(|(_, l)| l),
            ),
            Campo::Parte(rotulo) => {
                let (papel, nome) = papel(rotulo, &valor(&junto(&ls)));
                match (papel, ficam.last_mut()) {
                    (Some(papel), _) => ficam.push(format!("{rotulo}: {papel}")),
                    // "RECORRENTE/ : DIVISÃO …" e, na linha de baixo, só "RECORRIDA": os dois papéis são de todos.
                    (None, Some(antes)) if antes.starts_with("RECORRENTE:") => {
                        *antes = antes.replacen("RECORRENTE:", &format!("RECORRENTE/{rotulo}:"), 1);
                    }
                    (None, _) => {}
                }
                nomes.extend(nome);
            }
            Campo::Sai => {}
        }
    }
    (ficam, nomes)
}

/// Alguns votos repetem o cabeçalho (a 57/2025): o parágrafo que começa por "REQUERENTE:" fica também com o papel.
fn sem_as_partes_no_voto(ls: Vec<String>) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let mut na_parte = false;
    for l in ls {
        let campo = que_campo(&l).filter(|_| l.contains(':') && l.starts_with(char::is_uppercase));
        na_parte &= campo.is_none() && !l.is_empty();
        if na_parte {
            continue;
        }
        match campo {
            Some(Campo::Parte(rotulo)) if out.last().is_none_or(String::is_empty) => {
                na_parte = true;
                let papel = papel(rotulo, &valor(&l)).0.unwrap_or_default();
                out.push(format!("{rotulo}: {papel}"));
            }
            _ => out.push(l),
        }
    }
    out
}

/// O papel de quem está na linha da parte, e o nome, se não é só o Estado. Quem recorre de ofício, ou responde ao recurso
/// do contribuinte, é a Divisão de Procedimentos, que julga na 1ª instância.
fn papel(rotulo: &str, valor: &str) -> (Option<String>, Option<String>) {
    static DIVISAO: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"(?i)\bdiv(?:is[ãa]o|\.)?\s+de\s+proc\w*\.?(?:\s+adm\w*\.?)?(?:\s+fisc\w*\.?)?|\b(?:julgador\w*|decis[ãa]o)\s+d[ae]\s+(?:primeira|1ª)\s+inst[âa]ncia")
            .unwrap()
    });
    static FAZENDA: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"(?i)\b(?:fazenda\s+p[úu]blica(?:\s+(?:do\s+)?estad\w+)?(?:\s+de\s+roraima)?|estado\s+de\s+roraima|conselho\s+de\s+recursos\s+fiscais(?:\s*[–-]\s*sefaz/rr)?)\b")
            .unwrap()
    });
    // A barra entre dois nomes, e não a do "S/A".
    static BARRA: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\s/|/\s").unwrap());
    // "(CGF 24.000000-0)", "FAZENDA PÚBLICA ESTADUAL (Decisão nº 48/2025)".
    static PARENTESES: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\([^)]*\)").unwrap());
    let valor = &PARENTESES.replace_all(valor, " ");
    let resto = FAZENDA.replace_all(valor, " ; ");
    let resto = DIVISAO.replace_all(&resto, " ; ");
    let nome = BARRA
        .replace_all(&resto, " ; ")
        .trim_matches([' ', ';', '.', ','])
        .to_string();
    let mut papeis = Vec::new();
    if DIVISAO.is_match(valor) {
        papeis.push("a Divisão de Procedimentos Administrativos Fiscais (1ª instância)");
    }
    if FAZENDA.is_match(valor) {
        papeis.push("a Fazenda Pública Estadual");
    }
    let tem_nome = nome.contains(char::is_alphabetic);
    if tem_nome {
        papeis.push(if rotulo == SOLIDARIO {
            "o responsável solidário"
        } else {
            "o contribuinte"
        });
    }
    (
        (!papeis.is_empty()).then(|| papeis.join(" e ")),
        tem_nome.then_some(nome),
    )
}

/// "RELATOR: …", "CONSELHEIRO RELATOR: …", "A S SU N T O : …".
fn e_campo(l: &str, rotulo: &str) -> bool {
    let so = letras(l);
    let so = so
        .trim_start_matches("CONSELHEIRO")
        .trim_start_matches("CONSELHEIRA");
    // O "RELATÓRIO JULGADO NA: 94ª SESSÃO…" (a 190/2026) não é o relator.
    so.starts_with(rotulo) && !so.starts_with("RELATORIO")
}

/// O valor de um campo do cabeçalho, com as linhas em que continua.
fn campo(cabecalho: &[String], rotulo: &str) -> String {
    let Some(i) = cabecalho.iter().position(|l| e_campo(l, rotulo)) else {
        return String::new();
    };
    let fim = (i + 1..cabecalho.len())
        .find(|&k| CAMPO.is_match(&sem_acento(&cabecalho[k])))
        .unwrap_or(cabecalho.len());
    valor(&junto(&cabecalho[i..fim]))
}

/// O que vem depois do rótulo; o texto do scanner perde os dois-pontos de alguns.
fn valor(campo: &str) -> String {
    match campo.split_once(':') {
        Some((_, v)) => v.trim_start_matches([':', ' ']).to_string(),
        None => campo
            .split_once(' ')
            .map_or(String::new(), |(_, v)| v.to_string()),
    }
}

/// Onde a decisão acaba: na "SALA DAS SESSÕES", na 1ª assinatura ou no termo da sessão por vídeo. O scanner às vezes não
/// lê a "SALA DAS SESSÕES": aí vale também o fim do parágrafo, porque o que vem depois são as assinaturas.
fn fim_da_decisao(ls: &[String], inicio: usize, da_decisao: bool) -> usize {
    let marca = (inicio + 1..ls.len()).find(|&k| {
        let l = letras(&ls[k]);
        ["SALADASSESS", "DOCUMENTOASSINADO", "TERMODECLARATORIO"]
            .iter()
            .any(|m| l.starts_with(m))
    });
    match marca {
        Some(k) if letras(&ls[k]).starts_with("SALA") || !da_decisao => k,
        _ => (inicio + 1..marca.unwrap_or(ls.len()))
            .find(|&k| ls[k].is_empty())
            .or(marca)
            .unwrap_or(ls.len()),
    }
}

/// Uma palavra do texto corrido: os títulos, os nomes e quase todas as ementas são em maiúsculas.
fn minuscula(p: &str) -> bool {
    p.len() > 3 && p.chars().all(char::is_lowercase)
}

/// O texto sem a assinatura que o relator repete no fim do relatório e do voto: o nome dele, o "CONSELHEIRO RELATOR" e o
/// "VIDEOCONFERÊNCIA" no lugar dela. O scanner erra letras do nome ("FULANO DE TAIy"): bastam as seis primeiras.
fn sem_assinatura_do_relator(ls: Vec<String>, relator: &str) -> Vec<String> {
    let nome: String = letras(relator).chars().take(6).collect();
    ls.into_iter()
        .filter(|l| {
            let so = letras(l);
            let curta = l.chars().count() <= 60 && (!l.contains(char::is_numeric) || tem_cpf(l));
            let assinatura = so.contains("CONSELHEIRORELATOR")
                || so.contains("CONSELHEIRARELATORA")
                || so.starts_with("VIDEOCONFERENCIA")
                || nome.len() == 6 && so.starts_with(&nome);
            // O texto corrido também fala do "Conselheiro Relator".
            let corrido = l.split(' ').any(minuscula);
            !(curta && assinatura && !corrido)
        })
        .collect()
}

/// "SESSÃO 23a EM: 29/03/2022", "62ª SESSÃO ORDINÁRIA 22 /08/2025", "18 de Fevereiro de 2025" → "29/03/2022".
fn data(s: &str) -> Option<String> {
    static NUMEROS: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"\b(\d{1,2})\s?/\s?(\d{1,2})\s?/\s?(20\d{2}|\d{2})\b").unwrap()
    });
    static EXTENSO: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"\b(\d{1,2})[º°]?\s+DE\s+(\p{L}+)\s+DE\s+(\d{4})\b").unwrap());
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
    let s = sem_acento(s);
    let (dia, mes, ano): (u32, u32, u32) = if let Some(c) = NUMEROS.captures(&s) {
        (
            c[1].parse().ok()?,
            c[2].parse().ok()?,
            ano_inteiro(c[3].parse().ok()?),
        )
    } else {
        let c = EXTENSO.captures(&s)?;
        let mes = MESES.iter().position(|m| *m == &c[2])? as u32 + 1;
        (c[1].parse().ok()?, mes, c[3].parse().ok()?)
    };
    ((1..=31).contains(&dia) && (1..=12).contains(&mes)).then(|| format!("{dia:02}/{mes:02}/{ano}"))
}

// ───────────────────────────── o resultado e o documento ─────────────────────────────

impl Resolucao {
    /// O assunto decide ("RESTITUIÇÃO DE TRIBUTOS – ICMS", com erro de digitação em alguns); a ementa, só quando ele falta ou
    /// não diz nem restituição nem auto de infração.
    fn e_restituicao(&self) -> bool {
        let restitui = |s: &str| {
            ["RESTIT", "RESTIU", "RESITU", "RESSARC", "REPETICAODEIND"]
                .iter()
                .any(|p| s.contains(p))
        };
        let (assunto, ementa) = (letras(&self.assunto), letras(&self.ementa));
        restitui(&assunto)
            || !assunto.contains("INFRA") && !ementa.contains("AUTODEINFRA") && restitui(&ementa)
    }
}

/// O que o parecer opina não é o resultado: "de acordo com o parecer pelo deferimento", "que opinou pelo indeferimento".
static PARECER: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\b(?:PARECER|OPIN\w+|PROCURADORIA)\b[^.,;:–-]{0,60}$").unwrap());

/// O resultado de um pedido de restituição, como a frase o diz: o último "PEDIDO DEFERIDO", "DEFERIMENTO PARCIAL DO
/// PEDIDO", "PEDIDO NÃO CONHECIDO" etc. ou, sem "pedido", o último "deferido" sozinho entre a pontuação ("COMPROVAÇÃO.
/// DEFERIMENTO."): o "LIMINAR DEFERIDA" e o parecer que opina "pelo deferimento" não são o resultado.
fn pedido(s: &str) -> Option<&'static str> {
    static COM_PEDIDO: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(
            r"PEDIDOS?\s+(?:DE\s+RESTITUICAO\s+(?:D[EO]S?\s+[\w/-]+\s+)?)?(?:CONHECIDO\s+E\s+)?(?:JULGADO\s+)?((?:NAO\s+(?:CONHECID|DEFERID|PROCEDENTE)|PARCIALMENTE\s+(?:DEFERID|PROCEDENTE)|INDEFERID|DEFERID|IMPROCEDENTE|PROCEDENTE)\w*(?:\s+(?:PARCIALMENTE|EM\s+PARTE|PARCIAL))?)|((?:NAO\s+CONHEC(?:ER|IMENTO)|(?:NAO\s+|IN|PARCIAL\s+)?DEFERIMENTO(?:\s+(?:PARCIAL|EM\s+PARTE))?))\s+(?:DO\s+)?PEDIDO|RESTITUICAO\s+(?:D[EO]S?\s+[\w/-]+\s+)?((?:PARCIAL(?:MENTE)?\s+)?(?:IN)?DEFERIDA(?:\s+(?:PARCIALMENTE|EM\s+PARTE))?)",
        )
        .unwrap()
    });
    static SOLTO: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"(?:^|[.,;:–-]\s*|\b(?:PLEITO|REQUERIMENTO)\s+)((?:NAO\s+|PARCIALMENTE\s+)?(?:IN)?DEFERI(?:D[OA]S?|MENTO)(?:\s+(?:PARCIALMENTE|PARCIAL|EM\s+PARTE))?)\s*(?:$|[.,;:–-]|DECISAO\b)|\b(ARQUIVAMENTO\b|CONVER\w+\s[^.]{0,40}DILIGENCIA)")
            .unwrap()
    });
    // "Pedido deferido para as notas fiscais com o trânsito comprovado e indeferido para as demais."
    static DIVIDIDO: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(
            r"PEDIDO\s+(?:DEFERIDO\s[^.]*\bE\s+INDEFERIDO|INDEFERIDO\s[^.]*\bE\s+DEFERIDO)\b",
        )
        .unwrap()
    });
    let s = sem_acento(s);
    if DIVIDIDO.is_match(&s) {
        return Some("restituição concedida em parte");
    }
    let ultimo = |re: &Regex| {
        re.captures_iter(&s)
            .filter(|c| !PARECER.is_match(&s[..c.get(0).unwrap().start()]))
            .last()
            .and_then(|c| c.iter().skip(1).flatten().next().map(|m| m.as_str()))
    };
    let dito = ultimo(&COM_PEDIDO).or_else(|| ultimo(&SOLTO))?;
    Some(if dito.starts_with("NAO CONHEC") {
        "pedido não conhecido"
    } else if dito.starts_with("NAO") {
        "restituição negada"
    } else if dito.starts_with("ARQUIV") {
        "pedido arquivado sem julgamento do mérito"
    } else if dito.starts_with("CONVER") {
        "julgamento convertido em diligência"
    } else if dito.contains("PARCIAL") || dito.contains("PARTE") {
        "restituição concedida em parte"
    } else if dito.starts_with("INDEFERI") || dito.starts_with("IMPROCED") {
        "restituição negada"
    } else {
        "restituição concedida"
    })
}

/// O que o parágrafo da decisão diz de um pedido de restituição. O "provimento" sozinho não é traduzido (D-CRFRR-6), e o
/// que defere uma coisa e indefere outra ("indeferir a preliminar e deferir o pedido") fica sem resultado.
fn pedido_na_decisao(decisao: &str) -> Option<&'static str> {
    static DITO: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(
            r"NAO\s+CONHEC(?:ER|IMENTO)|CONVERTER\s[^.]{0,40}DILIGENCIA|ARQUIVAMENTO|NAO\s+(?:O\s+)?DEFERI|(?:IN)?DEFERI\w*(?:-L?[OA])?\s+(?:(?:[AO]|DO\s+PEDIDO\s+DE)\s+\w+\s+)?(?:PARCIAL|EM\s+PARTE)|PARCIAL(?:MENTE)?\s+(?:DEFERI|PROVIMENTO)|INDEFERI|DEFERI",
        )
        .unwrap()
    });
    static PARCIAL: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"PARCIAL\s+PROVIMENTO|PROVIMENTO\s+(?:PARCIAL|EM\s+PARTE)").unwrap()
    });
    let s = sem_acento(decisao);
    let ditos: Vec<&str> = DITO
        .find_iter(&s)
        .filter(|m| !PARECER.is_match(&s[..m.start()]))
        .map(|m| m.as_str())
        .collect();
    if ditos.contains(&"INDEFERI") && ditos.contains(&"DEFERI") {
        return None;
    }
    let dito = *ditos.first()?;
    Some(if dito.starts_with("NAO CONHEC") {
        "pedido não conhecido"
    } else if dito == "ARQUIVAMENTO" {
        "pedido arquivado sem julgamento do mérito"
    } else if dito.starts_with("CONVER") {
        "julgamento convertido em diligência"
    } else if dito.contains("PARCIAL")
        || dito.contains("PARTE")
        || dito == "DEFERI" && PARCIAL.is_match(&s)
    {
        "restituição concedida em parte"
    } else if dito != "DEFERI" {
        "restituição negada"
    } else {
        "restituição concedida"
    })
}

/// O "procedente", "nulidade" etc. depois deste texto não é o resultado do recurso: é o da decisão que se desfaz ("reformar
/// a decisão que havia julgado", "que manteve a"), a tese recusada ("rejeitar a preliminar de") ou uma negação.
fn nao_e_o_resultado(antes: &str, dito: &str) -> bool {
    static DESFEITO: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(
            r"\b(?:ALTER|REFORM|MODIFIC|CANCEL|ANUL|CASS|REVOG)\w*\s[^;]{0,80}?\b(?:(?:QUE|ONDE)\s+(?:\w+\s+){1,5}|DECISAO\s+(?:\w+\s+){0,4}DE\s+)$",
        )
        .unwrap()
    });
    // "a nulidade", "a procedência": só com quem a declara. O "reconhecendo e impondo a nulidade" é da fonte.
    static AFIRMA: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(
            r"\b(?:PELA|PARA|(?:DECLAR|DECRET|CONFIRM|RATIFIC)(?:AR|ANDO|A|OU)|(?:RECONHEC|ACOLH|MANT|RESTABELEC)(?:ER|ENDO|EM|EU)|IMPO(?:R|NDO|E))\s+(?:\w+\s+){0,4}$",
        )
        .unwrap()
    });
    static RECUSA: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(
            r"\b(?:QUE|ONDE|NAO|REJEIT\w*|AFAST\w*|REPEL\w*|INDEFERI\w*|SUPERA\w*)\s+(?:\w+\s+){0,5}$",
        )
        .unwrap()
    });
    let nominal = dito.contains("NULIDADE") || dito.contains("PROCEDENCIA");
    DESFEITO.is_match(antes)
        || antes.ends_with(" NAO ")
        || nominal && (!AFIRMA.is_match(antes) || RECUSA.is_match(antes))
}

const DITO_DO_AUTO: &str = r"(PARCIAL(?:MENTE)?\s+PROCEDENTE|PROCEDENTE\s+EM\s+PARTE|PROCEDENCIA\s+PARCIAL|PARCIAL\s+PROCEDENCIA|IMPROCEDENTE|IMPROCEDENCIA|PROCEDENTE|PROCEDENCIA|NUL[OA]|NULIDADE)";

/// O que "parcial procedente", "nulo" etc. é para a cobrança.
fn cobranca(dito: &str) -> &'static str {
    if dito.contains("PARCIAL") || dito.contains("PARTE") {
        "cobrança mantida em parte (auto de infração procedente em parte)"
    } else if dito.starts_with("IMPROC") {
        "cobrança cancelada (auto de infração improcedente)"
    } else if dito.starts_with("PROC") {
        "cobrança mantida (auto de infração procedente)"
    } else {
        "auto de infração anulado"
    }
}

/// O que o parágrafo da decisão, ou o fim do voto, diz do auto de infração.
fn auto_na_decisao(decisao: &str) -> Option<&'static str> {
    static DITO: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(&format!(
            r"\b{DITO_DO_AUTO}\s+(?:[DO]\w?\s+)?AUTO\s+DE\s+INFRACAO"
        ))
        .unwrap()
    });
    // Depois da decisão vem, às vezes, o que diziam os votos vencidos.
    static VENCIDO: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"\bVOTOS?\s+(?:VENCIDO|DIVERGENTE)").unwrap());
    static VOLTA: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"ANULA\w+\s+A\s+DECISAO\s+DE\s+PRIMEIRA\s+INSTANCIA").unwrap()
    });
    static DILIGENCIA: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"CONVERTER\s[^.]{0,40}DILIGENCIA").unwrap());
    let d = sem_acento(decisao);
    let d = &d[..VENCIDO.find(&d).map_or(d.len(), |m| m.start())];
    if DILIGENCIA.is_match(d) {
        return Some("julgamento convertido em diligência");
    }
    DITO.captures_iter(d)
        .filter(|c| !nao_e_o_resultado(&d[..c.get(0).unwrap().start()], &c[1]))
        .last()
        .map(|c| cobranca(&c[1]))
        // O auto que a ementa diz "nulo" é, aí, o da decisão anulada.
        .or_else(|| {
            VOLTA
                .is_match(d)
                .then_some("decisão de 1ª instância anulada, sem decidir a cobrança")
        })
}

fn auto_na_ementa(ementa: &str) -> Option<&'static str> {
    static DITO: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(&format!(r"AUTO\s+DE\s+INFRACAO\s+{DITO_DO_AUTO}\b")).unwrap());
    // "DECISÃO SINGULAR QUE JULGOU O AUTO DE INFRAÇÃO IMPROCEDENTE", "PRELIMINAR DE AUTO DE INFRAÇÃO NULO".
    static DE_OUTRO: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"\b(?:(?:QUE|ONDE)\s+(?:\w+\s+){1,4}|(?:PRELIMINAR|ALEGACAO|PEDIDO)\s+DE\s+)$")
            .unwrap()
    });
    let e = sem_acento(ementa);
    DITO.captures_iter(&e)
        .filter(|c| !DE_OUTRO.is_match(&e[..c.get(0).unwrap().start()]))
        .last()
        .map(|c| cobranca(&c[1]))
}

/// O resultado de um auto de infração: o que a decisão diz e, quando ela não o diz, o da ementa. Se as duas falam da
/// cobrança e se contradizem, vale a ementa só quando o voto a confirma.
fn resultado_do_auto(r: &Resolucao) -> (Option<&'static str>, Option<String>) {
    static CONCLUI: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"\bVOTO\s+P(?:OR|EL[OA])\b[^.]{0,200}").unwrap());
    let da_cobranca = |x: &str| x.starts_with("cobrança") || x.starts_with("auto");
    let (ementa, decisao) = match (auto_na_ementa(&r.ementa), auto_na_decisao(&r.decisao)) {
        (Some(e), Some(d)) if e != d && da_cobranca(d) => (e, d),
        (e, d) => return (d.or(e), None),
    };
    let s = sem_acento(&junto(&r.texto));
    let voto = CONCLUI
        .find_iter(&s)
        .last()
        .and_then(|m| auto_na_decisao(m.as_str()));
    let (resultado, vale) = if voto == Some(ementa) {
        (ementa, "a ementa, que o voto confirma")
    } else if voto == Some(decisao) {
        (decisao, "o parágrafo, que o voto confirma")
    } else {
        (decisao, "o parágrafo")
    };
    (Some(resultado), Some(contradicao(ementa, decisao, vale)))
}

fn contradicao(ementa: &str, decisao: &str, vale: &str) -> String {
    format!(
        "Na fonte, a ementa e o parágrafo da decisão se contradizem: a ementa diz \"{ementa}\" e o parágrafo, \
         \"{decisao}\". Vale {vale}."
    )
}

/// As palavras da decisão, sem o começo de praxe e até o fundamento.
fn palavras_da_decisao(decisao: &str) -> String {
    static PRAXE: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"(?i)^.{0,200}?\w+\s+os\s+membros\s+d.{0,120}?\bRoraima\s*,?\s*(?:(?:por|pela)\s+(?:unanimidade|maioria)\w*\s+d[eo]s?\s+(?:votos?|presentes|conselheiros)(?:\s+(?:presentes|com\s+direito\s+a\s+voto))*\s*[,:]?\s*)?").unwrap()
    });
    // O ponto do "art." e o do "n°." não acabam a frase.
    static FIM: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r", (?:nos\s+termos|de\s+acordo)\b|[\p{L}\d)]{4,}(\.\s)").unwrap()
    });
    let d = PRAXE.replace(decisao, "");
    let fim = FIM
        .captures(&d)
        .map_or(d.len(), |c| c.get(1).or(c.get(0)).unwrap().start());
    d[..fim].trim_end_matches(['.', ',', ' ']).to_string()
}

/// "por unanimidade" ou "por maioria", quando a decisão e a ementa não se contradizem. A frase que diz as duas ("por
/// maioria, rejeitar a preliminar e, por unanimidade, negar") não conta.
fn votacao(r: &Resolucao) -> Option<&'static str> {
    static VOTO: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"UNAN\w*|MAIORIA").unwrap());
    let de = |s: &str| {
        let s = sem_acento(s);
        let mut ditos: Vec<&str> = VOTO
            .find_iter(&s)
            .map(|m| match m.as_str() {
                "MAIORIA" => "por maioria",
                _ => "por unanimidade",
            })
            .collect();
        ditos.dedup();
        (ditos.len() == 1).then(|| ditos[0])
    };
    match (de(&r.decisao), de(&r.ementa)) {
        (Some(d), Some(e)) if d != e => None,
        (d, e) => d.or(e),
    }
}

/// O que o voto conclui de um pedido de restituição: "voto pelo deferimento do pedido", "conheço do pedido, para
/// INDEFERI-LO".
fn pedido_no_voto(texto: &[String]) -> Option<&'static str> {
    static CONCLUI: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"\b(?:VOTO\s+P(?:OR|EL[OA])|CONHECO\s+DO\s+PEDIDO)\b[^.]{0,120}").unwrap()
    });
    let s = sem_acento(&junto(texto));
    pedido_na_decisao(CONCLUI.find_iter(&s).last()?.as_str())
}

/// O resultado de um pedido de restituição e, quando a ementa e o parágrafo da decisão se contradizem, o aviso que vai no
/// resumo e no corpo. Um dos dois é modelo copiado: vale a ementa, a não ser que o voto confirme o parágrafo.
fn resultado_do_pedido(r: &Resolucao) -> (Option<&'static str>, Option<String>) {
    let (ementa, decisao) = match (pedido(&r.ementa), pedido_na_decisao(&r.decisao)) {
        (Some(e), Some(d)) if e != d => (e, d),
        (e, d) => return (e.or(d), None),
    };
    // O "não conhecido" de um lado e o "arquivado" do outro dizem o mesmo.
    if ![ementa, decisao]
        .iter()
        .any(|x| x.starts_with("restituição"))
    {
        return (Some(ementa), None);
    }
    let (resultado, vale) = match pedido_no_voto(&r.texto) {
        Some(voto) if voto == decisao => (decisao, "o parágrafo, que o voto confirma"),
        Some(voto) if voto == ementa => (ementa, "a ementa, que o voto confirma"),
        _ => (ementa, "a ementa"),
    };
    (Some(resultado), Some(contradicao(ementa, decisao, vale)))
}

fn resultado(r: &Resolucao) -> (Option<&'static str>, Option<String>) {
    if r.e_restituicao() {
        resultado_do_pedido(r)
    } else {
        resultado_do_auto(r)
    }
}

/// "Resultado: restituição concedida. Pedido de restituição (ICMS), sessão de 29/03/2022. Votação: por unanimidade."
fn primeira_linha(r: &Resolucao, ano: u32) -> String {
    let restituicao = r.e_restituicao();
    let (resultado, contradicao) = resultado(r);
    let mut partes = Vec::new();
    match resultado {
        Some(x) => partes.push(format!("Resultado: {x}.")),
        None if !r.decisao.is_empty() => {
            partes.push(format!("Decisão: {}.", palavras_da_decisao(&r.decisao)))
        }
        None => {}
    }
    partes.extend(contradicao);

    let tudo = sem_acento(&format!("{} {} {}", r.assunto, r.ementa, r.decisao));
    let tipo = if restituicao {
        "Pedido de restituição"
    } else {
        // O "de ofício" sozinho não é o recurso: "reconhecer, de ofício, a decadência".
        let oficio = Regex::new(r"\bRECURSOS?\b[^.,;]{0,40}\bOFF?ICIO\b|\bREEXAME\s+NECESSARIO\b")
            .unwrap()
            .is_match(&tudo);
        match (oficio, tudo.contains("VOLUNTARIO")) {
            (true, true) => "Recursos de ofício e voluntário em auto de infração",
            (true, false) => "Recurso de ofício em auto de infração",
            (false, true) => "Recurso voluntário em auto de infração",
            (false, false) if letras(&tudo).contains("AUTODEINFRA") => {
                "Processo de auto de infração"
            }
            (false, false) => "Processo administrativo",
        }
    };
    let tributos: Vec<&str> = ["ICMS", "IPVA", "ITCD"]
        .into_iter()
        .filter(|t| {
            Regex::new(&format!(r"\b{}\b", t.replace("ITCD", "ITCM?D")))
                .unwrap()
                .is_match(&tudo)
        })
        .collect();
    let mut julgado = tipo.to_string();
    if !tributos.is_empty() {
        julgado.push_str(&format!(" ({})", tributos.join(", ")));
    }
    // O ano da sessão erra na fonte ("28/01/2024" na 12/2025): a data só é dita no ano da resolução ou no dezembro antes.
    let do_ano =
        |d: &&String| d.ends_with(&ano.to_string()) || d.ends_with(&format!("/12/{}", ano - 1));
    if let Some(d) = r.sessao.as_ref().filter(do_ano) {
        julgado.push_str(&format!(", sessão de {d}"));
    }
    partes.push(format!("{julgado}."));
    if let Some(v) = votacao(r) {
        partes.push(format!("Votação: {v}."));
    }
    partes.join(" ")
}

/// As partes que são pessoas (D-CRFRR-8); a empresa não entra. O nome do arquivo ("R30.21 FULANO DE TAL - 22101… -
/// Relator.pdf") também o diz, às vezes com outra letra, e vale sozinho se o cabeçalho não traz a parte.
fn partes_pessoas(l: &Lido) -> Vec<Regex> {
    static NO_ARQUIVO: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"(?i)^(?:R\.?\s*)?[\d\s._-]+(.+?)(?:\s+-\s*\d.*)?\.pdf$").unwrap()
    });
    let partes = &l.resolucao.partes;
    let mut nomes = pessoas_das_partes(partes);
    if (partes.is_empty() || !nomes.is_empty())
        && let Some(c) = NO_ARQUIVO.captures(&l.arquivo.nome)
    {
        nomes.extend(pessoas_das_partes(&[c[1].to_string()]));
    }
    nomes
}

/// O documento de uma resolução (D-CRFRR-7), sem o nome das pessoas, o CPF e o CNPJ (D-CRFRR-8).
fn documento(l: &Lido) -> Doc {
    let r = &l.resolucao;
    let mut nomes = partes_pessoas(l);
    let da_parte = !nomes.is_empty();
    // Quem o relatório e o voto apresentam sai também da ementa.
    let texto = r.texto.join("\n");
    nomes.extend(pessoas_apresentadas(&texto));
    if da_parte {
        nomes.extend(pessoas_no_papel_da_parte(&texto));
    }
    nomes.sort_by_key(|n| std::cmp::Reverse(n.as_str().len()));
    let limpo = |t: &str| sem_dados_pessoais(t, &nomes);
    // O nome do arquivo, e com ele o link, repete o da parte (D-CRFRR-9).
    let link = if da_parte || nomes.iter().any(|n| n.is_match(&l.arquivo.nome)) {
        l.arquivo.pagina_da_pasta(PASTA)
    } else {
        l.arquivo.url.clone()
    };
    let mut corpo = vec![l.chave.titulo()];
    corpo.extend(r.cabecalho.iter().cloned());
    corpo.push(String::new());
    if let Some(c) = resultado(r).1 {
        corpo.extend([format!("[Nota da coleta: {c}]"), String::new()]);
    }
    corpo.extend([format!("EMENTA: {}", r.ementa), String::new()]);
    corpo.extend(r.texto.iter().cloned());
    let mut h = mddoc::cabecalho_jurisprudencia(&l.chave.titulo(), &limpo(&r.ementa), &link);
    let mut resumo = limpo(&format!(
        "{}\n\n{}",
        primeira_linha(r, l.chave.ano),
        r.ementa
    ));
    let mut corpo = limpo(&corpo.join("\n"));
    Marcas::default().fechar(&mut [&mut h.ementa, &mut resumo, &mut corpo]);
    (h, Some(resumo), corpo)
}

#[cfg(test)]
mod tests {
    use super::*;

    // Texto real dos PDFs (`pdftotext -layout`), encurtado, com os nomes, os números dos autos e os documentos trocados
    // por fictícios.
    const ESCANEADA: &str = include_str!("../tests/fixtures/rr-crf-escaneada.txt");
    const SEI: &str = include_str!("../tests/fixtures/rr-crf-sei.txt");

    fn arquivo(pasta: Option<u32>, nome: &str) -> Arquivo {
        Arquivo {
            nome: nome.to_string(),
            pasta,
            url: format!("https://exemplo.test/?file={pasta:?}/{nome}"),
            vazio: false,
        }
    }

    fn lido<'a>(a: &'a Arquivo, texto: &str) -> Lido<'a> {
        let resolucao = ler(texto).unwrap();
        Lido {
            arquivo: a,
            chave: chave(a, &resolucao, std::slice::from_ref(a)).unwrap(),
            resolucao,
        }
    }

    fn resolucao(assunto: &str, ementa: &str, decisao: &str) -> Resolucao {
        Resolucao {
            numero: None,
            cabecalho: vec![],
            partes: vec![],
            assunto: assunto.to_string(),
            sessao: None,
            ementa: ementa.to_string(),
            texto: vec![],
            decisao: decisao.to_string(),
        }
    }

    fn auto(decisao: &str, ementa: &str) -> Option<&'static str> {
        resultado_do_auto(&resolucao("AUTO DE INFRAÇÃO 1/2021", ementa, decisao)).0
    }

    #[test]
    fn a_resolucao_do_scanner_inteira() {
        let a = arquivo(Some(2021), "900.21 ALFA - Relator.pdf");
        let (cabecalho, resumo, corpo) = documento(&lido(&a, ESCANEADA));
        assert_eq!(cabecalho.titulo, "Resolução CRF/RR nº 900/2021");
        assert_eq!(cabecalho.link, a.url);
        assert_eq!(cabecalho.trilha, "");
        let ementa = "RESTITUIÇÃO DE TRIBUTOS – ICMS/ST – LOJA FECHADA – NÃO ENTREGA DA MERCADORIA – PEDIDO DEFERIDO \
                      – DECISÃO POR UNANIMIDADE DE VOTOS.";
        assert_eq!(cabecalho.ementa, ementa);
        assert_eq!(
            resumo.unwrap(),
            format!(
                "Resultado: restituição concedida. Na fonte, a ementa e o parágrafo da decisão se contradizem: a ementa \
                 diz \"restituição concedida\" e o parágrafo, \"restituição negada\". Vale a ementa, que o voto confirma. Pedido de \
                 restituição (ICMS), sessão de 13/05/2021. Votação: por unanimidade.\n\n{ementa}"
            )
        );
        assert_eq!(
            corpo,
            format!(
                "Resolução CRF/RR nº 900/2021\n\
                 SESSÃO : 36ª EM: 13/05/21\n\
                 PROCESSO : 22101.000001/2020.00\n\
                 REQUERENTE: o contribuinte\n\
                 ASSUNTO : RESTITUIÇÃO DE TRIBUTOS – ICMS\n\n\
                 [Nota da coleta: Na fonte, a ementa e o parágrafo da decisão se contradizem: a ementa diz \
                 \"restituição concedida\" e o parágrafo, \"restituição negada\". Vale a ementa, que o voto confirma.]\n\n\
                 EMENTA: {ementa}\n\n\
                 RELATÓRIO\n\n\
                 Trata-se o presente do pedido de restituição de ICMS pleiteado por ALFA\n\
                 COMÉRCIO FICTÍCIO LTDA inscrita no CNPJ [CNPJ 1], por seu sócio, CPF nº\n\
                 [CPF 1].\n\
                 O Conselheiro Relator já o tinha pedido.\n\n\
                 VOTO\n\n\
                 Voto pelo deferimento do pedido.\n\n\
                 DECISÃO:\n\n\
                 Vistos, discutidos e examinados os presentes autos, em que é requerente: ALFA\n\
                 COMÉRCIO FICTÍCIO LTDA,\n\
                 RESOLVEM os membros da CÂMARA DE JULGAMENTO DO CONSELHO DE\n\
                 RECURSOS FISCAIS DO ESTADO DE RORAIMA, por unanimidade de votos, conhecer do\n\
                 pedido de restituição, para indeferi-lo, nos termos do inciso III, art. 21, da Lei 072/1994, de\n\n\
                 acordo com o parecer da Procuradoria do Estado, nos termos do voto do Relator."
            )
        );
    }

    /// No modelo do SEI a ementa vem antes do cabeçalho, e uma linha dela pode começar por "RECORRENTE".
    /// D-CRFRR-8 e D-CRFRR-9: o nome da pessoa sai da ementa, do resumo e do corpo, com a letra que cada lugar lhe dá, e o
    /// link, que o repete, é o da pasta. A empresa citada no texto fica.
    #[test]
    fn o_nome_da_pessoa_sai_do_documento_inteiro() {
        let t = ESCANEADA
            .replace(
                "REQUERENTE : ALFA COMÉRCIO FICTÍCIO LTDA",
                "REQUERENTE : LUIZ EXEMPLO MODELO VAZ - ME",
            )
            .replace("ALFA\nCOMÉRCIO FICTÍCIO LTDA,", "LUIS\nEXEMPLO MODELO VAZ,")
            .replace("LOJA FECHADA", "LOJA DE LUIZ EXEMPLO MODELO VAZ")
            .replace(
                "por seu sócio, CPF",
                "por seu sócio Beltrano de Amostra, CPF",
            )
            .replace(
                "Voto pelo",
                "Luiz Exemplo Modelo Vaz e Beltrano de Amostra têm razão. Voto pelo",
            );
        let a = arquivo(Some(2021), "900.21 LUIS MODELO VAZ - 22101 - Relator.pdf");
        let (cabecalho, resumo, corpo) = documento(&lido(&a, &t));
        assert_eq!(
            cabecalho.link,
            format!("https://www.sefaz.rr.gov.br/downloads/acervo-contencioso?dir={PASTA}%2F2021")
        );
        assert!(cabecalho.ementa.contains("– LOJA DE [NOME OMITIDO] –"));
        let resumo = resumo.unwrap();
        assert!(resumo.contains("– LOJA DE [NOME OMITIDO] –"));
        assert!(corpo.contains("\nREQUERENTE: o contribuinte\nASSUNTO"));
        assert!(corpo.contains("pleiteado por ALFA\nCOMÉRCIO FICTÍCIO LTDA inscrita"));
        assert!(corpo.contains("por seu sócio [NOME OMITIDO], CPF nº"));
        assert!(corpo.contains("[NOME OMITIDO] e [NOME OMITIDO] têm razão."));
        assert!(corpo.contains("requerente: [NOME OMITIDO],\n"));
        for (onde, texto) in [
            ("ementa", &cabecalho.ementa),
            ("resumo", &resumo),
            ("corpo", &corpo),
        ] {
            for nome in ["MODELO", "Modelo", "Beltrano"] {
                assert!(!texto.contains(nome), "{nome} na {onde}");
            }
        }
        // O nome mais longo sai antes do que está dentro dele, e o do arquivo vale também quando tem outra letra.
        let t = ESCANEADA
            .replace("ALFA COMÉRCIO FICTÍCIO LTDA", "LUIZ EXEMPLO MODELO VAZ")
            .replace(
                "por seu sócio, CPF",
                "por seu sócio Luiz Exemplo Modelo Vaz Amostra, CPF",
            )
            .replace("Voto pelo", "Luiz Esemplo Modela Vaz tem razão. Voto pelo");
        let a = arquivo(
            Some(2021),
            "900.21 LUIZ ESEMPLO MODELA VAZ - 22101 - Relator.pdf",
        );
        let (_, _, corpo) = documento(&lido(&a, &t));
        assert!(corpo.contains("por seu sócio [NOME OMITIDO], CPF nº"));
        assert!(corpo.contains("[NOME OMITIDO] tem razão."));
        // Um pedaço do nome no arquivo já basta para o link não servir.
        let (cabecalho, _, _) = documento(&lido(&arquivo(Some(2021), "900.21 LUIZ.pdf"), &t));
        assert!(cabecalho.link.ends_with("%2F2021"));
        // O nome do arquivo às vezes tem a letra certa e, sem a parte no cabeçalho, vale sozinho.
        let t = ESCANEADA.replace("REQUERENTE : ALFA COMÉRCIO FICTÍCIO LTDA\n", "");
        let t = t.replace("LOJA FECHADA", "LOJA DE SICRANO DE AMOSTRA");
        let a = arquivo(
            Some(2021),
            "R900.21 SICRANO DE AMOSTRA - 22101 - Relator.pdf",
        );
        let (cabecalho, _, _) = documento(&lido(&a, &t));
        assert!(cabecalho.ementa.contains("LOJA DE [NOME OMITIDO]"));
        assert!(cabecalho.link.ends_with("%2F2021"));
    }

    /// O mesmo número tem a mesma marca na ementa, no resumo e no corpo, contada na ordem de leitura. Ela só entra com o
    /// documento montado: a linha do cabeçalho que começa pelo número é a continuação da parte, e traz um nome.
    #[test]
    fn o_cpf_e_o_cnpj_saem_do_documento_inteiro() {
        let t = ESCANEADA
            .replace(
                "FICTÍCIO LTDA\nASSUNTO",
                "FICTÍCIO LTDA\n11.444.777/0001-61 E BELTRANO EXEMPLO VAZ\nASSUNTO",
            )
            .replace(
                "DE TRIBUTOS – ICMS\n",
                "DE TRIBUTOS – CNPJ 11.444.777/0001-61\n",
            )
            .replace(
                "LOJA FECHADA",
                "LOJA DO CNPJ 11.222.333/0001-81 E DO CPF 529.982.247-25",
            )
            .replace(
                "Voto pelo",
                "Beltrano Exemplo Vaz, sócio da 11222333000181, CPF 111.222333-44. Voto pelo",
            );
        let a = arquivo(Some(2021), "900.21 ALFA - Relator.pdf");
        let (cabecalho, resumo, corpo) = documento(&lido(&a, &t));
        let ementa = "– LOJA DO CNPJ [CNPJ 1] E DO CPF [CPF 1] –";
        assert!(cabecalho.ementa.contains(ementa), "{}", cabecalho.ementa);
        let resumo = resumo.unwrap();
        assert!(resumo.contains(ementa), "{resumo}");
        for trecho in [
            "\nREQUERENTE: o contribuinte\nASSUNTO : RESTITUIÇÃO DE TRIBUTOS – CNPJ [CNPJ 2]\n",
            ementa,
            "inscrita no CNPJ [CNPJ 3], por seu sócio, CPF nº\n[CPF 2].",
            "[NOME OMITIDO], sócio da [CNPJ 1], CPF [CPF 3]. Voto pelo",
        ] {
            assert!(corpo.contains(trecho), "{trecho}: {corpo}");
        }
    }

    #[test]
    fn o_papel_no_lugar_do_nome_no_cabecalho() {
        let limpo = |t: &str| {
            let ls: Vec<String> = t.lines().map(str::to_string).collect();
            let (cabecalho, nomes) = sem_as_partes(&ls);
            (cabecalho.join("\n"), nomes)
        };
        const DIVISAO: &str = "a Divisão de Procedimentos Administrativos Fiscais (1ª instância)";
        // O título em letras separadas, os autuantes, o advogado e os dados da parte saem, com as linhas em que continuam.
        let (cabecalho, nomes) = limpo(
            "R E S O L U Ç Ã O N° 900/21\nSESSÃO : 78ª EM: 27/10/21\nPROCESSO : 1/2016\nFÍSICO\n22101.000001/2020.00\n\
             RECORRENTE : DIVISÃO DE PROCEDIMENTOS ADMINISTRATIVOS FISCAIS /\nALFA FICTÍCIA S/A (CGF 24.000000-0)\n\
             RECORRIDA DIV. DE PROC. ADM. FISCAIS\nAUTUANTES : FULANO MODELO /\nBELTRANO MODELO.\n\
             ADVOGADO : SICRANO MODELO\nCNPJ Nº 00.000.000/0001-00\nENDEREÇO: RUA INVENTADA,\n10, CENTRO\n\
             TELEFONE: 0000\nASSUNTO : AUTO DE INFRAÇÃO\nn° 1/2016\nPROCURADOR: SICRANO MODELO",
        );
        assert_eq!(
            cabecalho,
            format!(
                "SESSÃO : 78ª EM: 27/10/21\nPROCESSO : 1/2016\n22101.000001/2020.00\nRECORRENTE: {DIVISAO} e o \
                 contribuinte\nRECORRIDO: {DIVISAO}\nASSUNTO : AUTO DE INFRAÇÃO\nn° 1/2016"
            )
        );
        assert_eq!(nomes, ["ALFA FICTÍCIA S/A"]);
        // As formas de 2026, com quem recorre de ofício e a decisão recorrida.
        let (cabecalho, nomes) = limpo(
            "RECORRENTE (RECURSO VOLUNTÁRIO): ALFA LTDA\nRECORRENTE DE OFÍCIO: JULGADOR DE PRIMEIRA INSTÂNCIA (DECISÃO Nº \
             60/2021)\nRECORRIDO: FAZENDA PÚBLICA ESTADUAL (Decisão nº 48/2025)\nINTERESSADO: DECISÃO DA PRIMEIRA INSTÂNCIA",
        );
        assert_eq!(
            cabecalho,
            format!(
                "RECORRENTE: o contribuinte\nRECORRENTE: {DIVISAO}\nRECORRIDO: a Fazenda Pública Estadual\nINTERESSADO: \
                 {DIVISAO}"
            )
        );
        assert_eq!(nomes, ["ALFA LTDA"]);
        // No voto que repete o cabeçalho; a "requerente:" do parágrafo da decisão é texto corrido.
        let voto = "VOTO\n\nPROCESSO: 1/2020\n\nREQUERENTE: ALFA FICTÍCIA S/A E\nFILIAIS\n\nem que é\nREQUERENTE: ALFA LTDA";
        let voto = sem_as_partes_no_voto(voto.lines().map(str::to_string).collect());
        assert_eq!(
            voto.join("\n"),
            "VOTO\n\nPROCESSO: 1/2020\n\nREQUERENTE: o contribuinte\n\nem que é\nREQUERENTE: ALFA LTDA"
        );
        let t = ESCANEADA.replace(
            "Voto pelo",
            "\n\nINTERESSADO: ALFA FICTÍCIA S/A\n\nVoto pelo",
        );
        let (_, _, corpo) = documento(&lido(&arquivo(Some(2021), "900.21.pdf"), &t));
        assert!(corpo.contains("\n\nINTERESSADO: o contribuinte\n\n"));
        // Os dois rótulos em duas linhas, com os dois nomes na primeira.
        let (cabecalho, nomes) = limpo(
            "RECORRENTE/ : DIVISÃO DE PROCEDIMENTOS ADM. FISCAIS / E DA SILVA MODELO\nRECORRIDA",
        );
        assert_eq!(
            cabecalho,
            format!("RECORRENTE/RECORRIDO: {DIVISAO} e o contribuinte")
        );
        assert_eq!(nomes, ["E DA SILVA MODELO"]);
        // A autoridade fiscal acaba a linha da parte, e o que vem depois dela não é nome.
        let (cabecalho, nomes) = limpo(
            "RECORRENTE: ALFA LTDA\nAUTORIDADE\nFULANO MODELO\nFISCAL\nCRÉDITO NA ESCRITA\nASSUNTO:",
        );
        assert_eq!(cabecalho, "RECORRENTE: o contribuinte\nASSUNTO:");
        assert_eq!(nomes, ["ALFA LTDA"]);
        let (cabecalho, _) = limpo(
            "INTERESSADO: FAZENDA CAJU AGRÍCOLA LTDA\nAUTUADA FULANO DE TAL\nRECORRIDO: FAZENDA PÚBLICA DO ESTADO DE \
             RORAIMA\nRESPONSÁVEL SOLIDÁRIO: FULANO DE TAL",
        );
        assert_eq!(
            cabecalho,
            "INTERESSADO: o contribuinte\nAUTUADO: o contribuinte\nRECORRIDO: a Fazenda Pública Estadual\n\
             RESPONSÁVEL SOLIDÁRIO: o responsável solidário"
        );
    }

    #[test]
    fn a_resolucao_do_sei_com_a_ementa_antes_do_cabecalho() {
        let a = arquivo(Some(2025), "937 BETA IND.pdf");
        let (cabecalho, resumo, corpo) = documento(&lido(&a, SEI));
        assert_eq!(cabecalho.titulo, "Resolução CRF/RR nº 937/2025");
        assert_eq!(
            cabecalho.ementa,
            "ICMS-OBRIGAÇÃO ACESSÓRIA-ENTRADA DE MERCADORIAS SEM NOTA FISCAL. ILEGITIMIDADE DA RECORRENTE-NÃO \
             RECONHECIDA. NULIDADE INSANÁVEL. AUTO DE INFRAÇÃO NULO.DECISÃO POR UNANIMIDADES DOS VOTOS."
        );
        assert!(resumo.unwrap().starts_with(
            "Resultado: auto de infração anulado. Recurso de ofício em auto de infração (ICMS), sessão de 18/02/2025. \
             Votação: por unanimidade.\n\n"
        ));
        assert!(corpo.starts_with(
            "Resolução CRF/RR nº 937/2025\nSESSÃO ORDINÁRIA : 18 de Fevereiro de 2025.\nPROCESSO: 22101.000002/2021.00\n"
        ));
        assert!(corpo.ends_with("nos termos do voto\ndo relator."));
        for resto in [
            "SEI/GRR",
            "sei.rr.gov.br",
            "SICRANO",
            "SALA DAS",
            "Governo do Estado",
        ] {
            assert!(!corpo.contains(resto), "sobrou {resto}");
        }
    }

    #[test]
    fn o_numero_nas_formas_da_fonte() {
        for (linha, numero_, ano) in [
            ("RESOLUÇÃO Nº 190/2026", 190, 2026),
            ("RESOLUÇÃO N° 35/22", 35, 2022),
            ("RESOLUÇÃO : 224/2025 de de agosto de 2025.", 224, 2025),
            ("RESOLUÇÃO N° 1762022", 176, 2022),
            ("RESOLUÇÃO 54, DE 18 DE março DE 2024.", 54, 2024),
            ("RESOLUÇÃO N° 173 DE 08 DE agosto DE 2022.", 173, 2022),
            ("RESOLUÇÃO 0037/2025, DE 19 DE fevereiro DE 2025.", 37, 2025),
            ("165/2023, DE 17 DE outubro DE 2023.", 165, 2023),
        ] {
            let esperado = Some(Chave {
                ano,
                numero: numero_,
            });
            assert_eq!(numero(linha), esperado, "{linha}");
        }
        assert_eq!(numero("a RESOLUÇÃO Nº 12/2020 deste Conselho"), None);
        assert_eq!(numero("Boa Vista – RR, 26 de maio de 2021."), None);
        // Sem o ano não há número: não é a 1/2020.
        assert_eq!(numero("RESOLUÇÃO Nº 120"), None);
    }

    #[test]
    fn o_numero_no_nome_do_arquivo() {
        for (nome, esperado) in [
            ("16.22 ALFA LTDA - 22101000001202100.pdf", (16, Some(2022))),
            ("R.327.19 ALFA.pdf", (327, Some(2019))),
            ("054_2024 ALFA.pdf", (54, Some(2024))),
            ("182_ 2024 alfa.pdf", (182, Some(2024))),
            ("225 ALFA.pdf", (225, None)),
            ("Resolu o 40.pdf", (40, None)),
        ] {
            assert_eq!(numero_do_nome(nome), Some(esperado), "{nome}");
        }
        assert_eq!(numero_do_nome("ALFA E BETA COMERCIO LTDA.pdf"), None);
    }

    /// D-CRFRR-4: vale o número do texto, a não ser que ele já seja de outro arquivo do mesmo ano.
    #[test]
    fn a_identidade_quando_o_texto_e_o_nome_divergem() {
        let com = |numero, ano| Resolucao {
            numero: Some(Chave { ano, numero }),
            sessao: Some("07/08/2023".to_string()),
            ..resolucao("", "E", "")
        };
        let todos = [
            arquivo(Some(2024), "182_ 2024 alfa.pdf"),
            arquivo(Some(2024), "183_2024 beta.pdf"),
            arquivo(Some(2025), "225 GAMA.pdf"),
            arquivo(Some(2022), "179.23 DELTA.pdf"),
            arquivo(None, "Resolu o 40.pdf"),
            arquivo(None, "ALFA.pdf"),
        ];
        let titulo = |i: usize, r: &Resolucao| chave(&todos[i], r, &todos).map(|c| c.titulo());
        // O 183 é de outro arquivo: fica o do nome.
        assert_eq!(
            titulo(0, &com(183, 2024)).unwrap(),
            "Resolução CRF/RR nº 182/2024"
        );
        // O 224 não é de ninguém: fica o do texto.
        assert_eq!(
            titulo(2, &com(224, 2025)).unwrap(),
            "Resolução CRF/RR nº 224/2025"
        );
        // O ano também é o do texto, e não o da pasta, se a sessão é dele; senão, o texto traz o ano errado, e o número pode
        // já ser de outro.
        assert_eq!(
            titulo(3, &com(179, 2023)).unwrap(),
            "Resolução CRF/RR nº 179/2023"
        );
        assert_eq!(
            titulo(3, &com(179, 2021)).unwrap(),
            "Resolução CRF/RR nº 179/2022"
        );
        assert_eq!(
            titulo(4, &com(40, 2024)).unwrap(),
            "Resolução CRF/RR nº 40/2024"
        );
        // Sem número no texto: o do nome e o ano da pasta; sem nenhum dos dois, erro.
        let sem = resolucao("", "E", "");
        assert_eq!(titulo(1, &sem).unwrap(), "Resolução CRF/RR nº 183/2024");
        assert!(titulo(5, &sem).is_err());
    }

    #[test]
    fn o_solto_na_raiz_de_antes_de_2020_nao_e_baixado() {
        assert!(antigo(&arquivo(None, "R.327.19 ALFA.pdf")));
        assert!(!antigo(&arquivo(None, "16.22 ALFA.pdf")));
        assert!(!antigo(&arquivo(None, "Resolu o 40.pdf")));
        // Dentro da pasta de um ano, o ano do nome não decide.
        assert!(!antigo(&arquivo(Some(2020), "10.19 ALFA.pdf")));
    }

    #[test]
    fn as_copias_viram_uma_e_vale_a_versao_atualizada() {
        let raiz = arquivo(None, "900.21 ALFA.pdf");
        let pasta = arquivo(Some(2021), "900.21 ALFA0.pdf");
        let nova = arquivo(Some(2021), "900 ALFA - atualizada.pdf");
        // Cópia: uma só, a da pasta do ano, sem aviso.
        let (docs, avisos) = unicos(vec![lido(&raiz, ESCANEADA), lido(&pasta, ESCANEADA)]);
        assert_eq!((docs.len(), avisos.len()), (1, 0));
        assert_eq!(docs[0].arquivo, &pasta);
        // Textos diferentes: a atualizada, com aviso.
        let outro = ESCANEADA.replace("LOJA FECHADA", "LOJA ABERTA");
        let (docs, avisos) = unicos(vec![lido(&pasta, ESCANEADA), lido(&nova, &outro)]);
        assert_eq!((docs.len(), avisos.len()), (1, 1));
        assert_eq!(docs[0].arquivo, &nova);
        assert!(avisos[0].contains("900/2021 tem dois textos"));
        // O 901 com o texto da 900 é cópia só se a 900 está no acervo com o mesmo texto.
        let todos = [pasta, arquivo(Some(2021), "901.21 ALFA.pdf")];
        let ler_com = |a, texto: &str| {
            let resolucao = ler(texto).unwrap();
            let chave = chave(a, &resolucao, &todos).unwrap();
            Lido {
                arquivo: a,
                chave,
                resolucao,
            }
        };
        let (docs, avisos) = unicos(vec![
            ler_com(&todos[1], ESCANEADA),
            ler_com(&todos[0], ESCANEADA),
        ]);
        assert_eq!((docs.len(), avisos.len()), (1, 1));
        assert_eq!(docs[0].arquivo, &todos[0]);
        assert!(avisos[0].contains("901.21 ALFA.pdf fica de fora"));
        let (docs, avisos) = unicos(vec![
            ler_com(&todos[1], &outro),
            ler_com(&todos[0], ESCANEADA),
        ]);
        assert_eq!((docs.len(), avisos.len()), (2, 0));
    }

    /// Na 173/2022 o PDF separa as letras das palavras.
    #[test]
    fn as_letras_separadas_pelo_pdf() {
        let r = ler("RESOLUÇÃO N° 173 DE 08 DE agosto DE 2022.\n\
                     60a S E SSÃ O O R D IN Á R IA D E 09/08/2022\n\
                     A S SU N T O : R E S T IT U IÇ Ã O D O IC M S\n\
                     R E L A T O R : F U L A N O D E T A L\n\n\
                     EMENTA: RESTITUIÇÃO DO ICMS. COMPROVAÇÃO. DEFERIMENTO.\n\n\
                     R E L A T Ó R IO\nFatos relatados.\n\n\
                     R E SO L V E M os membros da C Â M A R A, por unanimidade dos votos, conhecer do pedido.\n\n\
                     S A L A D A S S E S S Õ E S\n")
        .unwrap();
        assert_eq!(r.sessao.as_deref(), Some("09/08/2022"));
        assert_eq!(r.ementa, "RESTITUIÇÃO DO ICMS. COMPROVAÇÃO. DEFERIMENTO.");
        assert!(r.e_restituicao());
        assert!(r.decisao.starts_with("R E SO L V E M"));
        assert!(primeira_linha(&r, 2021).starts_with("Resultado: restituição concedida."));
        assert!(!r.cabecalho.iter().any(|l| l.contains("F U L A N O")));
    }

    #[test]
    fn a_folha_de_retificacao_e_a_sem_relatorio_ficam_de_fora() {
        let e = ler(
            "RETIFICAÇÃO\nONDE SE LÊ:\nRESOLUÇÃO Nº 193/2024\nLEIA-SE:\nRESOLUÇÃO Nº 183/2024\n",
        );
        assert!(e.unwrap_err().to_string().contains("não é uma resolução"));
        let e = ler("RESOLUÇÃO Nº 1/2024\nEMENTA: ICMS.\nRESOLVEM os membros\n");
        assert!(e.unwrap_err().to_string().contains("RELATÓRIO"));
    }

    /// Sem o título "RELATÓRIO", o texto começa no parágrafo depois da ementa ou no voto.
    #[test]
    fn a_resolucao_sem_o_titulo_do_relatorio() {
        let ementa = "ICMS. RESTITUIÇÃO. PEDIDO INDEFERIDO.";
        let sem = "RESOLUÇÃO Nº 1/2024\nASSUNTO: RESTITUIÇÃO\nEMENTA: ICMS. RESTITUIÇÃO.\nPEDIDO INDEFERIDO.\n";
        let r = ler(&format!("{sem}VOTO\nRESOLVEM os membros\n")).unwrap();
        assert_eq!((r.ementa.as_str(), r.texto[0].as_str()), (ementa, "VOTO"));
        let relatorio = "Trata o presente de pedido de restituição do imposto";
        let r = ler(&format!(
            "{sem}\n{relatorio}\n\nVOTO\nRESOLVEM os membros\n"
        ))
        .unwrap();
        assert_eq!(
            (r.ementa.as_str(), r.texto[0].as_str()),
            (ementa, relatorio)
        );
        assert!(e_relatorio("RELATÓRIO 79/SEFAZ/CAJ"));
    }

    /// A ementa que vem antes do cabeçalho acaba nele, mesmo com um título que o `numero` não lê, e a que vem antes das
    /// assinaturas do SEI, nelas: senão o nome da parte iria para a ementa e para a manchete.
    #[test]
    fn a_ementa_acaba_no_cabecalho_e_nas_assinaturas() {
        for titulo in [
            "RESOLUÇÃO: 301 de 22 novembro de 2024.\n",
            "ESOLUÇÃO : 010/2025\n",
            "RESOLUÇÃO DE 2024.\n",
            "242/2024, de 05 setembro de 2024.\n",
            "",
        ] {
            let t = format!(
                "EMENTA: ICMS. PEDIDO DEFERIDO.\n{titulo}SESSÃO ORDINÁRIA : 65ª\nREQUERENTE: ALFA S/A\nRELATÓRIO\n\nVOTO\n"
            );
            let r = ler(&t).unwrap();
            assert_eq!(r.ementa, "ICMS. PEDIDO DEFERIDO.", "{titulo}");
            assert_eq!(r.cabecalho[1], "REQUERENTE: o contribuinte");
        }
        let t = "RESOLUÇÃO Nº 1/2024\nASSUNTO: ICMS\nEMENTA: ICMS. PEDIDO DEFERIDO.\nDocumento assinado eletronicamente por \
                 Fulano de Tal,\nem 05/09/2024, às 09:16.\nRELATÓRIO\n\nVOTO\n";
        let r = ler(t).unwrap();
        assert_eq!(r.ementa, "ICMS. PEDIDO DEFERIDO.");
        assert_eq!(r.cabecalho, ["ASSUNTO: ICMS"]);
    }

    /// A errata na primeira página traz outro número: vale o do último cabeçalho antes do relatório.
    #[test]
    fn a_errata_antes_da_resolucao_nao_da_o_numero() {
        let com_errata = format!("ERRATA\nRESOLUÇÃO Nº 11/2021\nONDE SE LÊ X\n\u{c}{ESCANEADA}");
        let r = ler(&com_errata).unwrap();
        assert_eq!(r.numero.unwrap().titulo(), "Resolução CRF/RR nº 900/2021");
        assert!(r.ementa.starts_with("RESTITUIÇÃO DE TRIBUTOS"));
    }

    /// Sem a "SALA DAS SESSÕES" legível, a decisão acaba no fim do parágrafo.
    #[test]
    fn a_decisao_sem_a_sala_das_sessoes() {
        let t = ESCANEADA
            .replace("SALA DAS SESSÕES", "\n5ALA 0AS S")
            .replace("de\n\nacordo", "de\nacordo");
        let r = ler(&t).unwrap();
        assert_eq!(
            r.texto.last().unwrap(),
            "acordo com o parecer da Procuradoria do Estado, nos termos do voto do Relator."
        );
    }

    /// O CPF ao lado do nome não faz da assinatura um texto.
    #[test]
    fn a_assinatura_do_relator_sai_com_o_cpf() {
        let com_cpf = "FULANO EXEMPLO DE TAL 529.982.247-25\n";
        let r = ler(&ESCANEADA.replace("FULANO EXEMPLO DE TAL\n", com_cpf)).unwrap();
        assert!(r.texto.iter().all(|l| !l.contains("529.982")), "{r:?}");
        assert_eq!(r.texto, ler(ESCANEADA).unwrap().texto);
    }

    #[test]
    fn a_linha_do_relatorio_no_cabecalho_nao_e_o_relator() {
        let linha = "RELATÓRIO JULGADO NA: 94ª SESSÃO ORDINÁRIA DE 20/08/2026";
        let t = ESCANEADA.replace("RELATOR  ", &format!("{linha}\nRELATOR  "));
        let r = ler(&t).unwrap();
        assert!(r.cabecalho.contains(&linha.to_string()));
        assert!(!r.texto.iter().any(|l| l.contains("FULANO EXEMPLO")));
    }

    /// Na 57/2025 o "RELATÓRIO" vem também acima do cabeçalho.
    #[test]
    fn o_relatorio_acima_do_cabecalho_nao_e_o_comeco_do_relatorio() {
        let r = ler(&ESCANEADA.replace("SESSÃO   ", "RELATÓRIO\n\nSESSÃO   ")).unwrap();
        assert_eq!(r, ler(ESCANEADA).unwrap());
        // Se é o único, é ele.
        assert!(ler("EMENTA: ICMS.\nRELATÓRIO\nPROCESSO: 1\nRESOLVEM os membros\n").is_ok());
    }

    #[test]
    fn a_data_da_sessao_vem_do_fim_da_decisao_se_falta_no_cabecalho() {
        let r = ler(&ESCANEADA.replace("36ª EM: 13/05/21", "36ª")).unwrap();
        assert_eq!(r.sessao.as_deref(), Some("26/05/2021"));
        assert_eq!(
            data("62ª SESSÃO ORDINÁRIA 22 /08/2025").as_deref(),
            Some("22/08/2025")
        );
        assert_eq!(data("PROCESSO: 22101.000001/2020.00"), None);
        // Só a data do ano da resolução, ou do dezembro antes, é dita: a fonte erra o ano.
        for (sessao, dita) in [
            ("26/05/2021", true),
            ("15/12/2020", true),
            ("26/05/2020", false),
            ("09/04/2045", false),
        ] {
            let r = Resolucao {
                sessao: Some(sessao.to_string()),
                ..resolucao("", "ICMS", "")
            };
            assert_eq!(primeira_linha(&r, 2021).contains(sessao), dita, "{sessao}");
        }
    }

    #[test]
    fn o_resultado_do_pedido_de_restituicao() {
        for (ementa, esperado) in [
            (
                "ICMS – PEDIDO DEFERIDO – DECISÃO UNÂNIME",
                Some("restituição concedida"),
            ),
            ("ICMS - PEDIDO INDEFERIDO", Some("restituição negada")),
            (
                "Pedido julgado procedente, por unanimidade.",
                Some("restituição concedida"),
            ),
            (
                "PEDIDO CONHECIDO E INDEFERIDO NO MÉRITO.",
                Some("restituição negada"),
            ),
            (
                "Pedido deferido para as notas com trânsito e indeferido para as demais.",
                Some("restituição concedida em parte"),
            ),
            ("ICMS. INDEFERIMENTO DO PEDIDO.", Some("restituição negada")),
            (
                "ICMS. DEFERIMENTO PARCIAL DO PEDIDO.",
                Some("restituição concedida em parte"),
            ),
            (
                "PEDIDO PARCIALMENTE PROCEDENTE.",
                Some("restituição concedida em parte"),
            ),
            (
                "RESTITUIÇÃO DEFERIDA PARCIALMENTE",
                Some("restituição concedida em parte"),
            ),
            (
                "FORMA SUJEITA AO ART. 100. PEDIDO PROCEDENTE.",
                Some("restituição concedida"),
            ),
            (
                "PEDIDO NÃO CONHECIDO – DECISÃO",
                Some("pedido não conhecido"),
            ),
            (
                "NÃO CONHECER DO PEDIDO DE RESTITUIÇÃO",
                Some("pedido não conhecido"),
            ),
            (
                "COM O ARQUIVAMENTO DOS AUTOS SEM JULGAMENTO",
                Some("pedido arquivado sem julgamento do mérito"),
            ),
            (
                "CONVERTER O JULGAMENTO EM DILIGÊNCIA",
                Some("julgamento convertido em diligência"),
            ),
            // O parecer opina, não decide; e o último dito vale.
            ("PARECER PELO DEFERIMENTO. RESTITUIÇÃO DE ICMS.", None),
            (
                "PARECER PELO DEFERIMENTO. PEDIDO INDEFERIDO.",
                Some("restituição negada"),
            ),
            ("RECURSO PROVIDO", None),
        ] {
            assert_eq!(pedido(ementa), esperado, "{ementa}");
        }
    }

    #[test]
    fn o_resultado_do_auto_de_infracao_e_o_da_decisao() {
        for (decisao, ementa, esperado) in [
            (
                "negar provimento, julgando nulo o Auto de Infração nº 1",
                "",
                "auto de infração anulado",
            ),
            (
                "mantendo a decisão que julgou parcial procedente o Auto de Infração",
                "",
                "cobrança mantida em parte (auto de infração procedente em parte)",
            ),
            (
                "julgando procedente o Auto de Infração",
                "",
                "cobrança mantida (auto de infração procedente)",
            ),
            (
                "julgando improcedente o Auto de Infração",
                "",
                "cobrança cancelada (auto de infração improcedente)",
            ),
            // O resultado antigo não conta: vale a ementa.
            (
                "alterar a decisão de primeira instância, onde considerou IMPROCEDENTE o Auto de Infração",
                "AUTO DE INFRAÇÃO NULO",
                "auto de infração anulado",
            ),
            // Nem o dos votos vencidos.
            (
                "julgando nulo o Auto de Infração. Foram votos vencidos os que julgavam procedente o Auto de Infração",
                "",
                "auto de infração anulado",
            ),
            (
                "anulando a decisão de primeira instância",
                "",
                "decisão de 1ª instância anulada, sem decidir a cobrança",
            ),
            // O nulo da ementa é o auto da decisão anulada.
            (
                "anular a decisão de Primeira Instância, para que outra seja proferida",
                "AUTO DE INFRAÇÃO NULO",
                "decisão de 1ª instância anulada, sem decidir a cobrança",
            ),
            (
                "converter o julgamento em diligência",
                "AUTO DE INFRAÇÃO PROCEDENTE",
                "julgamento convertido em diligência",
            ),
        ] {
            assert_eq!(auto(decisao, ementa), Some(esperado), "{decisao}");
        }
        // O provimento sozinho não é traduzido: saem as palavras da decisão.
        let r = resolucao(
            "AUTO DE INFRAÇÃO 1/2021",
            "ICMS. RECURSO VOLUNTÁRIO.",
            "RESOLVEM os membros da CÂMARA DE JULGAMENTO DO CONSELHO DE RECURSOS FISCAIS DO ESTADO DE RORAIMA, por \
             maioria de votos, dar provimento ao recurso, nos termos do voto do Relator.",
        );
        assert_eq!(
            primeira_linha(&r, 2021),
            "Decisão: dar provimento ao recurso. Recurso voluntário em auto de infração (ICMS). Votação: por maioria."
        );
    }

    #[test]
    fn a_contradicao_no_auto_de_infracao() {
        let mut r = resolucao(
            "AUTO DE INFRAÇÃO 1/2021",
            "ICMS. AUTO DE INFRAÇÃO IMPROCEDENTE.",
            "RESOLVEM os membros da CÂMARA, julgando PROCEDENTE o Auto de Infração",
        );
        // Só o voto faz a ementa valer; o aviso sai nos dois casos.
        let (dito, aviso) = resultado_do_auto(&r);
        assert_eq!(dito, Some("cobrança mantida (auto de infração procedente)"));
        assert!(aviso.unwrap().ends_with("Vale o parágrafo."));
        r.texto = vec!["Voto pela improcedência do Auto de Infração.".to_string()];
        let (dito, aviso) = resultado_do_auto(&r);
        assert_eq!(
            dito,
            Some("cobrança cancelada (auto de infração improcedente)")
        );
        assert!(
            aviso
                .unwrap()
                .ends_with("Vale a ementa, que o voto confirma.")
        );
        r.texto = vec!["Voto pela procedência do Auto de Infração.".to_string()];
        let (dito, aviso) = resultado_do_auto(&r);
        assert_eq!(dito, Some("cobrança mantida (auto de infração procedente)"));
        assert!(
            aviso
                .unwrap()
                .ends_with("Vale o parágrafo, que o voto confirma.")
        );
    }

    #[test]
    fn as_palavras_da_decisao_nao_param_na_abreviatura() {
        let praxe = "RESOLVEM os membros da CÂMARA DE JULGAMENTO DO CONSELHO DE RECURSOS FISCAIS DO ESTADO DE RORAIMA, \
                     por unanimidade dos presentes com direito a voto, ";
        for (decisao, palavras) in [
            (
                "acolher o pedido com base no art. 99 da Lei n°. 1/1900. Sala das Sessões",
                "acolher o pedido com base no art. 99 da Lei n°. 1/1900",
            ),
            (
                "conhecer do recurso, nos termos do art. 99",
                "conhecer do recurso",
            ),
        ] {
            assert_eq!(palavras_da_decisao(&format!("{praxe}{decisao}")), palavras);
        }
    }

    /// Frases que a amostra não tem e que os tribunais administrativos usam: o resultado que a decisão desfaz, a nulidade
    /// recusada e a negação não são o resultado. Calar é aceito; dizer o contrário, não.
    #[test]
    fn o_que_a_decisao_desfaz_ou_recusa_nao_e_o_resultado() {
        for (decisao, ementa, esperado) in [
            (
                "reformar a decisão que havia julgado procedente o Auto de Infração",
                "",
                None,
            ),
            (
                "reformar a decisão singular, que manteve a procedência do Auto de Infração",
                "",
                None,
            ),
            (
                "cancelar a decisão que julgou procedente o Auto de Infração",
                "",
                None,
            ),
            (
                "reformar a decisão de primeira instância de improcedência do Auto de Infração",
                "",
                None,
            ),
            (
                "rejeitar a preliminar de nulidade do Auto de Infração e negar provimento ao recurso",
                "",
                None,
            ),
            (
                "negar provimento ao pedido de declaração de nulidade do Auto de Infração",
                "",
                None,
            ),
            ("não acolher a nulidade do Auto de Infração", "", None),
            ("julgar não procedente o Auto de Infração", "", None),
            (
                "dar provimento",
                "DECISÃO QUE JULGOU O AUTO DE INFRAÇÃO IMPROCEDENTE – REFORMA",
                None,
            ),
            (
                "dar provimento",
                "PRELIMINAR DE AUTO DE INFRAÇÃO NULO REJEITADA",
                None,
            ),
            (
                "reformar a decisão que julgou procedente o auto e, no mérito, julgar improcedente o Auto de Infração",
                "",
                Some("cobrança cancelada (auto de infração improcedente)"),
            ),
            (
                "acolher a preliminar para declarar a nulidade do Auto de Infração",
                "",
                Some("auto de infração anulado"),
            ),
            (
                "modificar a decisão de improcedência para procedência do Auto de Infração",
                "",
                Some("cobrança mantida (auto de infração procedente)"),
            ),
            (
                "não conhecer do recurso, mantendo a decisão que julgou procedente o Auto de Infração",
                "",
                Some("cobrança mantida (auto de infração procedente)"),
            ),
        ] {
            assert_eq!(auto(decisao, ementa), esperado, "{decisao} / {ementa}");
        }
        for (ementa, esperado) in [
            ("PEDIDO NÃO DEFERIDO.", Some("restituição negada")),
            ("NÃO DEFERIMENTO DO PEDIDO.", Some("restituição negada")),
            (
                "PEDIDO DE RESTITUIÇÃO DO ICMS/ST INDEFERIDO.",
                Some("restituição negada"),
            ),
            (
                "RESTITUIÇÃO PARCIAL DEFERIDA.",
                Some("restituição concedida em parte"),
            ),
            ("LIMINAR DEFERIDA – PEDIDO PREJUDICADO.", None),
            (
                "PARECER DA PROCURADORIA PELO DEFERIMENTO DO PEDIDO. DECADÊNCIA.",
                None,
            ),
        ] {
            assert_eq!(pedido(ementa), esperado, "{ementa}");
        }
        for (decisao, esperado) in [
            (
                "conhecer do pedido, para não deferi-lo",
                Some("restituição negada"),
            ),
            ("indeferir a preliminar e deferir o pedido", None),
            (
                "dar-lhe provimento parcial, deferindo-o",
                Some("restituição concedida em parte"),
            ),
            (
                "para deferir a restituição parcial do valor",
                Some("restituição concedida em parte"),
            ),
        ] {
            assert_eq!(pedido_na_decisao(decisao), esperado, "{decisao}");
        }
    }

    /// O "de ofício" sozinho não é o recurso, e nem tudo o que não é restituição é auto de infração.
    #[test]
    fn o_tipo_do_processo() {
        let linha =
            |assunto, ementa, decisao| primeira_linha(&resolucao(assunto, ementa, decisao), 2021);
        assert!(
            linha(
                "AUTO DE INFRAÇÃO",
                "DECADÊNCIA",
                "reconhecer, de ofício, a decadência"
            )
            .contains("Processo de auto de infração.")
        );
        assert!(
            linha("REGIME ESPECIAL", "ICMS", "deferir").contains("Processo administrativo (ICMS).")
        );
        // O scanner estraga o assunto: aí a ementa diz que é restituição, se não fala de auto de infração.
        assert!(resolucao("RE5T1TUIÇÃO", "RESTITUIÇÃO DO ICMS", "").e_restituicao());
        assert!(!resolucao("ICMS", "AUTO DE INFRAÇÃO. RESTITUIÇÃO", "").e_restituicao());
        // Com o erro de digitação da fonte.
        assert!(resolucao("RESITUIÇÃO DE TRIBUTO", "ICMS", "").e_restituicao());
    }

    #[test]
    fn a_votacao_que_se_contradiz_nao_e_dita() {
        let r = |d: &str, e: &str| votacao(&resolucao("", e, d));
        assert_eq!(r("por unanimidade de votos", "DECISÃO POR MAIORIA"), None);
        assert_eq!(r("por maioria de votos", ""), Some("por maioria"));
        assert_eq!(r("", "DECISÃO UNÂNIME"), Some("por unanimidade"));
        let duas = "por maioria, rejeitar a preliminar e, por unanimidade, negar provimento";
        assert_eq!(r(duas, ""), None);
    }

    /// O "não conhecido" e o "arquivado" dizem o mesmo; o "conhecido e deferido" contra o "não conhecido", não.
    #[test]
    fn a_contradicao_entre_a_ementa_e_a_decisao() {
        let com = |ementa: &str, voto: &str, decisao: &str| {
            let r = Resolucao {
                texto: vec![voto.to_string()],
                ..resolucao("RESTITUIÇÃO", ementa, decisao)
            };
            let (resultado, aviso) = resultado_do_pedido(&r);
            let vale = aviso.map(|a| a[a.find("Vale").unwrap()..].to_string());
            (resultado.unwrap(), vale)
        };
        assert_eq!(
            com("ARQUIVAMENTO DOS AUTOS", "", "não conhecer do pedido"),
            ("pedido arquivado sem julgamento do mérito", None)
        );
        assert_eq!(
            com("PEDIDO DEFERIDO", "", "conhecer do pedido, para deferi-lo"),
            ("restituição concedida", None)
        );
        // O voto desempata; sem ele, vale a ementa.
        let deferi_lo = "conhecer do pedido, para deferi-lo";
        for (voto, resultado, vale) in [
            ("", "restituição negada", "Vale a ementa."),
            (
                "Voto pelo indeferimento do pedido, conforme o parecer.",
                "restituição negada",
                "Vale a ementa, que o voto confirma.",
            ),
            (
                "O pedido de restituição. Conheço do pedido para DEFERI-LO, no valor de R$ 1,00.",
                "restituição concedida",
                "Vale o parágrafo, que o voto confirma.",
            ),
        ] {
            assert_eq!(
                com("PEDIDO INDEFERIDO", voto, deferi_lo),
                (resultado, Some(vale.to_string())),
                "{voto}"
            );
        }
        assert_eq!(
            com(
                "PEDIDO DEFERIDO",
                "voto pelo deferimento do pedido de restituição parcial",
                "deferi-lo parcialmente"
            )
            .0,
            "restituição concedida em parte"
        );
        // O deferimento de que a fonte fala não é o do CRF: é o da outra repartição, e o do outro processo.
        assert_eq!(
            com(
                "PEDIDO DEFERIDO PELA DITRI - NÃO CONHECIMENTO DO PEDIDO",
                "",
                "não conhecer do pedido"
            ),
            ("pedido não conhecido", None)
        );
        assert_eq!(
            pedido_na_decisao("o ARQUIVAMENTO do processo, porque o outro foi deferido"),
            Some("pedido arquivado sem julgamento do mérito")
        );
        assert_eq!(
            pedido_na_decisao(
                "dar-lhe provimento, em desacordo com o parecer, que opinou pelo indeferimento"
            ),
            None
        );
        for parcial in ["dar-lhe parcial provimento", "dar-lhe parcial deferimento"] {
            assert_eq!(
                pedido_na_decisao(parcial),
                Some("restituição concedida em parte")
            );
        }
    }
}
