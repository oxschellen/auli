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
//! documento do contexto, o link é o dele. Se cita vários, só se mexe no link que não existe, e vale o
//! documento que abre o item da lista ("ACÓRDÃO 569/21 – caso idêntico ao 568/21"). Na dúvida, fica
//! como veio.
//!
//! Este módulo é PURO (sem rede, sem I/O). A chamada vive no `rag.rs`.

use std::collections::BTreeSet;
use std::sync::LazyLock;

use regex::{Captures, Regex};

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
            let inexistente = !contexto.contains(url);
            let citados = numeros(&format!("{antes} {depois}"));
            let links: Vec<&str> = links_dos_citados(&citados, docs).into_iter().collect();
            let certo = match links[..] {
                [unico] if inexistente || docs.iter().any(|d| d.link == url) => Some(unico),
                [_, _, ..] if inexistente => link_do_item(antes, docs),
                _ => None,
            };
            certo.filter(|c| host(c) == host(url)).unwrap_or(url)
        };
        corrigida.push_str(antes);
        corrigida.push_str(certo);
        anterior = (url, certo);
    }
    corrigida + resto
}

/// Um link do Markdown: `[rótulo](endereço)`. O rótulo pode ter um `[Serviço 1]` dentro.
static LINK: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\[((?:[^\[\]]|\[[^\[\]]*\])*)\]\(https?://[^)\s]*\)").unwrap());

/// A resposta com cada link que leva o nome de um serviço do contexto apontando para ele. O texto do
/// serviço traz links para outros, e o modelo às vezes copia um deles: "Parcelamentos - Informações Gerais"
/// saiu com o endereço do parcelamento com garantia.
///
/// Serviço não tem número como o acórdão ([`corrigir`]), então quem decide é o nome: o rótulo é o título,
/// ou termina nele depois de um separador ("Cidadãos | Débitos – Parcelamentos - Informações Gerais").
/// Rótulo que serve a dois serviços fica como veio.
pub(crate) fn corrigir_servicos(resposta: &str, servicos: &[Citavel]) -> String {
    LINK.replace_all(resposta, |c: &Captures| {
        let rotulo = comparavel(&c[1]);
        let mut citados = servicos.iter().filter(|s| {
            rotulo
                .strip_suffix(&comparavel(&s.titulo))
                .is_some_and(|antes| {
                    antes.is_empty() || antes.trim_end().ends_with(['-', '|', ':', ']'])
                })
        });
        match (citados.next(), citados.next()) {
            (Some(unico), None) => format!("[{}]({})", &c[1], unico.link),
            _ => c[0].to_string(),
        }
    })
    .into_owned()
}

/// O texto sem o que o modelo muda ao copiar um título: o traço, o negrito, a caixa e o espaço invisível.
fn comparavel(texto: &str) -> String {
    texto
        .replace(
            ['\u{2010}', '\u{2011}', '\u{2012}', '\u{2013}', '\u{2014}'],
            "-",
        )
        .replace(['*', '\u{200B}', '\u{2060}'], "")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .to_lowercase()
}

/// Os links dos documentos que os números citados identificam, sem repetir.
fn links_dos_citados<'a>(citados: &[String], docs: &'a [Citavel]) -> BTreeSet<&'a str> {
    // Em MG o modelo às vezes omite a câmara: escreve `25.648/26` do acórdão `25.648/26/3ª`.
    let cita = |numero: &String| {
        citados.iter().any(|c| {
            c == numero
                || c.contains('/') && numero.strip_prefix(c).is_some_and(|r| r.starts_with('/'))
        })
    };
    docs.iter()
        .filter(|d| numeros(&d.titulo).first().is_some_and(cita))
        .map(|d| d.link.as_str())
        .collect()
}

/// O link do documento que abre o item da lista (ou a linha da tabela) em que o trecho termina.
/// `None` quando a última linha sem recuo não é a do marcador, porque com um parágrafo ou um título no
/// meio não há como saber, e quando o primeiro número do item não é o de um documento do contexto.
fn link_do_item<'a>(trecho: &str, docs: &'a [Citavel]) -> Option<&'a str> {
    let (i, _) = trecho
        .match_indices('\n')
        .rfind(|(i, _)| trecho[i + 1..].starts_with(|c: char| !c.is_whitespace()))?;
    let item = &trecho[i + 1..];
    let numerado = item.trim_start_matches(|c: char| c.is_ascii_digit());
    let marcador = ["- ", "* ", "|"].iter().any(|m| item.starts_with(m))
        || numerado.len() < item.len() && numerado.starts_with(". ");
    if !marcador {
        return None;
    }
    let abre = links_dos_citados(numeros(item).get(..1)?, docs);
    (abre.len() == 1).then(|| abre.first().copied())?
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
            // Cita dois documentos do contexto, antes do link ou com um deles depois, fora de um item.
            format!("ACÓRDÃO 300/21, no mesmo sentido do 007/25. [Link]({EMENDADO})"),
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
    fn no_item_que_cita_varios_vale_o_que_abre_o_item() {
        for item in [
            // Caso real, no RS, com os acórdãos 568/21 e 569/21.
            "- **ACÓRDÃO 300/21** – caso idêntico ao 007/25.  \n  [Link](LINK)",
            "- ACÓRDÃO 300/21\n  - Como no 007/25.\n  - Link: LINK",
            "| 300/21 | igual ao 007/25 | LINK |",
            "2. ACÓRDÃO 300/21, igual ao 007/25: LINK",
        ] {
            let com = |link: &str| format!("O 007/25 trata disso:\n{}", item.replace("LINK", link));
            assert_eq!(corrige(&com(EMENDADO)), com(A));
            // O link que existe pode ser mesmo o do outro: não se mexe.
            assert_eq!(corrige(&com(B)), com(B));
        }
        for resposta in [
            // O item abre com um documento que não está no contexto.
            format!("\n- ACÓRDÃO 999/19, como o 300/21 e o 007/25: {EMENDADO}"),
            // Entre o item e o link há um título ou um parágrafo.
            format!("\n- ACÓRDÃO 300/21\n\n### Outros\n  O 007/25: {EMENDADO}"),
            format!("\n- ACÓRDÃO 300/21\n\nO 007/25 é igual: {EMENDADO}"),
        ] {
            assert_eq!(corrige(&resposta), resposta);
        }
    }

    #[test]
    fn o_mesmo_numero_em_dois_documentos_nao_decide() {
        // No DF, a Câmara e o Pleno numeram à parte.
        let docs = [
            ("Acórdão TARF/DF 1ª Câmara nº 173/2024", A),
            ("Acórdão TARF/DF Pleno nº 173/2024", B),
        ]
        .map(|(titulo, link)| Citavel {
            titulo: titulo.into(),
            link: link.into(),
        });
        let resposta = format!("Acórdãos:\n- 173/2024: {EMENDADO}");
        assert_eq!(corrigir(&resposta, "", &docs), resposta);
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

    #[test]
    fn o_link_com_o_nome_do_servico_leva_a_ele() {
        const GERAIS: &str =
            "https://www.fazenda.rs.gov.br/servicos-ao-cidadao/servicos?servico=1701";
        const GARANTIA: &str =
            "https://www.fazenda.rs.gov.br/servicos-ao-cidadao/servicos?servico=1702";
        let servicos = [
            ("Parcelamentos - Informações Gerais", GERAIS),
            ("Solicitar Parcelamento com Garantia", GARANTIA),
            ("Certidões", "https://exemplo.test/a"),
            ("Certidões", "https://exemplo.test/b"),
        ]
        .map(|(titulo, link)| Citavel {
            titulo: titulo.into(),
            link: link.into(),
        });
        let outro = "https://atendimento.receita.rs.gov.br/pessoa-juridica/servicos?servico=1702";
        // Rótulos que o modelo escreveu nos testes de 31/12/2026.
        for rotulo in [
            "Parcelamentos - Informações Gerais",
            "**Parcelamentos – Informações Gerais**",
            "Cidadãos | Débitos, Pagamentos e Parcelamentos – Parcelamentos - Informações Gerais",
            "[Serviço 1] Parcelamentos \u{2011} Informações Gerais",
        ] {
            assert_eq!(
                corrigir_servicos(&format!("Veja [Serviço 1] [{rotulo}]({outro})."), &servicos),
                format!("Veja [Serviço 1] [{rotulo}]({GERAIS}).")
            );
        }
        // Não é o nome de um serviço, só acaba como um, ou serve a dois: fica como veio.
        for rotulo in [
            "clique aqui",
            "Quero Solicitar Parcelamento com Garantia",
            "Certidões",
        ] {
            let resposta = format!("Veja [{rotulo}]({outro}).");
            assert_eq!(corrigir_servicos(&resposta, &servicos), resposta);
        }
    }
}
