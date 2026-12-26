//! biblioteca — a leitura das bibliotecas de documentos do SharePoint 2013 do `legislacaoonline.sefaz.se.gov.br`, comum
//! aos acórdãos e às consultas (D-CCSE-2, D-SECON-2; `docs/ESTUDO-SE-Consultas-Acordaos.md` §3).
//!
//! A LISTA — a página `Forms/AllItems.aspx` com `RootFolder=*` (todas as pastas numa lista só), só os PDFs, do maior ID
//! para o menor, 30 por página. O link da próxima página vem no `onclick` da paginação, com o `p_ID` igual ao ID da última
//! linha; na última página ele não vem. O `/_api` do SharePoint responde 401 ao visitante e não é usado.
//!
//! O CACHE — da lista, guarda-se uma linha por arquivo, e só depois de lida até o fim (cada página tem 128 KB); de cada
//! PDF, o texto (`pdftotext -layout`), não o arquivo.

use std::sync::LazyLock;
use std::thread::sleep;
use std::time::Duration;

use anyhow::{Context, Result, anyhow, bail};
use regex::Regex;
use scraper::{Html, Selector};

use auli_scraper_kit::{cache, clean, decode_entities, pdf};

pub const HOST: &str = "https://legislacaoonline.sefaz.se.gov.br";
/// Todas as pastas, só os PDFs, o ID maior primeiro.
const VISAO: &str = "/Forms/AllItems.aspx?RootFolder=*&FilterField1=DocIcon&FilterValue1=pdf&SortField=ID&SortDir=Desc";
/// A chave da lista no cache.
const LISTA: &str = "lista";
/// Antes de cada pedido (D-FROTA-ROBOTS).
const CORTESIA: Duration = Duration::from_secs(1);
const TENTATIVAS: u32 = 3;
/// A espera antes da 2ª tentativa; dobra na 3ª.
const ESPERA: Duration = Duration::from_secs(5);
/// Nenhuma das duas bibliotecas passa de 226 páginas de 2019 para cá (25/12/2026).
const MAX_PAGINAS: usize = 1_000;

/// Um PDF da biblioteca.
#[derive(Debug, Clone, PartialEq)]
pub struct Arquivo {
    /// O ID do SharePoint, que só cresce.
    pub id: u32,
    /// `/Conselho de Contribuinte/Pleno/2025/03/201404365.pdf`.
    pub caminho: String,
    /// A coluna do número, digitada à mão ("202530041", "16-2026").
    pub numero: String,
    /// O ano em que o arquivo entrou no site; só a lista dos acórdãos tem a coluna.
    pub criado: Option<u32>,
}

impl Arquivo {
    pub fn nome(&self) -> &str {
        self.caminho.rsplit('/').next().unwrap_or_default()
    }

    /// O endereço do PDF: o caminho com percent-encoding (D-CCSE-11, D-SECON-9).
    pub fn url(&self) -> String {
        let mut url = String::from(HOST);
        for b in self.caminho.bytes() {
            if b.is_ascii_alphanumeric() || b"/-_.~".contains(&b) {
                url.push(b as char);
            } else {
                url.push_str(&format!("%{b:02X}"));
            }
        }
        url
    }
}

// ───────────────────────────── a lista ─────────────────────────────

/// A lista da `biblioteca` (o caminho dela, já codificado), página por página, até `parar` dizer que chega ou até a última
/// página. Erro se a 1ª vier sem linhas ou se faltar uma no meio.
pub fn listar(
    agente: &ureq::Agent,
    biblioteca: &str,
    parar: impl FnMut(&[Arquivo]) -> bool,
) -> Result<Vec<Arquivo>> {
    percorrer(
        &format!("{HOST}{biblioteca}{VISAO}"),
        |url| {
            String::from_utf8(baixar(agente, url)?).context("a página da lista não está em UTF-8")
        },
        parar,
    )
}

fn percorrer(
    primeira: &str,
    mut pagina: impl FnMut(&str) -> Result<String>,
    mut parar: impl FnMut(&[Arquivo]) -> bool,
) -> Result<Vec<Arquivo>> {
    let mut todos: Vec<Arquivo> = Vec::new();
    let mut url = primeira.to_string();
    for n in 1..=MAX_PAGINAS {
        let (arquivos, proxima) = ler_pagina(&pagina(&url)?)?;
        let Some(ultimo) = arquivos.last() else {
            bail!("a página {n} da lista veio sem nenhum arquivo: o SharePoint mudou? {url}");
        };
        // A ordem é o que dá sentido à parada: sem ela, a página dos conhecidos não diz nada das seguintes.
        let menor = todos.last().map_or(u32::MAX, |a| a.id);
        if arquivos[0].id >= menor || ultimo.id > arquivos[0].id {
            bail!("a página {n} da lista não segue a ordem do ID: {url}");
        }
        let chega = parar(&arquivos);
        todos.extend(arquivos);
        match proxima {
            Some(p) if !chega => url = p,
            _ => return Ok(todos),
        }
    }
    bail!("a lista passou de {MAX_PAGINAS} páginas: a paginação anda em círculo?");
}

/// Os arquivos de uma página e o endereço da próxima.
fn ler_pagina(html: &str) -> Result<(Vec<Arquivo>, Option<String>)> {
    static PROXIMA: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"RefreshPageTo\(event, &quot;(.*?)&quot;\)").unwrap());
    static LINHA: LazyLock<Selector> =
        LazyLock::new(|| Selector::parse("tr.ms-itmhover[iid]").unwrap());
    static CELULA: LazyLock<Selector> = LazyLock::new(|| Selector::parse("td").unwrap());
    static LINK: LazyLock<Selector> = LazyLock::new(|| Selector::parse("a[href^='/']").unwrap());
    let mut arquivos = Vec::new();
    for tr in Html::parse_document(html).select(&LINHA) {
        // "110,22985,0": a lista, o ID e o tipo (0 = arquivo).
        let iid = tr.value().attr("iid").unwrap_or_default();
        let id = iid
            .split(',')
            .nth(1)
            .and_then(|i| i.parse().ok())
            .ok_or_else(|| anyhow!("linha da lista com iid fora do formato: {iid:?}"))?;
        let caminho = tr
            .select(&LINK)
            .next()
            .and_then(|a| a.value().attr("href"))
            .ok_or_else(|| anyhow!("linha da lista sem o link do arquivo (ID {id})"))?;
        // A caixa de seleção, o ícone, o nome, o número; nos acórdãos, a homologação e a criação.
        let celulas: Vec<String> = tr
            .select(&CELULA)
            .map(|td| clean(&td.text().collect::<String>()))
            .collect();
        arquivos.push(Arquivo {
            id,
            caminho: caminho.to_string(),
            numero: celulas.get(3).cloned().unwrap_or_default(),
            criado: celulas.get(5).and_then(|c| ano_da_data(c)),
        });
    }
    let Some(ultimo) = arquivos.last() else {
        return Ok((arquivos, None));
    };
    // A página traz também o link da anterior.
    let marca = format!("&p_ID={}&", ultimo.id);
    let proxima = PROXIMA
        .captures_iter(html)
        .map(|c| decode_entities(&c[1]))
        .find(|p| p.contains("?Paged=TRUE&") && p.contains(&marca))
        .map(|p| format!("{HOST}{}", p.replace('{', "%7B").replace('}', "%7D")));
    Ok((arquivos, proxima))
}

/// "18/08/2026 09:20" → 2026.
fn ano_da_data(s: &str) -> Option<u32> {
    let data = s.split(' ').next()?;
    data.split('/').nth(2)?.parse().ok()
}

/// A lista guardada na última rodada, vazia se não há nenhuma.
pub fn lista_do_cache(data_dir: &str, kind: &str) -> Result<Vec<Arquivo>> {
    cache::read(data_dir, kind, LISTA)
        .unwrap_or_default()
        .lines()
        .map(|l| {
            let c: Vec<&str> = l.split('\t').collect();
            let [id, caminho, numero, criado] = c[..] else {
                bail!("linha estranha na lista do cache de {kind}: {l:?}");
            };
            Ok(Arquivo {
                id: id.parse()?,
                caminho: caminho.to_string(),
                numero: numero.to_string(),
                criado: criado.parse().ok(),
            })
        })
        .collect()
}

pub fn guardar_lista(data_dir: &str, kind: &str, arquivos: &[Arquivo]) {
    let linhas: Vec<String> = arquivos
        .iter()
        .map(|a| {
            let criado = a.criado.map_or(String::new(), |c| c.to_string());
            format!("{}\t{}\t{}\t{criado}", a.id, a.caminho, a.numero)
        })
        .collect();
    cache::write(data_dir, kind, LISTA, &linhas.join("\n"));
}

// ───────────────────────────── a rede ─────────────────────────────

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
    Err(anyhow!("{TENTATIVAS} tentativas falharam: {ultimo}"))
}

/// O texto de um PDF: do cache, se já veio; senão da rede, e o cache guarda só o texto.
pub fn texto_do_pdf(
    agente: Option<&ureq::Agent>,
    data_dir: &str,
    kind: &str,
    url: &str,
) -> Result<String> {
    if let Some(t) = cache::read(data_dir, kind, url) {
        return Ok(t);
    }
    let Some(agente) = agente else {
        bail!("cache miss (modo --usecache, sem rede)");
    };
    let bytes = baixar(agente, url)?;
    // O que não é PDF é página de erro com 200: falha, que a próxima rodada tenta de novo.
    if !bytes.starts_with(b"%PDF") {
        bail!("a resposta não é um PDF");
    }
    let texto = pdf::extrair(&bytes)?.texto;
    cache::write(data_dir, kind, url, &texto);
    Ok(texto)
}

/// O caminho e o motivo de cada PDF que não se leu.
pub type Falhas = Vec<(String, String)>;

/// Lê os PDFs de `arquivos`, um por vez. Devolve os textos e as falhas (o caminho e o motivo). Para com
/// [`MAX_FALHAS_SEGUIDAS`] em sequência: o portal caiu, e o que já veio está no cache.
pub fn textos(
    arquivos: &[Arquivo],
    texto: impl Fn(&str) -> Result<String>,
) -> Result<(Vec<(&Arquivo, String)>, Falhas)> {
    let (mut lidos, mut falhas) = (Vec::new(), Vec::new());
    let mut seguidas = 0;
    for (i, a) in arquivos.iter().enumerate() {
        match texto(&a.url()) {
            Ok(t) => {
                seguidas = 0;
                lidos.push((a, t));
            }
            Err(e) => {
                falhas.push((a.caminho.clone(), format!("{e:#}")));
                seguidas += 1;
                if seguidas == MAX_FALHAS_SEGUIDAS {
                    mostrar("❌", &falhas);
                    bail!(
                        "{MAX_FALHAS_SEGUIDAS} PDFs falharam em sequência: nada foi gravado. O texto dos que já vieram \
                         está no cache, e a próxima rodada continua dele"
                    );
                }
            }
        }
        if (i + 1) % 500 == 0 {
            println!("  … {}/{}", i + 1, arquivos.len());
        }
    }
    Ok((lidos, falhas))
}

const MAX_FALHAS_SEGUIDAS: usize = 5;

pub fn mostrar(marca: &str, itens: &[(String, String)]) {
    for (caminho, motivo) in itens {
        eprintln!("{marca} {caminho}: {motivo}");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const PAGINA: &str = include_str!("../tests/fixtures/se-lista.html");

    /// Uma página só com as linhas destes IDs, e com o link da próxima se `proxima`.
    fn pagina(ids: &[u32], proxima: bool) -> String {
        let linhas: String = ids
            .iter()
            .map(|id| {
                format!(r#"<tr class="ms-itmhover" iid="1,{id},0"><td><a href="/B/{id}.pdf">x</a></td></tr>"#)
            })
            .collect();
        let link = ids.last().filter(|_| proxima).map_or(String::new(), |id| {
            format!(r#"<a onclick="RefreshPageTo(event, &quot;/B/Forms/AllItems.aspx?Paged=TRUE&amp;p_ID={id}&amp;X=1&quot;);">"#)
        });
        format!("<table>{linhas}</table>{link}")
    }

    fn ids(arquivos: &[Arquivo]) -> Vec<u32> {
        arquivos.iter().map(|a| a.id).collect()
    }

    #[test]
    fn a_pagina_da_lista_traz_os_arquivos_e_o_link_da_proxima_e_nao_o_da_anterior() {
        let (arquivos, proxima) = ler_pagina(PAGINA).unwrap();
        assert_eq!(ids(&arquivos), [9002, 9001]);
        assert_eq!(
            arquivos[1],
            Arquivo {
                id: 9001,
                caminho: "/Conselho de Contribuinte/Pleno/2019/12/2019000001.pdf".into(),
                numero: "201930001".into(),
                // A criação, e não a modificação, que é de 2020.
                criado: Some(2019),
            }
        );
        let proxima = proxima.unwrap();
        assert!(proxima.starts_with(
            "https://legislacaoonline.sefaz.se.gov.br/Conselho%20de%20Contribuinte/Forms/AllItems.aspx?Paged=TRUE&p_Sort"
        ));
        assert!(proxima.contains("&p_ID=9001&"));
        assert!(proxima.ends_with("View=%7B7CC80FEF-F487-434A-B458-282323396855%7D"));
    }

    #[test]
    fn o_endereco_do_pdf_e_codificado_e_o_nome_e_o_do_arquivo() {
        let (arquivos, _) = ler_pagina(PAGINA).unwrap();
        assert_eq!(
            arquivos[0].url(),
            "https://legislacaoonline.sefaz.se.gov.br/Conselho%20de%20Contribuinte/Primeira%20C%C3%A2mara/2020/08/2020000002.pdf"
        );
        assert_eq!(arquivos[0].nome(), "2020000002.pdf");
    }

    #[test]
    fn a_lista_segue_as_paginas_ate_a_ultima_ou_ate_parar() {
        let paginas = [
            pagina(&[9, 8], true),
            pagina(&[7, 5], true),
            pagina(&[2], false),
        ];
        let andar = |parar: &dyn Fn(&[Arquivo]) -> bool| {
            let mut urls = Vec::new();
            let l = percorrer(
                "a primeira",
                |u| {
                    urls.push(u.to_string());
                    Ok(paginas[urls.len() - 1].clone())
                },
                parar,
            )
            .unwrap();
            (ids(&l), urls)
        };
        let (todos, urls) = andar(&|_| false);
        assert_eq!(todos, [9, 8, 7, 5, 2]);
        assert_eq!(urls[0], "a primeira");
        assert!(urls[2].contains("p_ID=5&"));
        let (ate_o_7, urls) = andar(&|p| p[0].id == 7);
        assert_eq!(ate_o_7, [9, 8, 7, 5]);
        assert_eq!(urls.len(), 2);
    }

    #[test]
    fn a_pagina_sem_linhas_ou_fora_de_ordem_para_a_lista() {
        let erro = |paginas: Vec<String>| {
            let mut n = 0;
            percorrer(
                "a primeira",
                |_| {
                    n += 1;
                    Ok(paginas[n - 1].clone())
                },
                |_| false,
            )
            .unwrap_err()
            .to_string()
        };
        assert!(erro(vec!["<html>manutenção</html>".into()]).contains("sem nenhum arquivo"));
        assert!(erro(vec![pagina(&[9, 8], true), pagina(&[], false)]).contains("página 2"));
        assert!(erro(vec![pagina(&[9, 8], true), pagina(&[9, 8], true)]).contains("ordem do ID"));
        assert!(erro(vec![pagina(&[3, 8], false)]).contains("ordem do ID"));
    }

    #[test]
    fn a_lista_guardada_volta_igual() {
        let dir = std::env::temp_dir().join(format!("auli-se-lista-{}", std::process::id()));
        let dir = dir.to_str().unwrap();
        assert_eq!(lista_do_cache(dir, "acordaos").unwrap(), []);
        let (mut arquivos, _) = ler_pagina(PAGINA).unwrap();
        arquivos[1].criado = None;
        arquivos[1].numero = String::new();
        guardar_lista(dir, "acordaos", &arquivos);
        assert_eq!(lista_do_cache(dir, "acordaos").unwrap(), arquivos);
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn cinco_pdfs_seguidos_que_nao_baixam_param_a_rodada_e_um_solto_so_fica_para_depois() {
        let arquivos: Vec<Arquivo> = (0..12)
            .map(|id| Arquivo {
                id,
                caminho: format!("/B/{id}.pdf"),
                numero: String::new(),
                criado: None,
            })
            .collect();
        let falham = |quais: &'static [&'static str]| {
            textos(&arquivos, |url| {
                let n = url.rsplit('/').next().unwrap();
                if quais.contains(&n) {
                    bail!("fora do ar")
                } else {
                    Ok(n.to_string())
                }
            })
        };
        let (lidos, falhas) = falham(&["1.pdf", "2.pdf", "3.pdf", "4.pdf", "6.pdf"]).unwrap();
        assert_eq!((lidos.len(), falhas.len()), (7, 5));
        assert_eq!(
            falhas[4],
            ("/B/6.pdf".to_string(), "fora do ar".to_string())
        );
        assert!(falham(&["3.pdf", "4.pdf", "5.pdf", "6.pdf", "7.pdf"]).is_err());
    }
}
