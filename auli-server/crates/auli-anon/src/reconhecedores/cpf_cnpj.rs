//! Reconhecedores de **CPF** e de **CNPJ numérico**, na forma oficial (`529.982.247-25`,
//! `11.222.333/0001-81`) ou corrida, só com os dígitos verificadores certos. O CNPJ com letras é do
//! `cnpj_alfanumerico`.

use crate::motor::{EntityType, PiiEntity, Recognizer, Span};
use regex::Regex;
use std::sync::LazyLock;

static CPF: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"\b(?:\d{3}\.\d{3}\.\d{3}-\d{2}|\d{11})\b").expect("regex de CPF é válida")
});
static CNPJ: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"\b(?:\d{2}\.\d{3}\.\d{3}/\d{4}-\d{2}|\d{14})\b").expect("regex de CNPJ é válida")
});

/// Reconhecedor do CPF. Sem estado.
pub struct CpfRecognizer;

/// Reconhecedor do CNPJ numérico. Sem estado.
pub struct CnpjRecognizer;

impl Recognizer for CpfRecognizer {
    fn entity_type(&self) -> EntityType {
        EntityType::Cpf
    }

    fn scan(&self, text: &str) -> Vec<PiiEntity> {
        achar(&CPF, cpf_cnpj::cpf::validate, EntityType::Cpf, text)
    }
}

impl Recognizer for CnpjRecognizer {
    fn entity_type(&self) -> EntityType {
        EntityType::Cnpj
    }

    fn scan(&self, text: &str) -> Vec<PiiEntity> {
        achar(&CNPJ, cpf_cnpj::cnpj::validate, EntityType::Cnpj, text)
    }
}

fn achar(re: &Regex, dv_ok: fn(&str) -> bool, tipo: EntityType, text: &str) -> Vec<PiiEntity> {
    re.find_iter(text)
        .filter(|m| dv_ok(m.as_str()) && limites_ok(text, m.start(), m.end()))
        .map(|m| PiiEntity {
            entity_type: tipo.clone(),
            span: Span::new(m.start(), m.end()),
            confidence: 0.8,
        })
        .collect()
}

/// O número não pode ser pedaço de outro: nem colado a um hífen, nem separado de um algarismo só por
/// espaço, ponto ou barra. Colado a letra, algarismo ou `_`, o `\b` das regex já não casa.
fn limites_ok(text: &str, start: usize, end: usize) -> bool {
    let livre = |vizinho: Option<char>, seguinte: Option<char>| match vizinho {
        Some(' ' | '.' | '/') => !seguinte.is_some_and(|c| c.is_ascii_digit()),
        Some('-') => false,
        _ => true,
    };
    let mut antes = text[..start].chars().rev();
    let mut depois = text[end..].chars();
    livre(antes.next(), antes.next()) && livre(depois.next(), depois.next())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn achados(text: &str) -> Vec<String> {
        CpfRecognizer
            .scan(text)
            .into_iter()
            .chain(CnpjRecognizer.scan(text))
            .map(|e| text[e.span.start..e.span.end].to_string())
            .collect()
    }

    #[test]
    fn casa_pontuado_e_corrido() {
        assert_eq!(achados("CPF 529.982.247-25."), ["529.982.247-25"]);
        assert_eq!(achados("(52998224725)"), ["52998224725"]);
        assert_eq!(achados("CNPJ 11.222.333/0001-81?"), ["11.222.333/0001-81"]);
        assert_eq!(achados("a 11222333000181 b"), ["11222333000181"]);
    }

    #[test]
    fn rejeita_dv_errado_e_repetido() {
        assert!(achados("529.982.247-26 e 11.222.333/0001-82").is_empty());
        assert!(achados("111.111.111-11 e 00000000000000").is_empty());
    }

    #[test]
    fn rejeita_pedaco_de_outro_numero() {
        for t in [
            "1 529.982.247-25",
            "529.982.247-25 1",
            "1.52998224725",
            "11222333000181/2026",
            "52998224725-",
            "x_52998224725",
        ] {
            assert!(achados(t).is_empty(), "casou em {t:?}");
        }
    }
}
