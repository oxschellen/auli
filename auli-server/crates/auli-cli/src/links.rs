//! Conserto dos links que o LLM copia errado.
//!
//! O modelo copia o link letra por letra, e às vezes erra: em 30/12/2026, 4 de 68 links de acórdãos
//! do RS e 2 de 10 de SC saíram trocados, e o portal do TARF não avisa que o endereço não existe. Mais
//! raro, e pior, é ele pôr num acórdão o link de outro: o link abre, e ninguém nota.
//!
//! Duas saídas foram testadas e descartadas. Pôr o link **mais parecido** do contexto não serve:
//! links de documentos vizinhos costumam diferir em uma letra, e um dos trocados juntava o começo do
//! link de um acórdão com o fim do de outro. Dar ao modelo um **código curto** no lugar do link também
//! não: numa resposta de MG ele trocou os códigos de dois acórdãos entre si.
//!
//! Então o que decide é o **número do documento** citado junto do link: se o trecho cita um único
//! documento do contexto, o link é o dele. Na dúvida, fica como veio.
//!
//! Este módulo é PURO (sem rede, sem I/O). A chamada vive no `rag.rs`.

use std::collections::BTreeSet;

/// Um documento do contexto que a resposta pode citar.
pub(crate) struct Citavel {
    pub titulo: String,
    pub link: String,
}

/// A resposta com cada link no documento certo. `contexto` é o texto que o modelo leu: um link que
/// está no corpo de um documento é citação legítima, e não é tocado.
pub(crate) fn corrigir(resposta: &str, contexto: &str, docs: &[Citavel]) -> String {
    let mut corrigida = String::with_capacity(resposta.len());
    let mut resto = resposta;
    let mut anterior = ("", "");
    while let Some(i) = resto.find("http") {
        let (antes, daqui) = resto.split_at(i);
        let url = url_no_comeco(daqui);
        resto = &daqui[url.len()..];
        let certo = if antes == "](" && url == anterior.0 {
            // `[link](link)`: o segundo segue o primeiro.
            anterior.1
        } else {
            // O trecho do link: desde o link anterior até o fim da linha ou o próximo link.
            let depois = resto.lines().next().unwrap_or_default();
            let depois = depois.split("http").next().unwrap_or_default();
            link_do_citado(&format!("{antes} {depois}"), docs)
                .filter(|certo| host(certo) == host(url))
                .filter(|_| !contexto.contains(url) || docs.iter().any(|d| d.link == url))
                .unwrap_or(url)
        };
        corrigida.push_str(antes);
        corrigida.push_str(certo);
        anterior = (url, certo);
    }
    corrigida + resto
}

/// O link do documento cujo número o trecho cita. `None` quando não cita nenhum, ou cita mais de um.
fn link_do_citado<'a>(trecho: &str, docs: &'a [Citavel]) -> Option<&'a str> {
    let citados = numeros(trecho);
    // Em MG o modelo às vezes omite a câmara: escreve `25.648/26` do acórdão `25.648/26/3ª`.
    let cita = |numero: &String| {
        citados.iter().any(|c| {
            c == numero
                || c.contains('/') && numero.strip_prefix(c).is_some_and(|r| r.starts_with('/'))
        })
    };
    let links: BTreeSet<&str> = docs
        .iter()
        .filter(|d| numeros(&d.titulo).first().is_some_and(cita))
        .map(|d| d.link.as_str())
        .collect();
    match links.len() {
        1 => links.first().copied(),
        _ => None,
    }
}

/// Os números de um texto como identificam um documento (`300/21`, `25.648/26/3`, `0183-12/21`), sem
/// os zeros à esquerda. Os traços especiais que o modelo usa valem o comum, e um dígito sozinho (o
/// "1ª" de "1ª Câmara") não conta.
fn numeros(texto: &str) -> Vec<String> {
    texto
        .replace(['\u{2010}', '\u{2011}', '\u{2012}', '\u{2013}'], "-")
        .split(|c: char| !(c.is_ascii_digit() || matches!(c, '.' | '/' | '-')))
        .map(|t| t.trim_matches(|c: char| !c.is_ascii_digit()))
        .map(|t| t.trim_start_matches('0'))
        .filter(|t| t.len() > 1)
        .map(str::to_string)
        .collect()
}

/// O link que abre o texto, sem a pontuação e a marcação do Markdown que o cercam.
fn url_no_comeco(texto: &str) -> &str {
    let mut abertos = 0;
    let fim = texto
        .find(|c: char| match c {
            '(' => {
                abertos += 1;
                false
            }
            ')' if abertos > 0 => {
                abertos -= 1;
                false
            }
            ')' | ']' | '<' | '>' | '|' | '"' | '*' => true,
            _ => c.is_whitespace(),
        })
        .unwrap_or(texto.len());
    texto[..fim].trim_end_matches(['.', ',', ';', ':'])
}

fn host(url: &str) -> Option<&str> {
    url.split('/').nth(2)
}

#[cfg(test)]
mod tests {
    use super::*;

    const A: &str = "https://tarf.sefaz.rs.gov.br/documento/9455b7ed-4f48-48f2-a4f7-08da5b80a2d1";
    const B: &str = "https://tarf.sefaz.rs.gov.br/documento/48ffc10f-60a1-45a9-a2ec-08de4d263315";
    /// O começo do link de A com o fim do de B: caso real, em SC.
    const EMENDADO: &str =
        "https://tarf.sefaz.rs.gov.br/documento/9455b7ed-4f48-45a9-a2ec-08de4d263315";

    fn docs() -> Vec<Citavel> {
        [("ACÓRDÃO 300/21", A), ("ACÓRDÃO PLENO 007/25", B)]
            .map(|(titulo, link)| Citavel {
                titulo: titulo.into(),
                link: link.into(),
            })
            .into()
    }

    fn corrige(resposta: &str) -> String {
        let contexto = format!("Ver https://tarf.sefaz.rs.gov.br/busca\nLink: {A}\nLink: {B}\n");
        corrigir(resposta, &contexto, &docs())
    }

    #[test]
    fn o_link_trocado_volta_a_ser_o_do_acordao_citado_ao_lado() {
        for modelo in [
            "- **ACÓRDÃO 300/21** – crédito indevido. [Link](LINK_A)\n- **007/25** <LINK_B>",
            "| 300/21 | negado | LINK_A |\n| 7/25 | provido | LINK_B |",
            "- **ACÓRDÃO 7/25**: <LINK_B>\n- **ACÓRDÃO 300/21**\n  Link: LINK_A.\n",
            "ACÓRDÃO 300/21: [LINK_A](LINK_A)",
        ] {
            let com = |a: &str, b: &str| modelo.replace("LINK_A", a).replace("LINK_B", b);
            let certa = com(A, B);
            assert_eq!(corrige(&certa), certa);
            // Um link que não existe, ainda que o mesmo nos dois, e o link de um no lugar do do outro.
            assert_eq!(corrige(&com(EMENDADO, B)), certa);
            assert_eq!(corrige(&com(EMENDADO, EMENDADO)), certa);
            assert_eq!(corrige(&com(B, A)), certa);
        }
    }

    #[test]
    fn na_duvida_o_link_fica_como_veio() {
        for resposta in [
            // Cita dois documentos do contexto, antes do link ou com um deles depois.
            format!("- ACÓRDÃO 300/21, no mesmo sentido do 007/25. [Link]({EMENDADO})"),
            format!("Acórdão 300/21\n[Link]({EMENDADO}) – Acórdão 007/25"),
            // Não cita nenhum.
            format!("- O Tribunal negou o recurso. [Link]({EMENDADO})"),
            format!("- ACÓRDÃO 1300/21 [Link]({EMENDADO})"),
            // Links que não são cópia errada: de outro site, e do corpo de um documento.
            "ACÓRDÃO 300/21: veja https://www.receita.exemplo.org/multas".to_string(),
            "ACÓRDÃO 300/21: veja https://tarf.sefaz.rs.gov.br/busca.".to_string(),
        ] {
            assert_eq!(corrige(&resposta), resposta);
        }
    }

    #[test]
    fn o_acordao_de_mg_vale_sem_a_camara() {
        let docs =
            [("Acórdão 25.648/26/3ª", A), ("Acórdão 25.649/26/3ª", B)].map(|(t, l)| Citavel {
                titulo: t.into(),
                link: l.into(),
            });
        for citado in ["25.648/26/3ª", "25.648/26 – 3ª Câmara"] {
            assert_eq!(
                corrigir(&format!("- {citado}: <{B}>"), B, &docs),
                format!("- {citado}: <{A}>")
            );
        }
        // Um pedaço que não chega ao ano não identifica o acórdão.
        let solto = format!("- multa de 25.648 UFEMG: <{B}>");
        assert_eq!(corrigir(&solto, B, &docs), solto);
    }

    #[test]
    fn numeros_dos_titulos_de_cada_estado() {
        for (titulo, numero) in [
            ("Acórdão 25.648/26/3ª", "25.648/26/3"),
            ("Acórdão CJF nº 0183-12/21", "183-12/21"),
            // O mesmo, com o traço que o modelo usa.
            ("CJF nº 0183\u{2011}12/21", "183-12/21"),
            ("ACÓRDÃO EPAF-0228/2026 1ª CÂMARA", "228/2026"),
            ("Acórdão TARF/DF 1ª Câmara nº 173/2024", "173/2024"),
            (
                "ACÓRDÃO AIIM 4103484-3 RECURSO ORDINÁRIO 04/11/2026",
                "4103484-3",
            ),
            ("ACÓRDÃO 2670000007353", "2670000007353"),
            ("PARECER Nº 25148", "25148"),
        ] {
            assert_eq!(numeros(titulo)[0], numero);
        }
    }

    #[test]
    fn o_link_acaba_onde_a_marcacao_comeca() {
        for (texto, url) in [
            ("https://x.org/a) e", "https://x.org/a"),
            ("https://x.org/a-(nfa-e)) e", "https://x.org/a-(nfa-e)"),
            ("https://x.org/a.pdf**.", "https://x.org/a.pdf"),
            ("https://x.org/a>; b", "https://x.org/a"),
            ("https://x.org/a.", "https://x.org/a"),
        ] {
            assert_eq!(url_no_comeco(texto), url);
        }
    }
}
