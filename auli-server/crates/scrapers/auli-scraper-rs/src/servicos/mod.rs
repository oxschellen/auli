// servicos scraper (SEFAZ-RS).
//
// A listagem de cada público vem do endpoint JSON interno do CMS (sem navegador); o ureq busca cada
// página de detalhe e raspa a descrição (`extrair_descricoes` / `utils`). Os arquivos per-tipo são gravados durante o
// scrape (recuperação de falha) em `raw/scrape/<filename>.json` — subdiretório próprio para não
// colidir com os per-público que o `process` deriva em `raw/<slug>.json` — e agregados em
// `Vec<ServicoRaw>` no snapshot. A derivação dos artefatos (contrato, prints, per-público, index) é
// o `auli-collections process`.

mod extrair_descricoes;
mod types;
mod utils;

use auli_scraper_kit::PerPublicoServicos;
use types::TipoServicos;

/// Raspa os serviços do RS e grava a coleta no snapshot de serviços (`<id>-servicos-snapshot.json`).
pub fn run(data_dir: &str, use_cache: bool) -> Result<(), Box<dyn std::error::Error>> {
    let tipos = utils::get_tipo_servicos();
    let failed = extrair_descricoes::extrair_descricoes_json(data_dir, use_cache)?;
    let mut inputs = load_per_tipo(data_dir, &tipos)?;
    um_link_por_servico(&mut inputs);
    marcar_encerrados(&mut inputs);
    write_servicos_snapshot(data_dir, &inputs, publicos_ordem_from(&tipos))?;
    report_failed_detail_urls(&failed);
    if tabela_de_parcelamento_mudou(&inputs) {
        eprintln!(
            "⚠️  O portal trocou a figura da tabela de parcelas (servico=1701), e a tabela digitada saiu do texto. \
             Conferir a figura nova e atualizar TABELA_PARCELAMENTO e FIGURA_PARCELAMENTO em extrair_descricoes.rs."
        );
    }
    println!("🎉 Coleta de serviços gravada no snapshot.");
    Ok(())
}

/// Agrega os per-público em memória em `Vec<ServicoRaw>` e grava a coleta no snapshot.
fn write_servicos_snapshot(
    data_dir: &str,
    inputs: &PerPublicoServicos,
    publicos_ordem: Vec<auli_contract::Publico>,
) -> Result<(), Box<dyn std::error::Error>> {
    let items = auli_scraper_kit::aggregate_servicos(inputs);
    auli_contract::snapshot::write_servicos(
        crate::ENTITY,
        data_dir,
        &crate::scraper_info(),
        publicos_ordem,
        items,
    )?;
    Ok(())
}

/// Programas com prazo de adesão vencido que continuam no portal sem aviso no título (conferidos em 31/12/2026).
/// Lista à mão: a data do fim vem escrita de um jeito em cada ficha, e marcar um programa aberto seria pior.
const ENCERRADOS: [&str; 8] = [
    "2163", // dispensa do ajuste ST, 2º semestre de 2022
    "2226", // Plano Rio Grande, 13/12/2024
    "2243", // isenção de caminhões e ônibus (enchentes), 31/03/2025
    "2977", // Refaz Frigoríficos, 29/05/2026
    "3149", // edital 2/25, 30/04/2026
    "4404", // edital 3/26, 18/12/2026
    "4485", // Refaz Óticas, 30/11/2026
    "4548", // Refaz Cervejarias, 30/11/2026
];

/// Põe no título a marca que o portal usa nas FAQs e que os prompts do chat já explicam ao modelo. Sem ela, a
/// ficha inteira esconde o prazo, e o chat oferece o programa como opção para parcelar hoje.
fn marcar_encerrados(inputs: &mut PerPublicoServicos) {
    for s in inputs.iter_mut().flat_map(|(_, servicos)| servicos) {
        let id = s.link.rsplit_once("servico=").map_or("", |(_, id)| id);
        if ENCERRADOS.contains(&id) && !s.titulo.contains("encerrado") {
            s.titulo = format!("{} (encerrado)", s.titulo.trim_end());
        }
    }
}

/// A ficha 1701 veio sem a tabela digitada: a figura já não é a que ela transcreve.
fn tabela_de_parcelamento_mudou(inputs: &PerPublicoServicos) -> bool {
    inputs.iter().flat_map(|(_, servicos)| servicos).any(|s| {
        s.link.ends_with("servico=1701")
            && !s
                .descricao
                .contains(extrair_descricoes::ABERTURA_PARCELAMENTO)
    })
}

/// O portal dá ao mesmo serviço um endereço por público (`/servicos-ao-cidadao/servicos?servico=1705` e
/// `/servicos-a-empresas/servicos?servico=1705`), com a mesma ficha. Fica o do primeiro público que o lista, e a
/// agregação, que junta por link, vê um serviço só, com uma ocorrência em cada público.
fn um_link_por_servico(inputs: &mut PerPublicoServicos) {
    let mut primeiro = std::collections::HashMap::new();
    for s in inputs.iter_mut().flat_map(|(_, servicos)| servicos) {
        if let Some((_, id)) = s.link.rsplit_once("servico=") {
            s.link = primeiro
                .entry(id.to_string())
                .or_insert_with(|| s.link.clone())
                .clone();
        }
    }
}

/// Lê os arquivos per-tipo (na ordem de `tipos`) para a agregação — o scrape os grava
/// incrementalmente como recuperação de falha. Arquivo ausente é ignorado.
fn load_per_tipo(
    data_dir: &str,
    tipos: &[TipoServicos],
) -> Result<PerPublicoServicos, Box<dyn std::error::Error>> {
    let mut loaded = Vec::new();
    for tipo in tipos {
        let path = utils::scrape_recovery_path(data_dir, &tipo.filename);
        if !std::path::Path::new(&path).exists() {
            continue;
        }
        loaded.push((tipo.tipo.clone(), utils::load_servicos_from_json(&path)?));
    }
    Ok(loaded)
}

/// `publicos_ordem` do snapshot a partir da lista de tipos (`tipo` -> `nome`, `filename` -> `slug`).
fn publicos_ordem_from(tipos: &[TipoServicos]) -> Vec<auli_contract::Publico> {
    tipos
        .iter()
        .map(|t| auli_contract::Publico {
            nome: t.tipo.clone(),
            slug: t.filename.clone(),
        })
        .collect()
}

/// Prints a summary of the detail-page URLs that failed to load during the scrape.
fn report_failed_detail_urls(failed: &[String]) {
    if failed.is_empty() {
        println!("✅ Todas as páginas de detalhe carregaram com sucesso.");
        return;
    }

    eprintln!(
        "\n⚠️  {} página(s) de detalhe falharam ao carregar:",
        failed.len()
    );
    for url in failed {
        eprintln!("  - {}", url);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn o_mesmo_servico_em_dois_publicos_vira_um_so_com_duas_ocorrencias() {
        let servico = |publico: &str, id: &str| auli_contract::ServicoPerPublico {
            id: 1,
            tipo: publico.into(),
            classe: "Débitos".into(),
            orgao: "RECEITA".into(),
            link: format!("https://exemplo.test/{publico}/servicos?servico={id}"),
            titulo: "T".into(),
            descricao: "a\nb\nc\ncorpo".into(),
        };
        let mut inputs = vec![
            ("Cidadãos".into(), vec![servico("cidadao", "1705")]),
            (
                "Empresas".into(),
                vec![servico("empresas", "1705"), servico("empresas", "17")],
            ),
        ];
        um_link_por_servico(&mut inputs);
        let itens = auli_scraper_kit::aggregate_servicos(&inputs);
        let resumo: Vec<(&str, usize)> = itens
            .iter()
            .map(|i| (i.link.as_str(), i.ocorrencias.len()))
            .collect();
        assert_eq!(
            resumo,
            [
                ("https://exemplo.test/cidadao/servicos?servico=1705", 2),
                ("https://exemplo.test/empresas/servicos?servico=17", 1),
            ]
        );
    }

    #[test]
    fn so_o_programa_da_lista_ganha_a_marca_e_uma_vez_so() {
        let servico = |id: &str, titulo: &str| auli_contract::ServicoPerPublico {
            id: 1,
            tipo: "Empresas".into(),
            classe: "Débitos".into(),
            orgao: "RECEITA".into(),
            link: format!("https://exemplo.test/servicos?servico={id}"),
            titulo: titulo.into(),
            descricao: String::new(),
        };
        let mut inputs = vec![(
            "Empresas".into(),
            vec![
                servico("4485", "Refaz Óticas "),
                servico("2226", "Plano (encerrado)"),
                servico("1705", "Consultar débitos"),
            ],
        )];
        marcar_encerrados(&mut inputs);
        let titulos: Vec<&str> = inputs[0].1.iter().map(|s| s.titulo.as_str()).collect();
        assert_eq!(
            titulos,
            [
                "Refaz Óticas (encerrado)",
                "Plano (encerrado)",
                "Consultar débitos"
            ]
        );
    }

    #[test]
    fn a_coleta_avisa_quando_o_1701_vem_sem_a_tabela_digitada() {
        let coleta = |id: &str, descricao: &str| -> PerPublicoServicos {
            let servico = auli_contract::ServicoPerPublico {
                id: 1,
                tipo: "Empresas".into(),
                classe: "Débitos".into(),
                orgao: "RECEITA".into(),
                link: format!("https://exemplo.test/servicos?servico={id}"),
                titulo: "T".into(),
                descricao: descricao.into(),
            };
            vec![("Empresas".into(), vec![servico])]
        };
        let com = format!(
            "a\nb\nc\n{}\nO pagamento",
            extrair_descricoes::ABERTURA_PARCELAMENTO
        );
        assert!(!tabela_de_parcelamento_mudou(&coleta("1701", &com)));
        assert!(tabela_de_parcelamento_mudou(&coleta(
            "1701",
            "a\nb\nc\nO pagamento"
        )));
        assert!(!tabela_de_parcelamento_mudou(&coleta(
            "1702",
            "a\nb\nc\nO pagamento"
        )));
    }
}
