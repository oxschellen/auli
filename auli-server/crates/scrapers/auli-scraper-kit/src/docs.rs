//! Emissão da árvore `.md` de consultas pelos produtores (G5).
//!
//! Cada scraper de consultas grava **um `.md` por consulta inédita** em
//! `data/<id>/docs/consultas/`, em vez de despejar tudo num `.txt` intermediário. O documento nasce
//! **pendente** (sem `## resumo`) — quem preenche é o passo `auli-collections <id> sinopse`.
//!
//! **"Existe ⇒ pula" é o incremental**, e é também a proteção: um `.md` já na árvore pode carregar
//! uma sinopse que custou LLM, então re-coletar nunca o toca. O contrato (`mddoc`) é quem decide o
//! nome do arquivo (slug do `numero`) e a forma; aqui só ficam o laço, a contagem e o relatório.

use std::path::Path;

use anyhow::Result;
use auli_contract::mddoc;

use crate::pessoais::Marcas;

/// Uma consulta coletada, na forma mínima que o documento precisa.
pub struct DocParaEmitir<'a> {
    pub numero: &'a str,
    pub assunto: &'a str,
    pub link: &'a str,
    pub corpo: &'a str,
}

/// Emite os documentos inéditos em `dir`; devolve `(criados, pulados)`. O CPF, o CNPJ e a chave de nota viram marca
/// aqui ([`Marcas`]).
///
/// Não remove nada: a árvore só cresce por aqui. `numero` que não gera slug, ou dois `numero`
/// distintos disputando o mesmo arquivo, são **erro** — violação de identidade. A checagem mora no
/// contrato (`escrever_lote_se_ausente`), que é quem enxerga o lote inteiro; aqui só adaptamos a
/// forma do scraper.
pub fn emitir_consultas(dir: &Path, docs: &[DocParaEmitir<'_>]) -> Result<(usize, usize)> {
    let lote: Vec<(mddoc::DocHeader, String)> = docs
        .iter()
        .map(|d| {
            let mut h = mddoc::cabecalho_jurisprudencia(d.numero, d.assunto, d.link);
            let mut corpo = d.corpo.to_string();
            Marcas::default().fechar(&mut [&mut h.ementa, &mut corpo]);
            (h, corpo)
        })
        .collect();
    mddoc::escrever_lote_se_ausente(dir, &lote)
}

/// Relatório padrão dos produtores, para as 4 entidades falarem a mesma língua.
pub fn relatar(dir: &Path, criados: usize, pulados: usize) {
    println!(
        "✅ árvore {}: {criados} novo(s), {pulados} já existente(s) (pulados). \
         Rode `auli-collections <id> sinopse` para preencher os pendentes.",
        dir.display()
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn o_documento_nasce_com_a_marca_no_lugar_do_numero() {
        let dir = std::env::temp_dir().join(format!("auli-kit-docs-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let doc = |numero, assunto, corpo| DocParaEmitir {
            numero,
            assunto,
            link: "https://exemplo.test",
            corpo,
        };
        let docs = [
            doc(
                "CONSULTA 1/2024",
                "ICMS. CNPJ 11.222.333/0001-81.",
                "CNPJ 11.444.777/0001-61, sócio de CPF 529.982.247-25, e 11.222.333/0001-81.",
            ),
            // A conta recomeça em cada documento.
            doc("CONSULTA 2/2024", "ICMS.", "CNPJ 11.444.777/0001-61."),
        ];
        assert_eq!(emitir_consultas(&dir, &docs).unwrap(), (2, 0));
        let ler = |nome: &str| {
            mddoc::parse_doc(&std::fs::read_to_string(dir.join(nome)).unwrap()).unwrap()
        };
        let (h, _, corpo) = ler("consulta-1-2024.md");
        assert_eq!(h.ementa, "ICMS. CNPJ [CNPJ 1].");
        assert_eq!(corpo, "CNPJ [CNPJ 2], sócio de CPF [CPF 1], e [CNPJ 1].");
        assert_eq!(ler("consulta-2-2024.md").2, "CNPJ [CNPJ 1].");
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
