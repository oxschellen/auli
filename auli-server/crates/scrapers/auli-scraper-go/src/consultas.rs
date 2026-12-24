//! consultas — os pareceres da GEOT (Gerência de Orientação Tributária) da Secretaria de Estado da Economia de Goiás.
//! Estudo e decisões D-GOCON-1..9: `docs/ESTUDO-GO-Consultas.md`.
//!
//! FONTE (D-GOCON-2) — a árvore de pareceres por assunto, `appasp.economia.go.gov.br/pareceres/`: uma página ASP em
//! ISO-8859-1 com todos os links, e um `.docx` por parecer, lido pelo [`auli_scraper_kit::docx`].
//!
//! RECORTE (D-GOCON-1) — o ano do número, de 2020 em diante: 695 na árvore de 23/12/2026, todos `.docx`.
//!
//! IDENTIDADE (D-GOCON-3) — (número, ano) do nome do arquivo (`P_124_2023_SEI.docx`, `P_ 015_2020_SEI.docx`),
//! conferido com a linha "PARECER … Nº n/aaaa" do texto. O mesmo parecer em vários assuntos é um documento só,
//! baixado uma vez.
//!
//! DOCUMENTO (D-GOCON-4..8) — título `Parecer GEOT nº 124/2023`; `ementa` = a linha "Assunto:" do cabeçalho; `trilha`
//! = os assuntos da árvore, com os níveis separados por ` | ` e os assuntos por ` · `; `## corpo` = da linha do número
//! até a data, sem o cabeçalho de cima e sem o que vem depois da data (o nome digitado, as assinaturas eletrônicas, a
//! autenticidade e a referência ao processo); o CNPJ vira "(...)"; `link` = o arquivo no primeiro assunto da árvore. O
//! `## resumo` é a sinopse do `auli-collections go sinopse`.
//!
//! INCREMENTAL — a árvore vai sempre à rede, inteira (a lição do SC, PR #248); o parecer que já tem `.md` nem baixa. O
//! texto de cada `.docx` fica em `cache/consultas/` — o texto, não o arquivo, como os PDFs do TIT/SP: mudar o
//! `kit::docx` pede apagar esse cache. O `--usecache` lê a árvore e os textos do cache, sem rede.

use std::collections::HashMap;
use std::path::Path;
use std::sync::LazyLock;
use std::thread::sleep;
use std::time::Duration;

use anyhow::{Context, Result, anyhow, bail};
use regex::Regex;

use auli_contract::mddoc::{self, DocHeader};
use auli_scraper_kit::{cache, clean, docs, docx};

const ARVORE: &str = "https://appasp.economia.go.gov.br/pareceres/";
const HOST: &str = "https://appasp.economia.go.gov.br";
const DOCS_DIR: &str = "../data/go/docs/consultas";
const ANO_MINIMO: u32 = 2020;
const SEPARADOR_NIVEL: &str = " | ";
const SEPARADOR_TRILHA: &str = " · ";
/// Antes de cada pedido (D-FROTA-ROBOTS).
const CORTESIA: Duration = Duration::from_secs(1);
const TENTATIVAS: u32 = 3;
/// A espera antes da 2ª tentativa; dobra na 3ª.
const ESPERA: Duration = Duration::from_secs(5);
const MAX_FALHAS_SEGUIDAS: usize = 5;

/// Um parecer da árvore, com todos os assuntos em que aparece.
#[derive(Debug, PartialEq)]
struct Parecer {
    numero: u32,
    ano: u32,
    /// O endereço do arquivo no primeiro assunto, já codificado (D-GOCON-8).
    url: String,
    assuntos: Vec<String>,
}

impl Parecer {
    fn titulo(&self) -> String {
        format!("Parecer GEOT nº {}/{}", self.numero, self.ano)
    }
}

/// O que a árvore lista.
#[derive(Debug)]
struct Lista {
    pareceres: Vec<Parecer>,
    links: usize,
    /// Arquivos de 2020 em diante que não são `P_<n>_<aaaa>_SEI.docx`.
    fora_do_padrao: Vec<String>,
}

/// O que o `.docx` deu.
enum Obtido {
    Texto(String),
    /// O arquivo veio, mas o leitor não o reconhece: vai para a lista, sem nova tentativa.
    Fora(String),
}

#[derive(Debug, PartialEq)]
struct Lido {
    ementa: String,
    corpo: String,
}

pub fn run(data_dir: &str, use_cache: bool) -> Result<()> {
    let agente = (!use_cache)
        .then(|| auli_scraper_kit::build_agent(crate::faqs::UA, Some(Duration::from_secs(60))));

    // 1) A árvore inteira, antes de baixar qualquer parecer.
    let lista = listar(&arvore(agente.as_ref(), data_dir)?)?;
    let recorte: Vec<&Parecer> = lista
        .pareceres
        .iter()
        .filter(|p| p.ano >= ANO_MINIMO)
        .collect();
    println!(
        "📇 Árvore: {} links, {} pareceres, {} de {ANO_MINIMO} em diante.",
        lista.links,
        lista.pareceres.len(),
        recorte.len()
    );

    // 2) Os que ainda não têm `.md`.
    let dir = Path::new(DOCS_DIR);
    std::fs::create_dir_all(dir).with_context(|| format!("criar {DOCS_DIR}"))?;
    let pendentes: Vec<&Parecer> = recorte
        .iter()
        .copied()
        .filter(|p| {
            !dir.join(format!("{}.md", mddoc::slug(&p.titulo())))
                .exists()
        })
        .collect();
    let pulados = recorte.len() - pendentes.len();
    let mut fora: Vec<(String, String)> = lista
        .fora_do_padrao
        .iter()
        .map(|nome| {
            (
                nome.clone(),
                "nome fora do padrão P_<n>_<aaaa>_SEI.docx".to_string(),
            )
        })
        .collect();
    let mut falhas: Vec<(String, String)> = Vec::new();
    let mut nao_tentados = 0;
    let mut lidos: Vec<(&Parecer, Lido)> = Vec::new();
    let mut seguidas = 0;
    for (i, p) in pendentes.iter().enumerate() {
        match obter(agente.as_ref(), data_dir, p) {
            Ok(obtido) => {
                seguidas = 0;
                match obtido {
                    Obtido::Texto(t) => match ler(&t, p) {
                        Ok(l) => lidos.push((p, l)),
                        Err(motivo) => fora.push((p.titulo(), motivo)),
                    },
                    Obtido::Fora(motivo) => fora.push((p.titulo(), motivo)),
                }
            }
            Err(erro) => {
                falhas.push((p.titulo(), format!("{erro:#}")));
                seguidas += 1;
                if seguidas == MAX_FALHAS_SEGUIDAS {
                    nao_tentados = pendentes.len() - i - 1;
                    eprintln!(
                        "⚠️  {MAX_FALHAS_SEGUIDAS} pareceres falharam em sequência: a rodada para aqui, e \
                         {nao_tentados} ficam sem tentar."
                    );
                    break;
                }
            }
        }
        if (i + 1) % 100 == 0 {
            println!("  … {}/{}", i + 1, pendentes.len());
        }
    }

    // 3) Os `.md` novos, pendentes de sinopse.
    let sem_ementa: Vec<String> = lidos
        .iter()
        .filter(|(_, l)| l.ementa.is_empty())
        .map(|(p, _)| p.titulo())
        .collect();
    if !sem_ementa.is_empty() {
        println!("  Sem \"Assunto:\" no texto: {}", sem_ementa.join(", "));
    }
    let lote: Vec<(DocHeader, String)> = lidos
        .iter()
        .map(|(p, l)| {
            let mut h = mddoc::cabecalho_jurisprudencia(&p.titulo(), &l.ementa, &p.url);
            h.trilha = p.assuntos.join(SEPARADOR_TRILHA);
            (h, l.corpo.clone())
        })
        .collect();
    let (criados, _) = mddoc::escrever_lote_se_ausente(dir, &lote)?;
    for (rotulo, motivo) in &fora {
        eprintln!("  ⤫ {rotulo}: {motivo}");
    }
    for (rotulo, erro) in &falhas {
        eprintln!("  ❌ {rotulo}: {erro}");
    }
    docs::relatar(dir, criados, pulados);
    if !fora.is_empty() {
        println!(
            "  {} parecer(es) fora (lista acima). A próxima rodada os relê do cache.",
            fora.len()
        );
    }
    if !falhas.is_empty() {
        bail!(
            "{} parecer(es) falharam e {nao_tentados} ficaram sem tentar; a próxima rodada tenta só eles",
            falhas.len()
        );
    }
    Ok(())
}

// ───────────────────────────── rede ─────────────────────────────

/// Os bytes de um GET: 1 s antes de cada pedido, um por vez, 3 tentativas.
fn baixar(agente: &ureq::Agent, url: &str) -> Result<Vec<u8>> {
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
            eprintln!("⚠️  {url}: tentativa {tentativa} falhou ({ultimo}); de novo em {espera:?}");
            sleep(espera);
            espera *= 2;
        }
    }
    Err(anyhow!("{url}: {TENTATIVAS} tentativas falharam: {ultimo}"))
}

fn do_cache(data_dir: &str, url: &str) -> Result<String> {
    cache::read(data_dir, "consultas", url)
        .with_context(|| format!("cache miss para {url} (modo --usecache, sem rede)"))
}

/// A página da árvore. Sempre da rede, fora do `--usecache`.
fn arvore(agente: Option<&ureq::Agent>, data_dir: &str) -> Result<String> {
    let Some(agente) = agente else {
        return do_cache(data_dir, ARVORE);
    };
    let bytes = baixar(agente, ARVORE)?;
    let html = encoding_rs::WINDOWS_1252.decode(&bytes).0.into_owned();
    // Vem com 200 mesmo quando é um desafio ou uma página de erro: sem a árvore, nada vai para o cache.
    if !html.contains("ListaGrupo") || !LINK.is_match(&html) {
        bail!("{ARVORE}: a página não traz a árvore de pareceres");
    }
    cache::write(data_dir, "consultas", ARVORE, &html);
    Ok(html)
}

/// O texto do `.docx` do parecer: do cache ou da rede.
fn obter(agente: Option<&ureq::Agent>, data_dir: &str, p: &Parecer) -> Result<Obtido> {
    let Some(agente) = agente else {
        return Ok(Obtido::Texto(do_cache(data_dir, &p.url)?));
    };
    if let Some(t) = cache::read(data_dir, "consultas", &p.url) {
        return Ok(Obtido::Texto(t));
    }
    let bytes = baixar(agente, &p.url)?;
    // O que não é zip é desafio ou erro com 200: falha, que a próxima rodada tenta de novo.
    if !bytes.starts_with(b"PK") {
        bail!("{}: a resposta não é um .docx", p.url);
    }
    match docx::texto(&bytes) {
        Ok(t) => {
            cache::write(data_dir, "consultas", &p.url, &t);
            Ok(Obtido::Texto(t))
        }
        Err(e) => Ok(Obtido::Fora(format!("o .docx não foi lido: {e:#}"))),
    }
}

// ───────────────────────────── a árvore ─────────────────────────────

/// O link de cada parecer, com as barras invertidas e as aspas simples da página.
static LINK: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"href='(\\pareceres\\arquivos\\[^']+)'").unwrap());
static NOME: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^P_\s*0*(\d{1,4})_(\d{4})_SEI\.docx$").unwrap());
/// O ano de um nome qualquer de parecer, para achar os de 2020 em diante fora do [`NOME`].
static ANO_DO_NOME: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)^P_\s*\d+[_ -](\d{4})").unwrap());

fn listar(html: &str) -> Result<Lista> {
    let mut pareceres: Vec<Parecer> = Vec::new();
    let mut indice: HashMap<(u32, u32), usize> = HashMap::new();
    let mut fora_do_padrao = Vec::new();
    let mut links = 0;
    for c in LINK.captures_iter(html) {
        links += 1;
        let partes: Vec<&str> = c[1].split('\\').filter(|s| !s.is_empty()).collect();
        let (arquivo, pastas) = partes.split_last().context("link vazio")?;
        // `pareceres\arquivos\` e o arquivo; o que fica no meio é o assunto, nível por nível. A pasta tem o nome do
        // assunto na árvore, salvo por espaços em dobro (6 dos 1.206 links em 23/12/2026).
        let assunto = pastas[2..]
            .iter()
            .map(|s| clean(s))
            .collect::<Vec<_>>()
            .join(SEPARADOR_NIVEL);
        let Some(n) = NOME.captures(arquivo) else {
            let ano = ANO_DO_NOME
                .captures(arquivo)
                .and_then(|a| a[1].parse::<u32>().ok());
            if ano.is_some_and(|a| a >= ANO_MINIMO) && !fora_do_padrao.iter().any(|f| f == arquivo)
            {
                fora_do_padrao.push(arquivo.to_string());
            }
            continue;
        };
        let chave = (n[1].parse()?, n[2].parse()?);
        match indice.get(&chave) {
            Some(&i) => {
                if !pareceres[i].assuntos.contains(&assunto) {
                    pareceres[i].assuntos.push(assunto);
                }
            }
            None => {
                indice.insert(chave, pareceres.len());
                pareceres.push(Parecer {
                    numero: chave.0,
                    ano: chave.1,
                    url: url(&partes),
                    assuntos: vec![assunto],
                });
            }
        }
    }
    if pareceres.is_empty() {
        bail!("a árvore não tem nenhum parecer P_<n>_<aaaa>_SEI.docx");
    }
    Ok(Lista {
        pareceres,
        links,
        fora_do_padrao,
    })
}

/// O endereço do arquivo, com cada parte codificada em UTF-8 (`Armazém Geral` → `Armaz%C3%A9m%20Geral`).
fn url(partes: &[&str]) -> String {
    let mut s = HOST.to_string();
    for parte in partes {
        s.push('/');
        for b in parte.bytes() {
            if b.is_ascii_alphanumeric() || b"-._~".contains(&b) {
                s.push(b as char);
            } else {
                s.push_str(&format!("%{b:02X}"));
            }
        }
    }
    s
}

// ───────────────────────────── o texto ─────────────────────────────

/// "PARECER ECONOMIA/GEOT-15962 Nº 124/2023" (2022 em diante) e "PARECER GEOT- 15962 Nº 146/2020".
static NUMERO: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)^PARECER\b.*?\bN\s*[º°o]\.?\s*0*(\d{1,4})\s*/\s*(\d{4})\b").unwrap()
});
static ASSUNTO: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)^Assunto\s*:\s*(.*)$").unwrap());
/// "… ao(s) 19 dia(s) do mês de maio de 2023.", "… aos 31 dias do mês de janeiro de 2020." e "GOIANIA, 16 de janeiro
/// de 2025.".
static DATA: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"(?i)(\baos?\s*(\(s\))?\s+\d{1,2}\s+dias?\s*(\(s\))?\s+do\s+m[êe]s\s+de\s+\w+\s+de\s+\d{4}|^GOI[ÂA]NIA\s*,\s*\d{1,2}\s+de\s+\w+\s+de\s+\d{4})",
    )
    .unwrap()
});
static ASSINATURA: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)Documento assinado eletronicamente por").unwrap());
/// O trecho do modelo do SEI que ficou sem preencher na data (6 de 36 na amostra).
static MODELO: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"<<\s*Cargo do Titular\s*>>\s*do\s*\(a\)\s*").unwrap());
static CNPJ: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\b\d{2}\.\d{3}\.\d{3}/\d{4}-\d{2}\b").unwrap());

fn ler(texto: &str, p: &Parecer) -> Result<Lido, String> {
    let linhas: Vec<String> = texto
        .lines()
        .map(clean)
        .filter(|l| !l.chars().all(|c| c == '|' || c.is_whitespace()))
        .collect();
    let inicio = linhas
        .iter()
        .position(|l| NUMERO.is_match(l))
        .ok_or("sem a linha \"PARECER … Nº n/aaaa\"")?;
    let n = NUMERO.captures(&linhas[inicio]).expect("casou acima");
    let (numero, ano): (u32, u32) = (n[1].parse().unwrap_or(0), n[2].parse().unwrap_or(0));
    if (numero, ano) != (p.numero, p.ano) {
        return Err(format!("o texto diz nº {numero}/{ano}: {}", linhas[inicio]));
    }
    let ementa = linhas[..inicio]
        .iter()
        .find_map(|l| ASSUNTO.captures(l).map(|c| c[1].trim().to_string()))
        .unwrap_or_default();
    // A data é a última antes da primeira assinatura eletrônica (o único de 2026 da amostra não tem nenhuma).
    let assinaturas = linhas
        .iter()
        .position(|l| ASSINATURA.is_match(l))
        .unwrap_or(linhas.len());
    let fim = (inicio + 1..assinaturas)
        .rev()
        .find(|&i| DATA.is_match(&linhas[i]))
        .ok_or("sem a linha do local e da data")?;
    let corpo = linhas[inicio..=fim]
        .iter()
        .map(|l| sem_cnpj(&MODELO.replace_all(l, "")))
        .collect::<Vec<_>>()
        .join("\n");
    Ok(Lido {
        ementa: sem_cnpj(&ementa),
        corpo,
    })
}

/// O CNPJ que escapou do anonimato vira a marca que o próprio texto usa (D-GOCON-7).
fn sem_cnpj(s: &str) -> String {
    CNPJ.replace_all(s, "(...)").into_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A árvore, encurtada: dois assuntos de 1º nível, um com subníveis, o mesmo parecer em dois lugares, os nomes
    /// fora do padrão e a pasta com espaço em dobro.
    const ARVORE_HTML: &str = "<h1 class=\"pageTitle\">Pareceres</h1>\
<ul class='ListaGrupo'><li id='Li1'><div class='group-item'><div class='grupoTitle' id='Div1' onclick='OpenItem(1)'>\
<i id='I1' class='fa fa-plus'></i><span>Armazém Geral</span></div><ul id='Ul1' style='display: none;'>\
<li id='Li2'><div class='group-item'><div class='grupoTitle'><span>Operações Interestaduais</span></div><ul id='Ul2'>\
<li class='Pergunta' id='li-pergunta-21055'><a class='perguntaItem' href='\\pareceres\\arquivos\\Armazém Geral\\Operações Interestaduais\\P_100_2025_SEI.docx'><i class='fa fa-check-circle'></i> P_100_2025_SEI</a></li>\
<li class='Pergunta'><a class='perguntaItem' href='\\pareceres\\arquivos\\Armazém Geral\\Operações Interestaduais\\P_181_2018 SEI.doc'>P_181_2018 SEI</a></li>\
</ul></li></ul></li>\
<li id='Li3'><div class='group-item'><div class='grupoTitle'><span>Benefício Fiscal</span></div><ul id='Ul3'>\
<li class='Pergunta'><a class='perguntaItem' href='\\pareceres\\arquivos\\Benefício Fiscal\\Isenção concedida por Prazo Indeterminado - Art. 6º\\CXXXII\\P_051_2023_SEI.docx'>P_051_2023_SEI</a></li>\
<li class='Pergunta'><a class='perguntaItem' href='\\pareceres\\arquivos\\Benefício Fiscal\\Crédito Outorgado - Art. 12\\XII\\P_51_2023_SEI.docx'>P_51_2023_SEI</a></li>\
<li class='Pergunta'><a class='perguntaItem' href='\\pareceres\\arquivos\\Benefício Fiscal\\Isenção concedida por Prazo Indeterminado - Art. 6º\\CXXXII\\P_051_2023_SEI.docx'>P_051_2023_SEI</a></li>\
<li class='Pergunta'><a class='perguntaItem' href='\\pareceres\\arquivos\\Recuperação de Crédito\\Lei n 22.935_24  Convalidação\\P_ 015_2020_SEI.docx'>P_ 015_2020_SEI</a></li>\
<li class='Pergunta'><a class='perguntaItem' href='\\pareceres\\arquivos\\Benefício Fiscal\\P_12_2021_SEI.pdf'>P_12_2021_SEI</a></li>\
</ul></li></ul>";

    fn parecer(numero: u32, ano: u32) -> Parecer {
        Parecer {
            numero,
            ano,
            url: String::new(),
            assuntos: Vec::new(),
        }
    }

    #[test]
    fn a_arvore_junta_os_assuntos_de_cada_parecer() {
        let l = listar(ARVORE_HTML).unwrap();
        assert_eq!(l.links, 7);
        assert_eq!(l.fora_do_padrao, vec!["P_12_2021_SEI.pdf"]);
        let titulos: Vec<String> = l.pareceres.iter().map(Parecer::titulo).collect();
        assert_eq!(
            titulos,
            vec![
                "Parecer GEOT nº 100/2025",
                "Parecer GEOT nº 51/2023",
                "Parecer GEOT nº 15/2020"
            ]
        );
        assert_eq!(
            l.pareceres[0].url,
            "https://appasp.economia.go.gov.br/pareceres/arquivos/Armaz%C3%A9m%20Geral/\
             Opera%C3%A7%C3%B5es%20Interestaduais/P_100_2025_SEI.docx"
        );
        assert_eq!(
            l.pareceres[0].assuntos,
            vec!["Armazém Geral | Operações Interestaduais"]
        );
        assert_eq!(
            l.pareceres[1].assuntos,
            vec![
                "Benefício Fiscal | Isenção concedida por Prazo Indeterminado - Art. 6º | CXXXII",
                "Benefício Fiscal | Crédito Outorgado - Art. 12 | XII"
            ]
        );
        assert!(l.pareceres[1].url.ends_with("/CXXXII/P_051_2023_SEI.docx"));
        assert_eq!(
            l.pareceres[2].assuntos,
            vec!["Recuperação de Crédito | Lei n 22.935_24 Convalidação"]
        );
        assert!(l.pareceres[2].url.ends_with("/P_%20015_2020_SEI.docx"));
    }

    #[test]
    fn arvore_sem_parecer_e_erro() {
        assert!(listar("<ul class='ListaGrupo'></ul>").is_err());
    }

    /// O formato de 2022 em diante, encurtado, com o cabeçalho, as assinaturas, a autenticidade e o rodapé.
    const P_2023: &str = "ESTADO DE GOIÁS
SECRETARIA DE ESTADO DA ECONOMIA
GERÊNCIA DE ORIENTAÇÃO TRIBUTÁRIA
Processo: 202300004000001
Assunto: Contribuição ao FUNDEINFRA. Decreto nº 10.187/2022; Art. 79-A do RCTE
PARECER ECONOMIA/GEOT-15962 Nº 124/2023
I - RELATÓRIO
\u{a0}
(...), solicita esclarecimentos acerca do recolhimento da contribuição devida ao FUNDEINFRA.
1- Nos casos de remessas para exportação, o recolhimento cabe a quem?
II – FUNDAMENTAÇÃO
A IN foi aprovada na sessão realizada aos 10 dias do mês de março de 2023 e vale desde então.
Base de cálculo | Percentual
 |
Valor da operação | 1,65%
III - CONCLUSÃO
1- A contribuição é devida pelo estabelecimento remetente.
É o parecer.
GERÊNCIA DE ORIENTAÇÃO TRIBUTÁRIA DO (A) SECRETARIA DE ESTADO DA ECONOMIA, ao(s) 19 dia(s) do mês de maio de 2023.
 | Documento assinado eletronicamente por FULANA DE TAL, Auditor (a) Fiscal da Receita Estadual, em 19/05/2023, às 22:25.
 | Documento assinado eletronicamente por BELTRANO DA SILVA, Gerente, em 22/05/2023, às 20:00.
 | A autenticidade do documento pode ser conferida no site http://sei.go.gov.br/sei/controlador_externo.php informando o código verificador 10000001.
Referência: Processo nº 202300004000001 | ";

    #[test]
    fn le_o_parecer_do_numero_ate_a_data() {
        let l = ler(P_2023, &parecer(124, 2023)).unwrap();
        assert_eq!(
            l.ementa,
            "Contribuição ao FUNDEINFRA. Decreto nº 10.187/2022; Art. 79-A do RCTE"
        );
        assert_eq!(
            l.corpo,
            "PARECER ECONOMIA/GEOT-15962 Nº 124/2023
I - RELATÓRIO
(...), solicita esclarecimentos acerca do recolhimento da contribuição devida ao FUNDEINFRA.
1- Nos casos de remessas para exportação, o recolhimento cabe a quem?
II – FUNDAMENTAÇÃO
A IN foi aprovada na sessão realizada aos 10 dias do mês de março de 2023 e vale desde então.
Base de cálculo | Percentual
Valor da operação | 1,65%
III - CONCLUSÃO
1- A contribuição é devida pelo estabelecimento remetente.
É o parecer.
GERÊNCIA DE ORIENTAÇÃO TRIBUTÁRIA DO (A) SECRETARIA DE ESTADO DA ECONOMIA, ao(s) 19 dia(s) do mês de maio de 2023."
        );
    }

    #[test]
    fn formas_de_2020_a_2026() {
        // 2020: sem "Assunto:", "PARECER GEOT- 15962" e "aos 31 dias".
        let t = "Processo: 202000004000002
PARECER GEOT- 15962 Nº 146/2020
I – RELATÓRIO:
(...) formula consulta.
Gerência de Orientação Tributária da SECRETARIA DE ESTADO DA ECONOMIA, aos 31 dias do mês de janeiro de 2020.
 | Documento assinado eletronicamente por FULANA DE TAL, em 29/03/2020.";
        let l = ler(t, &parecer(146, 2020)).unwrap();
        assert_eq!(l.ementa, "");
        assert!(
            l.corpo.ends_with("aos 31 dias do mês de janeiro de 2020."),
            "{}",
            l.corpo
        );

        // 2022: o modelo do SEI sem preencher sai da data.
        let t = "Assunto: ICMS. Aplicação analógica.
PARECER ECONOMIA/GEOT-15962 Nº 3/2022
Posto isso, está correto o procedimento.
Gabinete do << Cargo do Titular >> do (a) SECRETARIA DE ESTADO DA ECONOMIA, aos 03 dias do mês de janeiro de 2022.
 | Documento assinado eletronicamente por BELTRANO DA SILVA, Gerente, em 07/01/2022.";
        let l = ler(t, &parecer(3, 2022)).unwrap();
        assert!(
            l.corpo
                .ends_with("\nGabinete do SECRETARIA DE ESTADO DA ECONOMIA, aos 03 dias do mês de janeiro de 2022."),
            "{}",
            l.corpo
        );

        // 2025: "GOIANIA, …", o nome digitado e o marcador do cargo depois da data; o CNPJ vira "(...)".
        let t = "Assunto: ICMS. Substituição Tributária. Pneus. Contribuinte 12.345.678/0001-90.
PARECER ECONOMIA/GEOT-15962 Nº 9/2025
A Consulente recolheu o ICMS-ST sob o CNPJ nº 12.345.678/0001-90, e o processo 202500004012345 segue.
É o parecer.
 GOIANIA, 16 de janeiro de 2025.
FULANA DE TAL
[Cargo/função do usuário]
 | Documento assinado eletronicamente por FULANA DE TAL, em 20/01/2025.";
        let l = ler(t, &parecer(9, 2025)).unwrap();
        assert_eq!(
            l.ementa,
            "ICMS. Substituição Tributária. Pneus. Contribuinte (...)."
        );
        assert_eq!(
            l.corpo,
            "PARECER ECONOMIA/GEOT-15962 Nº 9/2025
A Consulente recolheu o ICMS-ST sob o CNPJ nº (...), e o processo 202500004012345 segue.
É o parecer.
GOIANIA, 16 de janeiro de 2025."
        );

        // 2026: sem assinatura eletrônica, só o nome e o cargo depois da data.
        let t = "PARECER ECONOMIA/GEOT-15962 Nº 62/2026
A (...), solicita reanálise do PARECER ECONOMIA/GEOT-15962 Nº 201/2022, exarado neste processo.
É o parecer.
 GOIANIA, 11 de março de 2026.
FULANO DE TAL
Auditor Fiscal da Receita Estadual";
        let l = ler(t, &parecer(62, 2026)).unwrap();
        assert!(
            l.corpo
                .ends_with("É o parecer.\nGOIANIA, 11 de março de 2026."),
            "{}",
            l.corpo
        );
    }

    #[test]
    fn o_que_nao_se_reconhece_fica_fora() {
        let outro_numero = ler(P_2023, &parecer(125, 2023)).unwrap_err();
        assert!(outro_numero.contains("124/2023"), "{outro_numero}");
        assert!(ler(P_2023, &parecer(124, 2022)).is_err());
        let sem_data = "PARECER ECONOMIA/GEOT-15962 Nº 1/2024\nÉ o parecer.\n | Documento assinado eletronicamente por X";
        assert!(
            ler(sem_data, &parecer(1, 2024))
                .unwrap_err()
                .contains("data")
        );
        // A data tem de vir antes da assinatura, e depois da linha do número.
        let data_depois = "PARECER ECONOMIA/GEOT-15962 Nº 1/2024\n | Documento assinado eletronicamente por X\n GOIANIA, 05 de janeiro de 2024.";
        assert!(ler(data_depois, &parecer(1, 2024)).is_err());
        assert!(
            ler(
                "Assunto: x\nsem número\n GOIANIA, 05 de janeiro de 2024.",
                &parecer(1, 2024)
            )
            .is_err()
        );
    }
}
