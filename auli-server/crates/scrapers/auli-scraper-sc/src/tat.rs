//! tat — Acórdãos do **TAT** (Tribunal Administrativo Tributário) de SC, a segunda instância
//! administrativa catarinense (irmão do TARF do RS). Estudo: `docs/ESTUDO-SC-TAT.md`.
//!
//! FONTE — as **Publicações Eletrônicas do TAT** (D-TAT-1), não a busca de julgados: o
//! `POST /Julgado/Lista` exige reCAPTCHA v3 e o `robots.txt` pede para não usá-lo.
//! - Listagem `www.tat.sc.gov.br/documento/lista/1`: UMA página com todas as edições, cada uma um
//!   link `sat.sef.sc.gov.br/…/ViewCompleto.aspx?x=<dígitos>` com o texto "Edição Nº N de dd/mm/aaaa".
//!   O `x` é estável entre listagens (medido nas 2.561), então serve de link e de chave de cache.
//! - Cada edição é um **PDF em duas colunas**. A seção "(Trânsito em julgado:) Decisões / Acórdãos"
//!   traz os documentos inteiros, cada um aberto pelo mesmo cabeçalho (estudo §5):
//!   `TRIBUNAL ADMINISTRATIVO TRIBUTÁRIO` / `<unidade>` / `Código Pe/SEF: …` / … /
//!   `Acórdão <nº>` ou `Decisão <nº>` / … / `Ementa` / … / `Relatório` / ….
//!
//! RECORTE — edições de **2020 em diante** (D-TAT-2) e **só acórdãos** (D-TAT-3): `Decisão` é sempre
//! da Unidade de Julgamento Singular e fica fora; as pautas (o mesmo cabeçalho, sem rótulo) também.
//!
//! ACESSO — o host `www.tat` tem `Crawl-delay: 10`, e a coleta o toca uma vez (a listagem). Os PDFs
//! ficam em `sat.sef.sc.gov.br` (`robots.txt` = `Disallow: /`, que pela regra da frota não barra):
//! UA AuliBot, cortesia de 1 s **só depois de ir à rede** e cache do PDF, que é imutável.
//!
//! SAÍDA — `data/sc/docs/acordaos/<slug>.md`, a coleção `acordaos` com o tribunal da entidade (D-TAT-4). O
//! `## resumo` nasce na coleta e é a ementa (D-TAT-6): não há passo de LLM. "Existe ⇒ pula", como no
//! resto da jurisprudência.

use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::sync::LazyLock;
use std::thread::sleep;
use std::time::Duration;

use anyhow::{Context, Result, anyhow, bail};
use regex::Regex;

use auli_contract::mddoc::{self, DocHeader};
use auli_scraper_kit::{
    build_agent,
    http::{GetOpts, get_string},
    pdf,
    pessoais::Marcas,
};

use crate::consultas::{COURTESY, UA};

const LISTA_URL: &str = "https://www.tat.sc.gov.br/documento/lista/1";
const DOCS_DIR: &str = "../data/sc/docs/acordaos";
const CACHE_DIR: &str = "../data/sc/raw/cache/tat";
/// D-TAT-2: o mesmo corte do TARF do RS (D-TARF-9), pela data da edição.
const ANO_MINIMO: u32 = 2020;
/// Guarda contra listagem truncada: eram 1.358 edições de 2020 a 05/12/2026.
const MIN_EDICOES: usize = 1300;
/// A maior edição da amostra tem 530 KB; o teto do `ureq` (10 MB) é folgado, mas um PDF não é
/// lugar para descobrir isso no meio da coleta.
const LIMITE_PDF: u64 = 64 * 1024 * 1024;
const TENTATIVAS: u32 = 3;
const LOTE: usize = 200;

static RE_EDICAO: LazyLock<Regex> = LazyLock::new(|| {
    // O texto vem com entidades ("Edi&#xE7;&#xE3;o N&#xBA; 2561 de 04/12/2026"); número e data não.
    Regex::new(
        r#"href="(https://sat\.sef\.sc\.gov\.br/[^"]*ViewCompleto\.aspx\?x=\d+)"[^>]*>[^<]*?(\d+) de \d{2}/\d{2}/(\d{4})\s*</a>"#,
    )
    .expect("regex da edição")
});
static RE_ROTULO: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)^(ac[óo]rd[ãa]o|decis[ãa]o)\s+(\d{10,})$").expect("regex do rótulo")
});
/// Título de seção no sumário: o texto antes da linha de pontos.
static RE_SUMARIO: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^(.*?\S)\s*\.{5,}").expect("regex do sumário"));
/// Cabeçalho e rodapé de página, intercalados no corpo pelo fluxo das duas colunas.
static RE_RUIDO: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"^(EDITAIS DO TAT [nN]\S* ?\d+|SEÇÃO [IVX]+( - .*| \(continuação\))?|CONTENCIOSO ADMINISTRATIVO TRIBUTÁRIO|pg\.\s*\d+|FLORIANÓPOLIS, .+ DE \d{4}\.?)$",
    )
    .expect("regex do ruído")
});
/// A 1ª tese numerada da ementa ("1. ", "1) ", "1.a) "): o que vem antes é o cabeçalho em caixa
/// alta, o assunto. "1.784" e "1º" não casam.
static RE_TESE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\s1(?:\.|\))(?:[a-z]\))?\s").expect("regex da tese"));

/// Uma edição da listagem.
#[derive(Debug, PartialEq)]
struct Edicao {
    numero: u32,
    ano: u32,
    url: String,
}

/// Um acórdão recortado de uma edição.
#[derive(Debug)]
struct Acordao {
    /// Os dígitos do rótulo (`ACÓRDÃO 2670000035874`).
    numero: String,
    unidade: String,
    ementa: String,
    corpo: String,
    /// Página do PDF (1-based) em que o rótulo está — vira `#page=N` no link.
    pagina: usize,
}

pub fn run(use_cache: bool) -> Result<()> {
    let agent = build_agent(UA, Some(Duration::from_secs(90)));
    std::fs::create_dir_all(CACHE_DIR).with_context(|| format!("criar {CACHE_DIR}"))?;

    // 1) Listagem: ao vivo (é ela que traz as edições novas); só o `--usecache` a lê do cache.
    let cache_lista = Path::new(CACHE_DIR).join("lista-1.html");
    let html = if use_cache {
        std::fs::read_to_string(&cache_lista)
            .with_context(|| format!("listagem ausente do cache (--usecache): {cache_lista:?}"))?
    } else {
        let opts = GetOpts {
            log_prefix: "SC-tat",
            ..GetOpts::default()
        };
        let html = get_string(&agent, LISTA_URL, &opts)?;
        let _ = std::fs::write(&cache_lista, &html);
        html
    };
    let todas = listar(&html);
    let edicoes: Vec<Edicao> = todas.into_iter().filter(|e| e.ano >= ANO_MINIMO).collect();
    println!(
        "📇 {} edições de {ANO_MINIMO} em diante (D-TAT-2).",
        edicoes.len()
    );
    if edicoes.len() < MIN_EDICOES {
        bail!(
            "listagem com {} edições de {ANO_MINIMO}+ (< {MIN_EDICOES}); abortando para não truncar.",
            edicoes.len()
        );
    }

    // 2) Edição a edição: PDF (cache-first) → texto → acórdãos. A listagem vem da mais nova para a
    //    mais antiga; um acórdão republicado fica com a 1ª vez vista, a mais nova.
    let dir = Path::new(DOCS_DIR);
    std::fs::create_dir_all(dir).with_context(|| format!("criar {DOCS_DIR}"))?;
    let mut vistos: HashSet<String> = HashSet::new();
    let mut lote: Vec<(DocHeader, Option<String>, String)> = Vec::new();
    let (mut criados, mut pulados) = (0usize, 0usize);
    let (mut repetidos, mut sem_ementa, mut fora_de_camara, mut falhas) = (0, 0, 0, 0);
    let total = edicoes.len();
    for (i, ed) in edicoes.iter().enumerate() {
        let (bytes, da_rede) = match pdf_da_edicao(&agent, ed, use_cache) {
            Ok(r) => r,
            Err(e) => {
                eprintln!("⚠️  edição {}: PDF indisponível — {e}", ed.numero);
                falhas += 1;
                continue;
            }
        };
        if da_rede {
            sleep(COURTESY);
        }
        let texto = match pdf::texto_em_duas_colunas(&bytes) {
            Ok(t) => t,
            Err(e) => {
                eprintln!("⚠️  edição {}: PDF ilegível — {e}", ed.numero);
                falhas += 1;
                continue;
            }
        };
        for a in acordaos(&texto) {
            if !vistos.insert(a.numero.clone()) {
                repetidos += 1;
                continue;
            }
            if a.ementa.is_empty() {
                eprintln!(
                    "⚠️  sem ementa: ACÓRDÃO {} (edição {})",
                    a.numero, ed.numero
                );
                sem_ementa += 1;
                continue;
            }
            if !a.unidade.to_lowercase().contains("câmara") {
                // Fora do padrão do estudo (§5): entra, mas fica no log para a medição.
                eprintln!(
                    "⚠️  acórdão fora de câmara: ACÓRDÃO {} ({}) (edição {})",
                    a.numero, a.unidade, ed.numero
                );
                fora_de_camara += 1;
            }
            lote.push(documento(a, &ed.url));
        }
        if lote.len() >= LOTE {
            gravar(dir, &mut lote, &mut criados, &mut pulados)?;
        }
        if (i + 1) % 50 == 0 || i + 1 == total {
            println!("  … {}/{total} edições — {} acórdãos.", i + 1, vistos.len());
        }
    }
    gravar(dir, &mut lote, &mut criados, &mut pulados)?;

    println!(
        "✅ árvore {}: {criados} novo(s), {pulados} já existente(s) (pulados). {repetidos} \
         republicado(s) em outra edição, {sem_ementa} sem ementa, {fora_de_camara} fora de câmara, \
         {falhas} edição(ões) com PDF indisponível ou ilegível.",
        dir.display()
    );
    Ok(())
}

/// O `.md` de um acórdão. O CPF e o CNPJ saem antes de o assunto ser cortado da ementa.
fn documento(a: Acordao, edicao: &str) -> (DocHeader, Option<String>, String) {
    let mut marcas = Marcas::default();
    let mut ementa = marcas.tirar(&a.ementa);
    let mut corpo = a.corpo;
    let mut h = DocHeader {
        titulo: format!("ACÓRDÃO {}", a.numero),
        // Jurisprudência não tem classificação: a trilha fica vazia (D-FMT-2).
        trilha: String::new(),
        ementa: assunto(&ementa).to_string(),
        link: format!("{edicao}#page={}", a.pagina),
        orgao: None,
        // O resumo é a ementa do próprio acórdão, não proveniência de LLM (D-TAT-6).
        resumo_info: None,
    };
    marcas.fechar(&mut [&mut h.ementa, &mut ementa, &mut corpo]);
    (h, Some(ementa), corpo)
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

/// O PDF da edição: do cache, ou da rede (e grava). Devolve também se foi à rede — é só aí que cabe
/// a cortesia.
fn pdf_da_edicao(agent: &ureq::Agent, ed: &Edicao, use_cache: bool) -> Result<(Vec<u8>, bool)> {
    let caminho: PathBuf = Path::new(CACHE_DIR).join(format!("edicao-{}.pdf", ed.numero));
    if let Ok(b) = std::fs::read(&caminho)
        && b.starts_with(b"%PDF")
    {
        return Ok((b, false));
    }
    if use_cache {
        bail!("cache miss (modo --usecache, sem rede)");
    }
    println!("Fetching: {}", ed.url);
    let mut ultimo = anyhow!("sem tentativa");
    for tentativa in 1..=TENTATIVAS {
        match agent
            .get(&ed.url)
            .call()
            .map_err(|e| anyhow!(e.to_string()))
            .and_then(|mut r| {
                r.body_mut()
                    .with_config()
                    .limit(LIMITE_PDF)
                    .read_to_vec()
                    .map_err(|e| anyhow!(e.to_string()))
            }) {
            Ok(b) if b.starts_with(b"%PDF") => {
                let _ = std::fs::write(&caminho, &b);
                return Ok((b, true));
            }
            Ok(_) => ultimo = anyhow!("a resposta não é um PDF"),
            Err(e) => ultimo = e,
        }
        if tentativa < TENTATIVAS {
            sleep(Duration::from_secs(tentativa as u64 * 2));
        }
    }
    Err(ultimo)
}

/// As edições da listagem, na ordem da página (da mais nova para a mais antiga).
fn listar(html: &str) -> Vec<Edicao> {
    RE_EDICAO
        .captures_iter(html)
        .filter_map(|c| {
            Some(Edicao {
                numero: c[2].parse().ok()?,
                ano: c[3].parse().ok()?,
                url: c[1].to_string(),
            })
        })
        .collect()
}

/// O assunto da ementa: o cabeçalho em caixa alta, antes da 1ª tese numerada. Sem tese numerada, a
/// ementa inteira.
fn assunto(ementa: &str) -> &str {
    match RE_TESE.find(ementa) {
        Some(m) if m.start() > 0 => ementa[..m.start()].trim(),
        _ => ementa,
    }
}

/// Os acórdãos de uma edição, a partir do texto em ordem de leitura (`kit::pdf::texto_em_duas_colunas`:
/// um bloco por parágrafo, separados por linha em branco).
fn acordaos(texto: &str) -> Vec<Acordao> {
    // Linhas com a página de origem, sem o ruído de cabeçalho/rodapé.
    let mut linhas: Vec<(usize, &str)> = Vec::new();
    for (p, pagina) in texto.split('\u{c}').enumerate() {
        for l in pagina.lines() {
            linhas.push((p + 1, l.trim()));
        }
    }
    // Os títulos de seção do sumário. O da seção de acórdãos é ruído (repete em toda página dela);
    // os outros marcam onde ela acabou. SÓ do sumário — antes do 1º documento — e com letra: o corpo
    // tem formulários-modelo ("NF nº ......, de ......./.....", edição 2224) que a regra dos pontos
    // também casa, e um "título" "." encerrava o acórdão na 1ª linha "." do texto.
    let fim_sumario = linhas
        .iter()
        .position(|(_, l)| l.starts_with("Código Pe/SEF:"))
        .unwrap_or(linhas.len());
    let titulos: Vec<&str> = linhas[..fim_sumario]
        .iter()
        .filter_map(|(_, l)| RE_SUMARIO.captures(l).map(|c| c.get(1).unwrap().as_str()))
        .filter(|t| t.chars().any(char::is_alphabetic))
        .collect();
    let (da_secao, outras): (Vec<&str>, Vec<&str>) = titulos
        .into_iter()
        .partition(|t| t.to_uppercase().contains("ACÓRDÃOS"));
    let ruido = |l: &str| RE_RUIDO.is_match(l) || da_secao.contains(&l);
    let linhas: Vec<(usize, &str)> = linhas.into_iter().filter(|(_, l)| !ruido(l)).collect();

    // Inícios de documento: "TRIBUNAL ADMINISTRATIVO TRIBUTÁRIO" / <unidade> / "Código Pe/SEF:",
    // pulando as linhas em branco entre blocos.
    let nao_vazias = |de: usize| {
        linhas[de..]
            .iter()
            .map(|(_, l)| *l)
            .filter(|l| !l.is_empty())
    };
    let inicios: Vec<usize> = (0..linhas.len())
        .filter(|&i| {
            linhas[i].1 == "TRIBUNAL ADMINISTRATIVO TRIBUTÁRIO"
                && nao_vazias(i + 1)
                    .nth(1)
                    .is_some_and(|l| l.starts_with("Código Pe/SEF:"))
        })
        .collect();

    let mut out = Vec::new();
    for (k, &ini) in inicios.iter().enumerate() {
        let mut fim = inicios.get(k + 1).copied().unwrap_or(linhas.len());
        // Todo documento da edição, de qualquer seção, tem UM "Código Pe/SEF:" — o 2º depois do
        // início já é de outro. Pega o que vem sem o cabeçalho do TAT: nos Documentos Diversos o
        // título da seção fica na coluna da direita, DEPOIS do código na ordem de leitura.
        if let Some(j) = (ini + 1..fim)
            .filter(|&j| linhas[j].1.starts_with("Código Pe/SEF:"))
            .nth(1)
        {
            fim = j;
        }
        // A seção seguinte (Termos de Ciência, Editais…) encerra o último documento.
        if let Some(j) = (ini + 1..fim).find(|&j| outras.contains(&linhas[j].1)) {
            fim = j;
        }
        // O "ESTADO DE SANTA CATARINA / SECRETARIA… / TRIBUNAL…" que abre o PRÓXIMO documento não é
        // deste — inteiro quando o corte veio pelo código de um documento que não é acórdão.
        while fim > ini
            && matches!(
                linhas[fim - 1].1,
                "" | "ESTADO DE SANTA CATARINA"
                    | "SECRETARIA DE ESTADO DA FAZENDA"
                    | "TRIBUNAL ADMINISTRATIVO TRIBUTÁRIO"
            )
        {
            fim -= 1;
        }
        let bloco = &linhas[ini + 1..fim];
        let Some((r, num, pagina)) = bloco.iter().take(12).enumerate().find_map(|(r, (p, l))| {
            RE_ROTULO
                .captures(l)
                .map(|c| (r, (c[1].to_string(), c[2].to_string()), *p))
        }) else {
            continue; // pauta: o mesmo cabeçalho, sem rótulo
        };
        let (rotulo, numero) = num;
        if !rotulo.to_lowercase().starts_with("ac") {
            continue; // `Decisão`: Unidade de Julgamento Singular (D-TAT-3)
        }
        out.push(Acordao {
            numero,
            unidade: bloco
                .iter()
                .map(|(_, l)| *l)
                .find(|l| !l.is_empty())
                .unwrap_or_default()
                .to_string(),
            ementa: ementa(&bloco[r + 1..]),
            corpo: juntar(bloco),
            pagina,
        });
    }
    out
}

/// A ementa: entre a linha "Ementa" e a linha "Relatório", numa linha só.
fn ementa(apos_rotulo: &[(usize, &str)]) -> String {
    let e = |l: &str| l.trim_end_matches(':').eq_ignore_ascii_case("ementa");
    let Some(i) = apos_rotulo.iter().position(|(_, l)| e(l)) else {
        return String::new();
    };
    let resto = &apos_rotulo[i + 1..];
    let Some(f) = resto
        .iter()
        .position(|(_, l)| l.to_lowercase().trim_end_matches(':') == "relatório")
    else {
        return String::new();
    };
    resto[..f]
        .iter()
        .map(|(_, l)| *l)
        .filter(|l| !l.is_empty())
        .collect::<Vec<_>>()
        .join(" ")
}

/// O corpo: as linhas do documento, sem ruído, com no máximo uma linha em branco seguida.
fn juntar(bloco: &[(usize, &str)]) -> String {
    let mut out = String::new();
    let mut brancas = 0;
    for (_, l) in bloco {
        if l.is_empty() {
            brancas += 1;
            continue;
        }
        if !out.is_empty() {
            out.push_str(if brancas > 0 { "\n\n" } else { "\n" });
        }
        out.push_str(l);
        brancas = 0;
    }
    out
}

#[cfg(test)]
mod testes {
    use super::*;

    /// Uma edição sintética com a forma real (estudo §5), já em ordem de leitura e com os blocos
    /// separados por linha em branco, como sai do `texto_em_duas_colunas`: sumário com três seções,
    /// uma pauta, uma
    /// decisão singular, um acórdão cuja ementa atravessa a quebra de página (rodapé, `pg.N`, `\f`
    /// e cabeçalho no meio) e um acórdão em caixa alta como último documento, seguido de um
    /// documento dos Documentos Diversos cujo código vem ANTES do título da seção (o caso da edição
    /// 2480). Sintética porque os acórdãos reais citam pessoas físicas.
    const EDICAO: &str = "ESTADO DE SANTA CATARINA
TRIBUNAL ADMINISTRATIVO TRIBUTÁRIO
PUBLICAÇÃO ELETRÔNICA DE EDITAIS DO TAT
nº 9999
SUMÁRIO
SEÇÃO I   CONTENCIOSO ADMINISTRATIVO TRIBUTÁRIO
PAUTAS DE JULGAMENTO..........................................
TRÂNSITO EM JULGADO: DECISÕES / ACÓRDÃOS......................
DOCUMENTOS DIVERSOS...........................................
\u{c}EDITAIS DO TAT nº 9999

SEÇÃO I - CONTENCIOSO ADMINISTRATIVO TRIBUTÁRIO

PAUTAS DE JULGAMENTO
ESTADO DE SANTA CATARINA
SECRETARIA DE ESTADO DA FAZENDA
TRIBUNAL ADMINISTRATIVO TRIBUTÁRIO
PRIMEIRA CÂMARA DE JULGAMENTO
Código Pe/SEF: 260250000001.
Disponibilização: 01/12/2026.
PAUTA DE JULGAMENTO N° 2670000000001
serão julgados os recursos referentes aos seguintes processos:
TRÂNSITO EM JULGADO: DECISÕES / ACÓRDÃOS
SEÇÃO I
CONTENCIOSO ADMINISTRATIVO TRIBUTÁRIO
ESTADO DE SANTA CATARINA
SECRETARIA DE ESTADO DA FAZENDA
TRIBUNAL ADMINISTRATIVO TRIBUTÁRIO
Unidade de Julgamento Singular
Código Pe/SEF: 260250000002.
Disponibilização: 01/12/2026.

Decisão 2670000000002
N° Processo: 2570000000002.
Tipo de Petição: Reclamação Inicial.

Ementa
ICMS. RECLAMAÇÃO. LANÇAMENTO MANTIDO.

Relatório
Texto da decisão singular.
ESTADO DE SANTA CATARINA
SECRETARIA DE ESTADO DA FAZENDA
TRIBUNAL ADMINISTRATIVO TRIBUTÁRIO
Segunda Câmara

Código Pe/SEF: 260250000003.
Disponibilização: 01/12/2026.

Acórdão 2670000000003
N° Processo: 2570000000003.
Tipo de Petição: Recurso Ordinario.

Ementa
TRIBUTÁRIO. ICMS. RECURSO VOLUNTÁRIO. CRÉDITO
INDEVIDO. 1. Apropriar créditos do imposto
FLORIANÓPOLIS, SEGUNDA-FEIRA, 7 DE DEZEMBRO DE 2026
não permitidos pela legislação. 2. Recurso desprovido.
pg.2
\u{c}EDITAIS DO TAT nº 9999

SEÇÃO I - CONTENCIOSO ADMINISTRATIVO TRIBUTÁRIO

TRÂNSITO EM JULGADO: DECISÕES / ACÓRDÃOS

Relatório
Trata-se de recurso voluntário. Modelo da nota:
......,de ......./...../...... - NF nº ........., de ......./.
.



Voto
Nego provimento.
ESTADO DE SANTA CATARINA
SECRETARIA DE ESTADO DA FAZENDA
TRIBUNAL ADMINISTRATIVO TRIBUTÁRIO
Câmara Especial de Recursos

Código Pe/SEF: 260250000004.
Disponibilização: 01/12/2026.

ACÓRDÃO 2670000000004
N° Processo: 2570000000004.
Tipo de Petição: RECURSO ESPECIAL.

Ementa
ITCMD. DOAÇÃO. BASE DE CÁLCULO DO ART. 1.784 DO CÓDIGO CIVIL.

Relatório
Recurso especial conhecido.
ESTADO DE SANTA CATARINA
SECRETARIA DE ESTADO DA FAZENDA
TRIBUNAL ADMINISTRATIVO TRIBUTÁRIO
FLORIANÓPOLIS, SEGUNDA-FEIRA, 7 DE DEZEMBRO DE 2026
pg.3
\u{c}EDITAIS DO TAT Nº 9999

SEÇÃO I - CONTENCIOSO ADMINISTRATIVO TRIBUTÁRIO

Código Pe/SEF: 1202026782.
Disponibilização: 01/12/2026.

DOCUMENTOS DIVERSOS

considerando:
";

    #[test]
    fn so_os_acordaos_entram_pauta_e_decisao_singular_ficam_fora() {
        let a = acordaos(EDICAO);
        let nums: Vec<&str> = a.iter().map(|x| x.numero.as_str()).collect();
        assert_eq!(nums, ["2670000000003", "2670000000004"]);
        assert_eq!(a[0].unidade, "Segunda Câmara");
        assert_eq!(a[1].unidade, "Câmara Especial de Recursos");
    }

    #[test]
    fn a_ementa_atravessa_a_quebra_de_pagina_sem_o_ruido() {
        let a = acordaos(EDICAO);
        assert_eq!(
            a[0].ementa,
            "TRIBUTÁRIO. ICMS. RECURSO VOLUNTÁRIO. CRÉDITO INDEVIDO. 1. Apropriar créditos do \
             imposto não permitidos pela legislação. 2. Recurso desprovido."
        );
        assert_eq!(
            a[1].ementa,
            "ITCMD. DOAÇÃO. BASE DE CÁLCULO DO ART. 1.784 DO CÓDIGO CIVIL."
        );
    }

    #[test]
    fn o_corpo_comeca_na_unidade_e_para_antes_do_proximo_documento_e_da_secao_seguinte() {
        let a = acordaos(EDICAO);
        assert!(
            a[0].corpo
                .starts_with("Segunda Câmara\n\nCódigo Pe/SEF: 260250000003.")
        );
        assert!(
            a[0].corpo.ends_with("Voto\nNego provimento."),
            "{}",
            a[0].corpo
        );
        for ruido in [
            "EDITAIS DO TAT",
            "FLORIANÓPOLIS",
            "pg.2",
            "DECISÕES / ACÓRDÃOS",
        ] {
            assert!(!a[0].corpo.contains(ruido), "{ruido} no corpo");
        }
        // Brancas seguidas viram uma só.
        assert!(
            a[0].corpo
                .contains("NF nº ........., de ......./.\n.\n\nVoto")
        );
        assert!(
            a[1].corpo.ends_with("Recurso especial conhecido."),
            "{}",
            a[1].corpo
        );
        for alheio in [
            "EDITAIS DO TAT Nº",
            "1202026782",
            "DOCUMENTOS DIVERSOS",
            "considerando",
        ] {
            assert!(!a[1].corpo.contains(alheio), "{alheio} no corpo");
        }
    }

    #[test]
    fn a_secao_seguinte_sem_codigo_tambem_encerra_o_ultimo_acordao() {
        // Os Termos de Ciência não têm "Código Pe/SEF:": quem encerra é o título da seção.
        let edicao = "TRÂNSITO EM JULGADO: DECISÕES / ACÓRDÃOS..........
TERMOS DE CIÊNCIA DO TAT..........
\u{c}TRIBUNAL ADMINISTRATIVO TRIBUTÁRIO
Primeira Câmara

Código Pe/SEF: 260250000005.

Acórdão 2670000000005

Ementa
ICMS. RECURSO.

Relatório
Fim do acórdão.

TERMOS DE CIÊNCIA DO TAT

DOCUMENTO Nº 2670000039502
";
        let a = acordaos(edicao);
        assert_eq!(a.len(), 1);
        assert!(a[0].corpo.ends_with("Fim do acórdão."), "{}", a[0].corpo);
    }

    #[test]
    fn a_pagina_e_a_do_rotulo() {
        let a = acordaos(EDICAO);
        assert_eq!((a[0].pagina, a[1].pagina), (2, 3));
    }

    #[test]
    fn o_assunto_e_o_cabecalho_antes_da_primeira_tese() {
        assert_eq!(
            assunto("TRIBUTÁRIO. ICMS. CRÉDITO INDEVIDO. 1. Apropriar créditos. 2. Desprovido."),
            "TRIBUTÁRIO. ICMS. CRÉDITO INDEVIDO."
        );
        assert_eq!(
            assunto("ICMS. RECURSOS ORDINÁRIOS. 1.a) Rejeitada a preliminar."),
            "ICMS. RECURSOS ORDINÁRIOS."
        );
        // Sem tese numerada, a ementa inteira — e "1.784" não é tese.
        let sem = "ITCMD. DOAÇÃO. ART. 1.784 DO CÓDIGO CIVIL.";
        assert_eq!(assunto(sem), sem);
    }

    #[test]
    fn o_numero_vira_marca_no_assunto_na_ementa_e_no_corpo() {
        let a = Acordao {
            numero: "2670000000003".into(),
            unidade: "Segunda Câmara".into(),
            ementa: "ICMS. CNPJ 11.222.333/0001-81. CPF 529.982.247-25. 1. Tese do CNPJ 11.444.777/0001-61."
                .into(),
            corpo: "CPF 529.982.247-25, CNPJ 11.444.777/0001-61 e CPF 111.444.777-35.".into(),
            pagina: 2,
        };
        let (h, resumo, corpo) = documento(a, "https://x/ed.pdf");
        assert_eq!(h.titulo, "ACÓRDÃO 2670000000003");
        assert_eq!(h.link, "https://x/ed.pdf#page=2");
        assert_eq!(h.ementa, "ICMS. CNPJ [CNPJ 1]. CPF [CPF 1].");
        assert_eq!(
            resumo.as_deref(),
            Some("ICMS. CNPJ [CNPJ 1]. CPF [CPF 1]. 1. Tese do CNPJ [CNPJ 2].")
        );
        assert_eq!(corpo, "CPF [CPF 1], CNPJ [CNPJ 2] e CPF [CPF 2].");
    }

    #[test]
    fn a_listagem_le_numero_ano_e_link_por_entre_as_entidades() {
        let html = r#"<h2><a href="https://sat.sef.sc.gov.br/tax.NET/Sat.Pesef.Web/Publicacao/ViewCompleto.aspx?x=104085" target="_blank" class="x">Edi&#xE7;&#xE3;o N&#xBA; 2561 de 04/12/2026</a></h2>
<a href="/documento/lista/2">Estatísticas</a>
<h2><a href="https://sat.sef.sc.gov.br/tax.NET/Sat.Pesef.Web/Publicacao/ViewCompleto.aspx?x=112083" target="_blank">Edi&#xE7;&#xE3;o N&#xBA; 1204 de 02/01/2020</a></h2>"#;
        assert_eq!(
            listar(html),
            [
                Edicao {
                    numero: 2561,
                    ano: 2026,
                    url: "https://sat.sef.sc.gov.br/tax.NET/Sat.Pesef.Web/Publicacao/ViewCompleto.aspx?x=104085".into()
                },
                Edicao {
                    numero: 1204,
                    ano: 2020,
                    url: "https://sat.sef.sc.gov.br/tax.NET/Sat.Pesef.Web/Publicacao/ViewCompleto.aspx?x=112083".into()
                },
            ]
        );
    }
}
