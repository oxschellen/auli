//! acordaos — os acórdãos do TATE (Tribunal Administrativo Tributário do Estado de Pernambuco), a segunda instância
//! administrativa de PE (o par do TARF do RS, do TAT de SC, do CCRF do PR, do TIT de SP e do CCMG de MG). Estudo e
//! decisões D-TATE-1..11: `docs/ESTUDO-PE-Consultas-Acordaos.md` (§5, §11.3).
//!
//! FONTE (D-TATE-1) — as cinco bibliotecas de inteiro teor do site, pela view `Forms/AllItems.aspx` ordenada por
//! "Modificado" ([`crate::biblioteca`]). As linhas já lidas ficam em `acordaos-bibliotecas.json`, com a data de
//! modificação mais recente de cada biblioteca: a 1ª rodada lê as bibliotecas inteiras (~300 páginas, ~40 min); as
//! seguintes, só até a 1ª página mais velha que essa data.
//!
//! RECORTE (D-TATE-2, D-TATE-3) — os acórdãos das Turmas Julgadoras e do Pleno de 2020 em diante. As Decisões de 1ª
//! instância ("1ª Inst.2020" na biblioteca de 2015–2020; as de 2021 em diante têm bibliotecas próprias, que não são
//! lidas) e o arquivo "OBSERVAÇÃO ACÓRDÃOS 128 e 129 PLENO" ficam fora.
//!
//! IDENTIDADE (D-TATE-5, D-TATE-6) — (colegiado, número, sufixo "-A", ano). O colegiado e o ano vêm da coluna da view
//! ("Turma 1/2025", "2026" no Pleno, "Pleno/2020"); o número e o sufixo, do nome do arquivo, digitado à mão
//! ([`NUMERO_NOME`]). Título `Acórdão 1ª TJ nº 0084/2025`, `Acórdão Pleno nº 0001-A/2025`. Dois arquivos da mesma
//! identidade: as cópias de mesmo nome em duas bibliotecas ficam com a mais nova; entre o original e a republicação,
//! fica a republicação. O resto é falha, listada.
//!
//! DOCUMENTO (D-TATE-7, D-TATE-10) — `## resumo` = a ementa com o dispositivo, sem LLM: no dossiê do e-Fisco, o
//! "Conteúdo do Acórdão"; no padrão do DOE, da ementa (depois do "EMENTA:" ou, sem ele, do relator) até a data do
//! julgamento ("(d.j. 24.09.24)") ou o fim do parágrafo. `ementa` = o trecho em caixa alta do começo do resumo, ou as
//! primeiras frases, quando ele é só o rótulo do tributo ("ICMS."). `## corpo` = o texto do PDF sem as folhas de rosto
//! do e-Fisco ("Documento inserido como arquivo…"), sem as assinaturas eletrônicas, sem o rodapé de validação e sem o
//! markup que o e-Fisco imprime ("&lt;style…&gt;"). `link` = a URL do PDF na biblioteca.
//!
//! ESCANEADOS (D-TATE-8) — o PDF sem texto (2020 inteiro e o 1º semestre de 2021) entra com a ementa e o dispositivo
//! do Ementário do TATE de 2013–2024 (dois PDFs, lidos uma vez e guardados como texto), e o corpo avisa que o inteiro
//! teor está só no PDF. O escaneado fora do Ementário fica de fora e é listado.
//!
//! SÓ RELATÓRIO E VOTO (D-TATE-11) — o PDF com texto, mas sem a ementa publicada (o Pleno 0001–0007, 0010 e
//! 0012/2022 e a 1ª TJ 0058/2022), entra com a ementa e o dispositivo do Ementário, como o escaneado, e o corpo do PDF.
//! O PDF que traz o número de outro acórdão do colegiado no ano é o do vizinho, trocado, e continua fora.
//!
//! INCREMENTAL — "existe ⇒ pula": o acórdão com `.md` nem baixa o PDF. O texto extraído fica em
//! `cache/acordaos/texto/` (D-TATE-9). O arquivo que a view mostra modificado depois da coleta, ou a republicação que
//! chegou depois, é listado para revisão: o `.md` não muda sozinho. O `--usecache` não vai à rede.

use std::collections::{BTreeMap, HashMap};
use std::path::Path;
use std::sync::LazyLock;

use anyhow::{Context, Result, bail};
use regex::Regex;
use serde::{Deserialize, Serialize};

use auli_contract::mddoc::{self, DocHeader};
use auli_scraper_kit::pessoais::{Marcas, juntar_partidos, sem_marca_partida};
use auli_scraper_kit::{clean, decode_entities, pdf};

use crate::biblioteca::{self, HOST, Linha};
use crate::rede::{Rede, codificar};
use crate::texto::{
    IMPRESSAO, RODAPE_SEI, caixa_alta, recuo, sem_brancos_repetidos, sem_ligaduras,
};

const DOCS_DIR: &str = "../data/pe/docs/acordaos";
/// As linhas lidas das bibliotecas e a data de modificação mais recente de cada uma.
const ESTADO: &str = "acordaos-bibliotecas.json";
/// D-TATE-2.
const ANO_MINIMO: u32 = 2020;
/// Guarda contra lista truncada: 3.955 acórdãos de 2020+ em 14/12/2026.
const MIN_ACORDAOS: usize = 3800;
/// Documentos por escrita na árvore.
const LOTE: usize = 200;
const MAX_FALHAS_SEGUIDAS: usize = 5;
/// Menos letras e algarismos que isto é PDF escaneado: o menor acórdão com texto da amostra tem ~3.100.
const MIN_TEXTO: usize = 500;

/// As bibliotecas de inteiro teor, da mais antiga para a mais nova (§5.1). A cópia de mesmo nome fica com a mais nova.
const BIBLIOTECAS: [(&str, Tipo); 5] = [
    ("/Servicos/TATE/Acordo Inteiro Teor", Tipo::Mista),
    (
        "/Servicos/TATE/AcórdaosInteiroTeor_a_partir_2021/Acrdos de Turmas",
        Tipo::Turmas,
    ),
    (
        "/Servicos/TATE/AcórdaosInteiroTeor_a_partir_2021/Acrdos do Pleno",
        Tipo::Pleno,
    ),
    (
        "/Servicos/TATE/AcordaosInteiroTeor_a_partir_2025/acordaos_do_turma_2025",
        Tipo::Turmas,
    ),
    (
        "/Servicos/TATE/AcordaosInteiroTeor_a_partir_2025/acordaos_do_pleno_2025",
        Tipo::Pleno,
    ),
];

/// O Ementário do TATE de 2013–2024, um PDF do Pleno e um das Turmas (§5.7).
const EMENTARIOS: [(&str, &str); 2] = [
    (
        "/Servicos/TATE/Acordaos  Primeira Turma/2013 - 2024 - PLENO.pdf",
        "ementario-pleno.txt",
    ),
    (
        "/Servicos/TATE/Acordaos  Primeira Turma/2013 - 2024 - TURMAS.pdf",
        "ementario-turmas.txt",
    ),
];

const AVISO_ESCANEADO: &str = "O inteiro teor deste acórdão está só no PDF do link, que é imagem escaneada, sem texto. \
     Abaixo, a ementa e o dispositivo publicados no DOE, como o Ementário do TATE de 2013–2024 os reproduz.";
const AVISO_SEM_EMENTA: &str = "O PDF do link traz só o relatório e o voto, sem a ementa publicada no DOE. A ementa e o \
     dispositivo do resumo são os do Ementário do TATE de 2013–2024.";

/// O que a coluna de agrupamento da biblioteca diz.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Tipo {
    /// A biblioteca de 2015–2020: "Turma 2/2017", "Pleno/2020", "1ª Inst.2020".
    Mista,
    /// "Turma 1/2025".
    Turmas,
    /// "2026": o colegiado é o da biblioteca.
    Pleno,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
enum Colegiado {
    Turma(u8),
    Pleno,
}

/// Um acórdão (D-TATE-5). A ordem é ano → colegiado → número → sufixo.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
struct Id {
    ano: u32,
    colegiado: Colegiado,
    numero: u32,
    /// O sufixo "-A" (§5.2): outro acórdão, não uma versão do de mesmo número.
    a: bool,
}

impl Id {
    fn titulo(&self) -> String {
        let colegiado = match self.colegiado {
            Colegiado::Turma(n) => format!("{n}ª TJ"),
            Colegiado::Pleno => "Pleno".to_string(),
        };
        let a = if self.a { "-A" } else { "" };
        format!("Acórdão {colegiado} nº {:04}{a}/{}", self.numero, self.ano)
    }
}

/// Uma linha da view guardada no estado.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
struct Arquivo {
    nome: String,
    modificado: String,
    grupo: String,
}

#[derive(Debug, Default, Serialize, Deserialize)]
struct Biblio {
    /// A data de modificação mais recente lida, `AAAA-MM-DD HH:MM`.
    corte: String,
    /// Os acórdãos de [`ANO_MINIMO`] em diante, por URL.
    arquivos: BTreeMap<String, Arquivo>,
}

#[derive(Debug, Default, Serialize, Deserialize)]
struct Estado {
    bibliotecas: BTreeMap<String, Biblio>,
}

/// (nome ou título, motivo), para a lista do fim da rodada.
type Motivo = (String, String);

/// Um acórdão com o arquivo que entra.
#[derive(Debug, PartialEq)]
struct Escolhido {
    id: Id,
    url: String,
    /// A identidade tem mais de um arquivo (republicação ou cópia).
    varios: bool,
}

/// O que sai do texto de um acórdão.
#[derive(Debug, PartialEq)]
struct Lido {
    ementa: String,
    resumo: String,
    corpo: String,
}

impl Lido {
    /// Com as marcas no lugar do CPF e do CNPJ, que saem antes de a ementa ser cortada do resumo.
    fn novo(resumo: &str, mut corpo: String) -> Self {
        let mut marcas = Marcas::default();
        let mut resumo = marcas.tirar(resumo);
        let mut ementa = ementa_curta(&resumo);
        marcas.fechar(&mut [&mut ementa, &mut resumo, &mut corpo]);
        Self {
            ementa,
            resumo,
            corpo,
        }
    }
}

pub fn run(data_dir: &str, use_cache: bool) -> Result<()> {
    // 1) As bibliotecas, e as guardas antes de qualquer download.
    let caminho_estado = Path::new(data_dir).join(ESTADO);
    let mut estado: Estado = match std::fs::read_to_string(&caminho_estado) {
        Ok(t) => serde_json::from_str(&t)
            .with_context(|| format!("{} ilegível", caminho_estado.display()))?,
        Err(_) => Estado::default(),
    };
    let rede = (!use_cache).then(Rede::new);
    let mut mudaram: Vec<String> = Vec::new();
    match &rede {
        Some(rede) => {
            for (caminho, tipo) in BIBLIOTECAS {
                let b = estado.bibliotecas.entry(caminho.to_string()).or_default();
                let corte = (!b.corte.is_empty()).then(|| b.corte.clone());
                let (linhas, paginas) = biblioteca::percorrer(rede, caminho, corte.as_deref())?;
                let (novos, mudados, estranhos) = juntar(b, tipo, &linhas);
                println!(
                    "📚 {caminho}: {paginas} página(s), {} linha(s), {novos} acórdão(s) novo(s) na lista.",
                    linhas.len()
                );
                for (nome, motivo) in &estranhos {
                    eprintln!("  ⤫ {nome}: {motivo}");
                }
                mudaram.extend(mudados);
            }
            gravar(&caminho_estado, &estado)?;
        }
        None if estado.bibliotecas.is_empty() => {
            bail!(
                "--usecache sem a lista das bibliotecas ({}): rode sem ele antes",
                caminho_estado.display()
            )
        }
        None => {}
    }
    let (escolhidos, fora_da_lista, falhas_da_lista) = escolher(&estado);
    println!(
        "📇 TATE: {} acórdãos de {ANO_MINIMO} em diante, {} arquivo(s) fora da lista.",
        escolhidos.len(),
        fora_da_lista.len()
    );
    for (nome, motivo) in &fora_da_lista {
        eprintln!("  ⤫ {nome}: {motivo}");
    }
    if escolhidos.len() < MIN_ACORDAOS {
        bail!(
            "as bibliotecas deram {} acórdãos (< {MIN_ACORDAOS}); abortando para não truncar.",
            escolhidos.len()
        );
    }

    // 2) Os PDFs dos acórdãos sem `.md`, em lotes.
    let dir = Path::new(DOCS_DIR);
    std::fs::create_dir_all(dir).with_context(|| format!("criar {DOCS_DIR}"))?;
    let cache = Path::new(data_dir).join("cache/acordaos");
    let textos = cache.join("texto");
    std::fs::create_dir_all(&textos).with_context(|| format!("criar {}", textos.display()))?;
    let (mut criados, mut pulados, mut nao_tentados, mut escaneados, mut sem_ementa) =
        (0usize, 0usize, 0usize, 0usize, 0usize);
    let mut rever: Vec<(String, String)> = Vec::new();
    let mut fora: Vec<(String, String)> = Vec::new();
    let mut falhas: Vec<(String, String)> = falhas_da_lista;
    let mut ementario: Option<HashMap<Id, String>> = None;
    let mut lote: Vec<(DocHeader, Option<String>, String)> = Vec::new();
    let mut seguidas = 0;
    let total = escolhidos.len();
    for (i, e) in escolhidos.iter().enumerate() {
        let titulo = e.id.titulo();
        let md = dir.join(format!("{}.md", mddoc::slug(&titulo)));
        if md.exists() {
            pulados += 1;
            if let Some(motivo) = a_rever(&md, e, &mudaram) {
                rever.push((titulo, motivo));
            }
            continue;
        }
        let t = match texto(rede.as_ref(), &textos, &e.url) {
            Ok(t) => {
                seguidas = 0;
                t
            }
            Err(err) => {
                falhas.push((titulo, format!("{err:#}")));
                seguidas += 1;
                if seguidas == MAX_FALHAS_SEGUIDAS {
                    nao_tentados = total - i - 1;
                    eprintln!(
                        "⚠️  {MAX_FALHAS_SEGUIDAS} acórdãos falharam em sequência: a rodada para aqui, e os que faltam \
                         ficam sem tentar."
                    );
                    break;
                }
                continue;
            }
        };
        let lido = if letras(&t) < MIN_TEXTO {
            escaneados += 1;
            escaneado(&e.id, carregado(&mut ementario, rede.as_ref(), &cache)?)
        } else {
            match ler(&t, &e.id) {
                Err(_) if sem_ementa_publicada(&t, &e.id) => {
                    sem_ementa += 1;
                    so_relatorio_e_voto(
                        &t,
                        &e.id,
                        carregado(&mut ementario, rede.as_ref(), &cache)?,
                    )
                }
                lido => lido,
            }
        };
        match lido {
            Ok(l) => {
                let h = mddoc::cabecalho_jurisprudencia(&titulo, &l.ementa, &e.url);
                lote.push((h, Some(l.resumo), l.corpo));
            }
            Err(motivo) => fora.push((titulo, motivo)),
        }
        if lote.len() >= LOTE {
            let (c, p) = mddoc::escrever_lote_se_ausente_com_resumo(dir, &lote)?;
            criados += c;
            pulados += p;
            lote.clear();
            println!("  … {}/{total}", i + 1);
        }
    }
    let (c, p) = mddoc::escrever_lote_se_ausente_com_resumo(dir, &lote)?;
    criados += c;
    pulados += p;

    for (titulo, motivo) in &fora {
        eprintln!("  ⤫ {titulo}: {motivo}");
    }
    for (titulo, e) in &falhas {
        eprintln!("  ❌ {titulo}: {e}");
    }
    for (titulo, motivo) in &rever {
        eprintln!("  🔁 {titulo}: {motivo}");
    }
    println!(
        "✅ árvore {}: {criados} novo(s) ({escaneados} escaneado(s) e {sem_ementa} só com relatório e voto, lidos pelo \
         Ementário), {pulados} já existente(s) (pulados), {} fora (sem as marcas do acórdão), {} falha(s), {} a rever.",
        dir.display(),
        fora.len(),
        falhas.len(),
        rever.len()
    );
    if !rever.is_empty() {
        println!(
            "  Os {} acórdão(s) a rever têm arquivo novo ou modificado depois da coleta: para recolher, apague o `.md` e \
             rode de novo.",
            rever.len()
        );
    }
    if !falhas.is_empty() {
        bail!(
            "{} acórdão(s) falharam e {nao_tentados} ficaram sem tentar; a próxima rodada tenta só eles",
            falhas.len()
        );
    }
    Ok(())
}

fn gravar(caminho: &Path, estado: &Estado) -> Result<()> {
    auli_contract::arquivo::escrever_atomico(
        caminho,
        &format!("{}\n", serde_json::to_string_pretty(estado)?),
    )
    .with_context(|| format!("gravar {}", caminho.display()))
}

/// Junta as linhas lidas ao estado da biblioteca: os acórdãos de [`ANO_MINIMO`] em diante entram ou são atualizados,
/// e o corte avança. Devolve quantos entraram, as URLs já conhecidas cuja data de modificação mudou e as linhas cujo
/// grupo a biblioteca não usa, que ficam fora e são listadas (a 1ª instância fica fora sem lista, pela D-TATE-3).
fn juntar(b: &mut Biblio, tipo: Tipo, linhas: &[Linha]) -> (usize, Vec<String>, Vec<Motivo>) {
    let mut novos = 0;
    let mut mudaram = Vec::new();
    let mut estranhos = Vec::new();
    for l in linhas {
        if l.modificado > b.corte {
            b.corte = l.modificado.clone();
        }
        match classificar(tipo, &l.grupo) {
            Some((_, ano)) if ano >= ANO_MINIMO => {}
            Some(_) => continue,
            None => {
                if !GRUPO_1A_INSTANCIA.is_match(l.grupo.trim()) {
                    let motivo =
                        format!("o grupo \"{}\" está fora do padrão da biblioteca", l.grupo);
                    estranhos.push((l.nome.clone(), motivo));
                }
                continue;
            }
        }
        let novo = Arquivo {
            nome: l.nome.clone(),
            modificado: l.modificado.clone(),
            grupo: l.grupo.clone(),
        };
        match b.arquivos.insert(l.url.clone(), novo) {
            None => novos += 1,
            Some(antes) if antes.modificado != l.modificado => mudaram.push(l.url.clone()),
            Some(_) => {}
        }
    }
    (novos, mudaram, estranhos)
}

/// "Turma 1/2025", e com o Caps Lock trocado, "tURMA 1/2021".
static GRUPO_TURMA: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)^Turma\s*(\d)\s*/\s*(\d{4})$").unwrap());
static GRUPO_1A_INSTANCIA: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^1ª\s*Inst").unwrap());
static GRUPO_PLENO: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^Pleno\s*/\s*(\d{4})$").unwrap());
static GRUPO_ANO: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^(\d{4})$").unwrap());

/// O colegiado e o ano da coluna de agrupamento (D-TATE-1). `None`: a 1ª instância ("1ª Inst.2020") ou um valor que
/// a biblioteca não usa.
fn classificar(tipo: Tipo, grupo: &str) -> Option<(Colegiado, u32)> {
    let grupo = grupo.trim();
    if let Some(c) = GRUPO_TURMA.captures(grupo)
        && tipo != Tipo::Pleno
    {
        return Some((Colegiado::Turma(c[1].parse().ok()?), c[2].parse().ok()?));
    }
    if let Some(c) = GRUPO_PLENO.captures(grupo)
        && tipo == Tipo::Mista
    {
        return Some((Colegiado::Pleno, c[1].parse().ok()?));
    }
    if let Some(c) = GRUPO_ANO.captures(grupo)
        && tipo == Tipo::Pleno
    {
        return Some((Colegiado::Pleno, c[1].parse().ok()?));
    }
    None
}

/// O número e o sufixo do nome do arquivo, digitado à mão (§5.3): `Nº 0001_2025`, `001_2023`, `0001.2025`,
/// `0105A.2025`, `0016-A.2025`, `0144-A_20224`, `0046_2021911)`, `Nº206.2022 (15)`. O ano do nome não conta: vale o
/// da coluna.
static NUMERO_NOME: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(\d{1,4})\s*(-?\s*[Aa])?\s*[._]\s*\d{4}").unwrap());
/// As marcas de republicação no fim do nome: `REP`, `Rep`, `REPUB`, `REPUBL`, `. REPUBL`, `.Repub`, `(republicado)`,
/// `REPUBLICADO pdf.pdf`, `COM ERRATA`.
static REPUBLICACAO: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)\b(?:rep|repub|republ|republicad[oa]|republicação)\b|\berrata\b").unwrap()
});

/// Os acórdãos da lista, um arquivo por identidade (D-TATE-5, D-TATE-6), na ordem da identidade; os arquivos que
/// ficam fora (o nome sem número, a "OBSERVAÇÃO") e as identidades com mais de um arquivo sem uma regra que decida.
fn escolher(estado: &Estado) -> (Vec<Escolhido>, Vec<Motivo>, Vec<Motivo>) {
    // (id) → [(biblioteca, url, arquivo)]
    let mut grupos: BTreeMap<Id, Vec<(usize, &String, &Arquivo)>> = BTreeMap::new();
    let mut fora = Vec::new();
    for (i, (caminho, tipo)) in BIBLIOTECAS.iter().enumerate() {
        let Some(b) = estado.bibliotecas.get(*caminho) else {
            continue;
        };
        for (url, a) in &b.arquivos {
            if a.nome.to_uppercase().starts_with("OBSERVA") {
                fora.push((a.nome.clone(), "não é acórdão (D-TATE-6)".to_string()));
                continue;
            }
            let Some((colegiado, ano)) = classificar(*tipo, &a.grupo) else {
                continue;
            };
            let Some(c) = NUMERO_NOME.captures(&a.nome) else {
                fora.push((
                    a.nome.clone(),
                    "o número não sai do nome do arquivo".to_string(),
                ));
                continue;
            };
            let Ok(numero) = c[1].parse() else {
                continue;
            };
            let id = Id {
                ano,
                colegiado,
                numero,
                a: c.get(2).is_some(),
            };
            grupos.entry(id).or_default().push((i, url, a));
        }
    }
    let mut out = Vec::new();
    let mut falhas = Vec::new();
    for (id, mut arquivos) in grupos {
        // A cópia de mesmo nome em duas bibliotecas: fica a da mais nova.
        arquivos.sort_by_key(|(i, _, a)| (a.nome.clone(), std::cmp::Reverse(*i)));
        arquivos.dedup_by(|x, y| x.2.nome == y.2.nome);
        let varios = arquivos.len() > 1;
        let republicados: Vec<&(usize, &String, &Arquivo)> = arquivos
            .iter()
            .filter(|(_, _, a)| REPUBLICACAO.is_match(a.nome.trim_end_matches(".pdf")))
            .collect();
        let url = match (arquivos.as_slice(), republicados.as_slice()) {
            ([(_, url, _)], _) => (*url).clone(),
            (_, [(_, url, _)]) => (*url).clone(),
            _ => {
                let nomes: Vec<&str> = arquivos.iter().map(|(_, _, a)| a.nome.as_str()).collect();
                falhas.push((
                    id.titulo(),
                    format!(
                        "{} arquivos da mesma identidade: {}",
                        nomes.len(),
                        nomes.join(" | ")
                    ),
                ));
                continue;
            }
        };
        out.push(Escolhido { id, url, varios });
    }
    (out, fora, falhas)
}

/// O motivo para rever um acórdão que já tem `.md`: o arquivo foi modificado na biblioteca depois da coleta, ou a
/// identidade tem um arquivo novo (a republicação) que não é o do `.md`.
fn a_rever(md: &Path, e: &Escolhido, mudaram: &[String]) -> Option<String> {
    if mudaram.contains(&e.url) {
        return Some("a biblioteca mostra o arquivo modificado depois da coleta".into());
    }
    if !e.varios {
        return None;
    }
    let texto = std::fs::read_to_string(md).ok()?;
    let (h, _, _) = mddoc::parse_doc(&texto).ok()?;
    (h.link != e.url).then(|| format!("o arquivo que entra agora é outro: {}", e.url))
}

/// O texto de um PDF: do cache, ou baixado e guardado nele. O escaneado fica guardado vazio.
fn texto(rede: Option<&Rede>, textos: &Path, url: &str) -> Result<String> {
    let nome = url.rsplit('/').next().unwrap_or_default();
    let cache = textos.join(format!("{}.txt", mddoc::slug(nome)));
    if let Ok(t) = std::fs::read_to_string(&cache) {
        return Ok(t);
    }
    let Some(rede) = rede else {
        bail!("sem o texto no cache (--usecache)");
    };
    let t = pdf::extrair(&rede.get(url)?)?.texto;
    std::fs::write(&cache, &t).with_context(|| format!("gravar {}", cache.display()))?;
    Ok(t)
}

fn letras(t: &str) -> usize {
    t.chars().filter(|c| c.is_alphanumeric()).count()
}

static PAGINA_DE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^Página \d+ de \d+$").unwrap());
static NUMERO_PAGINA: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^\d{1,3}$").unwrap());
/// O endereço do rodapé do SEI, com o CEP às vezes partido na linha seguinte ("240, Telefone:", "50010-240, Telefone:").
static ENDERECO: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"^(?:SECRETARIA DA FAZENDA DO ESTADO DE PERNAMBUCO|Rua Imperador .*|(?:\d{5}-)?\d{3}, Telefone:.*)$",
    )
    .unwrap()
});
static CONTEUDO: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^Conteúdo do Acórdão:\s*(.*)$").unwrap());
static RECIFE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)^Recife\s*,\s*\d").unwrap());
/// "ACÓRDÃO 1ª TJ Nº 0084/2025(05)", "ACÓRDÃO PLENO Nº0252/2021(08)", "ACÓRDÃO 2ª TJ Nº 0001-A/2025(06)", e as
/// grafias do Ementário de 2020–2021: "ACÓRDÃO DA 1ª TJ 0001/2021(09)", "ACÓRDÃO 4ª TJ Nª 0001/2021(02)",
/// "ACÓRDÃO DA 2° TJ N° 0016/2021(13)", "ACÓRDÃO PLENO 0008/2020(01)". O sufixo vem também com sublinhado
/// ("0009_A/2025").
static NUMERO_TEXTO: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"(?i)AC[ÓO]RD[ÃA]O\s+(?:DA\s+)?(PLENO|(\d)\s*[ª°º]\s*T\.?\s*J\.?)\s*(?:N\s*[º°oª]?\.?\s*)?(\d{1,4})\s*([-_]?\s*A\b)?\s*/\s*(\d{4})",
    )
    .unwrap()
});
/// A publicação conjunta, com os números na lista: "ACÓRDÃOS 1ª TJ NºS 098/2024(06); 099/2024(06); … E
/// 108/2024(06)", e sem o "S": "ACÓRDÃOS 2ª TJ Nº 0148/2024(02); 0149/2024(02); …".
static NUMEROS_TEXTO: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"(?i)AC[ÓO]RD[ÃA]OS\s+(?:DA\s+)?(PLENO|(\d)\s*[ª°º]\s*T\.?\s*J\.?)\s*N\s*[º°o]?\s*S?\.?\s*((?:\d{1,4}\s*(?:-?\s*A\b)?\s*/\s*\d{4}\s*(?:\(\d{1,2}\))?\s*(?:[;,]|\bE\b)?\s*)+)",
    )
    .unwrap()
});
static NUMERO_DA_LISTA: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(\d{1,4})\s*(?:-?\s*[Aa]\b)?\s*/\s*(\d{4})").unwrap());
/// A data do julgamento posta por engano logo depois do rótulo, que se repete: "EMENTA: (d.j 27/03/2024). EMENTA:
/// RECURSO ESPECIAL…".
static DATA_E_ROTULO: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^\s*\(\s*d\.?\s*j\.?\s*[\d./\s]{6,14}\)\.?\s*EMENT\s?A\s*[:.]\s*").unwrap()
});
/// O rótulo que abre o "Conteúdo do Acórdão" de alguns dossiês: "EMENTA:", "ACÓRDÃO EMENTA:".
static ROTULO_INICIAL: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)^(?:AC[ÓO]RD[ÃA]O\s+)?EMENT\s?A\s*[:.]\s*").unwrap());
/// O dispositivo: "ACORDA, por unanimidade…", "acordam os membros…".
static ACORDA: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)\bACORDA").unwrap());
/// O dispositivo do Ementário sem o "ACORDA": "decide a 2ª. Turma Julgadora, por maioria de votos, julgar…".
static DECIDE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\bdecide\b").unwrap());
/// O fim do dispositivo do Ementário sem a data: a linha terminada em ponto, ou o ponto antes do "Recife, <data>" da
/// assinatura ("…declarar NULO o auto de infração.Recife, 18 de março de 2020.").
static FIM_DISPOSITIVO: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\.(?:\n|\s*Recife\b)").unwrap());
/// O rótulo da ementa, com as grafias da fonte ("EMENT A:", "E M E NTA:", "EMENTA.").
static ROTULO_EMENTA: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\bE\s?M\s?E\s?N\s?T\s?A\s*[:.]\s*").unwrap());
static RELATOR: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)\bRELATOR[A]?\s*:").unwrap());
static FIM_FRASE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\.\s+").unwrap());
/// A data do julgamento que fecha o dispositivo: "(d.j.08.09.25)", "(dj 14.05.2024)", "(dj 15/12/2021)".
static DATA_JULGAMENTO: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)\(\s*d\.?\s*j\.?\s*[\d./\s]{6,14}\)\.?").unwrap());

/// A marca de estilo do relatório do e-Fisco, impressa como texto e escapada: "&lt;style fontName=&quot;Arial&quot;
/// size=&quot;12.0&quot;&gt;", "&lt;/style&gt;", ou cortada no fim da linha ("…relatora. &lt;style").
static MARCA_ESTILO: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?m)&lt;/?style\b(?:[^&]{0,80}(?:&quot;[^&]{0,80}&quot;[^&]{0,80})*&gt;|[^&\n]*$)")
        .unwrap()
});
/// O resto do atributo de estilo do Word no "Conteúdo do Acórdão", que acaba em `"="">` (ou, escapado,
/// `&amp;quot;=&amp;quot;&amp;quot;&amp;gt;`): com o CSS do Word, às vezes partido em linhas
/// ("mso-bidi-font-family:timesnewromanpsmt;mso-font-kerning:0pt"="">EMENTA:"), ou sem ele ("font-size:="" 10pt;"="">",
/// "bold"="">").
static RESTO_ESTILO: LazyLock<Regex> = LazyLock::new(|| {
    const FIM: &str = r#"(?:"\s*=\s*""\s*>|&amp;quot;\s*=\s*&amp;quot;&amp;quot;\s*&amp;gt;)"#;
    Regex::new(&format!(
        r#"(?:[\w"=-]+;)?mso-[^>]{{0,400}}?{FIM}|(?:\S*=""\s+)*[^\s"]*{FIM}"#
    ))
    .unwrap()
});

/// O texto sem o markup que o e-Fisco imprime e com as entidades decodificadas, que às vezes vêm escapadas duas
/// vezes ("NFC-e&amp;apos;s", "&amp;quot;a&amp;quot;").
fn sem_markup(t: &str) -> String {
    let t = MARCA_ESTILO.replace_all(t, "");
    let t = RESTO_ESTILO.replace_all(&t, "");
    decode_entities(&decode_entities(&t)).replace("&apos;", "'")
}

/// A ementa, o resumo e o corpo (D-TATE-7). `Err(motivo)` quando o texto não tem nem o "Conteúdo do Acórdão" nem a
/// ementa do padrão do DOE, ou quando o número no texto é de outro acórdão.
fn ler(bruto: &str, id: &Id) -> Result<Lido, String> {
    let linhas = sem_rosto_nem_assinaturas(&juntar_partidos(&sem_markup(&sem_ligaduras(bruto))));
    let limpas: Vec<String> = linhas.iter().map(|l| clean(l)).collect();
    let resumo = if let Some(i) = limpas.iter().position(|l| CONTEUDO.is_match(l)) {
        conteudo_efisco(&linhas, &limpas, i)?
    } else {
        paragrafo_doe(&limpas.join("\n"), id)?
    };
    if letras(&resumo) < 20 {
        return Err("a ementa saiu vazia".into());
    }
    Ok(Lido::novo(&resumo, sem_brancos_repetidos(&limpas)))
}

/// O "Conteúdo do Acórdão" do dossiê do e-Fisco: até a linha "Recife, <data>", sem o nome de quem assina, centralizado
/// em caixa alta logo acima dela.
fn conteudo_efisco(linhas: &[String], limpas: &[String], i: usize) -> Result<String, String> {
    let fim = (i + 1..limpas.len())
        .find(|&k| RECIFE.is_match(&limpas[k]))
        .ok_or("sem a linha \"Recife, <data>\" depois do \"Conteúdo do Acórdão\"")?;
    let mut ate = fim;
    while ate > i + 1
        && (limpas[ate - 1].is_empty()
            || (recuo(&linhas[ate - 1]) >= 20 && caixa_alta(&limpas[ate - 1])))
    {
        ate -= 1;
    }
    let primeira = CONTEUDO
        .captures(&limpas[i])
        .map(|c| c[1].to_string())
        .unwrap_or_default();
    let resumo = clean(&format!("{primeira} {}", limpas[i + 1..ate].join(" ")));
    Ok(ROTULO_INICIAL.replace(&resumo, "").into_owned())
}

/// O parágrafo publicado no DOE: da ementa (depois do "EMENTA:"; sem ele, depois da frase do relator) até a data do
/// julgamento ou o fim do parágrafo. Quando o texto traz o número de acórdãos do mesmo colegiado, um deles tem de ser
/// o da identidade, sozinho ou na lista da publicação conjunta: o do Pleno pode citar o da Turma que revê.
fn paragrafo_doe(t: &str, id: &Id) -> Result<String, String> {
    let mesmos: Vec<regex::Captures> = NUMERO_TEXTO
        .captures_iter(t)
        .filter(|c| colegiado_do_texto(c) == Some(id.colegiado))
        .collect();
    let proprio = mesmos.iter().find(|c| {
        c[3].parse::<u32>().ok() == Some(id.numero) && c[5].parse::<u32>().ok() == Some(id.ano)
    });
    let na_lista = NUMEROS_TEXTO
        .captures_iter(t)
        .filter(|c| colegiado_do_texto(c) == Some(id.colegiado))
        .find(|c| {
            NUMERO_DA_LISTA.captures_iter(&c[3]).any(|n| {
                n[1].parse::<u32>().ok() == Some(id.numero)
                    && n[2].parse::<u32>().ok() == Some(id.ano)
            })
        });
    let desde = match (proprio.or(na_lista.as_ref()), mesmos.first()) {
        (Some(c), _) => c.get(0).expect("casou").end(),
        (None, Some(c)) => return Err(format!("o texto é do acórdão {}/{}", &c[3], &c[5])),
        (None, None) => 0,
    };
    let inicio = match ROTULO_EMENTA.find_at(t, desde) {
        Some(m) if m.start() - desde < 2000 => m.end(),
        _ => {
            let r = RELATOR
                .find_at(t, desde)
                .filter(|m| m.start() - desde < 600)
                .ok_or("sem a EMENTA e sem o relator antes dela")?;
            FIM_FRASE
                .find_at(t, r.end())
                .map(|m| m.end())
                .ok_or("sem o fim da frase do relator")?
        }
    };
    let inicio = inicio + DATA_E_ROTULO.find(&t[inicio..]).map_or(0, |m| m.end());
    let fim_paragrafo = t[inicio..].find("\n\n").map_or(t.len(), |k| inicio + k);
    let fim = DATA_JULGAMENTO
        .find_at(t, inicio)
        .filter(|m| m.start() < fim_paragrafo)
        .map_or(fim_paragrafo, |m| m.end());
    Ok(clean(&t[inicio..fim]))
}

/// O colegiado de uma menção "ACÓRDÃO PLENO Nº…" ou "ACÓRDÃO 2ª TJ Nº…".
fn colegiado_do_texto(c: &regex::Captures) -> Option<Colegiado> {
    match c.get(2) {
        Some(n) => n.as_str().parse().ok().map(Colegiado::Turma),
        None => Some(Colegiado::Pleno),
    }
}

/// O trecho em caixa alta do começo da ementa, até o último ponto antes do texto corrido, sem o número do 1º item
/// ("…RECURSO IMPROVIDO. 1." → "…RECURSO IMPROVIDO."). Se a ementa não abre em caixa alta, ou se o trecho é só o
/// rótulo do tributo ou o número do item (a ementa em caixa mista de 2020–2022: "ICMS.", "1. ICMS.", "1."), as
/// [`primeiras_frases`].
fn ementa_curta(resumo: &str) -> String {
    let palavras: Vec<&str> = resumo
        .split_whitespace()
        .take_while(|p| {
            !p.chars()
                .any(|c| c.is_lowercase() && !matches!(c, 'ª' | 'º'))
        })
        .collect();
    let mut s = palavras.join(" ");
    s.truncate(s.rfind('.').map_or(0, |i| i + 1));
    // O número do item: depois de espaço ("IMPROVIDO. 1.", "PROVIMENTO. 1 .") ou colado ao ponto ("COBRANÇA.1."), não o
    // de uma lei ("LEI 10.654.").
    loop {
        let sem_ponto = s.trim_end_matches('.').trim_end();
        let Some(i) = sem_ponto.rfind([' ', '.']) else {
            break;
        };
        let (antes, numero) = (&sem_ponto[..i], &sem_ponto[i + 1..]);
        let item = !numero.is_empty() && numero.chars().all(|c| c.is_ascii_digit());
        let colado = sem_ponto[i..].starts_with('.') && antes.ends_with(char::is_alphabetic);
        if !item || !(sem_ponto[i..].starts_with(' ') || colado) {
            break;
        }
        s = if colado {
            format!("{antes}.")
        } else {
            antes.trim_end().to_string()
        };
    }
    if alfabeticas(&s) >= MIN_LETRAS_EMENTA {
        return s;
    }
    primeiras_frases(&ITEM_INICIAL.replace(resumo, ""))
}

/// Menos letras que isto não é ementa: "Consulta.", a maior das curtas da 1ª coleta, tem 8; "ICMS. RESTITUIÇÃO.", a
/// menor das boas, 15.
const MIN_LETRAS_EMENTA: usize = 15;
/// O número do 1º item no começo do resumo: "1. ", "1 - ".
static ITEM_INICIAL: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^\d{1,2}\s*[.)–-]\s+").unwrap());

fn alfabeticas(t: &str) -> usize {
    t.chars().filter(|c| c.is_alphabetic()).count()
}

/// As frases do começo do resumo até somar [`MIN_LETRAS_EMENTA`] letras, com até 300 caracteres. A frase acaba no ponto depois de uma
/// palavra de 4 letras ou mais, seguido de maiúscula ou algarismo: não no "Nr. 393", no "art. 42", no "LC n. 520"
/// nem no número do item ("2. DESISTÊNCIA").
fn primeiras_frases(r: &str) -> String {
    let fim = r
        .match_indices(". ")
        .map(|(i, _)| i + 1)
        .find(|&i| {
            let palavra = r[..i - 1].rsplit(char::is_whitespace).next().unwrap_or("");
            alfabeticas(palavra) >= 4
                && r[i..]
                    .trim_start()
                    .starts_with(|c: char| c.is_uppercase() || c.is_ascii_digit())
                && alfabeticas(&r[..i]) >= MIN_LETRAS_EMENTA
        })
        .unwrap_or(r.len());
    let frase = &r[..fim];
    match frase.char_indices().nth(300) {
        Some((i, _)) => {
            let corte = frase[..i].rsplit_once(' ').map_or(&frase[..i], |(a, _)| a);
            format!("{}…", sem_marca_partida(corte))
        }
        None => frase.to_string(),
    }
}

/// As linhas do `pdftotext -layout` sem as folhas de rosto do e-Fisco (a página com "Documento inserido como
/// arquivo"), sem as assinaturas eletrônicas ("Documento assinado eletronicamente…", até a linha em branco), sem o
/// aviso de autenticidade do SEI e sem os rodapés de página ("SEI … / pg. N", "Página N de M", o número sozinho, o
/// endereço da Secretaria). As linhas ficam com o recuo, que diz quem assina. A página que o navegador imprimiu do
/// SEI perde o cabeçalho e o rodapé da impressão, e a quebra dela não separa parágrafos: a página acaba no meio da
/// frase.
fn sem_rosto_nem_assinaturas(texto: &str) -> Vec<String> {
    let mut out = Vec::new();
    for pagina in texto.split('\u{c}') {
        if pagina.contains("Documento inserido como arquivo") {
            continue;
        }
        // O cabeçalho da impressão ("10/05/23, 11:18 SEI/GOVPE - 36065979 - GOVPE - Publicação"), não a URL do aviso
        // de autenticidade, que toda publicação do SEI traz.
        let impressa = pagina.lines().any(|l| {
            let t = clean(l);
            t.contains("SEI/GOVPE") && IMPRESSAO.is_match(&t)
        });
        let mut no_alto = impressa;
        let mut pulando = false;
        for l in pagina.lines().map(str::trim_end) {
            let t = clean(l);
            if (impressa && IMPRESSAO.is_match(&t)) || (no_alto && t.is_empty()) {
                continue;
            }
            no_alto = false;
            if pulando {
                if t.is_empty() {
                    pulando = false;
                    out.push(String::new());
                }
                continue;
            }
            if t.starts_with("Documento assinado eletronicamente")
                || t.starts_with("A autenticidade deste documento")
            {
                pulando = true;
                continue;
            }
            if RODAPE_SEI.is_match(&t)
                || PAGINA_DE.is_match(&t)
                || NUMERO_PAGINA.is_match(&t)
                || ENDERECO.is_match(&t)
            {
                continue;
            }
            out.push(l.to_string());
        }
        if impressa {
            while out.last().is_some_and(String::is_empty) {
                out.pop();
            }
        } else {
            out.push(String::new());
        }
    }
    out
}

/// Os dois Ementários em texto: do cache, ou baixados e guardados nele. São de 2013–2024 e não mudam.
fn ler_ementarios(rede: Option<&Rede>, cache: &Path) -> Result<HashMap<Id, String>> {
    let mut out = HashMap::new();
    for (caminho, arquivo) in EMENTARIOS {
        let destino = cache.join(arquivo);
        let t = match std::fs::read_to_string(&destino) {
            Ok(t) => t,
            Err(_) => {
                let Some(rede) = rede else {
                    bail!(
                        "{}: sem o Ementário no cache (--usecache)",
                        destino.display()
                    );
                };
                let url = format!("{HOST}{}", codificar(caminho));
                println!("📖 Ementário: {url}");
                let t = pdf::extrair(&rede.get(&url)?)?.texto;
                std::fs::write(&destino, &t)
                    .with_context(|| format!("gravar {}", destino.display()))?;
                t
            }
        };
        for (id, trecho) in ementario(&t) {
            out.entry(id).or_insert(trecho);
        }
    }
    println!("📖 Ementário: {} acórdãos com ementa.", out.len());
    Ok(out)
}

/// A ementa e o dispositivo de cada acórdão do Ementário: depois do número ("ACÓRDÃO PLENO Nº0012/2020(02).
/// EMENTA: …"), do rótulo da ementa até a data do julgamento ("(dj.19.02.2020)."). Só abre uma entrada o número
/// seguido do rótulo da ementa, às vezes com o relator no meio, antes de outro número: o acórdão citado dentro de uma
/// ementa não abre. Sem a data antes da entrada seguinte (as Turmas de 2020 e 2021 não a publicavam), o dispositivo
/// acaba na 1ª linha terminada em ponto depois do "ACORDA" (ou, sem ele, do "decide"), ou no ponto antes do "Recife,
/// <data>" da assinatura: a linha seguinte abre a entrada do próximo acórdão ("REEXAME NECESSÁRIO REF. AI SF…"). Sem o
/// "ACORDA" e sem o "decide" também ("A 3ª TJ … nega provimento"), o acórdão fica sem ementa.
fn ementario(texto: &str) -> Vec<(Id, String)> {
    let mut t = sem_ligaduras(texto)
        .lines()
        .map(clean)
        .collect::<Vec<_>>()
        .join("\n");
    t.push('\n');
    let marcas: Vec<regex::Captures> = NUMERO_TEXTO.captures_iter(&t).collect();
    let entradas: Vec<(&regex::Captures, regex::Match)> = marcas
        .iter()
        .enumerate()
        .filter_map(|(k, c)| {
            let fim = c.get(0).expect("casou").end();
            let proxima = marcas
                .get(k + 1)
                .map_or(t.len(), |p| p.get(0).expect("casou").start());
            let rotulo = ROTULO_EMENTA
                .find_at(&t, fim)
                .filter(|r| r.start() - fim < 300 && r.start() < proxima)?;
            Some((c, rotulo))
        })
        .collect();
    let mut out = Vec::new();
    for (k, (c, rotulo)) in entradas.iter().enumerate() {
        let Some(colegiado) = colegiado_do_texto(c) else {
            continue;
        };
        let (Ok(numero), Ok(ano)) = (c[3].parse(), c[5].parse()) else {
            continue;
        };
        let limite = entradas
            .get(k + 1)
            .map_or(t.len(), |(p, _)| p.get(0).expect("casou").start());
        let fim = match DATA_JULGAMENTO
            .find_at(&t, rotulo.end())
            .filter(|d| d.end() <= limite)
        {
            Some(data) => data.end(),
            None => {
                let dispositivo =
                    |re: &Regex| re.find_at(&t, rotulo.end()).filter(|a| a.start() < limite);
                let Some(fim) = dispositivo(&ACORDA)
                    .or_else(|| dispositivo(&DECIDE))
                    .and_then(|a| {
                        FIM_DISPOSITIVO
                            .find(&t[a.end()..limite])
                            .map(|m| a.end() + m.start() + 1)
                    })
                else {
                    continue;
                };
                fim
            }
        };
        let id = Id {
            ano,
            colegiado,
            numero,
            a: c.get(4).is_some(),
        };
        out.push((id, clean(&t[rotulo.end()..fim])));
    }
    out
}

/// O acórdão escaneado pelo Ementário (D-TATE-8).
fn escaneado(id: &Id, ementario: &HashMap<Id, String>) -> Result<Lido, String> {
    let resumo = ementario
        .get(id)
        .ok_or("escaneado (sem texto) e fora do Ementário de 2013–2024")?;
    Ok(Lido::novo(resumo, format!("{AVISO_ESCANEADO}\n\n{resumo}")))
}

/// O Ementário, lido na 1ª vez que um acórdão precisa dele.
fn carregado<'a>(
    ementario: &'a mut Option<HashMap<Id, String>>,
    rede: Option<&Rede>,
    cache: &Path,
) -> Result<&'a HashMap<Id, String>> {
    if ementario.is_none() {
        *ementario = Some(ler_ementarios(rede, cache)?);
    }
    Ok(ementario.as_ref().expect("carregado acima"))
}

/// As linhas do texto como o [`ler`] as limpa.
fn limpas(bruto: &str) -> Vec<String> {
    sem_rosto_nem_assinaturas(&juntar_partidos(&sem_markup(&sem_ligaduras(bruto))))
        .iter()
        .map(|l| clean(l))
        .collect()
}

/// O PDF com texto que não traz a ementa publicada (D-TATE-11): sem o "Conteúdo do Acórdão" do e-Fisco e sem o número
/// de nenhum acórdão do colegiado no ano, nem o próprio, que abre o parágrafo do DOE, nem o do vizinho, que o PDF
/// trocado traz (a 2ª TJ 0082/2021 traz a 0081). O voto que cita acórdãos de outros anos (o Pleno 0001/2022 cita o
/// Pleno 110/2018) não conta.
fn sem_ementa_publicada(bruto: &str, id: &Id) -> bool {
    let t = limpas(bruto).join("\n");
    let do_ano = |c: &regex::Captures, ano: &str| {
        colegiado_do_texto(c) == Some(id.colegiado) && ano.parse::<u32>().ok() == Some(id.ano)
    };
    !t.lines().any(|l| CONTEUDO.is_match(l))
        && !NUMERO_TEXTO.captures_iter(&t).any(|c| do_ano(&c, &c[5]))
        && !NUMEROS_TEXTO.captures_iter(&t).any(|c| {
            NUMERO_DA_LISTA
                .captures_iter(&c[3])
                .any(|n| do_ano(&c, &n[2]))
        })
}

/// O acórdão que o PDF traz só com o relatório e o voto (D-TATE-11): a ementa e o dispositivo do Ementário, como no
/// escaneado, e o corpo do PDF, depois do aviso.
fn so_relatorio_e_voto(
    bruto: &str,
    id: &Id,
    ementario: &HashMap<Id, String>,
) -> Result<Lido, String> {
    let resumo = ementario
        .get(id)
        .ok_or("só o relatório e o voto, sem a ementa, e fora do Ementário de 2013–2024")?;
    Ok(Lido::novo(
        resumo,
        format!(
            "{AVISO_SEM_EMENTA}\n\n{}",
            sem_brancos_repetidos(&limpas(bruto))
        ),
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    const EFISCO: &str = include_str!("../tests/fixtures/pe-acordao-efisco.txt");
    const DOE: &str = include_str!("../tests/fixtures/pe-acordao-doe.txt");
    const DOE_SEM_ROTULO: &str = include_str!("../tests/fixtures/pe-acordao-doe-sem-rotulo.txt");
    const EMENTARIO: &str = include_str!("../tests/fixtures/pe-tate-ementario.txt");

    fn id(colegiado: Colegiado, numero: u32, a: bool, ano: u32) -> Id {
        Id {
            ano,
            colegiado,
            numero,
            a,
        }
    }

    fn linha(url: &str, nome: &str, modificado: &str, grupo: &str) -> Linha {
        Linha {
            url: url.into(),
            nome: nome.into(),
            modificado: modificado.into(),
            grupo: grupo.into(),
        }
    }

    #[test]
    fn o_titulo_tem_o_colegiado_o_numero_em_4_algarismos_e_o_sufixo() {
        assert_eq!(
            id(Colegiado::Turma(1), 84, false, 2025).titulo(),
            "Acórdão 1ª TJ nº 0084/2025"
        );
        assert_eq!(
            id(Colegiado::Pleno, 1, false, 2026).titulo(),
            "Acórdão Pleno nº 0001/2026"
        );
        assert_eq!(
            id(Colegiado::Turma(2), 1, true, 2025).titulo(),
            "Acórdão 2ª TJ nº 0001-A/2025"
        );
    }

    #[test]
    fn a_coluna_da_o_colegiado_e_o_ano_e_a_1a_instancia_fica_fora() {
        assert_eq!(
            classificar(Tipo::Turmas, "Turma 1/2025"),
            Some((Colegiado::Turma(1), 2025))
        );
        assert_eq!(
            classificar(Tipo::Pleno, "2026"),
            Some((Colegiado::Pleno, 2026))
        );
        assert_eq!(
            classificar(Tipo::Mista, "Pleno/2020"),
            Some((Colegiado::Pleno, 2020))
        );
        assert_eq!(
            classificar(Tipo::Mista, "Turma 2/2017"),
            Some((Colegiado::Turma(2), 2017))
        );
        assert_eq!(
            classificar(Tipo::Turmas, "tURMA 1/2021"),
            Some((Colegiado::Turma(1), 2021))
        );
        assert_eq!(classificar(Tipo::Mista, "1ª Inst.2020"), None);
        assert_eq!(classificar(Tipo::Turmas, "2026"), None);
        assert_eq!(classificar(Tipo::Pleno, "Turma 1/2025"), None);
    }

    #[test]
    fn o_estado_junta_as_linhas_avanca_o_corte_e_acusa_a_modificacao() {
        let mut b = Biblio::default();
        let (novos, mudaram, estranhos) = juntar(
            &mut b,
            Tipo::Mista,
            &[
                linha(
                    "u1",
                    "ACÓRDÃO PLENO Nº 0012_2020(02).pdf",
                    "2021-03-01 10:00",
                    "Pleno/2020",
                ),
                linha(
                    "u2",
                    "Decisão JT nº0627_2020(15).pdf",
                    "2021-04-29 15:33",
                    "1ª Inst.2020",
                ),
                linha(
                    "u3",
                    "Acórdão 2ª TJ 183_2017(09).pdf",
                    "2023-02-15 11:40",
                    "Turma 2/2017",
                ),
                linha(
                    "u4",
                    "ACÓRDÃO 1ª TJ Nº 0099_2021(11).pdf",
                    "2021-06-22 10:58",
                    "Turma1-2021",
                ),
            ],
        );
        assert_eq!((novos, mudaram.len()), (1, 0));
        // O grupo fora do padrão é listado; a 1ª instância e o ano antes de 2020, não.
        assert_eq!(
            estranhos,
            [(
                "ACÓRDÃO 1ª TJ Nº 0099_2021(11).pdf".to_string(),
                "o grupo \"Turma1-2021\" está fora do padrão da biblioteca".to_string()
            )]
        );
        assert_eq!(b.corte, "2023-02-15 11:40", "o corte conta toda linha lida");
        assert_eq!(b.arquivos.keys().collect::<Vec<_>>(), ["u1"]);
        let (novos, mudaram, _) = juntar(
            &mut b,
            Tipo::Mista,
            &[linha(
                "u1",
                "ACÓRDÃO PLENO Nº 0012_2020(02).pdf",
                "2024-01-01 09:00",
                "Pleno/2020",
            )],
        );
        assert_eq!((novos, mudaram), (0, vec!["u1".to_string()]));
        assert_eq!(b.corte, "2024-01-01 09:00");
    }

    fn estado(arquivos: &[(usize, &str, &str, &str)]) -> Estado {
        let mut e = Estado::default();
        for (i, url, nome, grupo) in arquivos {
            e.bibliotecas
                .entry(BIBLIOTECAS[*i].0.to_string())
                .or_default()
                .arquivos
                .insert(
                    url.to_string(),
                    Arquivo {
                        nome: nome.to_string(),
                        modificado: "2026-01-01 00:00".into(),
                        grupo: grupo.to_string(),
                    },
                );
        }
        e
    }

    #[test]
    fn os_nomes_digitados_a_mao_dao_a_identidade() {
        let e = estado(&[
            (3, "a", "ACÓRDÃO 1ª TJ Nº 0001_2025(08).pdf", "Turma 1/2025"),
            (1, "b", "ACÓRDÃO 1ª TJ Nº 001_2023(15).pdf", "Turma 1/2023"),
            (4, "c", "ACÓRDÃO PLENO Nº 0105A.2025(02).pdf", "2025"),
            (4, "d", "ACÓRDÃO PLENO Nº 0016-A.2025(08).pdf", "2025"),
            (
                1,
                "e",
                "ACÓRDÃO 2ª TJ nº 0144-A_20224(02).pdf",
                "Turma 2/2024",
            ),
            (1, "f", "ACÓRDÃO 1ª TJ Nº0046_2021911).pdf", "Turma 1/2021"),
            (2, "g", "ACÓRDÃO PLENO Nº206.2022 (15).pdf", "2022"),
            (0, "h", "Acórdão Pleno Nº 0015.2020(02).pdf", "Pleno/2020"),
            (
                2,
                "i",
                "OBSERVAÇÃO ACÓRDÃOS 128 e 129 PLENO-2024.pdf",
                "2024",
            ),
            (2, "j", "ACÓRDÃO PLENO SEM NÚMERO.pdf", "2024"),
            (0, "k", "Decisão JT nº0627_2020(15).pdf", "1ª Inst.2020"),
        ]);
        let (escolhidos, fora, falhas) = escolher(&e);
        assert!(falhas.is_empty(), "{falhas:?}");
        assert_eq!(
            escolhidos.iter().map(|e| e.id.titulo()).collect::<Vec<_>>(),
            [
                "Acórdão Pleno nº 0015/2020",
                "Acórdão 1ª TJ nº 0046/2021",
                "Acórdão Pleno nº 0206/2022",
                "Acórdão 1ª TJ nº 0001/2023",
                "Acórdão 2ª TJ nº 0144-A/2024",
                "Acórdão 1ª TJ nº 0001/2025",
                "Acórdão Pleno nº 0016-A/2025",
                "Acórdão Pleno nº 0105-A/2025",
            ]
        );
        assert_eq!(
            fora.iter().map(|(n, _)| n.as_str()).collect::<Vec<_>>(),
            [
                "OBSERVAÇÃO ACÓRDÃOS 128 e 129 PLENO-2024.pdf",
                "ACÓRDÃO PLENO SEM NÚMERO.pdf"
            ]
        );
    }

    #[test]
    fn a_republicacao_substitui_a_original_e_a_copia_fica_com_a_biblioteca_mais_nova() {
        let e = estado(&[
            (
                1,
                "orig",
                "ACÓRDÃO 2ª TJ Nº 0035_2021(02).pdf",
                "Turma 2/2021",
            ),
            (
                1,
                "rep",
                "ACÓRDÃO 2ª TJ Nº 0035_2021(02) REPUBL.pdf",
                "Turma 2/2021",
            ),
            (2, "velha", "ACÓRDÃO PLENO Nº 0101_2026(05).pdf", "2026"),
            (4, "nova", "ACÓRDÃO PLENO Nº 0101_2026(05).pdf", "2026"),
            (1, "x", "ACÓRDÃO 1ª TJ Nº 0007_2022(01).pdf", "Turma 1/2022"),
            (1, "y", "ACÓRDÃO 1ª TJ Nº 0007_2022(03).pdf", "Turma 1/2022"),
        ]);
        let (escolhidos, _, falhas) = escolher(&e);
        let urls: Vec<(String, &str, bool)> = escolhidos
            .iter()
            .map(|e| (e.id.titulo(), e.url.as_str(), e.varios))
            .collect();
        assert_eq!(
            urls,
            [
                ("Acórdão 2ª TJ nº 0035/2021".to_string(), "rep", true),
                ("Acórdão Pleno nº 0101/2026".to_string(), "nova", false),
            ]
        );
        assert_eq!(falhas.len(), 1);
        assert!(falhas[0].1.contains("2 arquivos da mesma identidade"));
    }

    #[test]
    fn o_dossie_do_efisco_da_o_conteudo_do_acordao_e_perde_as_folhas_de_rosto() {
        let l = ler(EFISCO, &id(Colegiado::Turma(1), 46, false, 2025)).unwrap();
        assert_eq!(
            l.ementa,
            "RECURSO ORDINÁRIO. CONFRONTO ENTRE DÉBITOS E CRÉDITOS. SÚMULA Nº 04/TATE. DESPROVIMENTO."
        );
        assert!(l.resumo.starts_with("RECURSO ORDINÁRIO. CONFRONTO"));
        assert!(
            l.resumo.ends_with(
                "acrescido da multa de 90% do imposto devido e dos demais consectários legais."
            ),
            "{}",
            l.resumo
        );
        assert!(
            !l.resumo.contains("FULANO"),
            "o nome de quem assina sai do resumo"
        );
        for fora in [
            "Documento inserido como arquivo",
            "Documento assinado eletronicamente",
            "Página 1 de 1",
            "Dados do Processo",
        ] {
            assert!(!l.corpo.contains(fora), "{fora:?} ficou no corpo");
        }
        assert!(l.corpo.contains("\nRELATÓRIO\n"));
        assert!(l.corpo.contains("\nVOTO\n"));
        assert!(l.corpo.contains("Conteúdo do Acórdão:"));
    }

    #[test]
    fn o_padrao_do_doe_vai_da_ementa_a_data_do_julgamento() {
        let l = ler(DOE, &id(Colegiado::Turma(2), 84, false, 2025)).unwrap();
        assert_eq!(
            l.ementa,
            "RECURSO ORDINÁRIO. AUTO DE INFRAÇÃO. OMISSÃO DE SAÍDAS. SIMPLES NACIONAL."
        );
        assert!(l.resumo.starts_with("RECURSO ORDINÁRIO. AUTO DE INFRAÇÃO."));
        assert!(
            l.resumo
                .ends_with("nos termos do voto do Relator. (d.j.08.09.25)."),
            "{}",
            l.resumo
        );
        assert!(l.corpo.contains("identificado"), "a ligadura sai");
        for fora in [
            "Documento assinado",
            "A autenticidade",
            "/ pg. 1",
            "Rua Imperador",
            "Telefone:",
        ] {
            assert!(!l.corpo.contains(fora), "{fora:?} ficou no corpo");
        }
        assert!(l.corpo.ends_with("É como voto."), "{}", l.corpo);
        // O número do texto tem de ser o da identidade.
        assert_eq!(
            ler(DOE, &id(Colegiado::Turma(2), 85, false, 2025)).unwrap_err(),
            "o texto é do acórdão 0084/2025"
        );
    }

    #[test]
    fn sem_o_rotulo_a_ementa_comeca_depois_do_relator_e_sem_data_acaba_no_paragrafo() {
        let l = ler(DOE_SEM_ROTULO, &id(Colegiado::Turma(1), 63, false, 2024)).unwrap();
        assert_eq!(
            l.ementa,
            "AUTO DE INFRAÇÃO. MULTA REGULAMENTAR. NULIDADE PARCIAL. IMPROCEDÊNCIA DO REMANESCENTE."
        );
        assert!(l.resumo.starts_with("AUTO DE INFRAÇÃO."));
        assert!(
            l.resumo
                .ends_with("julgar improcedentes os períodos fiscais restantes."),
            "{}",
            l.resumo
        );
        let sem_relator = DOE_SEM_ROTULO.replace("RELATOR:", "JULGADOR:");
        assert!(ler(&sem_relator, &id(Colegiado::Turma(1), 63, false, 2024)).is_err());
    }

    #[test]
    fn a_publicacao_conjunta_a_data_fora_do_lugar_e_a_pagina_impressa() {
        // Onze acórdãos num PDF só: o número da identidade está na lista; o 094/2023 é citado no voto.
        let conjunta = "RECURSOS ORDINÁRIOS REF. PEDIDOS DE RESTITUIÇÃO. ACÓRDÃOS\n\
            1ª TJ NºS 098/2024(06); 099/2024(06); 100/2024(06)\n\
            E 101/2024(06) RELATORA JULGADORA FULANA DE TAL. EMENTA:\n\
            RECURSOS ORDINÁRIOS. PUBLICAÇÃO IRREGULAR. PROVIMENTO. 1. A publicação não\n\
            identifica o pedido. A 1ª Turma Julgadora ACORDA, por unanimidade de votos, em dar\n\
            provimento aos recursos. (d.j. 24.09.24)\n\n\
            VOTO\n\
            Como no ACÓRDÃO 1ª TJ Nº 094/2023(01), dou provimento.\n";
        let l = ler(conjunta, &id(Colegiado::Turma(1), 99, false, 2024)).unwrap();
        assert_eq!(
            l.ementa,
            "RECURSOS ORDINÁRIOS. PUBLICAÇÃO IRREGULAR. PROVIMENTO."
        );
        assert!(
            l.resumo
                .ends_with("em dar provimento aos recursos. (d.j. 24.09.24)"),
            "{}",
            l.resumo
        );
        assert_eq!(
            ler(conjunta, &id(Colegiado::Turma(1), 102, false, 2024)).unwrap_err(),
            "o texto é do acórdão 094/2023"
        );
        // O Pleno cita o acórdão da Turma que revê; o número dele, numa grafia fora do padrão, não casa.
        let revisao = "RECURSO ESPECIAL REFERENTE AO ACÓRDÃO DA 3ª TJ Nº 062/2023(06). ACÓRDÃO PLENO n° Nº\n\
            0040/2024(02). EMENTA: RECURSO ESPECIAL. NÃO CONHECIMENTO. O Pleno do TATE ACORDA, por\n\
            unanimidade de votos, em não conhecer do Recurso Especial. (d.j 27/03/2024).\n\n";
        let l = ler(revisao, &id(Colegiado::Pleno, 40, false, 2024)).unwrap();
        assert_eq!(l.ementa, "RECURSO ESPECIAL. NÃO CONHECIMENTO.");
        // A data do julgamento colada ao rótulo, que se repete.
        let data = "ACÓRDÃO PLENO Nº0035/2024(02). EMENTA: (d.j 27/03/2024). EMENTA: RECURSO ESPECIAL.\n\
            NÃO CONHECIMENTO. O recorrente não demonstrou a divergência. O Pleno do TATE ACORDA, por\n\
            unanimidade de votos, em não conhecer do Recurso Especial\n\n";
        let l = ler(data, &id(Colegiado::Pleno, 35, false, 2024)).unwrap();
        assert_eq!(l.ementa, "RECURSO ESPECIAL. NÃO CONHECIMENTO.");
        assert!(
            l.resumo.ends_with("em não conhecer do Recurso Especial"),
            "{}",
            l.resumo
        );
        // A página impressa pelo navegador acaba no meio da frase.
        let impressa = "10/05/23, 11:18                SEI/GOVPE - 00000000 - GOVPE - Publicação\n\n\n\
            \x20  ACÓRDÃO PLENO Nº0052/2023(01). EMENTA: RECURSO ORDINÁRIO. PARCIAL PROCEDÊNCIA. 1 - A\n\
            \x20  exclusão alcança as pré-misturas para pães, pão\n\n\
            https://sei.pe.gov.br/sei/controlador.php?acao=documento_imprimir_web&id_documento=0      1/2\n\
            \u{c}10/05/23, 11:18                SEI/GOVPE - 00000000 - GOVPE - Publicação\n\n\
            \x20  de ló e panetone. O Pleno do TATE ACORDA, por unanimidade, em dar provimento parcial.\n\
            \x20  (dj 26/04/2023).\n\n\
            https://sei.pe.gov.br/sei/controlador.php?acao=documento_imprimir_web&id_documento=0      2/2\n";
        let l = ler(impressa, &id(Colegiado::Pleno, 52, false, 2023)).unwrap();
        assert!(
            l.resumo.contains("para pães, pão de ló e panetone."),
            "{}",
            l.resumo
        );
        assert!(l.resumo.ends_with("(dj 26/04/2023)."), "{}", l.resumo);
        assert!(!l.corpo.contains("SEI/GOVPE") && !l.corpo.contains("sei.pe.gov.br"));
    }

    #[test]
    fn o_ementario_da_a_ementa_e_o_dispositivo_dos_escaneados() {
        let e: HashMap<Id, String> = ementario(EMENTARIO).into_iter().collect();
        let pleno = id(Colegiado::Pleno, 12, false, 2020);
        assert_eq!(
            e[&pleno],
            "CONSULTA SOBRE O RECOLHIMENTO DE ICMS-ST. A CONSULTA NÃO ATENDE AOS REQUISITOS DO ARTIGO 57 DA LEI \
             10.654/91. O Pleno do TATE, no exame e julgamento do processo acima identificado, ACORDA, por \
             unanimidade de votos, em não conhecer da presente consulta. (dj.19.02.2020)."
        );
        let turma = id(Colegiado::Turma(2), 5, false, 2020);
        assert!(e[&turma].starts_with("ICMS. AUTO DE INFRAÇÃO."));
        // Sem a data do julgamento antes do acórdão seguinte, até a linha terminada em ponto depois do "ACORDA".
        let sem_data = &e[&id(Colegiado::Pleno, 13, false, 2020)];
        assert!(
            sem_data.ends_with("ACORDA, por unanimidade de votos, em não conhecer do recurso."),
            "{sem_data}"
        );
        let da_turma = &e[&id(Colegiado::Turma(1), 1, false, 2021)];
        assert!(da_turma.starts_with("ICMS. REMESSA NECESSÁRIA."));
        assert!(
            da_turma.ends_with(
                "mantida a decisão. Reexame necessário (art. 75, II, Lei nº 10.654/1991)."
            ),
            "{da_turma}"
        );
        // Sem a data e sem o "ACORDA", fica sem ementa; o acórdão citado não abre entrada.
        assert!(!e.contains_key(&id(Colegiado::Pleno, 14, false, 2020)));
        assert!(!e.contains_key(&id(Colegiado::Turma(2), 16, false, 2020)));
        assert!(!e.contains_key(&id(Colegiado::Turma(1), 40, false, 2019)));
        assert_eq!(e.len(), 4);
        let l = escaneado(&pleno, &e).unwrap();
        assert_eq!(
            l.ementa,
            "CONSULTA SOBRE O RECOLHIMENTO DE ICMS-ST. A CONSULTA NÃO ATENDE AOS REQUISITOS DO ARTIGO 57 DA LEI \
             10.654/91."
        );
        assert!(l.corpo.starts_with(AVISO_ESCANEADO));
        assert!(l.corpo.ends_with("(dj.19.02.2020)."));
        assert!(escaneado(&id(Colegiado::Pleno, 99, false, 2020), &e).is_err());
    }

    #[test]
    fn a_ementa_curta_para_no_texto_corrido() {
        assert_eq!(
            ementa_curta(
                "ICMS-ST. NULIDADES REJEITADAS. RECURSO IMPROVIDO. 1. Descrição dos fatos."
            ),
            "ICMS-ST. NULIDADES REJEITADAS. RECURSO IMPROVIDO."
        );
        assert_eq!(
            ementa_curta("Recurso conhecido e provido. Decisão unânime."),
            "Recurso conhecido e provido."
        );
        assert_eq!(
            ementa_curta("ICMS DIFAL. POSSIBILIDADE DA COBRANÇA.1. Texto corrido."),
            "ICMS DIFAL. POSSIBILIDADE DA COBRANÇA."
        );
        assert_eq!(
            ementa_curta("CONSULTA. REQUISITOS DA LEI 10.654. Texto corrido."),
            "CONSULTA. REQUISITOS DA LEI 10.654."
        );
        assert_eq!(
            ementa_curta("RECURSO ORDINÁRIO. NEGADO PROVIMENTO. 1 . Texto corrido."),
            "RECURSO ORDINÁRIO. NEGADO PROVIMENTO."
        );
    }

    #[test]
    fn so_o_rotulo_do_tributo_em_caixa_alta_da_as_primeiras_frases() {
        assert_eq!(
            ementa_curta("ICMS. Consulta sobre a alíquota do pão de forma. O Pleno do TATE ACORDA"),
            "ICMS. Consulta sobre a alíquota do pão de forma."
        );
        // Sem o número do 1º item; a frase acaba antes do item seguinte.
        assert_eq!(
            ementa_curta(
                "1. Duas formas de intimação na mesma ação fiscal. 1.1. A Lei nº 10.654/91 regula."
            ),
            "Duas formas de intimação na mesma ação fiscal."
        );
        // Nem a abreviatura nem o número do item acabam a frase.
        assert_eq!(
            ementa_curta(
                "1. DESISTÊNCIA DO RECURSO COM AS REDUÇÕES DA LC n. 520/2023. 2. EXTINÇÃO DO PROCESSO. \
                 Está comprovado."
            ),
            "DESISTÊNCIA DO RECURSO COM AS REDUÇÕES DA LC n. 520/2023. 2. EXTINÇÃO DO PROCESSO."
        );
        // Sem fim de frase em 300 caracteres, o corte fica na palavra.
        let e = ementa_curta(&format!("ICMS. {}fim.", "palavra ".repeat(60)));
        assert!(e.ends_with(" palavra…") && e.chars().count() <= 301, "{e}");
    }

    #[test]
    fn as_grafias_da_1a_coleta_no_numero_e_no_rotulo() {
        // A publicação conjunta com "Nº", sem o "S"; o 0213/2023 é citado no voto.
        let sem_s = "RECURSOS ORDINÁRIOS REF. PEDIDOS DE RESTITUIÇÃO. ACÓRDÃOS 2ª TJ Nº 0148/2024(02);\n\
            0149/2024(02);      0150/2024(02). RELATOR: JULGADOR FULANO DE TAL. EMENTA: RECURSOS ORDINÁRIOS.\n\
            NULIDADE DAS PUBLICAÇÕES. PROVIMENTO. A 2ª TJ ACORDA, por unanimidade, em dar provimento. (d.j.\n\
            10.04.24)\n\n\
            VOTO\n\
            Como no ACÓRDÃO 2ª TJ Nº 0213/2023(02), dou provimento.\n";
        let l = ler(sem_s, &id(Colegiado::Turma(2), 149, false, 2024)).unwrap();
        assert_eq!(
            l.ementa,
            "RECURSOS ORDINÁRIOS. NULIDADE DAS PUBLICAÇÕES. PROVIMENTO."
        );
        // O sufixo com sublinhado; o 0123/2022 é citado na ementa.
        let sublinhado = "ACÓRDÃO 2ª TJ Nº 0009_A/2025(04) RELATOR: JULGADOR FULANO DE TAL. EMENTA: REEXAME\n\
            NECESSÁRIO. PEDIDO DE RESTITUIÇÃO. NEGADO PROVIMENTO. 1. Como no ACÓRDÃO 2ª TJ Nº 0123/2022(14), a base\n\
            é a efetiva. A 2ª TJ ACORDA, por unanimidade, em negar provimento. (dj 12.03.2025)\n\n";
        let l = ler(sublinhado, &id(Colegiado::Turma(2), 9, true, 2025)).unwrap();
        assert_eq!(
            l.ementa,
            "REEXAME NECESSÁRIO. PEDIDO DE RESTITUIÇÃO. NEGADO PROVIMENTO."
        );
        // O rótulo espaçado; o "EMENTA:" da decisão de 1ª instância, citada no relatório, não é o do acórdão.
        let espacado = "RECURSO ORDINÁRIO REF. AI SF 2022.000000000001-00. ACÓRDÃO 3ª TJ Nº\n\
            053/2023(06). RELATOR JULGADOR FULANO DE TAL.\n\
            E M E N TA : RECURSO ORDINÁRIO. AUTO DE INFRAÇÃO. ICMS-ANTECIPADO. NEGADO PROVIMENTO. 1. A intimação\n\
            foi válida. A 3ª TJ ACORDA, por unanimidade, em negar provimento. (dj 18.05.2023)\n\n\
            RELATÓRIO\n\
            A decisão recorrida (DECISÃO JT nº1308/2022(16). EMENTA: ICMS. AUTO DE INFRAÇÃO. PROCEDÊNCIA.)\n\
            manteve o lançamento.\n";
        let l = ler(espacado, &id(Colegiado::Turma(3), 53, false, 2023)).unwrap();
        assert_eq!(
            l.ementa,
            "RECURSO ORDINÁRIO. AUTO DE INFRAÇÃO. ICMS-ANTECIPADO. NEGADO PROVIMENTO."
        );
    }

    #[test]
    fn o_markup_que_o_efisco_imprime_sai_do_texto() {
        // A marca de estilo escapada e o resto do atributo do Word: inteiro, partido em linhas, sem o CSS, cortado.
        assert_eq!(
            sem_markup(
                "&lt;style size=&quot;14.0&quot;&gt;mso-bidi-font-family:timesnewromanpsmt;mso-font-\n\
                 kerning:0pt&amp;quot;=&amp;quot;&amp;quot;&amp;gt;EMENTA: RECURSO.&lt;/style&gt; Fim."
            ),
            "EMENTA: RECURSO. Fim."
        );
        assert_eq!(
            sem_markup(
                "CNPJ nº mso-fareast-font-family:calibri;mso-fareast-theme-font:minor-\n\
                 latin;mso-fareast-language:= \"\" en-us\"= \"\"> 00.000.000/0000-00. Requerente: bold\"=\"\">EMPRESA \
                 EXEMPLO LTDA."
            ),
            "CNPJ nº  00.000.000/0000-00. Requerente: EMPRESA EXEMPLO LTDA."
        );
        assert_eq!(
            sem_markup(
                "nos termos do voto do relator. font-size:=\"\" 10pt;\"=\"\">\nVencido o relator. &lt;style\n"
            ),
            "nos termos do voto do relator. \nVencido o relator. \n"
        );
        // As entidades, às vezes escapadas duas vezes.
        assert_eq!(
            sem_markup("as NFC-e&amp;apos;s, a alínea &amp;quot;a&amp;quot; e Costa &amp;amp; Cia"),
            "as NFC-e's, a alínea \"a\" e Costa & Cia"
        );
        let efisco = EFISCO.replace(
            "EMENTA: RECURSO",
            "&lt;style size=&quot;11.0&quot;&gt;mso-font-kerning:0pt\"=\"\">EMENTA: RECURSO",
        );
        let l = ler(&efisco, &id(Colegiado::Turma(1), 46, false, 2025)).unwrap();
        assert_eq!(
            l.ementa,
            "RECURSO ORDINÁRIO. CONFRONTO ENTRE DÉBITOS E CRÉDITOS. SÚMULA Nº 04/TATE. DESPROVIMENTO."
        );
    }

    #[test]
    fn o_pdf_so_com_relatorio_e_voto_entra_pelo_ementario_e_o_do_vizinho_fica_fora() {
        let e: HashMap<Id, String> = ementario(EMENTARIO).into_iter().collect();
        let pleno = id(Colegiado::Pleno, 12, false, 2020);
        // O relatório e o voto, sem a ementa publicada; o voto cita um acórdão do Pleno de outro ano.
        let so_voto = "                     GOVERNO DO ESTADO DE PERNAMBUCO\n\
            \x20                         SECRETARIA DA FAZENDA\n\n\
            PROCESSO TATE Nº: 00.000/19-0\n\
            RECORRENTE: EMPRESA EXEMPLO LTDA.\n\n\
            \x20                                    RELATÓRIO\n\n\
            \x20       Cuida-se de CONSULTA formulada por EMPRESA EXEMPLO LTDA.\n\
            \x20       É o relatório.\n\
            \x20       Recife, 19 de fevereiro de 2020.\n\n\
            \x20                                    VOTO\n\n\
            \x20       Como decidiu o Pleno: \"ACÓRDÃO PLENO Nº110/2018(05). EMENTA: CONSULTA. NÃO\n\
            CONHECIMENTO. O Pleno ACORDA, por unanimidade, em não conhecer da consulta\".\n\
            \x20       Ante o exposto, voto por não conhecer da consulta.\n\n\
            \x20                                                                     1\n";
        assert_eq!(
            ler(so_voto, &pleno).unwrap_err(),
            "o texto é do acórdão 110/2018"
        );
        assert!(sem_ementa_publicada(so_voto, &pleno));
        let l = so_relatorio_e_voto(so_voto, &pleno, &e).unwrap();
        assert_eq!(l.resumo, e[&pleno]);
        assert_eq!(
            l.ementa,
            "CONSULTA SOBRE O RECOLHIMENTO DE ICMS-ST. A CONSULTA NÃO ATENDE AOS REQUISITOS DO ARTIGO 57 DA LEI \
             10.654/91."
        );
        assert!(l.corpo.starts_with(AVISO_SEM_EMENTA), "{}", l.corpo);
        assert!(
            l.corpo.contains("\n\nRELATÓRIO\n\nCuida-se de CONSULTA"),
            "{}",
            l.corpo
        );
        assert!(l.corpo.contains("voto por não conhecer da consulta."));
        // Fora do Ementário, continua fora.
        let fora = id(Colegiado::Pleno, 99, false, 2020);
        assert!(sem_ementa_publicada(so_voto, &fora));
        assert!(so_relatorio_e_voto(so_voto, &fora, &e).is_err());
        // O PDF do vizinho do mesmo ano (a 2ª TJ 0082/2021 traz a 0081), sozinho ou na publicação conjunta, fica fora.
        let vizinho = so_voto.replace("Nº110/2018(05)", "Nº 0011/2020(02)");
        assert!(!sem_ementa_publicada(&vizinho, &pleno));
        let conjunta = so_voto.replace(
            "ACÓRDÃO PLENO Nº110/2018(05)",
            "ACÓRDÃOS PLENO NºS 0010/2020(02); 0011/2020(02)",
        );
        assert!(!sem_ementa_publicada(&conjunta, &pleno));
        // Com a ementa publicada (o parágrafo do DOE, o "Conteúdo do Acórdão" do e-Fisco), não.
        for numero in [84, 85] {
            assert!(!sem_ementa_publicada(
                DOE,
                &id(Colegiado::Turma(2), numero, false, 2025)
            ));
        }
        assert!(!sem_ementa_publicada(
            &so_voto.replace("RELATÓRIO", "Conteúdo do Acórdão: RELATÓRIO"),
            &pleno
        ));
    }

    #[test]
    fn o_ementario_sem_data_acaba_no_recife_da_assinatura_e_no_decide() {
        let t = "AUTUADA: EMPRESA EXEMPLO LTDA. ACÓRDÃO 4ª TJ Nº 0001/2020(08). RELATOR: JULGADOR\n\
            FULANO DE TAL. EMENTA: ICMS. PRODEPE. NULIDADE. 1. Não é possível verificar o montante. A 4ª TJ\n\
            ACORDA, por unanimidade de votos, em declarar\n\
            NULO o auto de infração.Recife, 18 de março de 2020. Fulano de Tal. Presidente da 4ª TJ\n\
            TRIBUNAL ADMINISTRATIVO TRIBUTÁRIO DO ESTADO 2ª TJ REUNIÃO DIA 17.03.2020 AI SF\n\
            2012.000000000001-00. AUTUADA: EMPRESA EXEMPLO LTDA. ACÓRDÃO 2ª TJ Nº 013/2020(10). RELATORA:\n\
            JULGADORA FULANA DE TAL. EMENTA: 1. ICMS AUTO DE INFRAÇÃO. 2. CRÉDITO FISCAL SOBRE ENERGIA\n\
            ELÉTRICA. Diante dos fundamentos acima ementados, decide a 2ª. Turma Julgadora, por maioria\n\
            de votos, julgar procedente em parte o auto de\n\
            infração.\n\
            AI SF 2012.000000000002-00. AUTUADA: EMPRESA EXEMPLO LTDA. ACÓRDÃO 2ª TJ Nº 014/2020(10).\n\
            RELATORA: JULGADORA FULANA DE TAL. EMENTA: ICMS. RESTITUIÇÃO. A 2ª TJ nega provimento ao\n\
            reexame.\n";
        let e: HashMap<Id, String> = ementario(t).into_iter().collect();
        assert_eq!(
            e[&id(Colegiado::Turma(4), 1, false, 2020)],
            "ICMS. PRODEPE. NULIDADE. 1. Não é possível verificar o montante. A 4ª TJ ACORDA, por \
             unanimidade de votos, em declarar NULO o auto de infração."
        );
        let decide = &e[&id(Colegiado::Turma(2), 13, false, 2020)];
        assert!(
            decide.ends_with("julgar procedente em parte o auto de infração."),
            "{decide}"
        );
        // Sem a data, o "ACORDA" e o "decide", fica sem ementa.
        assert!(!e.contains_key(&id(Colegiado::Turma(2), 14, false, 2020)));
    }

    /// O CPF e o CNPJ, nas três origens do texto, e no lugar em que a ementa é cortada.
    #[test]
    fn o_numero_sai_antes_do_corte_da_ementa_e_do_numero_da_pagina() {
        let da_2a = id(Colegiado::Turma(2), 84, false, 2025);
        let doe = DOE
            .replacen("OMISSÃO DE SAÍDAS.", "CNPJ 11.222.333/0001-81.", 1)
            // O fim do CPF sozinho na linha não é o número da página.
            .replacen(
                "       É como voto.",
                "       É como voto. CPF 529.982.247-\n25\nCNPJ 11.222.333/0001-81\n12\nFim.",
                1,
            );
        let l = ler(&doe, &da_2a).unwrap();
        assert_eq!(
            l.ementa,
            "RECURSO ORDINÁRIO. AUTO DE INFRAÇÃO. CNPJ [CNPJ 1]. SIMPLES NACIONAL."
        );
        assert!(l.resumo.contains("CNPJ [CNPJ 1]"));
        assert!(
            l.corpo.ends_with("CPF [CPF 1]\nCNPJ [CNPJ 1]\nFim."),
            "{}",
            l.corpo
        );

        // O escaneado e o que só tem o relatório e o voto levam o resumo do Ementário. A ementa acaba no último ponto
        // da caixa alta, que seria o do CNPJ, ou no espaço antes dos 300 caracteres, que seria o do CPF.
        let voto = "VOTO\nCPF 111.444.777-\n35\nCPF 529.982.247-25 e CNPJ 11.222.333/0001-81.";
        let longa = "a".repeat(275);
        for (resumo, ementa) in [
            (
                "AUTO DE INFRAÇÃO MANTIDO. CNPJ 11.222.333/0001-81 da empresa.".to_string(),
                "AUTO DE INFRAÇÃO MANTIDO.".to_string(),
            ),
            (
                format!("ICMS. {longa} CPF 529.982.247 - 25 e CNPJ 11.222.333/0001-81"),
                format!("ICMS. {longa} CPF [CPF 1] e…"),
            ),
            (
                format!("ICMS. aaaaaaaa {longa} CPF 529.982.247 - 25 e CNPJ 11.222.333/0001-81"),
                format!("ICMS. aaaaaaaa {longa} CPF…"),
            ),
        ] {
            let e = HashMap::from([(da_2a, resumo)]);
            for l in [
                escaneado(&da_2a, &e).unwrap(),
                so_relatorio_e_voto(voto, &da_2a, &e).unwrap(),
            ] {
                assert_eq!(l.ementa, ementa);
                assert!(l.resumo.contains(" CNPJ [CNPJ 1]"), "{}", l.resumo);
                assert!(l.corpo.contains("CNPJ [CNPJ 1]"));
                assert!(!l.corpo.contains("11.222.333") && !l.corpo.contains("529.982"));
            }
        }
        let e = HashMap::from([(da_2a, "AUTO DE INFRAÇÃO. CPF 529.982.247-25.".to_string())]);
        let l = so_relatorio_e_voto(voto, &da_2a, &e).unwrap();
        assert!(
            l.corpo
                .ends_with("VOTO\nCPF [CPF 2]\nCPF [CPF 1] e CNPJ [CNPJ 1]."),
            "{}",
            l.corpo
        );
    }

    /// Quem assina é funcionário, e o carimbo traz o CPF, partido entre as colunas.
    #[test]
    fn o_cpf_do_carimbo_da_assinatura_sai() {
        let carimbo = "\n   FULANA DE   Assinado de forma digital\n   TAL         por FULANA DE\n\
                       \x20              TAL:5299822\n   TAL:        4725\n   52998224725 Dados: 2024.03.05\n\
                       \x20              10:11:12 -03'00'\n";
        let doe = DOE.replacen("É como voto.", &format!("É como voto.{carimbo}"), 1);
        let l = ler(&doe, &id(Colegiado::Turma(2), 84, false, 2025)).unwrap();
        assert!(
            l.corpo
                .contains("TAL:[CPF 1]\nTAL:\n[CPF 1] Dados: 2024.03.05\n"),
            "{}",
            l.corpo
        );
        assert!(!l.corpo.contains("4725") && !l.corpo.contains("5299822"));
    }
}
