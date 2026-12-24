//! O texto de um `.docx` (Word 2007 em diante), sem LibreOffice: o `word/document.xml` do zip, um parágrafo por linha
//! e cada linha de tabela numa linha só, com as células separadas por ` | `. A quebra de linha do Word (`w:br`) vira
//! linha nova; a tabulação (`w:tab`), `\t`. Os pareceres da GEOT de Goiás (`docs/ESTUDO-GO-Consultas.md` §5.3).
//!
//! A numeração automática do Word (`w:numPr`) não está no texto: o número é escrito aqui, pelo `word/numbering.xml`,
//! contando por lista e nível. Só a decimal, o único formato que a amostra do estudo usa (4 parágrafos em 36
//! documentos). Outro formato, a caixa de texto e a tabela dentro de tabela, que a amostra não tem, são erro: o
//! documento vai para a lista do coletor em vez de sair com o texto faltando.

use std::collections::HashMap;
use std::io::{Cursor, Read};

use anyhow::{Context, Result, bail};
use roxmltree::{Document, Node};

const W: &str = "http://schemas.openxmlformats.org/wordprocessingml/2006/main";

/// O texto do `.docx`, uma linha por parágrafo ou linha de tabela.
pub fn texto(docx: &[u8]) -> Result<String> {
    let mut zip =
        zip::ZipArchive::new(Cursor::new(docx)).context("o arquivo não é um .docx (zip)")?;
    let documento =
        parte(&mut zip, "word/document.xml")?.context("o .docx não tem word/document.xml")?;
    let numeracao = parte(&mut zip, "word/numbering.xml")?;
    texto_dos_xml(&documento, numeracao.as_deref())
}

fn parte(zip: &mut zip::ZipArchive<Cursor<&[u8]>>, nome: &str) -> Result<Option<String>> {
    let mut arquivo = match zip.by_name(nome) {
        Ok(a) => a,
        Err(zip::result::ZipError::FileNotFound) => return Ok(None),
        Err(e) => return Err(e).with_context(|| format!("abrir {nome}")),
    };
    let mut xml = String::new();
    arquivo
        .read_to_string(&mut xml)
        .with_context(|| format!("ler {nome}"))?;
    Ok(Some(xml))
}

fn texto_dos_xml(documento: &str, numeracao: Option<&str>) -> Result<String> {
    let doc = Document::parse(documento).context("XML do word/document.xml")?;
    let body = filhos(doc.root_element(), "body")
        .next()
        .context("o word/document.xml não tem w:body")?;
    let num = match numeracao {
        Some(xml) => Numeracao::ler(xml)?,
        None => Numeracao::default(),
    };
    let mut leitor = Leitor {
        num,
        contadores: HashMap::new(),
        linhas: Vec::new(),
    };
    leitor.bloco(body)?;
    Ok(leitor.linhas.join("\n"))
}

/// O elemento `w:<nome>`.
fn e(n: &Node, nome: &str) -> bool {
    n.is_element() && n.tag_name().namespace() == Some(W) && n.tag_name().name() == nome
}

fn filhos<'a, 'i>(n: Node<'a, 'i>, nome: &'static str) -> impl Iterator<Item = Node<'a, 'i>> {
    n.children().filter(move |f| e(f, nome))
}

/// O atributo `w:val` do primeiro filho `w:<nome>`.
fn val<'a>(n: Node<'a, '_>, nome: &'static str) -> Option<&'a str> {
    filhos(n, nome).next()?.attribute((W, "val"))
}

struct Leitor {
    num: Numeracao,
    /// O último número de cada nível, por lista (`w:numId`).
    contadores: HashMap<String, [Option<u32>; 9]>,
    linhas: Vec<String>,
}

impl Leitor {
    /// O corpo, ou o conteúdo de um controle (`w:sdt`): parágrafos e tabelas na ordem.
    fn bloco(&mut self, no: Node) -> Result<()> {
        for filho in no.children() {
            if e(&filho, "p") {
                let p = self.paragrafo(filho)?;
                self.linhas.push(p);
            } else if e(&filho, "tbl") {
                for tr in filhos(filho, "tr") {
                    let mut celulas = Vec::new();
                    for tc in filhos(tr, "tc") {
                        celulas.push(self.celula(tc)?);
                    }
                    self.linhas.push(celulas.join(" | "));
                }
            } else if e(&filho, "sdt") {
                for conteudo in filhos(filho, "sdtContent") {
                    self.bloco(conteudo)?;
                }
            }
        }
        Ok(())
    }

    /// Os parágrafos da célula numa linha só.
    fn celula(&mut self, tc: Node) -> Result<String> {
        let mut partes = Vec::new();
        for filho in tc.descendants() {
            if e(&filho, "tbl") {
                bail!("tabela dentro de tabela");
            }
        }
        for p in filhos(tc, "p") {
            partes.push(self.paragrafo(p)?.replace('\n', " "));
        }
        Ok(partes.join(" "))
    }

    fn paragrafo(&mut self, p: Node) -> Result<String> {
        let mut s = self.numero(p)?;
        for n in p.descendants() {
            if e(&n, "txbxContent") {
                bail!("caixa de texto");
            }
            let no_run = n.parent().is_some_and(|pai| e(&pai, "r"));
            if e(&n, "t") {
                s.push_str(n.text().unwrap_or(""));
            } else if no_run && e(&n, "tab") {
                s.push('\t');
            } else if no_run && (e(&n, "br") || e(&n, "cr")) {
                s.push('\n');
            } else if no_run && e(&n, "noBreakHyphen") {
                s.push('-');
            }
        }
        Ok(s)
    }

    /// O número automático do parágrafo, com um espaço depois; vazio se ele não tem.
    fn numero(&mut self, p: Node) -> Result<String> {
        let Some(num_pr) = filhos(p, "pPr")
            .next()
            .and_then(|ppr| filhos(ppr, "numPr").next())
        else {
            return Ok(String::new());
        };
        let Some(lista) = val(num_pr, "numId").filter(|id| *id != "0") else {
            return Ok(String::new());
        };
        let nivel: usize = val(num_pr, "ilvl")
            .unwrap_or("0")
            .parse()
            .context("w:ilvl")?;
        if nivel >= 9 {
            bail!("nível de numeração {nivel}");
        }
        let niveis = self.num.niveis(lista)?;
        let cont = self.contadores.entry(lista.to_string()).or_default();
        cont[nivel] = Some(cont[nivel].map_or(niveis[nivel].inicio, |c| c + 1));
        for c in &mut cont[nivel + 1..] {
            *c = None;
        }
        let mut texto = niveis[nivel].texto.clone();
        for k in (1..=nivel + 1).rev() {
            let marca = format!("%{k}");
            if !texto.contains(&marca) {
                continue;
            }
            let nv = &niveis[k - 1];
            if nv.formato != "decimal" {
                bail!("numeração automática no formato {}", nv.formato);
            }
            texto = texto.replace(&marca, &cont[k - 1].unwrap_or(nv.inicio).to_string());
        }
        Ok(if texto.is_empty() { texto } else { texto + " " })
    }
}

#[derive(Clone, Default)]
struct Nivel {
    formato: String,
    /// O modelo do número, como `%1.` ou `%1.%2)`.
    texto: String,
    inicio: u32,
}

/// As listas do `word/numbering.xml`: cada `w:num` aponta para um `w:abstractNum`, com os 9 níveis.
#[derive(Default)]
struct Numeracao {
    listas: HashMap<String, Vec<Nivel>>,
}

impl Numeracao {
    fn ler(xml: &str) -> Result<Self> {
        let doc = Document::parse(xml).context("XML do word/numbering.xml")?;
        let raiz = doc.root_element();
        let mut abstratas: HashMap<&str, Vec<Nivel>> = HashMap::new();
        for a in filhos(raiz, "abstractNum") {
            let id = a
                .attribute((W, "abstractNumId"))
                .context("w:abstractNum sem id")?;
            let mut niveis = vec![Nivel::default(); 9];
            for lvl in filhos(a, "lvl") {
                let i: usize = lvl
                    .attribute((W, "ilvl"))
                    .unwrap_or("0")
                    .parse()
                    .context("w:ilvl")?;
                if let Some(nv) = niveis.get_mut(i) {
                    *nv = Nivel {
                        formato: val(lvl, "numFmt").unwrap_or("decimal").to_string(),
                        texto: val(lvl, "lvlText").unwrap_or("").to_string(),
                        inicio: val(lvl, "start")
                            .unwrap_or("1")
                            .parse()
                            .context("w:start")?,
                    };
                }
            }
            abstratas.insert(id, niveis);
        }
        let mut listas = HashMap::new();
        for n in filhos(raiz, "num") {
            let id = n.attribute((W, "numId")).context("w:num sem id")?;
            let abstrata = val(n, "abstractNumId").context("w:num sem w:abstractNumId")?;
            let mut niveis = abstratas
                .get(abstrata)
                .with_context(|| format!("w:abstractNum {abstrata} ausente"))?
                .clone();
            for ov in filhos(n, "lvlOverride") {
                let i: usize = ov
                    .attribute((W, "ilvl"))
                    .unwrap_or("0")
                    .parse()
                    .context("w:ilvl")?;
                if let (Some(nv), Some(inicio)) = (niveis.get_mut(i), val(ov, "startOverride")) {
                    nv.inicio = inicio.parse().context("w:startOverride")?;
                }
            }
            listas.insert(id.to_string(), niveis);
        }
        Ok(Self { listas })
    }

    fn niveis(&self, lista: &str) -> Result<Vec<Nivel>> {
        self.listas
            .get(lista)
            .cloned()
            .with_context(|| format!("lista de numeração {lista} ausente do word/numbering.xml"))
    }
}

#[cfg(test)]
mod tests {
    use std::io::Write;

    use super::*;

    fn doc(corpo: &str) -> String {
        format!(
            r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<w:document xmlns:w="{W}"><w:body>{corpo}<w:sectPr/></w:body></w:document>"#
        )
    }

    fn p(texto: &str) -> String {
        format!("<w:p><w:r><w:t xml:space=\"preserve\">{texto}</w:t></w:r></w:p>")
    }

    fn p_num(lista: &str, nivel: u32, texto: &str) -> String {
        format!(
            "<w:p><w:pPr><w:numPr><w:ilvl w:val=\"{nivel}\"/><w:numId w:val=\"{lista}\"/></w:numPr></w:pPr>\
             <w:r><w:t>{texto}</w:t></w:r></w:p>"
        )
    }

    const NUMERACAO: &str = r#"<w:numbering xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main">
<w:abstractNum w:abstractNumId="7"><w:lvl w:ilvl="0"><w:start w:val="1"/><w:numFmt w:val="decimal"/><w:lvlText w:val="%1."/></w:lvl>
<w:lvl w:ilvl="1"><w:start w:val="1"/><w:numFmt w:val="decimal"/><w:lvlText w:val="%1.%2)"/></w:lvl></w:abstractNum>
<w:abstractNum w:abstractNumId="8"><w:lvl w:ilvl="0"><w:start w:val="1"/><w:numFmt w:val="lowerLetter"/><w:lvlText w:val="%1)"/></w:lvl></w:abstractNum>
<w:num w:numId="3"><w:abstractNumId w:val="7"/></w:num>
<w:num w:numId="4"><w:abstractNumId w:val="7"/><w:lvlOverride w:ilvl="0"><w:startOverride w:val="5"/></w:lvlOverride></w:num>
<w:num w:numId="5"><w:abstractNumId w:val="8"/></w:num>
</w:numbering>"#;

    #[test]
    fn paragrafos_quebras_e_entidades() {
        let xml = doc(&format!(
            "{}<w:p><w:pPr><w:tabs><w:tab w:val=\"left\" w:pos=\"709\"/></w:tabs></w:pPr>\
             <w:r><w:t>Art. 1º</w:t></w:r><w:r><w:tab/><w:t>A &amp; B &lt;C&gt;</w:t></w:r>\
             <w:r><w:br/><w:t>linha 2</w:t></w:r><w:r><w:delText>apagado</w:delText>\
             <w:instrText>HYPERLINK x</w:instrText></w:r></w:p>{}",
            p("PARECER ECONOMIA/GEOT-15962 Nº 9/2025"),
            p("É o parecer.")
        ));
        assert_eq!(
            texto_dos_xml(&xml, None).unwrap(),
            "PARECER ECONOMIA/GEOT-15962 Nº 9/2025\nArt. 1º\tA & B <C>\nlinha 2\nÉ o parecer."
        );
    }

    #[test]
    fn tabela_vira_uma_linha_por_linha_da_tabela() {
        let xml = doc(&format!(
            "{}<w:tbl><w:tr><w:tc>{}{}</w:tc><w:tc>{}</w:tc></w:tr><w:tr><w:tc>{}</w:tc><w:tc/></w:tr>\
             <w:tr><w:tc><w:p><w:r><w:t>linha</w:t><w:br/><w:t>dois</w:t></w:r></w:p></w:tc></w:tr></w:tbl>",
            p("antes"),
            p("Base de cálculo"),
            p("reduzida"),
            p("12%"),
            p("Documento assinado eletronicamente por FULANO")
        ));
        assert_eq!(
            texto_dos_xml(&xml, None).unwrap(),
            "antes\nBase de cálculo reduzida | 12%\nDocumento assinado eletronicamente por FULANO | \nlinha dois"
        );
    }

    #[test]
    fn numeracao_decimal_conta_por_lista_e_nivel() {
        let xml = doc(&[
            p_num("3", 0, "primeira"),
            p_num("3", 1, "sub"),
            p_num("3", 1, "sub 2"),
            p_num("3", 0, "segunda"),
            p_num("3", 1, "sub de novo"),
            p_num("4", 0, "outra lista"),
            p_num("0", 0, "sem número"),
        ]
        .concat());
        assert_eq!(
            texto_dos_xml(&xml, Some(NUMERACAO)).unwrap(),
            "1. primeira\n1.1) sub\n1.2) sub 2\n2. segunda\n2.1) sub de novo\n5. outra lista\nsem número"
        );
    }

    #[test]
    fn o_que_a_amostra_nao_tem_e_erro() {
        let letra = doc(&p_num("5", 0, "item"));
        let erro = texto_dos_xml(&letra, Some(NUMERACAO)).unwrap_err();
        assert!(erro.to_string().contains("lowerLetter"), "{erro}");
        let sem_numbering = doc(&p_num("3", 0, "item"));
        assert!(texto_dos_xml(&sem_numbering, None).is_err());
        let caixa = doc(
            "<w:p><w:r><w:txbxContent><w:p><w:r><w:t>x</w:t></w:r></w:p></w:txbxContent></w:r></w:p>",
        );
        assert!(
            texto_dos_xml(&caixa, None)
                .unwrap_err()
                .to_string()
                .contains("caixa de texto")
        );
        let aninhada = doc(&format!(
            "<w:tbl><w:tr><w:tc><w:tbl><w:tr><w:tc>{}</w:tc></w:tr></w:tbl>{}</w:tc></w:tr></w:tbl>",
            p("x"),
            p("y")
        ));
        assert!(
            texto_dos_xml(&aninhada, None)
                .unwrap_err()
                .to_string()
                .contains("tabela dentro")
        );
    }

    #[test]
    fn le_o_zip() {
        let mut zip = zip::ZipWriter::new(Cursor::new(Vec::new()));
        let opcoes = zip::write::SimpleFileOptions::default();
        zip.start_file("word/document.xml", opcoes).unwrap();
        zip.write_all(doc(&p_num("3", 0, "item")).as_bytes())
            .unwrap();
        zip.start_file("word/numbering.xml", opcoes).unwrap();
        zip.write_all(NUMERACAO.as_bytes()).unwrap();
        let bytes = zip.finish().unwrap().into_inner();
        assert_eq!(texto(&bytes).unwrap(), "1. item");
        assert!(texto(b"<html>desafio</html>").is_err());
    }
}
