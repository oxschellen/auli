//! O texto de um PDF pelo poppler, como processo: `pdftotext -layout` (o parágrafo começa recuado, o rodapé fica numa
//! linha, as páginas separadas por `\f`) e a data de criação pelo `pdfinfo -isodates`. As FAQs do PI e da BA
//! (`docs/faqs/ESTUDO-RO-PI-Faqs.md` §3.1, `docs/faqs/ESTUDO-BA-Faqs.md`). Quem coleta precisa do poppler-utils; os testes usam o
//! texto extraído como fixture.

use std::path::Path;
use std::process::Command;
use std::sync::atomic::{AtomicU32, Ordering};

use anyhow::{Context, Result, bail};

/// Um PDF lido.
#[derive(Debug, Clone, PartialEq)]
pub struct Pdf {
    pub texto: String,
    /// `(ano, mês)` da criação, quando o PDF a declara.
    pub criado: Option<(u32, u32)>,
}

static SEQ: AtomicU32 = AtomicU32::new(0);

/// O texto e a data de criação de um PDF. Erro se o poppler não está instalado ou não lê o arquivo.
pub fn extrair(pdf: &[u8]) -> Result<Pdf> {
    let caminho = temporario(pdf)?;
    let texto = rodar("pdftotext", &["-layout", "-enc", "UTF-8"], &caminho, true);
    let info = rodar("pdfinfo", &["-isodates"], &caminho, false);
    let _ = std::fs::remove_file(&caminho);
    Ok(Pdf {
        texto: texto?,
        criado: criado(&info?),
    })
}

/// O texto de um PDF em **duas colunas**, na ordem de leitura: em cada página, a coluna da esquerda
/// de cima para baixo e depois a da direita. Um parágrafo (bloco do poppler) por trecho, separados
/// por linha em branco; páginas separadas por `\f`.
///
/// Nem o `-layout` nem o modo sem ele servem: o `-layout` põe as colunas lado a lado na mesma linha,
/// e sem ele o poppler às vezes adianta o alto da coluna da direita para antes do fim da esquerda
/// (medido nas Publicações Eletrônicas do TAT/SC: o "Relatório" de um acórdão saía antes do
/// cabeçalho dele, no meio do anterior). Daí ler as coordenadas (`-bbox-layout`) e ordenar aqui.
/// `docs/ESTUDO-SC-TAT.md` §5.
pub fn texto_em_duas_colunas(pdf: &[u8]) -> Result<String> {
    Ok(ordenar_colunas(&caixas(pdf)?))
}

/// O texto de um PDF em duas colunas por **faixa** da página, uma linha por altura. A linha que
/// atravessa o meio da página (o título centrado) fecha a faixa de cima e abre outra, com as suas
/// duas colunas: no índice de assuntos das Resoluções de Consulta da SEFAZ-PE, a letra "T" no meio da
/// página separa o fim da letra "S", em duas colunas no alto, do começo da "T", em duas colunas
/// embaixo (`docs/ESTUDO-PE-Consultas-Acordaos.md` §4.2). E a linha é refeita das peças que o poppler
/// põe na mesma altura: no texto justificado, ele parte "INSUMOS PARA PRODUÇÃO OU" em quatro, em dois
/// blocos. Sem linha em branco entre os trechos. O TAT/SC fica no [`texto_em_duas_colunas`]: lá o
/// cabeçalho de seção no alto da página atravessa o meio e mudaria de lugar.
pub fn texto_em_faixas(pdf: &[u8]) -> Result<String> {
    Ok(ordenar_em_faixas(&caixas(pdf)?))
}

/// O XHTML do `pdftotext -bbox-layout`: as coordenadas de cada bloco, linha e palavra.
fn caixas(pdf: &[u8]) -> Result<String> {
    let caminho = temporario(pdf)?;
    let xhtml = rodar(
        "pdftotext",
        &["-bbox-layout", "-enc", "UTF-8"],
        &caminho,
        true,
    );
    let _ = std::fs::remove_file(&caminho);
    xhtml
}

/// Os endereços das anotações de link do PDF (`pdfinfo -url`), na ordem do arquivo, sem repetição. O índice das
/// Resoluções de Consulta da SEFAZ-PE é um PDF cujos links "Veja o inteiro teor" são a lista das resoluções
/// (`docs/ESTUDO-PE-Consultas-Acordaos.md` §4.1): o endereço não está no texto.
pub fn links(pdf: &[u8]) -> Result<Vec<String>> {
    let caminho = temporario(pdf)?;
    let saida = rodar("pdfinfo", &["-url"], &caminho, false);
    let _ = std::fs::remove_file(&caminho);
    Ok(urls(&saida?))
}

/// As URLs da tabela do `pdfinfo -url` ("Page  Type  URL", uma anotação por linha).
fn urls(tabela: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for l in tabela.lines().skip(1) {
        let mut campos = l.split_whitespace();
        let (Some(_pagina), Some(_tipo), Some(url)) = (campos.next(), campos.next(), campos.next())
        else {
            continue;
        };
        if !out.iter().any(|u| u == url) {
            out.push(url.to_string());
        }
    }
    out
}

/// O miolo puro de [`texto_em_duas_colunas`]: lê o XHTML do `-bbox-layout` e devolve o texto com os
/// blocos de cada página ordenados por (coluna, topo). A coluna é a do **centro** do bloco em relação
/// ao meio da página — um título centrado no alto da página cai numa delas no topo, que é onde ele
/// estava de qualquer jeito.
pub fn ordenar_colunas(xhtml: &str) -> String {
    let mut paginas: Vec<String> = Vec::new();
    for pagina in xhtml.split("<page ").skip(1) {
        let meio = attr(pagina, "width") / 2.0;
        let mut blocos: Vec<(bool, f64, String)> = Vec::new();
        for bloco in pagina.split("<block ").skip(1) {
            let (x0, x1, y0) = (
                attr(bloco, "xMin"),
                attr(bloco, "xMax"),
                attr(bloco, "yMin"),
            );
            let linhas: Vec<String> = bloco.split("<line ").skip(1).map(palavras).collect();
            blocos.push(((x0 + x1) / 2.0 >= meio, y0, linhas.join("\n")));
        }
        blocos.sort_by(|a, b| a.0.cmp(&b.0).then(a.1.total_cmp(&b.1)));
        paginas.push(
            blocos
                .into_iter()
                .map(|(_, _, t)| t)
                .collect::<Vec<_>>()
                .join("\n\n"),
        );
    }
    paginas.join("\n\u{c}")
}

/// O miolo puro de [`texto_em_faixas`]: as linhas do poppler de cada página ordenadas por (faixa,
/// coluna, topo), as da mesma altura juntas numa linha, da esquerda para a direita.
pub fn ordenar_em_faixas(xhtml: &str) -> String {
    let mut paginas: Vec<String> = Vec::new();
    for pagina in xhtml.split("<page ").skip(1) {
        let meio = attr(pagina, "width") / 2.0;
        let atravessa = |x0: f64, x1: f64| x0 < meio && x1 > meio;
        let pecas: Vec<(f64, f64, f64, String)> = pagina
            .split("<line ")
            .skip(1)
            .map(|l| {
                (
                    attr(l, "xMin"),
                    attr(l, "xMax"),
                    attr(l, "yMin"),
                    palavras(l),
                )
            })
            .collect();
        let cortes: Vec<f64> = pecas
            .iter()
            .filter(|p| atravessa(p.0, p.1))
            .map(|p| p.2)
            .collect();
        let mut ordem: Vec<(usize, bool, f64, f64, String)> = pecas
            .into_iter()
            .map(|(x0, x1, y0, t)| {
                let faixa = cortes.iter().filter(|&&c| c <= y0).count();
                let direita = !atravessa(x0, x1) && (x0 + x1) / 2.0 >= meio;
                (faixa, direita, y0, x0, t)
            })
            .collect();
        ordem.sort_by(|a, b| a.0.cmp(&b.0).then(a.1.cmp(&b.1)).then(a.2.total_cmp(&b.2)));
        // Uma linha por altura: a peça a menos de 2 pt do topo da 1ª peça da linha entra nela.
        let mut linhas: Vec<Vec<(f64, String)>> = Vec::new();
        let mut topo: Option<(usize, bool, f64)> = None;
        for (faixa, direita, y0, x0, t) in ordem {
            match (topo, linhas.last_mut()) {
                (Some((f, d, y)), Some(linha)) if f == faixa && d == direita && y0 - y < 2.0 => {
                    linha.push((x0, t))
                }
                _ => {
                    topo = Some((faixa, direita, y0));
                    linhas.push(vec![(x0, t)]);
                }
            }
        }
        paginas.push(
            linhas
                .into_iter()
                .map(|mut l| {
                    l.sort_by(|a, b| a.0.total_cmp(&b.0));
                    l.into_iter().map(|(_, t)| t).collect::<Vec<_>>().join(" ")
                })
                .collect::<Vec<_>>()
                .join("\n"),
        );
    }
    paginas.join("\n\u{c}")
}

/// O número de um atributo da 1ª tag do trecho (`xMin="28.5"`); 0 se falta.
fn attr(tag: &str, nome: &str) -> f64 {
    let chave = format!("{nome}=\"");
    tag.find(&chave)
        .and_then(|i| {
            let resto = &tag[i + chave.len()..];
            resto[..resto.find('"')?].parse().ok()
        })
        .unwrap_or(0.0)
}

/// As palavras de uma linha do `-bbox-layout`, separadas por espaço.
fn palavras(linha: &str) -> String {
    linha
        .split("<word ")
        .skip(1)
        .filter_map(|w| {
            let ini = w.find('>')? + 1;
            let fim = w.find("</word>")?;
            Some(desescapar(&w[ini..fim]))
        })
        .collect::<Vec<_>>()
        .join(" ")
}

/// As cinco entidades que o poppler escapa no XHTML.
fn desescapar(s: &str) -> String {
    s.replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&apos;", "'")
        .replace("&amp;", "&")
}

/// Grava o PDF num arquivo temporário de nome único, para o poppler ler.
fn temporario(pdf: &[u8]) -> Result<std::path::PathBuf> {
    if !pdf.starts_with(b"%PDF") {
        bail!("o corpo não é um PDF");
    }
    let caminho = std::env::temp_dir().join(format!(
        "auli-pdf-{}-{}.pdf",
        std::process::id(),
        SEQ.fetch_add(1, Ordering::Relaxed)
    ));
    std::fs::write(&caminho, pdf).with_context(|| format!("gravar {}", caminho.display()))?;
    Ok(caminho)
}

fn rodar(programa: &str, args: &[&str], pdf: &Path, para_stdout: bool) -> Result<String> {
    let mut cmd = Command::new(programa);
    cmd.args(args).arg(pdf);
    if para_stdout {
        cmd.arg("-");
    }
    let saida = cmd
        .output()
        .with_context(|| format!("{programa} não rodou — instale o poppler-utils"))?;
    if !saida.status.success() {
        bail!(
            "{programa} falhou: {}",
            String::from_utf8_lossy(&saida.stderr).trim()
        );
    }
    String::from_utf8(saida.stdout)
        .with_context(|| format!("{programa} devolveu texto fora de UTF-8"))
}

/// O `(ano, mês)` da linha "CreationDate: 2020-04-29T15:23:23-03" do `pdfinfo -isodates`.
fn criado(info: &str) -> Option<(u32, u32)> {
    let data = info
        .lines()
        .find_map(|l| l.strip_prefix("CreationDate:"))?
        .trim();
    let ano = data.get(0..4)?.parse().ok()?;
    let mes = data.get(5..7)?.parse().ok()?;
    (1..=12).contains(&mes).then_some((ano, mes))
}

/// "abr/2020".
pub fn mes_ano((ano, mes): (u32, u32)) -> String {
    const MESES: [&str; 12] = [
        "jan", "fev", "mar", "abr", "mai", "jun", "jul", "ago", "set", "out", "nov", "dez",
    ];
    format!("{}/{ano}", MESES[(mes - 1) as usize])
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Um bloco do `-bbox-layout`, na forma do poppler.
    fn bloco(x0: u32, y0: u32, x1: u32, linhas: &[&str]) -> String {
        let ls: String = linhas
            .iter()
            .map(|l| {
                let ws: String = l
                    .split(' ')
                    .map(|w| format!(r#"<word xMin="0" yMin="0" xMax="0" yMax="0">{w}</word>"#))
                    .collect();
                format!(r#"<line xMin="0" yMin="0" xMax="0" yMax="0">{ws}</line>"#)
            })
            .collect();
        format!(r#"<block xMin="{x0}.0" yMin="{y0}.5" xMax="{x1}.0" yMax="900.0">{ls}</block>"#)
    }

    #[test]
    fn duas_colunas_saem_esquerda_inteira_depois_direita() {
        // A ordem do XHTML imita o caso medido no TAT/SC: o alto da coluna da direita ("Relatório")
        // vem ANTES do fim da coluna da esquerda.
        let p1 = [
            bloco(133, 29, 226, &["EDITAIS DO TAT nº 1"]),
            bloco(28, 66, 279, &["fim do acórdão anterior."]),
            bloco(424, 66, 458, &["Relatório"]),
            bloco(315, 80, 566, &["Trata-se de recurso.", "Segunda linha."]),
            bloco(28, 352, 240, &["TRIBUNAL ADMINISTRATIVO TRIBUTÁRIO"]),
            bloco(28, 473, 265, &["ICMS &amp; ST. &lt;nota&gt;"]),
            bloco(542, 801, 562, &["pg.1"]),
        ]
        .concat();
        let p2 = bloco(28, 40, 279, &["página dois"]);
        let xhtml = format!(
            r#"<doc><page width="595.275000" height="841.889000"><flow>{p1}</flow></page><page width="595.275000" height="841.889000"><flow>{p2}</flow></page></doc>"#
        );
        assert_eq!(
            ordenar_colunas(&xhtml),
            "EDITAIS DO TAT nº 1\n\nfim do acórdão anterior.\n\nTRIBUNAL ADMINISTRATIVO TRIBUTÁRIO\n\n\
             ICMS & ST. <nota>\n\nRelatório\n\nTrata-se de recurso.\nSegunda linha.\n\npg.1\n\u{c}\
             página dois"
        );
    }

    /// Uma linha do `-bbox-layout` num bloco só dela, com as coordenadas.
    fn linha(x0: u32, y0: u32, x1: u32, texto: &str) -> String {
        let ws: String = texto
            .split(' ')
            .map(|w| format!(r#"<word xMin="0" yMin="0" xMax="0" yMax="0">{w}</word>"#))
            .collect();
        format!(
            r#"<block xMin="{x0}.0" yMin="{y0}.5" xMax="{x1}.0" yMax="900.0"><line xMin="{x0}.0" yMin="{y0}.5" xMax="{x1}.0" yMax="900.0">{ws}</line></block>"#
        )
    }

    #[test]
    fn a_linha_que_atravessa_o_meio_abre_uma_faixa_e_as_pecas_da_mesma_altura_se_juntam() {
        // A página do índice de assuntos da SEFAZ-PE: o fim da letra "S" em duas colunas no alto, a
        // letra "T" centrada, o começo da "T" em duas colunas embaixo. "OU" vem num bloco à parte,
        // na altura de "INSUMOS PARA PRODUÇÃO", que o poppler partiu em três.
        let p = [
            linha(56, 60, 200, "SIMPLES NACIONAL"),
            linha(56, 71, 120, "RC 2026/024"),
            linha(330, 60, 400, "RC 2023/011"),
            linha(56, 300, 120, "RC 2023/024"),
            linha(292, 400, 302, "T"),
            linha(56, 420, 120, "TFUSP"),
            linha(422, 440, 479, "PRODUÇÃO"),
            linha(315, 440, 364, "INSUMOS"),
            linha(379, 440, 407, "PARA"),
            linha(495, 440, 510, "OU"),
            linha(315, 451, 419, "INDUSTRIALIZAÇÃO"),
            linha(56, 431, 120, "RC 2022/144"),
        ]
        .concat();
        let xhtml = format!(
            r#"<doc><page width="595.275000" height="841.889000"><flow>{p}</flow></page><page width="595.275000" height="841.889000"><flow>{}</flow></page></doc>"#,
            linha(56, 40, 120, "RC 2022/001")
        );
        assert_eq!(
            ordenar_em_faixas(&xhtml),
            "SIMPLES NACIONAL\nRC 2026/024\nRC 2023/024\nRC 2023/011\nT\nTFUSP\nRC 2022/144\n\
             INSUMOS PARA PRODUÇÃO OU\nINDUSTRIALIZAÇÃO\n\u{c}RC 2022/001"
        );
    }

    #[test]
    fn data_de_criacao_do_pdfinfo() {
        let info =
            "Producer: x\nCreationDate:    2020-04-29T15:23:23-03\nModDate: 2020-04-30T00:00:00Z\n";
        assert_eq!(criado(info), Some((2020, 4)));
        assert_eq!(criado("Producer: x\n"), None);
        assert_eq!(criado("CreationDate: lixo\n"), None);
        assert_eq!(mes_ano((2020, 4)), "abr/2020");
        assert_eq!(mes_ano((2019, 12)), "dez/2019");
    }

    #[test]
    fn corpo_que_nao_e_pdf_e_erro() {
        assert!(extrair(b"<html>").is_err());
        assert!(links(b"<html>").is_err());
    }

    #[test]
    fn links_da_tabela_do_pdfinfo_sem_o_cabecalho_e_sem_repeticao() {
        let tabela = "Page  Type          URL\n\
                      \x20 14  Annotation    https://x/2026/RC039_2026.pdf\n\
                      \x20 14  Annotation    https://x/2026/RC038_2026.pdf\n\
                      \x20 15  Annotation    https://x/2026/RC039_2026.pdf\n\
                      \n";
        assert_eq!(
            urls(tabela),
            [
                "https://x/2026/RC039_2026.pdf",
                "https://x/2026/RC038_2026.pdf"
            ]
        );
    }
}
