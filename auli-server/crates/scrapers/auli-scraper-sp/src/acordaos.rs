//! acordaos — Acórdãos do **TIT** (Tribunal de Impostos e Taxas), a segunda instância administrativa
//! de SP (irmão do TARF do RS, do TAT de SC e do CCRF do PR). Estudo: `docs/ESTUDO-SP-TIT.md`.
//!
//! FONTE — a Consulta de Acórdãos do TIT, `VDTIT/ConsultarVotos.aspx?instancia=2`, um formulário ASP.NET
//! WebForms sem CAPTCHA (D-TIT-1). Para cada mês: GET do formulário, POST da busca por data de
//! publicação, e a grade, 6 linhas por página, por postback `Page$N`. O PDF do inteiro teor sai pelo
//! postback do `lnkArquivo` da linha, a partir da página em que ela está: não há URL por acórdão. Sem a
//! sessão (`ASP.NET_SessionId`) a busca cai na página de erro, e o agente da frota não guarda cookies,
//! então a [`Sessao`] carrega o cookie à mão.
//!
//! RECORTE — publicados de **2020 em diante** (D-TIT-2). Sem `--desde`, a rodada varre os últimos 3
//! meses, sempre ao vivo (a lição do SC #248 e do SP/PR #251); `--desde 2020-01` refaz o recorte todo.
//!
//! O QUE ENTRA — ver [`classificar`] (D-TIT-3, D-TIT-4).
//!
//! IDENTIDADE — (AIIM, recurso, data de publicação), da grade (D-TIT-6). O título sai dela
//! (`ACÓRDÃO AIIM 4103484-3 RECURSO ORDINÁRIO 04/11/2026`), e o nome do arquivo, do título. O `link` é a
//! consulta filtrada pelo processo, que abre por GET a grade com todos os acórdãos dele (D-TIT-7).
//!
//! DOCUMENTO (D-TIT-8) — `## resumo` é a ementa inteira, sem LLM; o `ementa` do cabeçalho é ela até ~300
//! caracteres. O `## corpo` é o texto do PDF até o resultado da `DECISÃO DA CÂMARA`, sem as listas de
//! juízes e sem a folha final do autuado (IE e CNPJ). Ver [`corpo_do_pdf`].
//! Os PDFs do PDFCreator (2020–2025) vêm com fontes sem `ToUnicode`, e o texto, embaralhado: ver
//! [`desembaralhar`].
//!
//! CACHE (D-TIT-9) — o texto extraído do PDF, não o PDF, em `data/sp/raw/cache/acordaos/<slug>.txt`.
//! "Existe ⇒ pula": o acórdão que já tem `.md` nem baixa o PDF.

use std::collections::{BTreeMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::LazyLock;
use std::thread::sleep;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use anyhow::{Context, Result, anyhow, bail};
use regex::Regex;

use auli_contract::mddoc::{self, DocHeader};
use auli_scraper_kit::pessoais::{Marcas, sem_marca_partida};
use auli_scraper_kit::{build_agent, clean, pdf};

use crate::consultas::{COURTESY, UA, decode_html};

const URL: &str = "https://www.fazenda.sp.gov.br/VDTIT/ConsultarVotos.aspx?instancia=2";
const DOCS_DIR: &str = "../data/sp/docs/acordaos";
const CACHE_DIR: &str = "../data/sp/raw/cache/acordaos";
/// D-TIT-2.
const ANO_MINIMO: u32 = 2020;
/// A janela de uma rodada sem `--desde`: este mês e os dois anteriores.
const MESES_PADRAO: u32 = 3;
/// Guarda da rodada completa: ~13.860 acórdãos entram pela amostra do estudo (§4).
const MIN_ACORDAOS: usize = 12_500;
/// O `ementa` do cabeçalho: até quantos caracteres (D-TIT-8, estudo §6).
const EMENTA_CURTA: usize = 300;
/// Prefixo dos controles do formulário.
const P: &str = "ctl00$ConteudoPagina$";
const TENTATIVAS: u32 = 3;
const LIMITE_PDF: u64 = 32 << 20;

static RE_OCULTO: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r#"<input[^>]*type="hidden"[^>]*>"#).unwrap());
static RE_NOME: LazyLock<Regex> = LazyLock::new(|| Regex::new(r#"\bname="([^"]*)""#).unwrap());
static RE_VALOR: LazyLock<Regex> = LazyLock::new(|| Regex::new(r#"\bvalue="([^"]*)""#).unwrap());
static RE_LINHA: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r#"(?s)<tr class="linha_grid(?:_alt)?">(.*?)</tr>"#).unwrap());
static RE_CELULA: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?s)<td[^>]*>(.*?)</td>").unwrap());
static RE_TAG: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"<[^>]*>").unwrap());
static RE_ARQUIVO: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"gdvEntidade\$(ctl\d+)\$lnkArquivo").unwrap());
/// A página atual no paginador: o único número sem link.
static RE_ATUAL: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"<td><span>(\d+)</span></td>").unwrap());
/// Um link do paginador, número ou `...`: `__doPostBack('…gdvEntidade','Page$N')`, escapado.
static RE_PAGINA: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"gdvEntidade&#39;,&#39;Page\$(\d+)&#39;").unwrap());
/// A grade traz só esta frase quando a câmara converteu o julgamento em diligência.
static RE_DILIGENCIA: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)^convers[ãa]o\s+d[oe]\s+julgamento\s+em\s+dilig[êe]ncia\W*$").unwrap()
});
/// Aviso de intimação no lugar da ementa: `Ficam as partes intimadas…`, `Fica o contribuinte
/// notificado…`, `Intimação de Julgamento.` (este, só, num PDF digitalizado de 2020).
static RE_AVISO: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)^(?:ficam?\s.{0,40}?(intimad|notificad)|intima[çc][ãa]o\s+de\s+julgamento)")
        .unwrap()
});
/// O despacho de admissibilidade de um recurso no lugar da ementa: `Intimação de Despacho. Defiro o
/// processamento do Recurso Especial…`. Não é acórdão (D-TIT-3).
static RE_DESPACHO: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)^intima[çc][ãa]o\s+de\s+despacho").unwrap());
/// O aviso de uma anulação: o acórdão existe, e a ementa dele está no PDF.
static RE_RETORNO: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)retorno\s+dos\s+autos").unwrap());
/// A câmara no cabeçalho do PDF: `SEGUNDA CÂMARA JULGADORA`, `CÂMARA SUPERIOR`, ou o nome longo que
/// quebra a linha antes de `JULGADORA` (`DÉCIMA SEGUNDA CÂMARA`).
static RE_CAMARA: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"C[ÂA]MARA(?: JULGADORA| SUPERIOR|$)").unwrap());
/// O cabeçalho institucional, que o PDF repete no início, na decisão e na folha final.
static RE_INSTITUCIONAL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"(?i)^(?:GOVERNO DO ESTADO DE S[ÃA]O PAULO|SECRETARIA DA FAZENDA(?: E PLANEJAMENTO)?|COORDENADORIA DA ADMINISTRA[ÇC][ÃA]O TRIBUT[ÁA]RIA|TRIBUNAL DE IMPOSTOS E TAXAS)$",
    )
    .unwrap()
});

/// Uma linha da grade.
#[derive(Debug, Clone, PartialEq)]
struct Linha {
    /// Data de publicação, `dd/mm/aaaa`.
    data: String,
    /// O código da grade: `ORDINARIO`, `ESPECIAL`, `ORDINARIO / OFICIO`, `RETIFICACAO`…
    recurso: String,
    drt: String,
    processo: String,
    ano: String,
    aiim: String,
    ementa: String,
    /// O controle do `lnkArquivo` da linha (`ctl03`), para o postback do PDF.
    arquivo: Option<String>,
}

/// Como uma linha da grade entra. A que fica de fora sai do [`classificar`] com o motivo.
#[derive(Debug, PartialEq)]
enum Entra {
    /// Processo físico: o PDF é imagem, e o acórdão entra só com a ementa da grade (D-TIT-4).
    SoEmenta(String),
    /// Processo eletrônico: baixa o PDF. `Some` traz a ementa da grade; `None` pede a do PDF.
    Pdf(Option<String>),
}

/// A sessão com a consulta: o agente, o cookie e a cortesia entre pedidos.
struct Sessao {
    agent: ureq::Agent,
    cookies: BTreeMap<String, String>,
    ultimo: Option<Instant>,
}

/// Uma resposta: o `Content-Type` e o corpo.
struct Resposta {
    tipo: String,
    corpo: Vec<u8>,
}

#[derive(Default)]
struct Contagem {
    linhas: usize,
    entram: usize,
    so_ementa: usize,
    criados: usize,
    pulados: usize,
    falhas: usize,
    fora: BTreeMap<&'static str, usize>,
}

pub fn run(args: &[String]) -> Result<()> {
    let hoje = hoje();
    let desde = match valor(args, "--desde") {
        Some(v) => mes_de(&v)?,
        None => recuar(hoje, MESES_PADRAO - 1),
    };
    if desde.0 < ANO_MINIMO {
        bail!("--desde antes de {ANO_MINIMO}: o recorte começa em {ANO_MINIMO} (D-TIT-2).");
    }
    let completa = desde == (ANO_MINIMO, 1);
    let meses = meses(desde, hoje);
    println!(
        "📅 Acórdãos do TIT publicados de {:02}/{} a {:02}/{} ({} mês(es)).",
        desde.1,
        desde.0,
        hoje.1,
        hoje.0,
        meses.len()
    );

    let dir = Path::new(DOCS_DIR);
    std::fs::create_dir_all(dir).with_context(|| format!("criar {DOCS_DIR}"))?;
    std::fs::create_dir_all(CACHE_DIR).with_context(|| format!("criar {CACHE_DIR}"))?;
    let mut sessao = Sessao::new();
    let mut vistos: HashSet<String> = HashSet::new();
    let mut total = Contagem::default();
    let mut falhos: Vec<(u32, u32)> = Vec::new();
    for mes in meses {
        let mut c = Contagem::default();
        match varrer_mes(&mut sessao, mes, dir, &mut vistos, &mut c) {
            Ok(()) => println!(
                "  {:02}/{}: {} linha(s), {} entram ({} só com a ementa), {} fora; {} novo(s), {} já \
                 existente(s), {} falha(s).",
                mes.1,
                mes.0,
                c.linhas,
                c.entram,
                c.so_ementa,
                c.fora.values().sum::<usize>(),
                c.criados,
                c.pulados,
                c.falhas
            ),
            Err(e) => {
                eprintln!("⚠️  {:02}/{}: {e:#}", mes.1, mes.0);
                falhos.push(mes);
            }
        }
        somar(&mut total, c);
    }

    println!(
        "✅ árvore {}: {} linha(s) lidas, {} acórdão(s) entram ({} só com a ementa); {} novo(s), {} já \
         existente(s), {} falha(s).",
        dir.display(),
        total.linhas,
        total.entram,
        total.so_ementa,
        total.criados,
        total.pulados,
        total.falhas
    );
    for (motivo, n) in &total.fora {
        println!("   fora: {n} — {motivo}");
    }
    if let Some(&(ano, mes)) = falhos.first() {
        bail!(
            "{} mês(es) não terminaram ({}). Rode de novo com `--desde {ano}-{mes:02}`: o que já tem \
             `.md` é pulado e o texto dos PDFs vem do cache.",
            falhos.len(),
            falhos
                .iter()
                .map(|(a, m)| format!("{m:02}/{a}"))
                .collect::<Vec<_>>()
                .join(", ")
        );
    }
    if completa && total.entram < MIN_ACORDAOS {
        bail!(
            "a rodada completa achou {} acórdãos (< MIN {MIN_ACORDAOS}): a consulta veio truncada?",
            total.entram
        );
    }
    if total.linhas == 0 {
        bail!("a consulta não devolveu nenhuma linha na janela: o formulário mudou?");
    }
    Ok(())
}

/// Um mês de publicações: a busca, página a página, e em cada página os acórdãos novos.
fn varrer_mes(
    s: &mut Sessao,
    mes: (u32, u32),
    dir: &Path,
    vistos: &mut HashSet<String>,
    c: &mut Contagem,
) -> Result<()> {
    let filtros = filtros(mes);
    let inicio = s.html(None)?;
    let mut form = ocultos(&inicio);
    form.extend(filtros.iter().cloned());
    form.push((format!("{P}btnConsultar"), "Consultar".into()));
    let mut pagina = s.html(Some(&form)).context("a busca")?;
    loop {
        let mut lote = Vec::new();
        for l in grade(&pagina)? {
            c.linhas += 1;
            let entra = match classificar(&l) {
                Ok(entra) => entra,
                Err(motivo) => {
                    *c.fora.entry(motivo).or_default() += 1;
                    continue;
                }
            };
            let titulo = titulo(&l);
            if !vistos.insert(titulo.clone()) {
                bail!("{titulo} aparece duas vezes na rodada: a paginação mudou no meio?");
            }
            c.entram += 1;
            if let Entra::SoEmenta(_) = entra {
                c.so_ementa += 1;
            }
            let slug = mddoc::slug(&titulo);
            if dir.join(format!("{slug}.md")).exists() {
                c.pulados += 1;
                continue;
            }
            match entra {
                Entra::SoEmenta(ementa) => lote.push(so_ementa(&l, &titulo, &ementa, AVISO_FISICO)),
                Entra::Pdf(da_grade) => {
                    let texto = texto_do_pdf(s, &pagina, &filtros, &l, &slug)?;
                    match documento(&l, &titulo, da_grade.as_deref(), &texto) {
                        Ok(doc) => lote.push(doc),
                        Err(e) => {
                            // O texto que não serve sai do cache: o TIT pode corrigir o arquivo (um
                            // PDF de outro AIIM já apareceu), e a próxima rodada o baixa de novo.
                            let _ = std::fs::remove_file(cache_de(&slug));
                            eprintln!("⚠️  {titulo}: {e:#}");
                            c.falhas += 1;
                        }
                    }
                }
            }
        }
        let (criados, pulados) = mddoc::escrever_lote_se_ausente_com_resumo(dir, &lote)?;
        c.criados += criados;
        c.pulados += pulados;
        let Some(proxima) = proxima(&pagina) else {
            break;
        };
        let mut form = ocultos(&pagina);
        form.extend(filtros.iter().cloned());
        definir(&mut form, "__EVENTTARGET", &format!("{P}gdvEntidade"));
        definir(&mut form, "__EVENTARGUMENT", &format!("Page${proxima}"));
        pagina = s
            .html(Some(&form))
            .with_context(|| format!("a página {proxima}"))?;
    }
    Ok(())
}

/// Onde fica o texto do PDF de um acórdão.
fn cache_de(slug: &str) -> PathBuf {
    PathBuf::from(CACHE_DIR).join(format!("{slug}.txt"))
}

/// O texto do PDF de uma linha: do cache ou, se ainda não está lá, do postback do `lnkArquivo`.
fn texto_do_pdf(
    s: &mut Sessao,
    pagina: &str,
    filtros: &[(String, String)],
    l: &Linha,
    slug: &str,
) -> Result<String> {
    let cache = cache_de(slug);
    if let Ok(texto) = std::fs::read_to_string(&cache) {
        return Ok(texto);
    }
    let ctl = l
        .arquivo
        .as_deref()
        .ok_or_else(|| anyhow!("a linha do AIIM {} não tem o link do arquivo", l.aiim))?;
    let mut form = ocultos(pagina);
    form.extend(filtros.iter().cloned());
    definir(
        &mut form,
        "__EVENTTARGET",
        &format!("{P}gdvEntidade${ctl}$lnkArquivo"),
    );
    definir(&mut form, "__EVENTARGUMENT", "");
    let r = s.pedir(Some(&form))?;
    if !r.tipo.starts_with("application/pdf") || !r.corpo.starts_with(b"%PDF") {
        bail!(
            "o arquivo do AIIM {} não veio como PDF ({}, {} bytes)",
            l.aiim,
            r.tipo,
            r.corpo.len()
        );
    }
    let texto = pdf::extrair(&r.corpo)?.texto;
    std::fs::write(&cache, &texto).with_context(|| format!("gravar {}", cache.display()))?;
    Ok(texto)
}

/// O que fazer com a linha (D-TIT-3, D-TIT-4):
/// - `DEFESA` e `PETIÇÃO` são despacho ou decisão de primeira instância, e ficam de fora;
/// - a conversão do julgamento em diligência e o despacho de admissibilidade ficam de fora;
/// - um aviso de intimação no lugar da ementa fica de fora, menos o da anulação ("retorno dos
///   autos"), que é acórdão e tem a ementa no PDF;
/// - o processo físico (o processo da DRT difere do AIIM) tem o PDF em imagem: entra só com a ementa
///   da grade, e sem ela fica de fora;
/// - o eletrônico baixa o PDF, e a ementa vem do PDF quando a da grade é aviso, vazia ou tem `¿`.
fn classificar(l: &Linha) -> Result<Entra, &'static str> {
    if matches!(l.recurso.as_str(), "DEFESA" | "PETIÇÃO" | "PETICAO") {
        return Err("primeira instância (DEFESA, PETIÇÃO)");
    }
    let e = l.ementa.trim();
    if RE_DILIGENCIA.is_match(e) {
        return Err("conversão do julgamento em diligência");
    }
    if RE_DESPACHO.is_match(e) {
        return Err("despacho de admissibilidade");
    }
    let aviso = RE_AVISO.is_match(e);
    if aviso && !RE_RETORNO.is_match(e) {
        return Err("aviso sem acórdão");
    }
    if fisico(l) {
        if e.is_empty() || aviso {
            return Err("processo físico sem ementa");
        }
        // `¿` está no lugar do travessão (estudo §8).
        return Ok(Entra::SoEmenta(e.replace('¿', "–")));
    }
    if e.is_empty() || aviso || e.contains('¿') {
        Ok(Entra::Pdf(None))
    } else {
        Ok(Entra::Pdf(Some(e.to_string())))
    }
}

/// No processo eletrônico o número do processo é o AIIM sem o dígito; no físico é o da DRT.
fn fisico(l: &Linha) -> bool {
    l.aiim.split('-').next() != Some(l.processo.as_str())
}

/// D-TIT-6: `ACÓRDÃO AIIM 4103484-3 RECURSO ORDINÁRIO 04/11/2026`.
fn titulo(l: &Linha) -> String {
    format!(
        "ACÓRDÃO AIIM {} {} {}",
        l.aiim,
        recurso_por_extenso(&l.recurso),
        l.data
    )
}

/// O código da grade por extenso, com os nomes do processo administrativo: recursos e pedidos. Um
/// código que não está aqui vai como veio.
fn recurso_por_extenso(codigo: &str) -> String {
    match codigo {
        "ORDINARIO" => "RECURSO ORDINÁRIO",
        "ESPECIAL" => "RECURSO ESPECIAL",
        "OFICIO" => "RECURSO DE OFÍCIO",
        "ORDINARIO / OFICIO" => "RECURSO ORDINÁRIO E DE OFÍCIO",
        "EXTRAORDINARIO" => "RECURSO EXTRAORDINÁRIO",
        "RETIFICACAO" => "PEDIDO DE RETIFICAÇÃO",
        "REFORMA" => "PEDIDO DE REFORMA",
        "RECONSIDERACAO" => "PEDIDO DE RECONSIDERAÇÃO",
        "REVISAO" => "PEDIDO DE REVISÃO",
        outro => outro,
    }
    .to_string()
}

/// D-TIT-7: a consulta filtrada pelo processo.
fn link(l: &Linha) -> String {
    format!("{URL}&processo={}", l.processo)
}

/// O `.md` de um acórdão eletrônico. O PDF tem de ser deste AIIM e de uma câmara do TIT, lido como
/// veio ou, se as fontes não trazem `ToUnicode`, pelo [`desembaralhar`]. O PDF sem texto legível
/// (digitalizado, ou noutra fonte) entra como o físico, só com a ementa: a da grade, ou a do PDF se
/// ela se lê inteira.
fn documento(
    l: &Linha,
    titulo: &str,
    ementa_da_grade: Option<&str>,
    texto: &str,
) -> Result<(DocHeader, Option<String>, String)> {
    if texto.trim().is_empty() {
        // PDF digitalizado de processo eletrônico: como o físico, só a ementa da grade (D-TIT-4).
        let Some(ementa) = ementa_da_grade else {
            bail!("o PDF não tem texto (imagem?) e a grade não traz a ementa");
        };
        return Ok(so_ementa(l, titulo, ementa, AVISO_ILEGIVEL));
    }
    let decodificado;
    let texto = if confere(texto, &l.aiim) {
        texto
    } else {
        let d = desembaralhar(texto);
        if !confere(&d, &l.aiim) {
            bail!(
                "o cabeçalho do PDF não traz o AIIM {} e uma câmara do TIT",
                l.aiim
            );
        }
        // Mais de um glifo ilegível por mil letras: o corpo está noutra fonte (estudo §11). Entra só
        // a ementa, a da grade ou a do PDF, se esta se lê inteira.
        if d.matches(ILEGIVEL).count() * 1000 > d.chars().filter(|c| c.is_alphabetic()).count() {
            let ementa = match ementa_da_grade {
                Some(e) => Some(e.to_string()),
                None => ementa_do_pdf(&d).filter(|e| !e.contains(ILEGIVEL)),
            };
            let Some(ementa) = ementa else {
                bail!("o texto do PDF é ilegível, a ementa também, e a grade não a traz");
            };
            return Ok(so_ementa(l, titulo, &ementa, AVISO_ILEGIVEL));
        }
        decodificado = d.replace(ILEGIVEL, "");
        decodificado.as_str()
    };
    let ementa = match ementa_da_grade {
        Some(e) => e.to_string(),
        None => ementa_do_pdf(texto).ok_or_else(|| anyhow!("sem ementa na grade e no PDF"))?,
    };
    let corpo = format!("Data da publicação: {}\n\n{}", l.data, corpo_do_pdf(texto));
    Ok(montar(l, titulo, &ementa, corpo))
}

/// O `.md` com as marcas no lugar do CPF e do CNPJ, que saem antes de a ementa ser cortada para o cabeçalho.
fn montar(
    l: &Linha,
    titulo: &str,
    ementa: &str,
    mut corpo: String,
) -> (DocHeader, Option<String>, String) {
    let mut marcas = Marcas::default();
    let mut ementa = marcas.tirar(ementa);
    let mut h = mddoc::cabecalho_jurisprudencia(titulo, &ementa_curta(&ementa), &link(l));
    marcas.fechar(&mut [&mut h.ementa, &mut ementa, &mut corpo]);
    (h, Some(ementa), corpo)
}

/// O aviso do processo eletrônico cujo PDF não tem texto legível: digitalizado, ou numa fonte que o
/// [`desembaralhar`] não lê.
const AVISO_ILEGIVEL: &str =
    "O PDF não tem texto legível: o inteiro teor está só no PDF da consulta do TIT.";

/// O aviso do processo físico, cujo PDF é sempre digitalizado.
const AVISO_FISICO: &str =
    "Processo físico: o inteiro teor está só no PDF digitalizado da consulta do TIT.";

/// O `.md` de um acórdão só com a ementa: os dados da grade, a ementa e o `aviso` de onde está o
/// inteiro teor (D-TIT-4).
fn so_ementa(
    l: &Linha,
    titulo: &str,
    ementa: &str,
    aviso: &str,
) -> (DocHeader, Option<String>, String) {
    let corpo = [
        format!("Data da publicação: {}", l.data),
        format!("DRT: {}", l.drt),
        format!("Processo: {}/{}", l.processo, l.ano),
        format!("AIIM: {}", l.aiim),
        format!("Recurso: {}", recurso_por_extenso(&l.recurso)),
        String::new(),
        format!("Ementa: {ementa}"),
        String::new(),
        aviso.into(),
    ]
    .join("\n");
    montar(l, titulo, ementa, corpo)
}

/// O PDF é deste acórdão: a linha de dados da 1ª tabela `DRT Número Ano AIIM Câmara` traz o AIIM da
/// linha e uma câmara do TIT. A tabela nem sempre abre o PDF: o que junta dois julgamentos do mesmo
/// recurso pode começar por um voto de vista (estudo §10).
fn confere(texto: &str, aiim: &str) -> bool {
    let mut linhas = texto.lines().map(str::trim);
    linhas
        .find(|l| l.starts_with("DRT") && l.contains("AIIM") && l.contains("Câmara"))
        .and_then(|_| linhas.next())
        .is_some_and(|dados| dados.contains(aiim) && RE_CAMARA.is_match(dados))
}

/// Acima do til, o glifo e a letra do português que ele desenha, na ordem padrão do Macintosh que a
/// Arial, a Times New Roman e a Verdana seguem (as mesmas nas dez variantes, conferido no `cmap`).
const GLIFOS: [(u32, char); 50] = [
    (100, 'Ç'),
    (101, 'É'),
    (104, 'Ü'),
    (105, 'á'),
    (106, 'à'),
    (107, 'â'),
    (109, 'ã'),
    (111, 'ç'),
    (112, 'é'),
    (113, 'è'),
    (114, 'ê'),
    (116, 'í'),
    (120, 'ñ'),
    (121, 'ó'),
    (123, 'ô'),
    (125, 'õ'),
    (126, 'ú'),
    (129, 'ü'),
    (131, '°'),
    (134, '§'),
    (135, '•'),
    (141, '´'),
    (157, 'ª'),
    (158, 'º'),
    (169, '«'),
    (170, '»'),
    (171, '…'),
    (172, 'À'),
    (173, 'Ã'),
    (174, 'Õ'),
    (177, '–'),
    (178, '—'),
    (179, '“'),
    (180, '”'),
    (181, '‘'),
    (182, '’'),
    (189, '‹'),
    (198, 'Â'),
    (199, 'Ê'),
    (200, 'Á'),
    (203, 'Í'),
    (207, 'Ó'),
    (208, 'Ô'),
    (210, 'Ú'),
    (220, '¸'),
    (238, '×'),
    (239, '¹'),
    (240, '²'),
    (241, '³'),
    (257, '·'),
];

/// O texto de um PDF cujas fontes não trazem a tabela `ToUnicode` (os gerados pelo PDFCreator,
/// 2020–2025: estudo §11): o `pdftotext` devolve o número do glifo no lugar da letra
/// (`'57 1~PHUR $QR $,,0 &kPDUD` é `DRT Número Ano AIIM Câmara`). Do espaço ao til, letra = glifo + 29;
/// acima, a [`GLIFOS`]. Quebra de linha, espaço e `\f` são do próprio `pdftotext` e ficam; os
/// parênteses e o apóstrofo (glifos 11, 12 e 10, controles) ele já descarta. O glifo fora da tabela
/// vira [`ILEGIVEL`]: alguns invisíveis no meio da palavra, ou um trecho numa fonte de outra ordem
/// (a Calibri, glifos acima de 256), que não se lê assim.
fn desembaralhar(texto: &str) -> String {
    texto
        .chars()
        .map(|c| match c as u32 {
            _ if matches!(c, '\n' | ' ' | '\u{c}') => c,
            g @ 3..=97 => char::from_u32(g + 29).unwrap_or(ILEGIVEL),
            g => GLIFOS
                .iter()
                .find(|(n, _)| *n == g)
                .map_or(ILEGIVEL, |&(_, letra)| letra),
        })
        .collect()
}

/// O glifo que o [`desembaralhar`] não lê.
const ILEGIVEL: char = '\u{fffd}';

/// A ementa do 1º voto do PDF: o que vem depois de `Ementa:` até `Relatório e Voto:`.
fn ementa_do_pdf(texto: &str) -> Option<String> {
    let mut linhas = texto.lines().map(str::trim);
    let resto = linhas.find_map(|l| l.strip_prefix("Ementa:"))?;
    let mut partes = vec![resto];
    partes.extend(linhas.take_while(|l| !l.starts_with("Relatório e Voto:")));
    let ementa = clean(&partes.join(" "));
    (!ementa.is_empty()).then_some(ementa)
}

/// O corpo (D-TIT-8): o texto do PDF até a folha final do autuado (a última linha `AUTUADO`; um voto
/// pode ter a sua). Em cada página de decisão — o PDF pode juntar mais de um julgamento do mesmo
/// recurso — saem as listas de juízes (`JUÍZES QUE ACOMPANHARAM…`, `JUÍZ(ES) AUSENTE(S)…`) e a data que
/// fecha a decisão; em todo o texto, o cabeçalho institucional. A página de decisão abre com o título
/// `DECISÃO DA CÂMARA` centrado: o voto que cita uma decisão anterior a traz rente à margem, e o que
/// vem depois da citação é texto do voto. Espaços colapsados, uma linha em branco no máximo.
fn corpo_do_pdf(texto: &str) -> String {
    let t = texto.replace('\u{c}', "\n");
    let linhas: Vec<&str> = t.lines().collect();
    let fim = linhas
        .iter()
        .rposition(|l| l.trim() == "AUTUADO")
        .unwrap_or(linhas.len());
    let mut out: Vec<String> = Vec::new();
    let (mut decisao, mut nomes) = (false, false);
    for bruta in &linhas[..fim] {
        let l = bruta.trim();
        if RE_INSTITUCIONAL.is_match(l) {
            continue;
        }
        if l == "DECISÃO DA CÂMARA" && bruta.len() - bruta.trim_start().len() >= 10 {
            decisao = true;
        } else if decisao {
            if l.starts_with("São Paulo,") {
                decisao = false;
                nomes = false;
                continue;
            }
            // Depois de `JUÍZES …:` vêm os nomes, um por linha, até o próximo `RÓTULO: valor`.
            if l.starts_with("JUÍZ") {
                nomes = true;
                continue;
            }
            if nomes && (l.is_empty() || !l.contains(':')) {
                continue;
            }
            nomes = false;
        }
        let l = clean(l);
        if l.is_empty() && out.last().is_none_or(String::is_empty) {
            continue;
        }
        out.push(l);
    }
    while out.last().is_some_and(String::is_empty) {
        out.pop();
    }
    out.join("\n")
}

/// O `ementa` do cabeçalho: a ementa inteira até [`EMENTA_CURTA`] caracteres; acima disso, cortada no
/// último fim de frase depois do 120º caractere, ou na última palavra, com `…`.
fn ementa_curta(ementa: &str) -> String {
    let Some((corte, _)) = ementa.char_indices().nth(EMENTA_CURTA) else {
        return ementa.to_string();
    };
    let ate = &ementa[..corte];
    match ate.rfind(". ") {
        Some(p) if ate[..p].chars().count() >= 120 => ate[..=p].to_string(),
        _ => match ate.rfind(' ') {
            Some(p) => format!("{}…", sem_marca_partida(&ate[..p])),
            None => format!("{ate}…"),
        },
    }
}

/// As linhas da grade. Linha com outro número de colunas é erro: a grade mudou.
fn grade(html: &str) -> Result<Vec<Linha>> {
    let mut out = Vec::new();
    for tr in RE_LINHA.captures_iter(html) {
        let celulas: Vec<&str> = RE_CELULA
            .captures_iter(&tr[1])
            .map(|c| c.get(1).map_or("", |m| m.as_str()))
            .collect();
        let [data, recurso, drt, processo, ano, aiim, ementa, arquivo] = celulas.as_slice() else {
            bail!(
                "linha da grade com {} colunas (esperava 8): a grade mudou?",
                celulas.len()
            );
        };
        let texto = |s: &str| clean(&decode_html(&RE_TAG.replace_all(s, " ")));
        out.push(Linha {
            data: texto(data),
            recurso: texto(recurso),
            drt: texto(drt),
            processo: texto(processo),
            ano: texto(ano),
            aiim: texto(aiim),
            ementa: texto(ementa),
            arquivo: RE_ARQUIVO.captures(arquivo).map(|c| c[1].to_string()),
        });
    }
    Ok(out)
}

/// A página seguinte, se o paginador a oferece (pelo número ou pelo `...`).
fn proxima(html: &str) -> Option<u32> {
    let atual: u32 = RE_ATUAL
        .captures(html)
        .and_then(|c| c[1].parse().ok())
        .unwrap_or(1);
    RE_PAGINA
        .captures_iter(html)
        .filter_map(|c| c[1].parse::<u32>().ok())
        .any(|n| n == atual + 1)
        .then_some(atual + 1)
}

/// Os campos ocultos do formulário (`__VIEWSTATE`, `__EVENTVALIDATION`…), na ordem da página.
fn ocultos(html: &str) -> Vec<(String, String)> {
    RE_OCULTO
        .find_iter(html)
        .filter_map(|m| {
            let tag = m.as_str();
            let nome = RE_NOME.captures(tag)?[1].to_string();
            let valor = RE_VALOR
                .captures(tag)
                .map_or(String::new(), |c| decode_html(&c[1]));
            Some((nome, valor))
        })
        .collect()
}

/// Os filtros da busca: o mês inteiro de publicação. Os `select` mandam `0`, o "Selecione": vazio faz
/// o `__EVENTVALIDATION` recusar o POST.
fn filtros((ano, mes): (u32, u32)) -> Vec<(String, String)> {
    [
        ("txbFiltroDataInicial", format!("01/{mes:02}/{ano}")),
        (
            "txbFiltroDataFinal",
            format!("{:02}/{mes:02}/{ano}", ultimo_dia(ano, mes)),
        ),
        ("ddlFiltroRecurso", "0".into()),
        ("txbFiltroAiim", String::new()),
        ("ddlFiltroDrt", "0".into()),
        ("txbFiltroProcesso", String::new()),
        ("txbFiltroAnoProcesso", String::new()),
        ("txbFiltroEmenta", String::new()),
    ]
    .into_iter()
    .map(|(k, v)| (format!("{P}{k}"), v))
    .collect()
}

/// Troca o valor de um campo do formulário, ou o acrescenta.
fn definir(form: &mut Vec<(String, String)>, nome: &str, valor: &str) {
    match form.iter_mut().find(|(k, _)| k == nome) {
        Some((_, v)) => *v = valor.to_string(),
        None => form.push((nome.to_string(), valor.to_string())),
    }
}

impl Sessao {
    fn new() -> Self {
        Sessao {
            agent: build_agent(UA, Some(Duration::from_secs(120))),
            cookies: BTreeMap::new(),
            ultimo: None,
        }
    }

    /// Uma página HTML da consulta. A página de erro genérica (`Erro.aspx`) é erro.
    fn html(&mut self, form: Option<&[(String, String)]>) -> Result<String> {
        let r = self.pedir(form)?;
        let html = String::from_utf8_lossy(&r.corpo).into_owned();
        if html.contains("Erro.aspx") {
            bail!("a consulta devolveu a página de erro");
        }
        if !r.tipo.starts_with("text/html") {
            bail!("a consulta devolveu {} em vez de HTML", r.tipo);
        }
        Ok(html)
    }

    /// GET (sem formulário) ou POST do formulário, com o cookie da sessão, a cortesia e retry.
    fn pedir(&mut self, form: Option<&[(String, String)]>) -> Result<Resposta> {
        let mut espera = Duration::from_secs(5);
        let mut erro = anyhow!("sem tentativa");
        for tentativa in 1..=TENTATIVAS {
            if let Some(t) = self.ultimo {
                sleep(COURTESY.saturating_sub(t.elapsed()));
            }
            let cabecalho_cookie = self
                .cookies
                .iter()
                .map(|(k, v)| format!("{k}={v}"))
                .collect::<Vec<_>>()
                .join("; ");
            let resposta = match form {
                None => {
                    let mut req = self.agent.get(URL);
                    if !cabecalho_cookie.is_empty() {
                        req = req.header("Cookie", cabecalho_cookie.as_str());
                    }
                    req.call()
                }
                Some(f) => {
                    let mut req = self.agent.post(URL);
                    if !cabecalho_cookie.is_empty() {
                        req = req.header("Cookie", cabecalho_cookie.as_str());
                    }
                    req.send_form(f.iter().map(|(k, v)| (k.as_str(), v.as_str())))
                }
            };
            self.ultimo = Some(Instant::now());
            match resposta {
                Ok(mut r) => {
                    for v in r.headers().get_all("set-cookie") {
                        if let Some((k, v)) = v.to_str().ok().and_then(cookie) {
                            self.cookies.insert(k, v);
                        }
                    }
                    let tipo = r
                        .headers()
                        .get("content-type")
                        .and_then(|v| v.to_str().ok())
                        .unwrap_or_default()
                        .to_string();
                    match r.body_mut().with_config().limit(LIMITE_PDF).read_to_vec() {
                        Ok(corpo) if !corpo.is_empty() => return Ok(Resposta { tipo, corpo }),
                        Ok(_) => erro = anyhow!("resposta vazia"),
                        Err(e) => erro = anyhow!(e),
                    }
                }
                Err(e) => erro = anyhow!(e),
            }
            if tentativa < TENTATIVAS {
                eprintln!("⚠️  tentativa {tentativa} falhou ({erro}); retentando…");
                sleep(espera);
                espera *= 2;
            }
        }
        Err(erro.context(format!("{URL} após {TENTATIVAS} tentativas")))
    }
}

/// O par `nome=valor` de um `Set-Cookie` (`ASP.NET_SessionId=…; path=/; HttpOnly`).
fn cookie(set_cookie: &str) -> Option<(String, String)> {
    let (k, v) = set_cookie.split(';').next()?.split_once('=')?;
    Some((k.trim().to_string(), v.trim().to_string()))
}

fn somar(total: &mut Contagem, c: Contagem) {
    total.linhas += c.linhas;
    total.entram += c.entram;
    total.so_ementa += c.so_ementa;
    total.criados += c.criados;
    total.pulados += c.pulados;
    total.falhas += c.falhas;
    for (motivo, n) in c.fora {
        *total.fora.entry(motivo).or_default() += n;
    }
}

/// O valor de `--opcao valor` ou `--opcao=valor`.
fn valor(args: &[String], opcao: &str) -> Option<String> {
    args.iter().enumerate().find_map(|(i, a)| {
        if a == opcao {
            args.get(i + 1).cloned()
        } else {
            a.strip_prefix(opcao)?.strip_prefix('=').map(str::to_string)
        }
    })
}

/// `AAAA-MM`.
fn mes_de(s: &str) -> Result<(u32, u32)> {
    let (a, m) = s
        .split_once('-')
        .ok_or_else(|| anyhow!("--desde espera AAAA-MM, veio {s:?}"))?;
    let (ano, mes): (u32, u32) = (a.parse()?, m.parse()?);
    if !(1..=12).contains(&mes) {
        bail!("--desde espera AAAA-MM, veio {s:?}");
    }
    Ok((ano, mes))
}

/// O mês corrente (UTC).
fn hoje() -> (u32, u32) {
    let dias = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_secs() / 86_400);
    let (ano, mes, _) = data_civil(dias as i64);
    (ano, mes)
}

/// Dias desde 1970-01-01 → (ano, mês, dia), pelo algoritmo `civil_from_days` de Howard Hinnant.
fn data_civil(dias: i64) -> (u32, u32, u32) {
    let z = dias + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let dia = doy - (153 * mp + 2) / 5 + 1;
    let mes = if mp < 10 { mp + 3 } else { mp - 9 };
    let ano = yoe + era * 400 + i64::from(mes <= 2);
    (ano as u32, mes as u32, dia as u32)
}

/// `n` meses antes.
fn recuar((ano, mes): (u32, u32), n: u32) -> (u32, u32) {
    let i = ano * 12 + (mes - 1) - n;
    (i / 12, i % 12 + 1)
}

/// Os meses de `desde` a `ate`, inclusive.
fn meses(desde: (u32, u32), ate: (u32, u32)) -> Vec<(u32, u32)> {
    let (a, b) = (desde.0 * 12 + desde.1 - 1, ate.0 * 12 + ate.1 - 1);
    (a..=b).map(|i| (i / 12, i % 12 + 1)).collect()
}

fn ultimo_dia(ano: u32, mes: u32) -> u32 {
    match mes {
        2 if ano.is_multiple_of(4) && (!ano.is_multiple_of(100) || ano.is_multiple_of(400)) => 29,
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        _ => 31,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A grade como a consulta a devolve (markup real, 07/12/2026), com duas linhas: a 1ª de um
    /// processo eletrônico, a 2ª de um físico. A ementa vem com quebras de linha.
    const GRADE: &str = r#"<form name="aspnetForm" method="post" action="./ConsultarVotos.aspx?instancia=2" id="aspnetForm">
<input type="hidden" name="__EVENTTARGET" id="__EVENTTARGET" value="" />
<input type="hidden" name="__EVENTARGUMENT" id="__EVENTARGUMENT" value="" />
<input type="hidden" name="__VIEWSTATE" id="__VIEWSTATE" value="/wEPDwUK+abc=" />
<input type="hidden" name="__VIEWSTATEGENERATOR" id="__VIEWSTATEGENERATOR" value="255F25E5" />
<input type="hidden" name="__EVENTVALIDATION" id="__EVENTVALIDATION" value="/wEdAA&amp;x" />
		<table class="TABELA" cellspacing="0" rules="all" border="1" id="ctl00_ConteudoPagina_gdvEntidade" width="100%">
			<tr>
				<td colspan="8"><table border="0">
					<tr>
						<td><span>1</span></td><td><a href="javascript:__doPostBack(&#39;ctl00$ConteudoPagina$gdvEntidade&#39;,&#39;Page$2&#39;)">2</a></td><td><a href="javascript:__doPostBack(&#39;ctl00$ConteudoPagina$gdvEntidade&#39;,&#39;Page$3&#39;)">3</a></td>
					</tr>
				</table></td>
			</tr><tr class="cabecalho">
				<th align="center" scope="col">Data da Publica&#231;&#227;o</th><th scope="col">Recurso</th><th scope="col">DRT</th><th scope="col">Processo</th><th scope="col">Ano</th><th scope="col">AIIM</th><th scope="col">Ementa</th><th scope="col">Arquivo</th>
			</tr><tr class="linha_grid">
				<td align="center" valign="middle">04/11/2026</td><td valign="middle">ORDINARIO</td><td valign="middle">16</td><td valign="middle">4103484</td><td valign="middle">2017</td><td valign="middle">4103484-3</td><td valign="middle">
                        <span id="ctl00_ConteudoPagina_gdvEntidade_ctl03_LabelEmenta">  AIIM
ICMS – FALTA DE REGISTRO DE ENTRADAS DE MERCADORIA NO ESTABELECIMENTO. OMISSÃO
DOLOSA. RECURSO ORDINÁRIO PARCIALMENTE PROVIDO.    </span>
                    </td><td valign="middle">
                        <a id="ctl00_ConteudoPagina_gdvEntidade_ctl03_lnkArquivo" href="javascript:WebForm_DoPostBackWithOptions(new WebForm_PostBackOptions(&quot;ctl00$ConteudoPagina$gdvEntidade$ctl03$lnkArquivo&quot;, &quot;&quot;, true, &quot;&quot;, &quot;&quot;, false, true))">4103484.pdf</a>
                    </td>
			</tr><tr class="linha_grid_alt">
				<td align="center" valign="middle">09/09/2026</td><td valign="middle">ESPECIAL</td><td valign="middle">04</td><td valign="middle">26251</td><td valign="middle">2009</td><td valign="middle">3107964-7</td><td valign="middle">
                        <span id="ctl00_ConteudoPagina_gdvEntidade_ctl04_LabelEmenta">ICMS ¿ Cr&#233;dito indevido. RECURSO ESPECIAL DO CONTRIBUINTE CONHECIDO E N&#195;O PROVIDO.</span>
                    </td><td valign="middle">
                        <a id="ctl00_ConteudoPagina_gdvEntidade_ctl04_lnkArquivo" href="javascript:WebForm_DoPostBackWithOptions(new WebForm_PostBackOptions(&quot;ctl00$ConteudoPagina$gdvEntidade$ctl04$lnkArquivo&quot;, &quot;&quot;, true, &quot;&quot;, &quot;&quot;, false, true))">26251.pdf</a>
                    </td>
			</tr>
		</table>"#;

    /// O texto de um PDF eletrônico (`pdftotext -layout`), no layout real e com nomes inventados: um
    /// voto inicial, um voto de vista, a decisão com as listas de juízes e a folha final do autuado.
    const PDF: &str = "                                            GOVERNO DO ESTADO DE SÃO PAULO
                                                SECRETARIA DA FAZENDA
                                         COORDENADORIA DA ADMINISTRAÇÃO TRIBUTÁRIA
                                                TRIBUNAL DE IMPOSTOS E TAXAS


 DRT           Número                Ano          AIIM                Câmara
 16            4103484-3             2017         4103484-3           SEGUNDA CÂMARA JULGADORA


 Tipo de Impugnação:               RECURSO ORDINÁRIO
 Recorrente:                       EMPRESA EXEMPLO LTDA
 Recorrido:                        FAZENDA PÚBLICA
 Relator:                          FULANO DE TAL


                           VOTO INICIAL DO RELATOR - Juiz: FULANO DE TAL
Ementa:

               AIIM ICMS – FALTA DE REGISTRO DE ENTRADAS DE MERCADORIA
               NO ESTABELECIMENTO. RECURSO ORDINÁRIO PARCIALMENTE PROVIDO.


Relatório e Voto:

                                                         RELATÓRIO
                       Trata-se de AIIM lavrado por 5 acusações fiscais.
\u{c}
                                                         VOTO
              Dou parcial provimento ao recurso.
                                       São Paulo, 25 de outubro de 2026.

                           VOTO DE VISTA - Juiz: BELTRANO DA SILVA
Ementa:
               ICMS. Acompanho o relator.
Relatório e Voto:
              Acompanho.

                                            DECISÃO DA CÂMARA

RECURSO ORDINÁRIO: CONHECIDO INTEGRALMENTE. PARCIALMENTE PROVIDO.

VOTO DO JUIZ RELATOR: FULANO DE TAL
RECURSO ORDINÁRIO: Conhecido Integralmente. Parcialmente Provido.
JUÍZES QUE ACOMPANHARAM O VOTO DO RELATOR:

CICRANO PEREIRA

JOANA SOUZA (Presidente)
JUÍZ(ES) AUSENTE(S) / IMPEDIDO(S):
MARIA COSTA

VOTO DE VISTA: BELTRANO DA SILVA
RECURSO ORDINÁRIO: Conhecido Integralmente. Parcialmente Provido.

                                       São Paulo, 03 de novembro de 2026
                                          Tribunal de Impostos e Taxas
                           GOVERNO DO ESTADO DE SÃO PAULO
AUTUADO
EMPRESA EXEMPLO LTDA
                                                                                               AIIM
IE                             CNPJ                            LOCALIDADE                      4103484-3
111111111111                   00000000000000                  Cidade - SP
                         JULGAMENTO NA CÂMARA DO TIT COM CERTIFICADO DIGITAL
";

    fn linha(recurso: &str, processo: &str, aiim: &str, ementa: &str) -> Linha {
        Linha {
            data: "04/11/2026".into(),
            recurso: recurso.into(),
            drt: "16".into(),
            processo: processo.into(),
            ano: "2017".into(),
            aiim: aiim.into(),
            ementa: ementa.into(),
            arquivo: Some("ctl03".into()),
        }
    }

    #[test]
    fn a_grade_le_as_oito_colunas_e_o_controle_do_arquivo() {
        let g = grade(GRADE).unwrap();
        assert_eq!(g.len(), 2);
        assert_eq!(
            g[0],
            Linha {
                data: "04/11/2026".into(),
                recurso: "ORDINARIO".into(),
                drt: "16".into(),
                processo: "4103484".into(),
                ano: "2017".into(),
                aiim: "4103484-3".into(),
                ementa:
                    "AIIM ICMS – FALTA DE REGISTRO DE ENTRADAS DE MERCADORIA NO ESTABELECIMENTO. \
                         OMISSÃO DOLOSA. RECURSO ORDINÁRIO PARCIALMENTE PROVIDO."
                        .into(),
                arquivo: Some("ctl03".into()),
            }
        );
        assert_eq!(g[1].arquivo.as_deref(), Some("ctl04"));
        assert_eq!(
            g[1].ementa,
            "ICMS ¿ Crédito indevido. RECURSO ESPECIAL DO CONTRIBUINTE CONHECIDO E NÃO PROVIDO."
        );
    }

    #[test]
    fn linha_da_grade_com_outra_largura_e_erro() {
        let html = r#"<tr class="linha_grid"><td>04/11/2026</td><td>ORDINARIO</td></tr>"#;
        assert!(grade(html).is_err());
    }

    #[test]
    fn o_paginador_oferece_a_seguinte_pelo_numero_ou_pelo_ellipsis() {
        assert_eq!(proxima(GRADE), Some(2));
        // Na página 10, a 11 vem pelo `...` da direita; o `...` da esquerda volta para a 1.
        let meio = "<td><a href=\"javascript:__doPostBack(&#39;ctl00$ConteudoPagina$gdvEntidade&#39;,&#39;Page$1&#39;)\">...</a></td>\
                    <td><span>10</span></td>\
                    <td><a href=\"javascript:__doPostBack(&#39;ctl00$ConteudoPagina$gdvEntidade&#39;,&#39;Page$11&#39;)\">...</a></td>";
        assert_eq!(proxima(meio), Some(11));
        // A última página não tem seguinte; sem paginador, a página única também não.
        let ultima = "<td><a href=\"javascript:__doPostBack(&#39;ctl00$ConteudoPagina$gdvEntidade&#39;,&#39;Page$8&#39;)\">8</a></td><td><span>9</span></td>";
        assert_eq!(proxima(ultima), None);
        assert_eq!(proxima("<table></table>"), None);
    }

    #[test]
    fn os_campos_ocultos_saem_na_ordem_e_decodificados() {
        let f = ocultos(GRADE);
        let nomes: Vec<&str> = f.iter().map(|(k, _)| k.as_str()).collect();
        assert_eq!(
            nomes,
            [
                "__EVENTTARGET",
                "__EVENTARGUMENT",
                "__VIEWSTATE",
                "__VIEWSTATEGENERATOR",
                "__EVENTVALIDATION"
            ]
        );
        assert_eq!(f[2].1, "/wEPDwUK+abc=");
        assert_eq!(f[4].1, "/wEdAA&x");
        // `definir` troca o valor do campo que existe, sem repetir o nome.
        let mut f = f;
        definir(&mut f, "__EVENTARGUMENT", "Page$2");
        assert_eq!(f.iter().filter(|(k, _)| k == "__EVENTARGUMENT").count(), 1);
        assert_eq!(f[1].1, "Page$2");
    }

    #[test]
    fn os_filtros_cobrem_o_mes_e_mandam_zero_nos_selects() {
        let f = filtros((2024, 2));
        let v = |k: &str| {
            f.iter()
                .find(|(n, _)| n == &format!("{P}{k}"))
                .map(|(_, v)| v.clone())
                .unwrap()
        };
        assert_eq!(v("txbFiltroDataInicial"), "01/02/2024");
        assert_eq!(v("txbFiltroDataFinal"), "29/02/2024");
        assert_eq!(v("ddlFiltroRecurso"), "0");
        assert_eq!(v("ddlFiltroDrt"), "0");
        assert_eq!(filtros((2023, 2))[1].1, "28/02/2023");
        assert_eq!(filtros((2026, 11))[1].1, "30/11/2026");
    }

    #[test]
    fn o_que_entra_e_o_que_fica_de_fora() {
        let e = "ICMS. CRÉDITO INDEVIDO. RECURSO PROVIDO.";
        let ok = |l: Linha| classificar(&l);
        assert_eq!(
            ok(linha("ORDINARIO", "4103484", "4103484-3", e)),
            Ok(Entra::Pdf(Some(e.into())))
        );
        // Primeira instância, diligência e aviso sem acórdão ficam de fora.
        assert!(ok(linha("DEFESA", "4103484", "4103484-3", e)).is_err());
        assert!(ok(linha("PETIÇÃO", "4103484", "4103484-3", e)).is_err());
        assert!(
            ok(linha(
                "ORDINARIO",
                "4103484",
                "4103484-3",
                "Conversão do julgamento em diligência"
            ))
            .is_err()
        );
        let interrupcao = "Ficam as partes intimadas de que foi proferida decisão pelo órgão de \
                           julgamento competente, com o seguinte teor: ICMS – Interrupção do contencioso.";
        assert!(ok(linha("ORDINARIO", "4103484", "4103484-3", interrupcao)).is_err());
        let intimacao = "Intimação de Julgamento.";
        assert!(ok(linha("OFICIO", "4103484", "4103484-3", intimacao)).is_err());
        let despacho = "Intimação de Despacho. Defiro o processamento do Recurso Especial da Fazenda \
                        Pública. Distribua-se para julgamento.";
        assert!(ok(linha("ESPECIAL", "9078812", "2006354-4", despacho)).is_err());
        assert!(ok(linha("ESPECIAL", "4103484", "4103484-3", despacho)).is_err());
        // O acórdão que só cita a intimação de um despacho entra.
        let cita = "ICMS. NULIDADE DA INTIMAÇÃO DE DESPACHO NÃO RECONHECIDA. RECURSO NÃO PROVIDO.";
        assert_eq!(
            ok(linha("ORDINARIO", "4103484", "4103484-3", cita)),
            Ok(Entra::Pdf(Some(cita.into())))
        );
        // A anulação ("retorno dos autos") é acórdão: a ementa vem do PDF. Vazia e com `¿` também.
        let anulacao = "Ficam as partes intimadas de que foi proferida decisão pela Câmara Julgadora \
                        determinando o retorno dos autos para julgamento da defesa.";
        assert_eq!(
            ok(linha("ORDINARIO", "4143391", "4143391-9", anulacao)),
            Ok(Entra::Pdf(None))
        );
        assert_eq!(
            ok(linha("ESPECIAL", "4143391", "4143391-9", "")),
            Ok(Entra::Pdf(None))
        );
        assert_eq!(
            ok(linha("ESPECIAL", "4143391", "4143391-9", "ICMS ¿ Crédito")),
            Ok(Entra::Pdf(None))
        );
        // Diligência só quando a ementa é só isso.
        let com_merito = "Conversão do julgamento em diligência cumprida. ICMS. Recurso provido.";
        assert_eq!(
            ok(linha("ORDINARIO", "4103484", "4103484-3", com_merito)),
            Ok(Entra::Pdf(Some(com_merito.into())))
        );
        // Físico (o processo da DRT difere do AIIM): só a ementa, com o travessão de volta.
        assert_eq!(
            ok(linha(
                "ESPECIAL",
                "26251",
                "3107964-7",
                "ICMS ¿ Crédito indevido."
            )),
            Ok(Entra::SoEmenta("ICMS – Crédito indevido.".into()))
        );
        assert!(ok(linha("ESPECIAL", "26251", "3107964-7", "")).is_err());
        assert!(ok(linha("ESPECIAL", "26251", "3107964-7", anulacao)).is_err());
        // Um AIIM da série 3 com o processo igual ao AIIM é eletrônico.
        assert_eq!(
            ok(linha("ORDINARIO", "3161771", "3161771-2", e)),
            Ok(Entra::Pdf(Some(e.into())))
        );
    }

    #[test]
    fn titulo_slug_e_link() {
        let l = linha("ORDINARIO", "4103484", "4103484-3", "x");
        assert_eq!(
            titulo(&l),
            "ACÓRDÃO AIIM 4103484-3 RECURSO ORDINÁRIO 04/11/2026"
        );
        assert_eq!(
            mddoc::slug(&titulo(&l)),
            "acordao-aiim-4103484-3-recurso-ordinario-04-11-2026"
        );
        assert_eq!(
            link(&l),
            "https://www.fazenda.sp.gov.br/VDTIT/ConsultarVotos.aspx?instancia=2&processo=4103484"
        );
        assert_eq!(
            recurso_por_extenso("ORDINARIO / OFICIO"),
            "RECURSO ORDINÁRIO E DE OFÍCIO"
        );
        assert_eq!(recurso_por_extenso("RETIFICACAO"), "PEDIDO DE RETIFICAÇÃO");
        assert_eq!(recurso_por_extenso("NOVO TIPO"), "NOVO TIPO");
    }

    #[test]
    fn a_ementa_do_pdf_e_a_do_primeiro_voto() {
        assert_eq!(
            ementa_do_pdf(PDF).as_deref(),
            Some(
                "AIIM ICMS – FALTA DE REGISTRO DE ENTRADAS DE MERCADORIA NO ESTABELECIMENTO. \
                 RECURSO ORDINÁRIO PARCIALMENTE PROVIDO."
            )
        );
        assert_eq!(ementa_do_pdf("Ementa:\n\nRelatório e Voto:\n"), None);
        assert_eq!(ementa_do_pdf("sem o rótulo"), None);
    }

    #[test]
    fn o_corpo_vai_ate_a_decisao_sem_juizes_nem_autuado() {
        let c = corpo_do_pdf(PDF);
        // O cabeçalho do acórdão, os votos e o resultado ficam.
        assert!(c.starts_with("DRT Número Ano AIIM Câmara\n16 4103484-3 2017 4103484-3 SEGUNDA"));
        for fica in [
            "Recorrente: EMPRESA EXEMPLO LTDA",
            "Trata-se de AIIM lavrado por 5 acusações fiscais.",
            "São Paulo, 25 de outubro de 2026.",
            "DECISÃO DA CÂMARA",
            "RECURSO ORDINÁRIO: CONHECIDO INTEGRALMENTE. PARCIALMENTE PROVIDO.",
            "VOTO DO JUIZ RELATOR: FULANO DE TAL",
            "VOTO DE VISTA: BELTRANO DA SILVA",
        ] {
            assert!(c.contains(fica), "falta {fica:?} em\n{c}");
        }
        // As listas de juízes, a data que fecha a decisão, a folha do autuado e o cabeçalho saem.
        for sai in [
            "JUÍZES",
            "CICRANO",
            "JOANA",
            "JUÍZ(ES)",
            "MARIA COSTA",
            "03 de novembro",
            "AUTUADO",
            "00000000000000",
            "GOVERNO DO ESTADO",
            "TRIBUNAL DE IMPOSTOS E TAXAS",
        ] {
            assert!(!c.contains(sai), "sobrou {sai:?} em\n{c}");
        }
        // Espaços colapsados, sem duas linhas em branco seguidas, sem form feed.
        assert!(!c.contains("  "));
        assert!(!c.contains("\n\n\n"));
        assert!(!c.contains('\u{c}'));
        assert!(c.ends_with("RECURSO ORDINÁRIO: Conhecido Integralmente. Parcialmente Provido."));
    }

    #[test]
    fn sem_decisao_o_corpo_para_na_folha_do_autuado() {
        let sem = PDF.replace("DECISÃO DA CÂMARA", "RESULTADO");
        let c = corpo_do_pdf(&sem);
        assert!(!c.contains("AUTUADO") && !c.contains("00000000000000"));
        assert!(c.contains("RESULTADO"));
    }

    /// Um PDF que junta dois julgamentos do mesmo recurso, no layout real e com nomes inventados: abre
    /// pelo voto de vista, sem a tabela do cabeçalho; cada julgamento fecha com a sua página de decisão
    /// (título centrado); o voto do segundo cita uma decisão anterior rente à margem e tem uma seção
    /// `AUTUADO` que não é a folha final.
    const COMPOSTO: &str = "                           VOTO DE VISTA - Juiz: BELTRANO DA SILVA
Ementa:
               ICMS. CRÉDITO INDEVIDO. RETORNO DOS AUTOS AO RELATOR.
Relatório e Voto:
              Os autos devem voltar ao relator.
                                            GOVERNO DO ESTADO DE SÃO PAULO
                                                TRIBUNAL DE IMPOSTOS E TAXAS


 DRT           Número                Ano          AIIM                Câmara
 16            4103484-3             2017         4103484-3           CÂMARA SUPERIOR


 Tipo de Impugnação:               RECURSO ESPECIAL (CONTRIB)

                                            DECISÃO DA CÂMARA

RECURSO ESPECIAL (CONTRIB): RETORNO AO RELATOR.
VOTO DE VISTA: BELTRANO DA SILVA
JUÍZES QUE ACOMPANHARAM ESSE VOTO DE VISTA:

CICRANO PEREIRA
                                  São Paulo, 10 de setembro de 2026
\u{c} DRT           Número                Ano          AIIM                Câmara
 16            4103484-3             2017         4103484-3           CÂMARA SUPERIOR

                           VOTO INICIAL DO RELATOR - Juiz: FULANO DE TAL
Ementa:
               ICMS. RECURSO ESPECIAL NÃO CONHECIDO.
Relatório e Voto:
              O paradigma traz esta decisão:
DECISÃO DA CÂMARA
RECURSO ORDINÁRIO: NÃO PROVIDO.
JUÍZES QUE ACOMPANHARAM O VOTO DO RELATOR:
MARIA COSTA
Do recurso especial
AUTUADO
              O paradigma não serve.
\u{c}                                            DECISÃO DA CÂMARA

RECURSO ESPECIAL (CONTRIB): NÃO CONHECIDO.
JUÍZES QUE ACOMPANHARAM O VOTO DO RELATOR:
JOANA SOUZA (Presidente)
JUÍZ(ES) AUSENTE(S) / IMPEDIDO(S):
ANA LIMA
                                  São Paulo, 24 de setembro de 2026
AUTUADO
EMPRESA EXEMPLO LTDA
IE                             CNPJ
111111111111                   00000000000000
                                  São Paulo, 24 de setembro de 2026
";

    #[test]
    fn o_pdf_composto_guarda_os_dois_julgamentos() {
        // A tabela do cabeçalho não abre o PDF, mas é dele, por mais longo que seja o voto de vista.
        assert!(confere(COMPOSTO, "4103484-3"));
        assert!(!confere(COMPOSTO, "4999999-1"));
        let voto = "Os autos devem voltar ao relator.\n";
        assert!(confere(
            &COMPOSTO.replace(voto, &voto.repeat(300)),
            "4103484-3"
        ));
        let c = corpo_do_pdf(COMPOSTO);
        for fica in [
            "VOTO DE VISTA - Juiz: BELTRANO DA SILVA",
            "Os autos devem voltar ao relator.",
            "RECURSO ESPECIAL (CONTRIB): RETORNO AO RELATOR.",
            "VOTO DE VISTA: BELTRANO DA SILVA",
            "VOTO INICIAL DO RELATOR - Juiz: FULANO DE TAL",
            // A decisão citada no voto é texto do voto, inteira; e a seção AUTUADO do voto não é o fim.
            "O paradigma traz esta decisão:\nDECISÃO DA CÂMARA\nRECURSO ORDINÁRIO: NÃO PROVIDO.\n\
             JUÍZES QUE ACOMPANHARAM O VOTO DO RELATOR:\nMARIA COSTA\nDo recurso especial\nAUTUADO\n\
             O paradigma não serve.",
        ] {
            assert!(c.contains(fica), "falta {fica:?} em\n{c}");
        }
        // Das duas páginas de decisão saem as listas de juízes e as datas; a folha final sai.
        for sai in [
            "CICRANO",
            "JOANA",
            "JUÍZ(ES)",
            "ANA LIMA",
            "10 de setembro",
            "24 de setembro",
            "EMPRESA EXEMPLO",
            "00000000000000",
        ] {
            assert!(!c.contains(sai), "sobrou {sai:?} em\n{c}");
        }
        assert_eq!(c.matches("JUÍZES").count(), 1, "só a da citação fica");
        assert!(c.ends_with("RECURSO ESPECIAL (CONTRIB): NÃO CONHECIDO."));
    }

    /// Um PDF de 2020 sem `ToUnicode`, como o `pdftotext` o devolve: o glifo no lugar da letra. Gerado
    /// pelo `cmap` da Arial a partir de um texto fictício (a tabela do código não entra na conta); o
    /// `(`, o `)` e o `=` saem como espaço, como no `pdftotext`; o `·` é o glifo 257 (`middot`), o dos
    /// PDFs, e não o do `cmap`.
    const EMBARALHADO: &str = "                                     *29(512\u{3}'2\u{3}(67$'2\u{3}'(\u{3}6\u{ad}2\u{3}3$8/2
                                         6(&5(7$5,$\u{3}'$\u{3})$=(1'$
                                &225'(1$'25,$\u{3}'$\u{3}$'0,1,675$d\u{ad}2\u{3}75,%87È5,$
                                     75,%81$/\u{3}'(\u{3},0326726\u{3}(\u{3}7$;$6

'57          1~PHUR                  $QR          $,,0                      &kPDUD
&\u{3},,         \u{17}\u{14}\u{13}\u{16}\u{17}\u{1b}\u{17}\u{10}\u{16}               \u{15}\u{13}\u{14}\u{1a}         \u{17}\u{14}\u{13}\u{16}\u{17}\u{1b}\u{17}\u{10}\u{16}                 7(5&(,5$\u{3}&Æ0$5$\u{3}-8/*$'25$

5HFRUUHQWH\u{1d}                                    (035(6$\u{3}(;(03/2\u{3}/7'$
5HODWRU\u{1d}                                       )8/$12\u{3}'(\u{3}7$/

                                           9272\u{3},1,&,$/\u{3}'2\u{3}5(/$725\u{3}\u{10}\u{3}-XL]\u{1d}\u{3})8/$12\u{3}'(\u{3}7$/

(PHQWD\u{1d}
,&06\u{3}±\u{3}&5e',72\u{3},1'(9,'2\u{11}\u{3}23(5$d®(6\u{3}35Ï35,$6\u{3}(\u{3}68%67,78,d\u{ad}2\u{3}75,%87È5,$\u{11}\u{3}5(&8562\u{3}25',1È5,2\u{3}1\u{ad}2\u{3}3529,'2\u{11}

5HODWyULR\u{3}H\u{3}9RWR\u{1d}
                   7UDWD\u{10}VH\u{3}GH\u{3}5HFXUVR\u{3}2UGLQiULR\u{3} IOV\u{11}\u{3}\u{16}\u{19}\u{13} \u{3}HP\u{3}TXH\u{3}D\u{3}DXWXDGD\u{3}DOHJD\u{3}D\u{3}GHFDGrQFLD\u{f}\u{3}QRV\u{3}WHUPRV\u{3}GR\u{3}DUW\u{11}\u{3}\u{14}\u{18}\u{13}\u{f}\u{3}\u{86}\u{3}\u{17}\u{9e}\u{f}
GR\u{3}&71\u{1e}\u{3}D\u{3}\u{14}\u{9d}\u{3}&kPDUD\u{3}Mi\u{3}GHFLGLX\u{1d}\u{3}³QmR\u{3}Ki\u{3}FUpGLWRV\u{3}j\u{3}YLVWD´\u{3}²\u{3}p\u{3}R\u{3}UHODWyULR\u{11}\u{3}ÐQXV\u{f}\u{3}ËQGLFH\u{f}\u{3}ÏUJmR\u{f}\u{3}Ç[LWR\u{f}\u{3}ÒPLGR\u{f}\u{3}¬\u{f}\u{3}®\u{f}\u{3}e\u{11}
                   9RWR\u{1d}\u{3}QHJR\u{3}SURYLPHQWR\u{3}DR\u{3}UHFXUVR\u{f}\u{3}\u{15}\u{11}\u{13}\u{13}\u{13}\u{3}î\u{3}\u{14}\u{f}\u{18}\u{3} \u{3}\u{16}\u{11}\u{13}\u{13}\u{13}\u{1e}\u{3}\u{14}\u{13}\u{83}\u{3}a\u{3}\u{14}\u{15}\u{83}\u{3}H\u{3}VHTXrQFLD\u{3}µD¶\u{3}«\u{3}{\u{f}\u{3}\u{81}\u{f}\u{3}h\u{f}\u{3}q\u{f}\u{3}x\u{f}\u{3}\u{8d}\u{f}\u{3}½\u{f}\u{3}Ü\u{f}\u{3}ā\u{11}
                                                      6mR\u{3}3DXOR\u{f}\u{3}\u{16}\u{13}\u{3}GH\u{3}MXQKR\u{3}GH\u{3}\u{15}\u{13}\u{15}\u{13}\u{11}

\u{c}                                                      '(&,6\u{ad}2\u{3}'$\u{3}&Æ0$5$
5(&8562\u{3}25',1È5,2\u{1d}\u{3}&21+(&,'2\u{11}\u{3}1\u{ad}2\u{3}3529,'2\u{11}
-8Ë=(6\u{3}48(\u{3}$&203$1+$5$0\u{3}2\u{3}9272\u{3}'2\u{3}5(/$725\u{1d}
&,&5$12\u{3}3(5(,5$
                                                  6mR\u{3}3DXOR\u{f}\u{3}\u{16}\u{13}\u{3}GH\u{3}MXQKR\u{3}GH\u{3}\u{15}\u{13}\u{15}\u{13}

 $878$'2
(035(6$\u{3}(;(03/2\u{3}/7'$
";

    #[test]
    fn o_pdf_sem_tounicode_e_desembaralhado() {
        let l = linha("ORDINARIO", "4103484", "4103484-3", "");
        let t = titulo(&l);
        let (h, _, corpo) = documento(&l, &t, None, EMBARALHADO).unwrap();
        assert_eq!(
            h.ementa,
            "ICMS – CRÉDITO INDEVIDO. OPERAÇÕES PRÓPRIAS E SUBSTITUIÇÃO TRIBUTÁRIA. RECURSO \
             ORDINÁRIO NÃO PROVIDO."
        );
        assert!(corpo.contains("\nC II 4103484-3 2017 4103484-3 TERCEIRA CÂMARA JULGADORA\n"));
        assert!(corpo.contains("Trata-se de Recurso Ordinário fls. 360 em que a autuada"));
        assert!(corpo.contains(
            "art. 150, § 4º,\ndo CTN; a 1ª Câmara já decidiu: “não há créditos à vista” — é o \
             relatório. Ônus, Índice, Órgão, Êxito, Úmido, À, Õ, É.\n"
        ));
        assert!(corpo.contains(
            "2.000 × 1,5 3.000; 10° ~ 12° e sequência ‘a’ … ô, ü, Ü, è, ñ, ´, ‹, ¸, ·.\n"
        ));
        assert!(corpo.ends_with("\nRECURSO ORDINÁRIO: CONHECIDO. NÃO PROVIDO."));
        // Texto legível desembaralhado não passa na guarda.
        let legivel = desembaralhar(PDF);
        assert!(legivel.contains(ILEGIVEL) && !confere(&legivel, "4103484-3"));
        // Embaralhado, mas de outro AIIM: erro.
        let outro = linha("ORDINARIO", "4999999", "4999999-1", "");
        assert!(documento(&outro, &t, None, EMBARALHADO).is_err());
        // Num PDF de tamanho real (mais texto depois da folha do autuado), um glifo invisível fora da
        // tabela sai do texto.
        let longo = format!(
            "{EMBARALHADO}\n{}",
            "9RWR\u{3}QHJR\u{3}SURYLPHQWR\n".repeat(100)
        );
        let invisivel = longo.replacen("5HFRUUHQWH", "5HFRUUHQWH\u{37e}", 1);
        let (_, _, corpo) = documento(&l, &t, None, &invisivel).unwrap();
        assert!(corpo.contains("\nRecorrente: EMPRESA EXEMPLO LTDA\n"));
        // O corpo noutra fonte (glifos acima de 256, mais de 1 por mil letras): só a ementa, a da
        // grade, ou a do PDF se ela se lê inteira; senão, erro.
        let calibri = longo.replacen(
            "GHFDGrQFLD",
            "\u{102}\u{11e}\u{17d}\u{190}\u{18c}\u{15d}",
            1,
        );
        let (h, resumo, corpo) = documento(&l, &t, Some("ICMS. DA GRADE."), &calibri).unwrap();
        assert_eq!(
            (h.ementa.as_str(), resumo.as_deref()),
            ("ICMS. DA GRADE.", Some("ICMS. DA GRADE."))
        );
        assert!(corpo.ends_with(&format!("\n\n{AVISO_ILEGIVEL}")));
        let (h, _, corpo) = documento(&l, &t, None, &calibri).unwrap();
        assert!(
            h.ementa
                .starts_with("ICMS – CRÉDITO INDEVIDO. OPERAÇÕES PRÓPRIAS")
        );
        assert!(
            corpo.contains("\nEmenta: ICMS – CRÉDITO INDEVIDO.") && !corpo.contains("Trata-se")
        );
        let ementa_calibri = calibri.replacen("&5e',72", "&5\u{11e}',72", 1);
        assert!(documento(&l, &t, None, &ementa_calibri).is_err());
    }

    #[test]
    fn o_documento_confere_o_pdf_e_escolhe_a_ementa() {
        let l = linha("ORDINARIO", "4103484", "4103484-3", "");
        let t = titulo(&l);
        // Sem ementa da grade, vem a do PDF; o corpo começa pela data de publicação.
        let (h, resumo, corpo) = documento(&l, &t, None, PDF).unwrap();
        assert_eq!(h.titulo, t);
        assert!(h.ementa.starts_with("AIIM ICMS – FALTA DE REGISTRO"));
        assert_eq!(h.link, link(&l));
        assert_eq!(resumo.as_deref(), Some(h.ementa.as_str()));
        assert!(corpo.starts_with("Data da publicação: 04/11/2026\n\nDRT Número"));
        // Com a ementa da grade, é ela.
        let (h, _, _) = documento(&l, &t, Some("ICMS. DA GRADE."), PDF).unwrap();
        assert_eq!(h.ementa, "ICMS. DA GRADE.");
        // PDF de outro AIIM, sem câmara do TIT ou sem texto: erro.
        let outro = linha("ORDINARIO", "4999999", "4999999-1", "");
        assert!(documento(&outro, &t, None, PDF).is_err());
        let sem_camara = PDF.replace("SEGUNDA CÂMARA JULGADORA", "DELEGACIA");
        assert!(documento(&l, &t, None, &sem_camara).is_err());
        // A tabela de outro AIIM não vale, mesmo com o da linha citado no texto (a folha do autuado).
        let tabela_de_outro = PDF.replacen("4103484-3", "4999999-1", 2);
        assert!(tabela_de_outro.contains("4103484-3"));
        assert!(documento(&l, &t, None, &tabela_de_outro).is_err());
        assert!(documento(&l, &t, None, " \n\u{c}\n").is_err());
        // PDF digitalizado com a ementa da grade: só ela, com o aviso.
        let (h, _, corpo) = documento(&l, &t, Some("ICMS. DA GRADE."), " \n\u{c}\n").unwrap();
        assert_eq!(h.ementa, "ICMS. DA GRADE.");
        assert!(corpo.ends_with(&format!("\n\n{AVISO_ILEGIVEL}")));
        // O nome longo da câmara quebra a linha antes de `JULGADORA`; outra câmara não vale.
        let quebrada = PDF.replace(
            "SEGUNDA CÂMARA JULGADORA",
            "DÉCIMA SEGUNDA CÂMARA\n                                     JULGADORA",
        );
        assert!(documento(&l, &t, None, &quebrada).is_ok());
        let municipal = PDF.replace("SEGUNDA CÂMARA JULGADORA", "CÂMARA MUNICIPAL");
        assert!(documento(&l, &t, None, &municipal).is_err());
        // Sem ementa em lugar nenhum: erro.
        let sem_ementa = PDF.replace("Ementa:", "Resumo:");
        assert!(documento(&l, &t, None, &sem_ementa).is_err());
    }

    #[test]
    fn o_documento_fisico_traz_os_dados_da_grade() {
        let l = linha("ESPECIAL", "26251", "3107964-7", "ICMS – Crédito indevido.");
        let (h, resumo, corpo) =
            so_ementa(&l, &titulo(&l), "ICMS – Crédito indevido.", AVISO_FISICO);
        assert_eq!(h.ementa, "ICMS – Crédito indevido.");
        assert_eq!(resumo.as_deref(), Some("ICMS – Crédito indevido."));
        assert!(corpo.contains("Processo: 26251/2017\nAIIM: 3107964-7\nRecurso: RECURSO ESPECIAL"));
        assert!(corpo.ends_with("só no PDF digitalizado da consulta do TIT."));
        assert!(h.link.ends_with("&processo=26251"));
    }

    /// O cabeçalho corta a ementa num espaço, que pode ser o de dentro de um número ou o de uma marca.
    #[test]
    fn o_numero_sai_antes_do_corte_da_ementa() {
        let l = linha("ORDINARIO", "4103484", "4103484-3", "");
        let pdf = PDF.replacen(
            "5 acusações",
            "CPF 111.444.777-35 e CPF 529.982.247-25 em 5 acusações",
            1,
        );
        for (antes, fim) in [(282, " CPF [CPF 1] e…"), (290, " CPF…")] {
            let antes = "A".repeat(antes);
            let ementa = format!("{antes} CPF 529.982.247 - 25 e CNPJ 11.222.333/0001-81.");
            let do_pdf = documento(&l, &titulo(&l), Some(&ementa), &pdf).unwrap();
            let da_grade = so_ementa(&l, &titulo(&l), &ementa, "CPF 529.982.247-25");
            assert!(
                do_pdf
                    .2
                    .contains("por CPF [CPF 2] e CPF [CPF 1] em 5 acusações"),
                "{}",
                do_pdf.2
            );
            assert!(da_grade.2.ends_with("CPF [CPF 1]"));
            for (h, resumo, _) in [do_pdf, da_grade] {
                assert_eq!(h.ementa, format!("{antes}{fim}"));
                assert_eq!(
                    resumo.unwrap(),
                    format!("{antes} CPF [CPF 1] e CNPJ [CNPJ 1].")
                );
            }
        }
    }

    #[test]
    fn a_ementa_curta_corta_no_fim_de_frase() {
        assert_eq!(ementa_curta("ICMS. Curta."), "ICMS. Curta.");
        let frase = "A".repeat(150);
        let longa = format!("{frase}. {}", "palavra ".repeat(40));
        assert_eq!(ementa_curta(&longa), format!("{frase}."));
        // O ponto cedo demais (`ICMS.`) não serve: corta na palavra, com reticências.
        let cedo = format!("ICMS. {}", "palavra ".repeat(60));
        let c = ementa_curta(&cedo);
        assert!(c.ends_with("palavra…") && c.chars().count() <= EMENTA_CURTA + 1);
        // Exatamente no limite fica inteira.
        let limite = "x".repeat(EMENTA_CURTA);
        assert_eq!(ementa_curta(&limite), limite);
    }

    #[test]
    fn o_cookie_da_sessao_sai_do_set_cookie() {
        assert_eq!(
            cookie("ASP.NET_SessionId=fkfinqby; path=/; HttpOnly; SameSite=Lax"),
            Some(("ASP.NET_SessionId".into(), "fkfinqby".into()))
        );
        assert_eq!(cookie("sem-igual; path=/"), None);
    }

    #[test]
    fn datas_e_janelas() {
        assert_eq!(data_civil(0), (1970, 1, 1));
        assert_eq!(data_civil(20_794), (2026, 12, 7));
        assert_eq!(data_civil(11_016), (2000, 2, 29));
        assert_eq!(recuar((2026, 2), 2), (2025, 12));
        assert_eq!(recuar((2026, 12), 2), (2026, 10));
        assert_eq!(
            meses((2025, 11), (2026, 2)),
            [(2025, 11), (2025, 12), (2026, 1), (2026, 2)]
        );
        assert_eq!(meses((2020, 1), (2026, 12)).len(), 84);
        assert_eq!(ultimo_dia(2100, 2), 28);
        assert_eq!(ultimo_dia(2000, 2), 29);
        let args: Vec<String> = ["acordaos", "--desde", "2020-01"].map(String::from).into();
        assert_eq!(valor(&args, "--desde").as_deref(), Some("2020-01"));
        let args: Vec<String> = ["acordaos", "--desde=2021-03"].map(String::from).into();
        assert_eq!(valor(&args, "--desde").as_deref(), Some("2021-03"));
        assert_eq!(mes_de("2020-01").unwrap(), (2020, 1));
        assert!(mes_de("2020-13").is_err() && mes_de("2020").is_err());
    }
}
