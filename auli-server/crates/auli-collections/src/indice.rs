//! Subcomando `indice` — deriva o **índice leve de jurisprudência** que o frontend consome.
//!
//! Fonte é a árvore `data/<id>/docs/<colecao>/*.md` (fonte única desde a G5b); destino é
//! `data/<id>/raw/<id>-<colecao>-index.json`, de onde o `build-frontend-public.sh` já copia todo
//! `raw/*.json` para `auli-frontend/public/<id>/`.
//!
//! Serve as coleções de **jurisprudência** — as do contrato com `exige_resumo()`: `consultas` (o
//! default, para não quebrar quem já roda `auli-collections <id> indice`) e `acordaos`. O que muda entre
//! elas é só o diretório, o nome do artefato e o relatório — a leitura, a ordenação e o shape da
//! entrada são os mesmos, porque o formato do `.md` é o mesmo desde a unificação do vocabulário.
//!
//! **Leve = sem o `corpo`.** A tab de Consultas Formais passa a mostrar a sinopse e um link para o portal,
//! e busca sobre `[numero, assunto, resumo]`. É a mesma escolha da G3 no servidor (pack leve +
//! leitura tardia do corpo), agora do lado do navegador: SP cai de 147 MB para ~20 MB.
//!
//! **Ordem: do mais recente para o mais antigo**, por [`chave_cronologica`]. A lista era ordenada
//! por nome de arquivo (`slug(numero)`), o que punha o número antes do ano — os nº 1 de todos os
//! anos vinham juntos. Ordenar aqui, e não no navegador, é o que torna isso grátis: o artefato chega
//! pronto, e a aba do SP renderiza progressivamente 15,6 mil entradas.
//!
//! Derivação pura: rode de novo depois de qualquer passo que mexa na árvore (`sinopse` ou os
//! scrapers) e o resultado é função só do que está no disco.

use std::cmp::Reverse;
use std::path::Path;

use auli_contract::{Kind, mddoc};
use serde::Serialize;

use crate::domain::entities::EntityConfig;
use crate::errors::Result;

/// Uma entrada do índice. É o `DocumentoPack` do contrato menos o `doc_path` e o `kind` (que só
/// interessam ao servidor) — o navegador não tem como ler a árvore.
///
/// Os nomes dos campos são os do vocabulário ANTIGO (`numero`/`assunto`) de propósito: este JSON é
/// contrato com o frontend, não com a árvore. Renomeá-los quebraria a tab sem ganho nenhum — e no
/// TARF eles continuam descrevendo o que descreviam: o número do acórdão e a ementa.
#[derive(Serialize)]
struct Entrada {
    numero: String,
    assunto: String,
    /// A síntese do documento: a sinopse LLM nas consultas, a fundamentação do cabeçalho no TARF.
    /// Vazia se o `.md` ainda está pendente.
    resumo: String,
    link: String,
}

pub fn run(entity: &EntityConfig, colecao: Kind) -> Result<()> {
    let dir = docs_dir(entity, colecao)?;
    if !dir.exists() {
        println!(
            "ℹ️  {} não tem árvore de {} ({}); nada a derivar.",
            entity.id,
            colecao.plural(),
            dir.display()
        );
        return Ok(());
    }

    let mut entradas = ler_arvore(&dir)?;
    let pendentes = entradas.iter().filter(|e| e.resumo.is_empty()).count();

    // Do mais RECENTE para o mais antigo — a aba do frontend renderiza progressivamente, então esta
    // ordem decide o que o usuário vê primeiro, e ordenar 15,6 mil entradas no navegador custaria
    // caro. `sort_by_cached_key` calcula a chave 1× por item (não a cada comparação) e é estável, o
    // que preserva a ordem de nome de arquivo entre os que empatam ou não têm chave.
    entradas.sort_by_cached_key(|e| match chave_cronologica(&e.numero) {
        Some((ano, seq)) => (0u8, Reverse(ano), Reverse(seq)),
        None => (1u8, Reverse(0), Reverse(0)),
    });

    let sem_chave: Vec<&str> = entradas
        .iter()
        .filter(|e| chave_cronologica(&e.numero).is_none())
        .map(|e| e.numero.as_str())
        .collect();

    let destino = format!(
        "{}/{}-{}-index.json",
        entity.data_dir,
        entity.id,
        colecao.as_str()
    );
    std::fs::write(&destino, serde_json::to_string_pretty(&entradas)?)?;

    println!(
        "✅ {} ({} {}, {pendentes} sem resumo)",
        destino,
        entradas.len(),
        colecao.plural()
    );
    if pendentes > 0 {
        // O remédio difere por coleção: a sinopse das consultas vem de um passo LLM; a do TARF é
        // extraída na coleta (a fundamentação do cabeçalho), então mandar rodar `sinopse` aqui seria
        // um beco — aquele passo varre só `docs/consultas/`.
        match colecao {
            Kind::Consultas => println!(
                "⚠️  rode `auli-collections {} sinopse` e derive de novo.",
                entity.id
            ),
            Kind::Acordaos => println!(
                "⚠️  acórdão sem resumo não deveria existir: a coleta usa a ementa como fallback \
                 quando não há fundamentação. Investigue o `.md` antes de publicar."
            ),
            // Inalcançável: `run` só é chamado com coleção de jurisprudência (a guarda está no
            // `main.rs`, que recusa qualquer `Kind` sem `exige_resumo`). O braço existe porque o
            // `match` é exaustivo, e é ele que vai apontar aqui se um dia isso mudar.
            Kind::Servicos | Kind::Faqs | Kind::Legislacao => println!(
                "⚠️  {} não é coleção de jurisprudência — o `## resumo` não se aplica.",
                colecao
            ),
        }
    }
    if !sem_chave.is_empty() {
        let amostra: Vec<&str> = sem_chave.iter().take(5).copied().collect();
        let reticencias = if sem_chave.len() > 5 { ", …" } else { "" };
        println!(
            "⚠️  {} de {} sem ano no `numero` — foram para o FIM da lista, sem data inventada: {}{}",
            sem_chave.len(),
            entradas.len(),
            amostra.join("; "),
            reticencias
        );
    }
    Ok(())
}

/// Diretório da árvore da coleção: `data/<id>/docs/<colecao>` (irmão de `raw/`, que é o `data_dir`).
///
/// Local, e não o `sinopse::docs_dir`, porque aquele é — corretamente — fixo em `consultas`: o passo
/// de sinopse só existe para a coleção que precisa de LLM.
pub(crate) fn docs_dir(entity: &EntityConfig, colecao: Kind) -> Result<std::path::PathBuf> {
    let base = Path::new(&entity.data_dir)
        .parent()
        .ok_or_else(|| format!("data_dir sem pai: {}", entity.data_dir))?;
    Ok(base.join("docs").join(colecao.as_str()))
}

/// Chave cronológica extraída do `numero`: `(ano, sequência)`. `None` quando o formato não é
/// reconhecido — aí o item vai para o FIM da lista, nunca ganha uma data chutada.
///
/// **Por que sair do `numero`:** não existe data de publicação em lugar nenhum do pipeline. O
/// frontmatter do `.md` tem só `sinopse_gerada_em`, que é quando NÓS geramos a sinopse, não quando o
/// consulta saiu. O ano vive dentro do próprio `numero`, em dois formatos — ambos conferidos contra o
/// acervo real (SP 15.605 / SC 1.743 / PR 2.060 / RS 372: 100% parseáveis):
///
/// - **`<seq>/<ano>`** — SP (`RESPOSTA À CONSULTA TRIBUTÁRIA 1000/2012`), PR (`CONSULTA Nº 1/2007`),
///   SC (`CONSULTA COPAT nº 0001/11`), RJ (`Consulta Tributária nº 001/26`; o sufixo de letra vem
///   depois do ano, `001/23A`, ou colado na sequência, `023A/21`), PE (`Resolução de Consulta nº
///   39/2026`; os acórdãos do TATE, `Acórdão 1ª TJ nº 0084/2025`, com o sufixo `-A` na sequência,
///   `0001-A/2025`). Ano de 4 ou 2 dígitos.
/// - **`<seq>/<AA>/<câmara>`** — os acórdãos do CCMG (`Acórdão 25.293/26/1ª`, `6.090/26/CE`): a
///   câmara (`1ª`, `2ª`, `3ª` ou `CE`) sai, e o ponto de milhar da sequência também.
/// - **`<seq>-<câmara>/<AA>`** — os acórdãos do CONSEF/BA (`Acórdão CJF nº 0120-11/23`, a retificação
///   `0037-11/24-A`): a câmara são os dois dígitos depois do hífen (`11` = a 1ª, `12` = a 2ª) e sai.
/// - **`<AA><NNN>` colado** — RS (`PARECER Nº 99028` = 1999 nº 028; `PARECER Nº 00070` = 2000 nº
///   070). Exige os 5 dígitos zero-padded: com menos, não há como distinguir ano+sequência de uma
///   sequência solta, e chutar seria pior que mandar para o fim.
/// - **`<AA>70<NNNNNNNNN>`** — os acórdãos do TAT/SC (`ACÓRDÃO 2670000035874` = 2026 nº
///   000035874), o padrão de número do contencioso de SC: 13 dígitos com o `70` fixo nas posições 3
///   e 4 (`docs/ESTUDO-SC-TAT.md`). Não cabe no `u32` inteiro, por isso tem o seu ramo.
/// - **`<AAAA><S><NNNN>`** — os acórdãos do CONTRIB/SE (`Acórdão CONTRIB/SE nº 202530041` = 2025 nº 41
///   da série 3): 9 dígitos colados, o ano, a série (de 1 a 3, pelo órgão) e a ordem. A série não entra na
///   chave. Vem antes do ramo da barra, que aqui é a de "/SE".
///
/// **Pivô de século** no ano de 2 dígitos: `> 30` ⇒ 1900+, senão 2000+. Sem ele o parecer do RS de
/// 1999 (`99…`) apareceria como o mais recente do acervo inteiro. O corte em 30 cobre a faixa real
/// (RS 96–26, SC 11–26) com folga até 2030.
///
/// A ordenação por esta chave é a razão de a lista NÃO ser mais lexicográfica: `slug(numero)` põe o
/// número antes do ano, então os nº 1 de todos os anos vinham juntos.
fn chave_cronologica(numero: &str) -> Option<(i32, u32)> {
    // CONTRIB/SE: `20AASNNNN`, 9 dígitos colados: o ano, a série (1 a 3) e 4 da ordem.
    if let Some((v, 9)) = digitos_finais(numero)
        && v / 10_000_000 == 20
        && matches!(v / 10_000 % 10, 1..=3)
    {
        return Some(((v / 100_000) as i32, v % 10_000));
    }
    // `<seq>/<ano>`: a barra é o separador em SP/PR/SC/RJ. `rsplit_once` para o caso de haver outra
    // barra antes (nenhum acervo tem hoje, mas o ano é sempre o último campo). No RJ o sufixo de
    // letra pode vir colado na sequência (`023A/21`): uma maiúscula no fim dela sai, e no TATE/PE o
    // hífen antes dela (`0001-A/2025`). No CCMG a
    // câmara vem depois do ano (`25.293/26/1ª`, `6.090/26/CE`) e sai antes, e o ponto de milhar da
    // sequência também.
    let numero = numero
        .rsplit_once('/')
        .filter(|(_, c)| matches!(*c, "1ª" | "2ª" | "3ª" | "CE"))
        .map_or(numero, |(n, _)| n);
    if let Some((antes, depois)) = numero.rsplit_once('/') {
        let (ano_bruto, digitos) = digitos_iniciais(depois)?;
        let antes = antes.replace('.', "");
        let seq = antes
            .strip_suffix(|c: char| c.is_ascii_uppercase())
            .map_or(antes.as_str(), |s| s.strip_suffix('-').unwrap_or(s));
        // CONSEF/BA: `0120-11` é o nº 120 da câmara 11.
        let seq = seq
            .rsplit_once('-')
            .filter(|(n, c)| {
                c.len() == 2
                    && c.bytes().all(|b| b.is_ascii_digit())
                    && n.ends_with(|c: char| c.is_ascii_digit())
            })
            .map_or(seq, |(n, _)| n);
        return Some((ano_pleno(ano_bruto, digitos)?, digitos_finais(seq)?.0));
    }
    // TAT/SC: `AA70NNNNNNNNN`, 13 dígitos com o `70` fixo.
    let fim: String = numero
        .trim_end()
        .chars()
        .rev()
        .take_while(char::is_ascii_digit)
        .collect::<Vec<_>>()
        .into_iter()
        .rev()
        .collect();
    if fim.len() == 13 && &fim[2..4] == "70" {
        return Some((
            ano_pleno(fim[..2].parse().ok()?, 2)?,
            fim[4..].parse().ok()?,
        ));
    }
    // RS: `AANNN` colado, exatamente 5 dígitos.
    let (v, digitos) = digitos_finais(numero)?;
    if digitos != 5 {
        return None;
    }
    Some((ano_pleno(v / 1000, 2)?, v % 1000))
}

/// Ano de 2 ou 4 dígitos → ano pleno. Qualquer outra largura é `None` (formato desconhecido).
fn ano_pleno(v: u32, digitos: usize) -> Option<i32> {
    match digitos {
        4 => Some(v as i32),
        2 => Some(if v > 30 {
            1900 + v as i32
        } else {
            2000 + v as i32
        }),
        _ => None,
    }
}

/// Corrida de dígitos no INÍCIO de `s` (após aparar espaços) + quantos dígitos tem — o comprimento
/// é o que decide 2 vs 4 dígitos de ano, então não pode ser perdido no `parse`.
fn digitos_iniciais(s: &str) -> Option<(u32, usize)> {
    let d: String = s
        .trim_start()
        .chars()
        .take_while(char::is_ascii_digit)
        .collect();
    (!d.is_empty()).then(|| Some((d.parse().ok()?, d.len())))?
}

/// Corrida de dígitos no FIM de `s` (após aparar espaços) + quantos dígitos tem.
fn digitos_finais(s: &str) -> Option<(u32, usize)> {
    let rev: String = s
        .trim_end()
        .chars()
        .rev()
        .take_while(char::is_ascii_digit)
        .collect();
    let d: String = rev.chars().rev().collect();
    (!d.is_empty()).then(|| Some((d.parse().ok()?, d.len())))?
}

/// Lê a árvore em ordem estável (nome do arquivo — a mesma ordem do `auli update`). Arquivo que não
/// parseia é **erro**: um documento sumir do índice em silêncio é pior do que a derivação falhar.
fn ler_arvore(dir: &Path) -> Result<Vec<Entrada>> {
    let mut caminhos: Vec<_> = std::fs::read_dir(dir)?
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| p.is_file() && p.extension().is_some_and(|e| e == "md"))
        .collect();
    caminhos.sort();

    let mut out = Vec::with_capacity(caminhos.len());
    for caminho in caminhos {
        let texto = std::fs::read_to_string(&caminho)?;
        let (header, sinopse, _corpo) = mddoc::parse_doc(&texto).map_err(|e| {
            format!(
                "`{}` não parseia ({e}) — corrija antes de derivar o índice",
                caminho.display()
            )
        })?;
        out.push(Entrada {
            numero: header.titulo,
            assunto: header.ementa,
            resumo: sinopse.unwrap_or_default(),
            link: header.link,
        });
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Os formatos REAIS dos acervos, um por linha, com a chave que devem produzir.
    #[test]
    fn chave_cobre_os_formatos_reais_dos_quatro_acervos() {
        let casos = [
            // SP e PR: ano de 4 dígitos depois da barra.
            ("RESPOSTA À CONSULTA TRIBUTÁRIA 1000/2012", (2012, 1000)),
            ("RESPOSTA À CONSULTA TRIBUTÁRIA 997/2012", (2012, 997)),
            ("CONSULTA Nº 1/2007", (2007, 1)),
            ("CONSULTA Nº 99/2022", (2022, 99)),
            // SC: ano de 2 dígitos, sequência zero-padded.
            ("CONSULTA COPAT nº 0001/11", (2011, 1)),
            ("CONSULTA COPAT nº 0175/14", (2014, 175)),
            // RJ: ano de 2 dígitos; o sufixo de letra vem depois do ano ou colado na sequência.
            ("Consulta Tributária nº 001/26", (2026, 1)),
            ("Consulta Tributária nº 001/23A", (2023, 1)),
            ("Consulta Tributária nº 014/22R", (2022, 14)),
            ("Consulta Tributária nº 023A/21", (2021, 23)),
            ("Consulta Tributária nº 065/22-esclarec", (2022, 65)),
            // RS: AANNN colado, com as 7 grafias de prefixo do acervo.
            ("PARECER Nº 99028", (1999, 28)),
            ("PARECER Nº 00070", (2000, 70)),
            ("Informação n.º 15001", (2015, 1)),
            ("INFORMAÇÃO Nº 26003", (2026, 3)),
            ("PARECER N° 21015", (2021, 15)),
            // TARF: `<seq>/<AA>`, com as grafias de prefixo do acervo (as quatro mais frequentes
            // cobrem 21,5 mil dos 22,5 mil acórdãos; o resto varia só no prefixo, que a chave ignora).
            ("ACÓRDÃO 510/24", (2024, 510)),
            ("ACÓRDÃO Nº 1389/12", (2012, 1389)),
            ("ACÓRDÃO DO PLENO Nº 082/18", (2018, 82)),
            ("ACÓRDÃO PLENO 128/24", (2024, 128)),
            ("ACÓRDÃO N° 1389/12", (2012, 1389)),
            ("Acordão 003/21", (2021, 3)),
            // TAT/SC: `AA70` + 9 dígitos.
            ("ACÓRDÃO 2670000035874", (2026, 35874)),
            ("ACÓRDÃO 1970000035114", (2019, 35114)),
            ("ACÓRDÃO 1270000059023", (2012, 59023)),
            // CCMG/MG: `<seq>/<AA>/<câmara>`, a sequência com ponto de milhar.
            ("Acórdão 25.293/26/1ª", (2026, 25293)),
            ("Acórdão 22.482/20/2ª", (2020, 22482)),
            ("Acórdão 23.947/21/3ª", (2021, 23947)),
            ("Acórdão 6.090/26/CE", (2026, 6090)),
            ("Acórdão 999/20/CE", (2020, 999)),
            // PE: as Resoluções de Consulta da DLO e os acórdãos do TATE, com o sufixo `-A`.
            ("Resolução de Consulta nº 39/2026", (2026, 39)),
            // MT: a área, que também tem barra, vem antes do número (D-MTCON-4).
            ("Solução de Consulta UDCR/UNERC nº 207/2026", (2026, 207)),
            ("Informação CDCR/SUCOR nº 353-A/2022", (2022, 353)),
            // GO: o número sem zeros à esquerda (D-GOCON-4).
            ("Parecer GEOT nº 124/2023", (2023, 124)),
            ("Parecer GEOT nº 9/2025", (2025, 9)),
            // SE: as três espécies de parecer, com a mesma forma.
            ("Parecer Consultivo SEFAZ/SE nº 13/2026", (2026, 13)),
            ("Parecer Normativo SEFAZ/SE nº 1/2026", (2026, 1)),
            ("Parecer Deliberativo SEFAZ/SE nº 68/2024", (2024, 68)),
            // PI, ES e RO: o setor antes do número; a GETRI é de dois estados (D-PICON-4, D-ESCON-5, D-ROCON-4).
            ("Parecer UNATRI nº 263/2023", (2023, 263)),
            ("Parecer GETRI nº 853/2026", (2026, 853)),
            ("Parecer Normativo GETRI nº 46/2026", (2026, 46)),
            // RR, MA, DF e AL: as soluções de consulta, e a ineficácia do DF, com numeração própria.
            ("Solução de Consulta DPAF nº 7/2024", (2024, 7)),
            ("Solução de Consulta SEFAZ/MA nº 22/2025", (2025, 22)),
            ("Solução de Consulta COTRI nº 24/2026", (2026, 24)),
            ("Declaração de Ineficácia COTRI nº 3/2024", (2024, 3)),
            ("Solução de Consulta nº 349/2026", (2026, 349)),
            ("Despacho DLO nº 001/2024", (2024, 1)),
            ("Acórdão 1ª TJ nº 0084/2025", (2025, 84)),
            ("Acórdão Pleno nº 0001-A/2025", (2025, 1)),
            // CCMT/MT: o número do processo, que tem o ano em que foi aberto, não o do julgamento.
            ("Acórdão CCMT – Processo nº 51521148/2026", (2026, 51521148)),
            ("Acórdão CCMT – Processo nº 5838446/2020", (2020, 5838446)),
            // CERF/ES: o órgão antes do número; o Pleno com o tipo do recurso entre parênteses.
            ("Acórdão CERF 2ª Câmara nº 288/2026", (2026, 288)),
            ("Acórdão CERF Pleno (Revista) nº 001/2026", (2026, 1)),
            ("Súmula CERF nº 004/2015", (2015, 4)),
            // TAT/MS: o "/MS" do tribunal antes do número, sem zeros à esquerda (D-TATMS-4).
            ("Acórdão TAT/MS nº 1/2026", (2026, 1)),
            ("Acórdão TAT/MS nº 594/2026", (2026, 594)),
            // TARF/DF: o órgão entre o tribunal e o número; a súmula com o ano (D-TARFDF-4, D-TARFDF-10).
            ("Acórdão TARF/DF 1ª Câmara nº 173/2024", (2024, 173)),
            ("Acórdão TARF/DF Pleno nº 97/2026", (2026, 97)),
            ("Súmula TARF/DF nº 12/2025", (2025, 12)),
            // CONSEF/BA: a câmara depois do hífen, e o "-A" da retificação depois do ano (D-CONSEF-4, D-CONSEF-5).
            ("Acórdão CJF nº 0120-11/23", (2023, 120)),
            ("Acórdão CJF nº 0529-12/24", (2024, 529)),
            ("Acórdão CJF nº 0037-11/24-A", (2024, 37)),
            // CAT/GO: a forma do TAT/MS (D-CATGO-5); o 12350/2024 é da fonte, e não um erro de leitura.
            ("Acórdão CAT/GO nº 12/2026", (2026, 12)),
            ("Acórdão CAT/GO nº 12350/2024", (2024, 12350)),
            // CONTRIB/SE: o ano, a série e a ordem colados (D-CCSE-4). As três séries se misturam no ano.
            ("Acórdão CONTRIB/SE nº 202530041", (2025, 41)),
            ("Acórdão CONTRIB/SE nº 202010532", (2020, 532)),
            ("Acórdão CONTRIB/SE nº 202620007", (2026, 7)),
            // CRF, a sigla de três tribunais: PB, AM (com o órgão, D-CRFAM-5) e RR, que decide por resolução.
            ("Acórdão CRF/PB nº 505/2026", (2026, 505)),
            ("Acórdão CRF/AM 1ª Câmara nº 68/2026", (2026, 68)),
            ("Acórdão CRF/AM Pleno nº 5/2021", (2021, 5)),
            ("Resolução CRF/RR nº 190/2026", (2026, 190)),
            // TARF/PI: o 2º julgamento com o mesmo número leva o órgão no fim (D-TARFPI-4).
            ("Acórdão TARF/PI nº 159/2020", (2020, 159)),
            ("Acórdão TARF/PI nº 213/2024 (Tribunal Pleno)", (2024, 213)),
            // TATE/RO: a câmara antes do número; o processo depois, quando o número se repete (D-TATERO-4).
            ("Acórdão TATE/RO 1ª Câmara nº 246/2020", (2020, 246)),
            (
                "Acórdão TATE/RO 1ª Câmara nº 224/2022 (PAT 20182900100001)",
                (2022, 224),
            ),
            ("Acórdão TATE/RO 2ª Câmara nº 224-A/2021", (2021, 224)),
            ("Acórdão TATE/RO Câmara Plena nº 4/2026", (2026, 4)),
            ("Súmula TATE/RO nº 7/2023", (2023, 7)),
            // O PDF escaneado: sem o número, vale o mês da sessão (D-TATERO-9).
            (
                "Acórdão TATE/RO – PAT nº 20192900400001 (sessão de 09/2025)",
                (2025, 9),
            ),
            // CERF/AP: a sigla é a do CERF do ES, e o "/AP" separa.
            ("Acórdão CERF/AP nº 42/2026", (2026, 42)),
            ("Acórdão CERF/AP nº 25-A/2023", (2023, 25)),
            // TARF/MA: seis algarismos no processo em papel; o dossiê anterior leva a marca no fim (D-TARFMA-3,
            // D-TARFMA-7).
            ("Acórdão TARF/MA nº 50/2026", (2026, 50)),
            ("Acórdão TARF/MA nº 600001/2026", (2026, 600001)),
            ("Acórdão TARF/MA nº 1/2022 (Dossiê anterior)", (2022, 1)),
            ("Acórdão TARF/MA nº 2/2025 (Dossiê anterior)", (2025, 2)),
            // TIT/SP: a data do julgamento no fim; o ano é o último campo, a câmara não entra.
            (
                "ACÓRDÃO AIIM 4111123-0 PEDIDO DE RETIFICAÇÃO 06/09/2023",
                (2023, 9),
            ),
        ];
        for (numero, esperada) in casos {
            assert_eq!(chave_cronologica(numero), Some(esperada), "{numero}");
        }
    }

    #[test]
    fn so_jurisprudencia_tem_indice() {
        // A guarda que o `main.rs` aplica ao 3º argumento: `Kind` conhece quatro coleções, e só as
        // de jurisprudência derivam índice leve. `servicos` é nome VÁLIDO de coleção — o que o
        // recusa aqui é o `exige_resumo`, não o parse.
        let aceita = |s: &str| Kind::parse(s).filter(|k| k.exige_resumo());
        assert_eq!(aceita("consultas"), Some(Kind::Consultas));
        assert_eq!(aceita("acordaos"), Some(Kind::Acordaos));
        assert_eq!(aceita("tarf"), None, "o nome antigo não vale na CLI");
        assert_eq!(aceita("pareceres"), None, "o nome antigo não vale na CLI");
        assert_eq!(aceita("servicos"), None, "coleção sem `## resumo`");
        assert_eq!(aceita("acordao"), None, "nome errado erra alto");
    }

    #[test]
    fn cada_colecao_le_e_escreve_no_seu_lugar() {
        // A troca que este enum existe para impedir: derivar o índice de uma coleção lendo a árvore
        // da outra produziria um JSON com nome certo e conteúdo errado.
        let ent = EntityConfig {
            id: "rs".into(),
            name: "SEFAZ-RS".into(),
            system_prompt: String::new(),
            data_dir: "/tmp/x/rs/raw".into(),
        };
        assert!(
            docs_dir(&ent, Kind::Consultas)
                .unwrap()
                .ends_with("docs/consultas")
        );
        assert!(
            docs_dir(&ent, Kind::Acordaos)
                .unwrap()
                .ends_with("docs/acordaos")
        );
    }

    /// O pivô de século é o que impede o RS de 1999 de virar o mais recente do acervo.
    #[test]
    fn pivo_de_seculo_separa_1999_de_2026() {
        let noventa_nove = chave_cronologica("PARECER Nº 99028").unwrap();
        let vinte_seis = chave_cronologica("PARECER Nº 26003").unwrap();
        assert_eq!(noventa_nove.0, 1999);
        assert_eq!(vinte_seis.0, 2026);
        assert!(
            vinte_seis > noventa_nove,
            "2026 tem de ser mais recente que 1999"
        );
        // A fronteira do pivô: 30 ainda é 2030; 31 cai para 1931.
        assert_eq!(ano_pleno(30, 2), Some(2030));
        assert_eq!(ano_pleno(31, 2), Some(1931));
    }

    /// Formato desconhecido devolve `None` — o item vai para o fim, sem data chutada.
    #[test]
    fn formato_desconhecido_nao_ganha_data() {
        for numero in [
            "PARECER SEM NUMERO",
            "PARECER Nº 70",         // 2 dígitos: indistinguível de sequência solta
            "PARECER Nº 1234",       // 4 dígitos colados: idem
            "PARECER Nº 123456",     // 6 dígitos: fora do AANNN
            "CONSULTA Nº 1/7",       // ano de 1 dígito
            "CONSULTA Nº /2012",     // sem sequência
            "ACÓRDÃO 2612345678901", // 13 dígitos sem o `70` do TAT
            "ACÓRDÃO 267000003587",  // 12 dígitos
            "Acórdão CONTRIB/SE nº 202540041", // a série 4 do CONTRIB não existe
            "ACÓRDÃO 192530041",     // 9 dígitos sem o `20` do CONTRIB
            "Súmula CAT/GO nº 3",    // sem ano: a barra é a do nome do tribunal
            "Súmula TATE/RO nº 1",
            "Enunciado TATE/RO nº 6",
            "Súmula CRF/PB nº 3",
            "",
        ] {
            assert_eq!(chave_cronologica(numero), None, "{numero:?}");
        }
    }

    /// A ordenação que o `run` aplica: mais recente primeiro, sem-chave no fim, estável entre eles.
    #[test]
    fn ordena_do_mais_recente_ao_mais_antigo_com_sem_chave_no_fim() {
        let numeros = [
            "CONSULTA Nº 1/2007",
            "SEM CHAVE A",
            "CONSULTA Nº 5/2024",
            "CONSULTA Nº 1/2024",
            "SEM CHAVE B",
            "PARECER Nº 99028",
        ];
        let mut v: Vec<&str> = numeros.to_vec();
        v.sort_by_cached_key(|n| match chave_cronologica(n) {
            Some((ano, seq)) => (0u8, Reverse(ano), Reverse(seq)),
            None => (1u8, Reverse(0), Reverse(0)),
        });
        assert_eq!(
            v,
            vec![
                "CONSULTA Nº 5/2024", // 2024 nº 5 antes de 2024 nº 1 — desempate pela sequência
                "CONSULTA Nº 1/2024",
                "CONSULTA Nº 1/2007",
                "PARECER Nº 99028", // 1999, o mais antigo COM chave
                "SEM CHAVE A",      // ordem de chegada preservada entre os sem chave
                "SEM CHAVE B",
            ]
        );
    }
}
