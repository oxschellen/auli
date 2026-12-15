//! texto — o que as consultas e os acórdãos fazem com o texto do `pdftotext -layout`: desfazer as ligaduras, tirar o
//! rodapé de página do SEI e juntar as linhas sem brancos repetidos.

use std::sync::LazyLock;

use regex::Regex;

/// As ligaduras que o iLovePDF deixa no texto ("identiﬁcado", "ﬂ. 49"). Sem elas, a busca não acha a palavra.
pub fn sem_ligaduras(s: &str) -> String {
    s.replace('ﬁ', "fi")
        .replace('ﬂ', "fl")
        .replace('ﬀ', "ff")
        .replace('ﬃ', "ffi")
        .replace('ﬄ', "ffl")
}

/// O rodapé de página do documento publicado pelo SEI: "SEFAZ - Despacho Padrão 001/DLO (47111310) SEI
/// 1500000042.000352/2024-59 / pg. 2", "GOVPE - Publicação 870 (44059300) SEI 1500000230.000611/2023-43 / pg. 1".
pub static RODAPE_SEI: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\bSEI\s+[\d.]+/\d{4}-\d{2}\s*/\s*pg\.\s*\d+$").unwrap());

/// O cabeçalho que o navegador imprime no alto de cada página ("30/11/26, 08:39 SEI/GOVPE - 94020874 - SEFAZ -
/// Resolução de Consulta") e o rodapé (a URL do SEI e "n/m").
pub static IMPRESSAO: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"^(?:(?:\d{2}/\d{2}/\d{2,4},?\s+\d{2}:\d{2}\s*)?SEI/GOVPE\s+-\s+\d+\s+-.*|\d{2}/\d{2}/\d{2,4},?\s+\d{2}:\d{2}|https?://sei\.pe\.gov\.br/\S*(?:\s+\d{1,3}/\d{1,3})?|\d{1,3}/\d{1,3})$",
    )
    .unwrap()
});

/// Sem letra minúscula, com ao menos uma maiúscula: o nome de quem assina, o título de seção. "ª" e "º" são minúsculas
/// para o Unicode e não contam.
pub fn caixa_alta(s: &str) -> bool {
    s.chars().any(char::is_uppercase)
        && !s
            .chars()
            .any(|c| c.is_lowercase() && !matches!(c, 'ª' | 'º'))
}

/// Os espaços antes do 1º caractere: o `-layout` centraliza o nome de quem assina.
pub fn recuo(l: &str) -> usize {
    l.len() - l.trim_start().len()
}

/// As linhas juntas, com uma linha em branco no máximo entre dois trechos e nenhuma nas pontas.
pub fn sem_brancos_repetidos<S: AsRef<str>>(linhas: &[S]) -> String {
    let mut out: Vec<&str> = Vec::new();
    for l in linhas {
        let l = l.as_ref();
        if l.is_empty() && out.last().is_none_or(|u| u.is_empty()) {
            continue;
        }
        out.push(l);
    }
    while out.last().is_some_and(|u| u.is_empty()) {
        out.pop();
    }
    out.join("\n")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ligaduras_caixa_alta_e_brancos() {
        assert_eq!(sem_ligaduras("identiﬁcado, ﬂ. 49"), "identificado, fl. 49");
        assert!(caixa_alta("JULGADORA FULANA DE TAL"));
        assert!(caixa_alta("ACÓRDÃO 1ª TJ Nº 0001/2025"));
        assert!(!caixa_alta("Auditor Fiscal"));
        assert!(!caixa_alta("1/3"));
        assert_eq!(recuo("    RESPOSTA"), 4);
        assert_eq!(sem_brancos_repetidos(&["", "a", "", "", "b", ""]), "a\n\nb");
        assert!(RODAPE_SEI.is_match(
            "SEFAZ - Despacho Padrão 001/DLO (47111310) SEI 1500000042.000352/2024-59 / pg. 2"
        ));
        assert!(
            RODAPE_SEI.is_match(
                "GOVPE - Publicação 162 (34997011) SEI 1500000230.000138/2023-02 / pg. 1"
            )
        );
        assert!(!RODAPE_SEI.is_match("processo SEI 1500000230.000138/2023-02, à fl. 3"));
    }
}
