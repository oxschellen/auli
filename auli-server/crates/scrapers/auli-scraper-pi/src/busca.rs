//! busca — a busca do Portal da Legislação da SEFAZ/PI (`/vivisimo/cgi-bin/query-meta`), a fonte dos acórdãos do TARF
//! (`acordaos.rs`) e dos pareceres da UNATRI (`consultas.rs`). Estudo: `docs/ESTUDO-PI-Consultas-Acordaos.md`.
//!
//! JANELAS (D-TARFPI-2, D-PICON-2) — um GET por janela de datas de publicação, com até [`TETO`] resultados numa página
//! só. A janela que diz ter mais do que mostra é partida ao meio, por meses. As janelas vão sempre à rede, inteiras (a
//! lição do SC, PR #248): o portal recebe documentos antigos com atraso. A API JSON do portal pede credencial e não é
//! usada.
//!
//! CACHE (D-TARFPI-11) — o texto de cada PDF, pelo número da pasta no endereço, que não se repete; o PDF não é guardado.

use std::collections::HashSet;
use std::sync::LazyLock;
use std::thread::sleep;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use anyhow::{Context, Result, anyhow, bail};
use regex::Regex;
use scraper::{ElementRef, Html, Selector};

use auli_scraper_kit::{cache, clean, pdf};

const BUSCA: &str =
    "https://portaldalegislacao.sefaz.pi.gov.br/vivisimo/cgi-bin/query-meta?v%3Aproject=Legislacao";
const PASTAS: &str = "https://portaldalegislacao.sefaz.pi.gov.br/Arquivos/ARQUIVOS_CHRONUS/ARQUIVO_PRINCIPAL_LEGISLACAO";
/// O máximo de resultados que a busca mostra, mesmo paginando.
const TETO: usize = 200;
/// Antes de cada pedido (D-FROTA-ROBOTS).
const CORTESIA: Duration = Duration::from_secs(1);
const TENTATIVAS: u32 = 3;
/// A espera antes da 2ª tentativa; dobra na 3ª.
const ESPERA: Duration = Duration::from_secs(5);
/// O maior PDF da medição tem 19 MB.
const LIMITE: u64 = 100 * 1024 * 1024;
/// O que o cache guarda do PDF sem texto nenhum: o arquivo vazio contaria como ausente.
const SEM_TEXTO: &str = "(PDF sem texto)";

/// De onde vêm as páginas e os PDFs: a rede (com o cache gravado) ou, no `--usecache`, só o cache de `kind`.
pub struct Fonte<'a> {
    agente: Option<ureq::Agent>,
    data_dir: &'a str,
    kind: &'a str,
}

/// Um resultado da busca.
#[derive(Clone, Debug, PartialEq)]
pub struct Entrada {
    pub numero: u32,
    pub ano: u32,
    /// "Acórdão n. 159/2020 - EMPRESA FICTÍCIA LTDA".
    pub titulo: String,
    /// O endereço do PDF; há decisões sem arquivo.
    pub url: Option<String>,
    /// `AAAA/MM/DD`.
    pub publicacao: String,
    /// Num parágrafo só; vazia em 3 acórdãos.
    pub ementa: String,
}

/// Os meses de uma janela, o primeiro e o último, contados do ano 0 (`ano * 12 + mês - 1`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Janela(u32, u32);

impl Janela {
    /// De 1º de janeiro de `de` a 31 de dezembro de `ate`.
    pub fn anos(de: u32, ate: u32) -> Self {
        Janela(de * 12, ate * 12 + 11)
    }

    /// As janelas de 4 meses que cobrem esta.
    pub fn quadrimestres(self) -> Vec<Self> {
        (self.0..=self.1)
            .step_by(4)
            .map(|m| Janela(m, self.1.min(m + 3)))
            .collect()
    }

    fn metades(self) -> Option<[Self; 2]> {
        let meio = (self.0 + self.1) / 2;
        (self.0 < self.1).then_some([Janela(self.0, meio), Janela(meio + 1, self.1)])
    }

    /// "2023-01-01..2023-02-28".
    fn intervalo(self) -> String {
        let (a, m) = (self.1 / 12, self.1 % 12 + 1);
        let ultimo = match m {
            2 if a.is_multiple_of(4) => 29, // vale até 2099
            2 => 28,
            4 | 6 | 9 | 11 => 30,
            _ => 31,
        };
        format!(
            "{}-{:02}-01..{a}-{m:02}-{ultimo}",
            self.0 / 12,
            self.0 % 12 + 1
        )
    }
}

/// O ano de hoje, em UTC.
pub fn ano_corrente() -> u32 {
    let dias = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_secs() / 86_400);
    ano_do_dia(dias)
}

/// O ano do dia `dias`, contado de 01/01/1970.
fn ano_do_dia(mut dias: u64) -> u32 {
    let mut ano = 1970;
    loop {
        let n = if ano % 4 == 0 { 366 } else { 365 }; // vale até 2099
        if dias < n {
            return ano;
        }
        dias -= n;
        ano += 1;
    }
}

/// `texto` com percent-encoding.
fn codificado(texto: &str) -> String {
    let mut s = String::new();
    for b in texto.bytes() {
        if b.is_ascii_alphanumeric() || b"-._~".contains(&b) {
            s.push(b as char);
        } else {
            s.push_str(&format!("%{b:02X}"));
        }
    }
    s
}

/// O endereço da busca, para o navegador (10 por página) ou, com `todos`, para a coleta ([`TETO`] numa página só: os dois
/// parâmetros juntos).
pub fn url_da_busca(consulta: &str, todos: bool) -> String {
    let quantos = if todos {
        format!("&num={TETO}&render.list-show={TETO}")
    } else {
        String::new()
    };
    format!("{BUSCA}{quantos}&query={}", codificado(consulta))
}

fn url_da_janela(tipo: &str, janela: Janela, todos: bool) -> String {
    url_da_busca(
        &format!("tipo:{tipo} AND data_publicacao:[{}]", janela.intervalo()),
        todos,
    )
}

impl<'a> Fonte<'a> {
    pub fn nova(data_dir: &'a str, kind: &'a str, use_cache: bool) -> Self {
        let agente = (!use_cache)
            .then(|| auli_scraper_kit::build_agent(crate::UA, Some(Duration::from_secs(120))));
        Fonte {
            agente,
            data_dir,
            kind,
        }
    }

    /// Os bytes de um GET: 1 s antes de cada pedido, um por vez, 3 tentativas.
    fn baixar(agente: &ureq::Agent, url: &str) -> Result<Vec<u8>> {
        println!("Fetching: {url}");
        let mut espera = ESPERA;
        let mut ultimo = anyhow!("sem tentativa");
        for tentativa in 1..=TENTATIVAS {
            sleep(CORTESIA);
            match agente
                .get(url)
                .call()
                .and_then(|mut r| r.body_mut().with_config().limit(LIMITE).read_to_vec())
            {
                Ok(b) if !b.is_empty() => return Ok(b),
                Ok(_) => ultimo = anyhow!("resposta vazia"),
                Err(e) => ultimo = anyhow!(e),
            }
            if tentativa < TENTATIVAS {
                eprintln!("⚠️  tentativa {tentativa} falhou ({ultimo}); de novo em {espera:?}");
                sleep(espera);
                espera *= 2;
            }
        }
        Err(ultimo.context(format!("{TENTATIVAS} tentativas falharam")))
    }

    fn do_cache(&self, chave: &str) -> Result<String> {
        cache::read(self.data_dir, self.kind, chave)
            .with_context(|| format!("cache miss para {chave} (modo --usecache, sem rede)"))
    }

    /// Uma página da busca, sempre da rede fora do `--usecache`: (o total que ela diz, os resultados que mostra). A página
    /// que não é da busca (erro ou desafio com 200) é erro, e não vai para o cache.
    fn pagina(&self, url: &str) -> Result<(usize, Vec<Result<Entrada, String>>)> {
        let Some(agente) = &self.agente else {
            return ler_pagina(&self.do_cache(url)?).with_context(|| url.to_string());
        };
        let html = String::from_utf8(Self::baixar(agente, url)?)
            .with_context(|| format!("{url}: a página não está em UTF-8"))?;
        let lida = ler_pagina(&html).with_context(|| url.to_string())?;
        cache::write(self.data_dir, self.kind, url, &html);
        Ok(lida)
    }

    /// Todos os resultados de `tipo` nas janelas; o `Err` é o título que não se lê. Erro se uma janela não mostra todos os
    /// que diz ter, e já não dá para partir.
    pub fn listar(&self, tipo: &str, janelas: Vec<Janela>) -> Result<Vec<Result<Entrada, String>>> {
        let lista = percorrer(janelas, |j| self.pagina(&url_da_janela(tipo, j, true)))?;
        let n = repetidos(&lista);
        if n > 0 {
            println!("⚠️  a busca repetiu {n} PDF(s): outros podem ter faltado; rode de novo");
        }
        Ok(lista)
    }

    /// Quantos resultados a busca diz ter na janela inteira, para conferir a soma das janelas.
    pub fn total(&self, tipo: &str, janela: Janela) -> Result<usize> {
        Ok(self.pagina(&url_da_janela(tipo, janela, false))?.0)
    }

    /// O texto do PDF: do cache, se já veio; senão da rede.
    pub fn texto_do_pdf(&self, url: &str) -> Result<String> {
        let chave = chave_do_pdf(url)?;
        let Some(agente) = &self.agente else {
            return self.do_cache(&chave);
        };
        if let Some(t) = cache::read(self.data_dir, self.kind, &chave) {
            return Ok(t);
        }
        let bytes = Self::baixar(agente, url)?;
        conferir_pdf(&bytes)?;
        let mut texto = pdf::extrair(&bytes)?.texto;
        if texto.trim().is_empty() {
            texto = SEM_TEXTO.to_string();
        }
        cache::write(self.data_dir, self.kind, &chave, &texto);
        Ok(texto)
    }
}

/// Só o PDF inteiro vai para o cache; o resto é falha, que a próxima rodada tenta de novo. O que não é PDF é erro ou desafio
/// com 200; do PDF cortado no meio o `pdftotext` ainda tiraria um texto, e ele ficaria no cache como se fosse bom.
fn conferir_pdf(bytes: &[u8]) -> Result<()> {
    if !bytes.starts_with(b"%PDF") {
        bail!("a resposta não é um PDF");
    }
    let fim = &bytes[bytes.len().saturating_sub(2048)..];
    if !fim.windows(5).any(|w| w == b"%%EOF") {
        bail!("o PDF veio cortado");
    }
    Ok(())
}

/// A chave do PDF no cache: o endereço até o número da pasta (D-TARFPI-11).
fn chave_do_pdf(url: &str) -> Result<String> {
    let pasta = pasta(url).ok_or_else(|| anyhow!("endereço sem o número da pasta"))?;
    Ok(format!("{PASTAS}/{pasta}"))
}

/// O número da pasta no endereço do PDF.
pub fn pasta(url: &str) -> Option<u32> {
    static PASTA: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"/ARQUIVO_PRINCIPAL_LEGISLACAO/(\d+)/").unwrap());
    PASTA.captures(url)?[1].parse().ok()
}

type Pagina = (usize, Vec<Result<Entrada, String>>);

fn percorrer(
    janelas: Vec<Janela>,
    pagina: impl Fn(Janela) -> Result<Pagina>,
) -> Result<Vec<Result<Entrada, String>>> {
    let mut out = Vec::new();
    let mut fila: Vec<Janela> = janelas.into_iter().rev().collect();
    while let Some(j) = fila.pop() {
        let (total, entradas) = pagina(j)?;
        if entradas.len() == total {
            out.extend(entradas);
        } else if let Some([a, b]) = j.metades() {
            fila.extend([b, a]);
        } else {
            bail!(
                "a busca diz ter {total} resultados em {} e mostra {}",
                j.intervalo(),
                entradas.len()
            );
        }
    }
    Ok(out)
}

/// Quantos PDFs vieram mais de uma vez na lista. Cada pasta é de um documento só: a repetida ocupa, na conta da janela, o
/// lugar de outro que não veio.
fn repetidos(lista: &[Result<Entrada, String>]) -> usize {
    let mut vistas = HashSet::new();
    lista
        .iter()
        .filter_map(|e| e.as_ref().ok()?.url.as_deref().and_then(pasta))
        .filter(|p| !vistas.insert(*p))
        .count()
}

/// Lê uma página da busca: o total ("Resultados 1-128 de cerca de 128") e cada resultado.
fn ler_pagina(html: &str) -> Result<Pagina> {
    static TOTAL: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"de cerca de\s+([\d.,]+)").unwrap());
    let sel = |s: &str| Selector::parse(s).expect("seletor fixo");
    let doc = Html::parse_document(html);
    let detalhe = doc
        .select(&sel("#search-details"))
        .next()
        .map(texto_de)
        .unwrap_or_default();
    let total = if let Some(c) = TOTAL.captures(&detalhe) {
        c[1].replace([',', '.'], "").parse()?
    } else if detalhe.contains("Nenhum resultado") {
        0
    } else {
        bail!("a resposta não é uma página da busca");
    };
    let titulo = sel(".field-titulo a.title");
    let entradas = doc
        .select(&sel("li.document"))
        .map(|li| {
            let campo = |nome: &str| {
                li.select(&sel(&format!(".field-{nome} .value")))
                    .next()
                    .map(texto_de)
                    .unwrap_or_default()
            };
            let a = li.select(&titulo).next().ok_or("resultado sem título")?;
            let titulo = texto_de(a);
            let (numero, ano) =
                numero_do_titulo(&titulo).ok_or(format!("título fora do formato: {titulo}"))?;
            Ok(Entrada {
                numero,
                ano,
                titulo,
                url: a
                    .value()
                    .attr("href")
                    .filter(|h| !h.is_empty())
                    .map(str::to_string),
                publicacao: campo("data_publicacao"),
                ementa: campo("ementa"),
            })
        })
        .collect();
    Ok((total, entradas))
}

fn texto_de(el: ElementRef) -> String {
    clean(&el.text().collect::<String>())
}

/// "Acórdão n. 159/2020 - …", "Acórdão n. 204 /2021", "Acórdão n. 258//2021", "Acórdão n. 125/25", "Consulta n. 4/2025".
fn numero_do_titulo(titulo: &str) -> Option<(u32, u32)> {
    static NUMERO: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"^(?:Acórdão|Consulta)\s+n\.?\s*(\d{1,4})\s*/+\s*(\d{4}|\d{2})\b").unwrap()
    });
    let c = NUMERO.captures(titulo)?;
    let ano: u32 = c[2].parse().ok()?;
    Some((c[1].parse().ok()?, if ano < 100 { 2000 + ano } else { ano }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;

    // Cinco resultados no formato da busca, com os nomes e os números trocados por fictícios.
    const PAGINA: &str = include_str!("../tests/fixtures/pi-busca-pagina.html");

    fn entrada(n: u32) -> Result<Entrada, String> {
        Ok(Entrada {
            numero: n,
            ano: 2023,
            titulo: format!("Acórdão n. {n}/2023 - X"),
            url: None,
            publicacao: "2023/01/02".into(),
            ementa: String::new(),
        })
    }

    #[test]
    fn as_janelas_cobrem_o_periodo_sem_buraco_nem_sobra() {
        let js = Janela::anos(2020, 2026).quadrimestres();
        assert_eq!(js.len(), 21);
        assert_eq!(js[0].intervalo(), "2020-01-01..2020-04-30");
        assert_eq!(js[1].intervalo(), "2020-05-01..2020-08-31");
        assert_eq!(js[20].intervalo(), "2026-09-01..2026-12-31");
        assert!(js.windows(2).all(|p| p[0].1 + 1 == p[1].0));
        assert_eq!(
            Janela::anos(2020, 2026).intervalo(),
            "2020-01-01..2026-12-31"
        );
    }

    #[test]
    fn a_janela_parte_ao_meio_por_meses() {
        let [a, b] = Janela::anos(2023, 2023).quadrimestres()[0]
            .metades()
            .unwrap();
        assert_eq!(a.intervalo(), "2023-01-01..2023-02-28");
        assert_eq!(b.intervalo(), "2023-03-01..2023-04-30");
        assert_eq!(a.metades().unwrap()[1].metades(), None);
        assert_eq!(
            Janela(2024 * 12 + 1, 2024 * 12 + 1).intervalo(),
            "2024-02-01..2024-02-29"
        );
    }

    #[test]
    fn a_janela_que_passa_do_teto_e_partida_e_a_ordem_fica() {
        let pedidas = RefCell::new(Vec::new());
        let r = percorrer(Janela::anos(2023, 2023).quadrimestres(), |j| {
            pedidas.borrow_mut().push(j.intervalo());
            Ok(match j.intervalo().as_str() {
                "2023-01-01..2023-04-30" => (211, (0..200).map(entrada).collect()),
                "2023-01-01..2023-02-28" => (1, vec![entrada(1)]),
                "2023-03-01..2023-04-30" => (2, vec![entrada(2), entrada(3)]),
                "2023-05-01..2023-08-31" => (1, vec![entrada(4)]),
                _ => (0, vec![]),
            })
        })
        .unwrap();
        let ns: Vec<u32> = r.into_iter().map(|e| e.unwrap().numero).collect();
        assert_eq!(ns, [1, 2, 3, 4]);
        assert_eq!(pedidas.borrow().len(), 5);
    }

    #[test]
    fn a_janela_que_nao_mostra_o_que_diz_ter_e_erro() {
        let j = Janela::anos(2023, 2023);
        let e = percorrer(vec![j], |_| Ok((3, vec![entrada(1)]))).unwrap_err();
        assert!(e.to_string().contains("diz ter 3 resultados"), "{e}");
        // Um mês só com mais do que o teto: não há como partir.
        assert!(percorrer(vec![Janela(24_276, 24_276)], |_| Ok((201, vec![]))).is_err());
    }

    #[test]
    fn le_os_resultados_da_pagina() {
        let (total, es) = ler_pagina(PAGINA).unwrap();
        assert_eq!((total, es.len()), (5, 5));
        let a = es[0].as_ref().unwrap();
        assert_eq!((a.numero, a.ano), (922, 2020));
        assert_eq!(a.titulo, "Acórdão n. 922/2020 - FULANA & CIA LTDA");
        assert!(
            a.url
                .as_ref()
                .unwrap()
                .contains("/95496/ACORDAO_922-2020_FULANA_&_CIA")
        );
        assert_eq!(a.publicacao, "2020/03/17");
        assert!(a.ementa.starts_with("ICMS. OBRIGAÇÃO"), "{}", a.ementa);
        assert!(a.ementa.contains("REGISTRO. I. Recurso"), "{}", a.ementa);
        let chaves: Vec<_> = es[..4].iter().map(|e| e.as_ref().unwrap()).collect();
        assert_eq!((chaves[1].numero, chaves[1].ano), (904, 2021));
        assert_eq!((chaves[2].numero, chaves[2].ano), (925, 2025));
        assert_eq!(chaves[2].url, None);
        assert_eq!((chaves[3].numero, chaves[3].ano), (958, 2021));
        assert_eq!(chaves[3].ementa, "");
        assert!(es[4].as_ref().unwrap_err().contains("fora do formato"));
    }

    #[test]
    fn o_total_e_a_pagina_que_nao_e_da_busca() {
        let com = |d: &str| ler_pagina(&format!("<div id=\"search-details\">{d}</div>"));
        let r = com(
            "Resultados <strong>1</strong>-<strong>10</strong> de cerca de <strong>2,177</strong>",
        );
        assert_eq!(r.unwrap().0, 2177);
        assert_eq!(
            com("Nenhum resultado foi encontrado para sua busca.")
                .unwrap()
                .0,
            0
        );
        assert!(ler_pagina("<html><h1>Manutenção</h1></html>").is_err());
    }

    #[test]
    fn os_enderecos_da_busca() {
        let j = Janela::anos(2023, 2023).quadrimestres()[0];
        assert_eq!(
            url_da_janela("Acórdão", j, true),
            "https://portaldalegislacao.sefaz.pi.gov.br/vivisimo/cgi-bin/query-meta?v%3Aproject=Legislacao\
             &num=200&render.list-show=200&query=tipo%3AAc%C3%B3rd%C3%A3o%20AND%20data_publicacao%3A%5B\
             2023-01-01..2023-04-30%5D"
        );
        assert!(!url_da_janela("Consulta", j, false).contains("num="));
    }

    #[test]
    fn a_chave_do_pdf_e_a_pasta() {
        let url = format!("{PASTAS}/95496/ACORDAO_922-2020_FULANA.pdf");
        assert_eq!(chave_do_pdf(&url).unwrap(), format!("{PASTAS}/95496"));
        assert!(chave_do_pdf("https://exemplo.invalid/a.pdf").is_err());
    }

    #[test]
    fn so_o_pdf_inteiro_vai_para_o_cache() {
        let pdf = [b"%PDF-1.7\n".as_slice(), &[b'x'; 5000], b"\n%%EOF\n"].concat();
        assert!(conferir_pdf(&pdf).is_ok());
        assert!(conferir_pdf(&pdf[..4000]).is_err());
        assert!(conferir_pdf(b"<html>%%EOF</html>").is_err());
        // O PDF assinado tem mais de um fim: o do começo não vale.
        let assinado = [b"%PDF-1.7\n%%EOF\n".as_slice(), &[b'x'; 5000]].concat();
        assert!(conferir_pdf(&assinado).is_err());
    }

    #[test]
    fn o_pdf_repetido_na_lista_e_contado() {
        let com = |n: u32, p: u32| {
            entrada(n).map(|e| Entrada {
                url: Some(format!("{PASTAS}/{p}/A.pdf")),
                ..e
            })
        };
        assert_eq!(
            repetidos(&[com(1, 10), com(2, 20), entrada(3), entrada(3)]),
            0
        );
        assert_eq!(repetidos(&[com(1, 10), com(2, 20), com(1, 10)]), 1);
    }

    #[test]
    fn o_ano_do_dia() {
        assert_eq!(ano_do_dia(0), 1970);
        assert_eq!(ano_do_dia(20_818), 2026); // 31/12/2026
        assert_eq!(ano_do_dia(20_819), 2027);
    }
}
