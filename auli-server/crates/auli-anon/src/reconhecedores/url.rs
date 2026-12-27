//! Reconhecedor de **endereço da internet que leva dado pessoal**. O endereço comum fica: o modelo
//! precisa saber de que página a pergunta fala. Sai inteiro o que traz um número comprido (CPF, CNPJ,
//! telefone, chave de nota) ou uma `@`, porque ali as outras regras falham: o número vem colado a
//! `/`, `-` ou `_`, ou escrito com `%2F` e `%40`.

use crate::motor::{EntityType, PiiEntity, Recognizer, Span};
use regex::Regex;
use std::sync::LazyLock;

/// O último caractere não é pontuação: o ponto final é da frase, não do endereço.
static ENDERECO: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?i)\b(?:(?:https?|ftp)://|www\.)[^\s<>"]*[^\s<>".,;:!?)\]]"#)
        .expect("regex de endereço da internet é válida")
});
static SEPARADOR: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)[.-]|%2f").expect("regex de separador é válida"));
/// Sem os separadores: 10 algarismos seguidos (telefone com DDD), ou CNPJ com a barra.
static NUMERO: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\d{10}|\d{8}/\d{6}").expect("regex de número é válida"));

/// Reconhecedor do endereço com dado pessoal. Sem estado.
pub struct UrlRecognizer;

fn leva_dado(endereco: &str) -> bool {
    endereco.contains('@')
        || endereco.contains("%40")
        || NUMERO.is_match(&SEPARADOR.replace_all(endereco, ""))
}

impl Recognizer for UrlRecognizer {
    fn entity_type(&self) -> EntityType {
        EntityType::Custom("url".into())
    }

    fn scan(&self, text: &str) -> Vec<PiiEntity> {
        ENDERECO
            .find_iter(text)
            .filter(|m| leva_dado(m.as_str()))
            .map(|m| PiiEntity {
                entity_type: self.entity_type(),
                span: Span::new(m.start(), m.end()),
                confidence: 0.9,
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn achados(text: &str) -> Vec<&str> {
        UrlRecognizer
            .scan(text)
            .into_iter()
            .map(|e| &text[e.span.start..e.span.end])
            .collect()
    }

    #[test]
    fn casa_o_endereco_com_dado() {
        for url in [
            "https://exemplo.test/doc_52998224725.pdf",
            "https://exemplo.test/doc/529.982.247-25/2026",
            "https://exemplo.test/cnpj/11.222.333/0001-81/2026",
            "HTTPS://exemplo.test/?cnpj=11.222.333%2F0001-81",
            "https://exemplo.test/u/joao%40exemplo.com.br/x",
            "https://joao.silva:senha@exemplo.test/x",
            "https://wa.me/5551998765432",
            "www.exemplo.test/?tel=5132145678",
        ] {
            assert_eq!(achados(&format!("Veja ({url}).")), [url]);
        }
    }

    #[test]
    fn deixa_o_endereco_comum() {
        for t in [
            "https://atendimento.receita.rs.gov.br/icms",
            "https://exemplo.test/lei/2026/12/27/123456",
            "www.exemplo.test/pagina-20261227.html",
            "52998224725 em https://exemplo.test",
        ] {
            assert!(achados(t).is_empty(), "casou em {t:?}");
        }
    }
}
