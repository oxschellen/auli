//! Reconhecedor de **e-mail**, também com acento, apóstrofo ou `&` no nome.

use crate::motor::{EntityType, PiiEntity, Recognizer, Span};
use regex::Regex;
use std::sync::LazyLock;

static PADRAO: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"[\w%+][\w.%+&'-]*@(?:[\w-]+\.)+[A-Za-z]{2,}").expect("regex de e-mail é válida")
});

/// Reconhecedor do e-mail. Sem estado.
pub struct EmailRecognizer;

impl Recognizer for EmailRecognizer {
    fn entity_type(&self) -> EntityType {
        EntityType::Email
    }

    fn scan(&self, text: &str) -> Vec<PiiEntity> {
        PADRAO
            .find_iter(text)
            .map(|m| PiiEntity {
                entity_type: EntityType::Email,
                span: Span::new(m.start(), m.end()),
                confidence: 0.95,
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn achados(text: &str) -> Vec<&str> {
        EmailRecognizer
            .scan(text)
            .into_iter()
            .map(|e| &text[e.span.start..e.span.end])
            .collect()
    }

    #[test]
    fn casa_as_formas_comuns() {
        assert_eq!(
            achados("Escreva para joao.silva+nf@exemplo.com.br."),
            ["joao.silva+nf@exemplo.com.br"]
        );
        assert_eq!(
            achados("e-mail:JOAO_1@EXEMPLO.COM-"),
            ["JOAO_1@EXEMPLO.COM"]
        );
        assert_eq!(achados("joão@exemplo.com"), ["joão@exemplo.com"]);
        assert_eq!(
            achados("é maria.d'avila@minha-empresa.com.br, sócia"),
            ["maria.d'avila@minha-empresa.com.br"]
        );
        assert_eq!(achados("ana&eva@exemplo.com"), ["ana&eva@exemplo.com"]);
    }

    #[test]
    fn nao_leva_a_aspa_nem_a_palavra_seguinte() {
        assert_eq!(achados("'joao@exemplo.com'"), ["joao@exemplo.com"]);
        assert_eq!(
            achados("para fale@exemplo.gov.br.Não recebi resposta"),
            ["fale@exemplo.gov.br"]
        );
    }

    #[test]
    fn nao_casa_sem_dominio() {
        assert!(achados("@fulano, preço 3 @ 10,00 e joao@servidor").is_empty());
    }
}
