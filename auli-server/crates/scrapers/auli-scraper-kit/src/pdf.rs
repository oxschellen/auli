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
    let caminho = temporario(pdf)?;
    let xhtml = rodar(
        "pdftotext",
        &["-bbox-layout", "-enc", "UTF-8"],
        &caminho,
        true,
    );
    let _ = std::fs::remove_file(&caminho);
    Ok(ordenar_colunas(&xhtml?))
}

/// O miolo puro de [`texto_em_duas_colunas`]: lê o XHTML do `-bbox-layout` e devolve o texto com os
/// blocos de cada página ordenados por (coluna, topo). A coluna é a do **centro** do bloco em relação
/// ao meio da página — um título centrado no alto da página cai numa delas no topo, que é onde ele
/// estava de qualquer jeito.
pub fn ordenar_colunas(xhtml: &str) -> String {
    let attr = |tag: &str, nome: &str| -> f64 {
        let chave = format!("{nome}=\"");
        tag.find(&chave)
            .and_then(|i| {
                let resto = &tag[i + chave.len()..];
                resto[..resto.find('"')?].parse().ok()
            })
            .unwrap_or(0.0)
    };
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
            let linhas: Vec<String> = bloco
                .split("<line ")
                .skip(1)
                .map(|l| {
                    l.split("<word ")
                        .skip(1)
                        .filter_map(|w| {
                            let ini = w.find('>')? + 1;
                            let fim = w.find("</word>")?;
                            Some(desescapar(&w[ini..fim]))
                        })
                        .collect::<Vec<_>>()
                        .join(" ")
                })
                .collect();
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
    }
}
