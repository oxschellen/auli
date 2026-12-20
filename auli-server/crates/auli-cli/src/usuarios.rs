//! **Minhas Notas** (D-USR-\*, docs/Estudo-users.md): as perguntas e respostas que cada usuário
//! escreve, e o código que o identifica.
//!
//! Dois arquivos por usuário e por entidade, em `data/users/`:
//!
//! ```text
//! rs-<hash>-notas.json     a FONTE: o que a pessoa escreveu
//! rs-<hash>-vetores.json   o índice, no formato dos packs — refeito a partir das notas
//! ```
//!
//! `<hash>` é o SHA-256 do código. O código em si não é gravado em lugar nenhum: nem aqui, nem no
//! log, nem no stdout. O arquivo das notas nasce VAZIO na criação do código, e é a existência dele
//! que diz que o código existe.
//!
//! **É a única escrita de vetores do servidor.** Os packs do acervo continuam sendo só do
//! `auli update` (o `Writer` segue fora daqui). A nota é vetorizada ao salvar, com o modelo que o
//! servidor já tem carregado, e vale na pergunta seguinte, sem reinício.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard};

use auli_contract::arquivo::escrever_atomico;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use tracing::warn;
use uuid::Uuid;
use vector_store::{CollectionData, ReadStore, Record};

/// Tamanho do código, em posições.
const CODIGO_MIN: usize = 10;
const CODIGO_MAX: usize = 12;

/// Tetos de uma nota e de um caderno. Existem para o arquivo não crescer sem limite: ele é
/// reescrito inteiro a cada gravação.
const PERGUNTA_MAX: usize = 500;
const RESPOSTA_MAX: usize = 10_000;
const NOTAS_MAX: usize = 500;

/// Uma nota, como está no arquivo e como vai ao navegador.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Nota {
    pub id: String,
    pub pergunta: String,
    pub resposta: String,
    /// Dia da última gravação (`AAAA-MM-DD`).
    pub em: String,
}

#[derive(Default, Serialize, Deserialize)]
struct ArquivoNotas {
    notas: Vec<Nota>,
}

/// O que pode dar errado, já com a mensagem que a tela mostra.
#[derive(Debug, PartialEq, thiserror::Error)]
pub enum ErroUsuario {
    #[error("O código deve ter de 10 a 12 letras e números.")]
    CodigoInvalido,
    /// Na criação. Não diz que o código é de alguém.
    #[error("Escolha outro código.")]
    CodigoEmUso,
    #[error("Código não encontrado.")]
    CodigoDesconhecido,
    #[error("{0}")]
    NotaInvalida(&'static str),
    #[error("Esta nota não existe mais.")]
    NotaInexistente,
    /// Disco, JSON ou embedder. O detalhe vai ao tracing, nunca à tela.
    #[error("Não foi possível concluir agora. Tente novamente.")]
    Falha,
}

type Resultado<T> = std::result::Result<T, ErroUsuario>;

fn falha(contexto: &str, e: impl std::fmt::Display) -> ErroUsuario {
    warn!("minhas notas: {contexto}: {e}");
    ErroUsuario::Falha
}

/// Texto → vetor. No servidor é o `Engine::embed`; nos testes, uma função qualquer — o que deixa
/// este módulo inteiro testável sem carregar o modelo.
pub type Vetorizar = Box<dyn Fn(&str) -> std::result::Result<Vec<f32>, String> + Send + Sync>;

pub struct Usuarios {
    dir: PathBuf,
    vetorizar: Vetorizar,
    /// Uma operação por vez: toda gravação relê o arquivo, altera e o reescreve inteiro, e duas ao
    /// mesmo tempo apagariam uma à outra. Um cadeado só para todos basta — o trecho demorado é a
    /// vetorização, e o modelo já atende um texto por vez.
    cadeado: Mutex<()>,
}

/// O código como a pessoa o digita → a chave dos arquivos. Maiúscula e minúscula valem o mesmo.
///
/// É também a peneira que torna seguro usá-la em nome de arquivo: o que sai daqui é sempre
/// hexadecimal, nunca um trecho do que veio da rede.
fn chave(codigo: &str) -> Resultado<String> {
    let codigo = codigo.trim().to_ascii_lowercase();
    let tamanho_ok = (CODIGO_MIN..=CODIGO_MAX).contains(&codigo.chars().count());
    if !tamanho_ok || !codigo.chars().all(|c| c.is_ascii_alphanumeric()) {
        return Err(ErroUsuario::CodigoInvalido);
    }
    Ok(Sha256::digest(codigo.as_bytes())
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect())
}

/// O texto que vira vetor: o MESMO das FAQs (`P: …` / `R: …`), para a distância de uma nota e a de
/// uma FAQ estarem na mesma régua.
fn key(nota: &Nota) -> String {
    auli_contract::compose_faq_text_to_embed("", &nota.pergunta, &nota.resposta)
}

/// Identifica um vetor: o texto que o gerou **e o modelo**. Sem o modelo, trocar de embedder
/// deixaria o vetor antigo valendo, porque o texto da nota não mudou.
fn key_hash(modelo: &str, texto: &str) -> String {
    auli_core::manifest::hash_hex(format!("{modelo}\n{texto}").as_bytes())
}

impl Usuarios {
    pub fn new(dir: PathBuf, vetorizar: Vetorizar) -> Self {
        Self {
            dir,
            vetorizar,
            cadeado: Mutex::new(()),
        }
    }

    fn trancar(&self) -> MutexGuard<'_, ()> {
        // Envenenado = alguém entrou em pânico com o cadeado na mão. O que ele protege está no
        // disco, escrito por `rename`, então seguir é seguro.
        self.cadeado.lock().unwrap_or_else(|e| e.into_inner())
    }

    fn caminho_notas(&self, entidade: &str, chave: &str) -> PathBuf {
        self.dir.join(format!("{entidade}-{chave}-notas.json"))
    }

    fn caminho_vetores(&self, entidade: &str, chave: &str) -> PathBuf {
        self.dir.join(format!("{entidade}-{chave}-vetores.json"))
    }

    /// O código existe se há arquivo de notas dele em QUALQUER estado: o código é da pessoa, e a
    /// lista é que é por estado.
    fn existe(&self, chave: &str) -> bool {
        let sufixo = format!("-{chave}-notas.json");
        std::fs::read_dir(&self.dir).is_ok_and(|dir| {
            dir.flatten()
                .any(|e| e.file_name().to_string_lossy().ends_with(&sufixo))
        })
    }

    fn chave_existente(&self, codigo: &str) -> Resultado<String> {
        let chave = chave(codigo)?;
        if self.existe(&chave) {
            Ok(chave)
        } else {
            Err(ErroUsuario::CodigoDesconhecido)
        }
    }

    /// Arquivo ausente é lista vazia (o usuário ainda não escreveu neste estado). Arquivo ilegível é
    /// ERRO: tratá-lo como vazio faria a próxima gravação apagar o que havia.
    fn ler(&self, entidade: &str, chave: &str) -> Resultado<Vec<Nota>> {
        match std::fs::read_to_string(self.caminho_notas(entidade, chave)) {
            Ok(t) => serde_json::from_str::<ArquivoNotas>(&t)
                .map(|a| a.notas)
                .map_err(|e| falha("arquivo de notas ilegível", e)),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Vec::new()),
            Err(e) => Err(falha("leitura das notas", e)),
        }
    }

    fn gravar(&self, entidade: &str, chave: &str, notas: &[Nota]) -> Resultado<()> {
        preparar_pasta(&self.dir).map_err(|e| falha("pasta dos usuários", e))?;
        let arquivo = ArquivoNotas {
            notas: notas.to_vec(),
        };
        let json = serde_json::to_string_pretty(&arquivo).map_err(|e| falha("serialização", e))?;
        escrever_atomico(&self.caminho_notas(entidade, chave), &json)
            .map_err(|e| falha("gravação das notas", e))
    }

    /// Cria o código. O arquivo nasce vazio, no estado em que a pessoa está.
    pub fn criar(&self, entidade: &str, codigo: &str) -> Resultado<()> {
        let chave = chave(codigo)?;
        let _c = self.trancar();
        if self.existe(&chave) {
            return Err(ErroUsuario::CodigoEmUso);
        }
        self.gravar(entidade, &chave, &[])
    }

    /// "Já tenho código": só confere se ele existe.
    pub fn entrar(&self, codigo: &str) -> Resultado<()> {
        self.chave_existente(codigo).map(|_| ())
    }

    /// As notas deste usuário neste estado, da mais nova para a mais antiga.
    pub fn listar(&self, entidade: &str, codigo: &str) -> Resultado<Vec<Nota>> {
        self.ler(entidade, &self.chave_existente(codigo)?)
    }

    /// Cria (`id` ausente) ou altera uma nota, vetoriza, e devolve a lista atualizada.
    ///
    /// A nota é gravada ANTES do vetor: se a vetorização falhar, ela já está salva, e o
    /// [`Self::sincronizar`] da próxima pergunta refaz o que faltou.
    pub fn salvar(
        &self,
        entidade: &str,
        codigo: &str,
        id: Option<&str>,
        pergunta: &str,
        resposta: &str,
    ) -> Resultado<Vec<Nota>> {
        let (pergunta, resposta) = (pergunta.trim(), resposta.trim());
        if pergunta.is_empty() || resposta.is_empty() {
            return Err(ErroUsuario::NotaInvalida(
                "Preencha a pergunta e a resposta.",
            ));
        }
        if pergunta.chars().count() > PERGUNTA_MAX || resposta.chars().count() > RESPOSTA_MAX {
            return Err(ErroUsuario::NotaInvalida(
                "Nota longa demais: até 500 caracteres na pergunta e 10.000 na resposta.",
            ));
        }
        let chave = self.chave_existente(codigo)?;
        let _c = self.trancar();
        let mut notas = self.ler(entidade, &chave)?;
        let em = chrono::Local::now().format("%Y-%m-%d").to_string();
        match id {
            Some(id) => {
                let nota = notas
                    .iter_mut()
                    .find(|n| n.id == id)
                    .ok_or(ErroUsuario::NotaInexistente)?;
                nota.pergunta = pergunta.to_string();
                nota.resposta = resposta.to_string();
                nota.em = em;
            }
            None => {
                if notas.len() >= NOTAS_MAX {
                    return Err(ErroUsuario::NotaInvalida("Limite de 500 notas atingido."));
                }
                notas.insert(
                    0,
                    Nota {
                        id: Uuid::now_v7().to_string(),
                        pergunta: pergunta.to_string(),
                        resposta: resposta.to_string(),
                        em,
                    },
                );
            }
        }
        self.gravar(entidade, &chave, &notas)?;
        // O erro já foi ao tracing; a nota está salva e é isso que a tela precisa saber.
        let _ = self.sincronizar(entidade, &chave, &notas);
        Ok(notas)
    }

    /// Apaga uma nota e devolve a lista atualizada.
    pub fn apagar(&self, entidade: &str, codigo: &str, id: &str) -> Resultado<Vec<Nota>> {
        let chave = self.chave_existente(codigo)?;
        let _c = self.trancar();
        let mut notas = self.ler(entidade, &chave)?;
        let antes = notas.len();
        notas.retain(|n| n.id != id);
        if notas.len() == antes {
            return Err(ErroUsuario::NotaInexistente);
        }
        self.gravar(entidade, &chave, &notas)?;
        let _ = self.sincronizar(entidade, &chave, &notas);
        Ok(notas)
    }

    /// A nota mais próxima da pergunta, com a distância cosseno. `None` = não há notas.
    ///
    /// Devolve a mais próxima SEMPRE, por longe que esteja: quem decide se ela serve é o `rag.rs`
    /// (`NOTA_DISTANCIA_MAX`), que também registra a distância no log, para a calibragem.
    pub fn buscar(
        &self,
        entidade: &str,
        codigo: &str,
        pergunta: &[f32],
    ) -> Resultado<Option<(Nota, f32)>> {
        let chave = self.chave_existente(codigo)?;
        let (notas, registros) = {
            let _c = self.trancar();
            let notas = self.ler(entidade, &chave)?;
            let registros = self.sincronizar(entidade, &chave, &notas)?;
            (notas, registros)
        };
        let achado = ReadStore::from_records(registros)
            .query_scored(pergunta, 1)
            .into_iter()
            .next();
        Ok(achado.and_then(|(id, d)| notas.into_iter().find(|n| n.id == id).map(|n| (n, d))))
    }

    /// Põe o arquivo de vetores em dia com as notas e devolve os registros.
    ///
    /// Vetor cuja `key_hash` bate com a nota é reaproveitado; o resto é calculado; vetor de nota
    /// apagada sai. Nada mudou ⇒ nada é gravado. É o mecanismo dos packs (D-INC-2), num arquivo
    /// que pode ser apagado a qualquer momento — por isso ilegível aqui vale vazio.
    fn sincronizar(
        &self,
        entidade: &str,
        chave: &str,
        notas: &[Nota],
    ) -> Resultado<Vec<Record<String>>> {
        let caminho = self.caminho_vetores(entidade, chave);
        let mut atuais: HashMap<String, Record<String>> =
            vector_store::read_collection_file::<String>(&caminho)
                .unwrap_or_default()
                .records
                .into_iter()
                .map(|r| (r.id.clone(), r))
                .collect();
        let mut registros = Vec::with_capacity(notas.len());
        let mut mudou = false;
        for nota in notas {
            let texto = key(nota);
            let hash = key_hash(auli_core::manifest::EMBED_MODEL_ID, &texto);
            let reaproveitado = atuais
                .remove(&nota.id)
                .filter(|r| r.key_hash.as_deref() == Some(hash.as_str()));
            registros.push(match reaproveitado {
                Some(r) => r,
                None => {
                    mudou = true;
                    Record {
                        id: nota.id.clone(),
                        embedding: (self.vetorizar)(&texto).map_err(|e| falha("vetorização", e))?,
                        payload: nota.id.clone(),
                        key_hash: Some(hash),
                    }
                }
            });
        }
        // O que sobrou no mapa é vetor de nota que não existe mais.
        if mudou || !atuais.is_empty() {
            let dados = CollectionData { records: registros };
            vector_store::write_collection_file(&caminho, &dados)
                .map_err(|e| falha("gravação dos vetores", e))?;
            registros = dados.records;
        }
        Ok(registros)
    }
}

/// Cria `data/users/` com acesso só do dono, como o diretório de logs — reaplicado a cada gravação
/// pelo mesmo motivo de lá: `create_dir_all` não muda o modo de uma pasta que já existe.
fn preparar_pasta(dir: &Path) -> std::io::Result<()> {
    std::fs::create_dir_all(dir)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(dir, std::fs::Permissions::from_mode(0o700))?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Arc;
    use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

    const CODIGO: &str = "farolazul77";

    /// Embedder de mentira: um eixo por assunto, então "parcelamento" fica perto de
    /// "parcelamento". Conta as chamadas e pode ser desligado.
    struct Falso {
        usuarios: Usuarios,
        chamadas: Arc<AtomicUsize>,
        ligado: Arc<AtomicBool>,
    }

    fn vetor(texto: &str) -> Vec<f32> {
        let t = texto.to_lowercase();
        let tem = |p: &str| if t.contains(p) { 1.0 } else { 0.0 };
        vec![tem("parcelamento"), tem("ipva"), 0.1]
    }

    fn novo() -> Falso {
        let chamadas = Arc::new(AtomicUsize::new(0));
        let ligado = Arc::new(AtomicBool::new(true));
        let (c, l) = (chamadas.clone(), ligado.clone());
        let dir = std::env::temp_dir().join(format!("auli-users-{}", Uuid::now_v7()));
        let usuarios = Usuarios::new(
            dir,
            Box::new(move |t| {
                if !l.load(Ordering::SeqCst) {
                    return Err("desligado".into());
                }
                c.fetch_add(1, Ordering::SeqCst);
                Ok(vetor(t))
            }),
        );
        Falso {
            usuarios,
            chamadas,
            ligado,
        }
    }

    fn com_usuario() -> Falso {
        let f = novo();
        f.usuarios.criar("rs", CODIGO).unwrap();
        f
    }

    #[test]
    fn codigo_so_aceita_letras_e_numeros_de_10_a_12() {
        for ok in ["abcdefghij", "1234567890", "AbCdEfGhIj12", " farolazul77 "] {
            assert!(chave(ok).is_ok(), "{ok}");
        }
        for ruim in [
            "",
            "abcdefghi",     // 9
            "abcdefghijklm", // 13
            "coração1234",   // acento e cedilha
            "farol-azul7",
            "../../etc/pw",
        ] {
            assert_eq!(chave(ruim), Err(ErroUsuario::CodigoInvalido), "{ruim}");
        }
        // Caixa não faz outro código, e a chave é o SHA-256 (vetor conferido com `sha256sum`).
        assert_eq!(chave("FarolAzul77"), chave("farolazul77"));
        assert_eq!(
            chave("1234567890").unwrap(),
            "c775e7b757ede630cd0aa1113bd102661ab38829ca52a6422ab782862f268646"
        );
    }

    #[test]
    fn codigo_repetido_e_recusado_em_qualquer_estado() {
        let f = com_usuario();
        for estado in ["rs", "sc"] {
            assert_eq!(
                f.usuarios.criar(estado, "FAROLAZUL77"),
                Err(ErroUsuario::CodigoEmUso)
            );
        }
        assert_eq!(f.usuarios.entrar(CODIGO), Ok(()));
        assert_eq!(
            f.usuarios.entrar("outrocodigo"),
            Err(ErroUsuario::CodigoDesconhecido)
        );
    }

    #[test]
    fn criar_nao_exige_nota_e_o_codigo_nao_aparece_no_disco() {
        let f = com_usuario();
        assert_eq!(f.usuarios.listar("rs", CODIGO), Ok(vec![]));
        f.usuarios.salvar("rs", CODIGO, None, "P", "R").unwrap();
        for e in std::fs::read_dir(&f.usuarios.dir).unwrap().flatten() {
            let nome = e.file_name().to_string_lossy().to_string();
            let texto = std::fs::read_to_string(e.path()).unwrap();
            assert!(!nome.contains(CODIGO) && !texto.contains(CODIGO), "{nome}");
        }
    }

    #[test]
    fn cada_estado_tem_a_sua_lista() {
        let f = com_usuario();
        f.usuarios.salvar("rs", CODIGO, None, "P", "do RS").unwrap();
        assert_eq!(f.usuarios.listar("sc", CODIGO), Ok(vec![]));
        f.usuarios.salvar("sc", CODIGO, None, "P", "de SC").unwrap();
        assert_eq!(
            f.usuarios.listar("rs", CODIGO).unwrap()[0].resposta,
            "do RS"
        );
    }

    #[test]
    fn salvar_cria_altera_e_apaga() {
        let f = com_usuario();
        f.usuarios.salvar("rs", CODIGO, None, "A", "1").unwrap();
        let notas = f.usuarios.salvar("rs", CODIGO, None, "B", "2").unwrap();
        assert_eq!(notas[0].pergunta, "B", "a mais nova vem primeiro");

        let id = notas[1].id.clone();
        let notas = f
            .usuarios
            .salvar("rs", CODIGO, Some(&id), "A", "1 corrigida")
            .unwrap();
        assert_eq!(notas.len(), 2);
        assert_eq!(notas[1].resposta, "1 corrigida");

        let notas = f.usuarios.apagar("rs", CODIGO, &id).unwrap();
        assert_eq!(notas.len(), 1);
        assert_eq!(
            f.usuarios.apagar("rs", CODIGO, &id),
            Err(ErroUsuario::NotaInexistente)
        );
        assert!(matches!(
            f.usuarios.salvar("rs", CODIGO, None, " ", "x"),
            Err(ErroUsuario::NotaInvalida(_))
        ));
    }

    #[test]
    fn a_busca_acha_a_nota_do_assunto_e_so_vetoriza_o_que_mudou() {
        let f = com_usuario();
        assert_eq!(
            f.usuarios.buscar("rs", CODIGO, &vetor("ipva")),
            Ok(None),
            "sem notas não há o que achar"
        );
        f.usuarios
            .salvar("rs", CODIGO, None, "Parcelamento cancelado?", "Reative.")
            .unwrap();
        let notas = f
            .usuarios
            .salvar("rs", CODIGO, None, "IPVA de PCD?", "Isento.")
            .unwrap();
        assert_eq!(f.chamadas.load(Ordering::SeqCst), 2);

        let (nota, d) = f
            .usuarios
            .buscar("rs", CODIGO, &vetor("parcelamento"))
            .unwrap()
            .unwrap();
        assert_eq!(nota.resposta, "Reative.");
        assert!(d < 0.05, "{d}");
        assert_eq!(
            f.chamadas.load(Ordering::SeqCst),
            2,
            "buscar não revetoriza"
        );

        // Regravar igual não custa vetor; mudar uma nota custa um.
        let n = &notas[0];
        f.usuarios
            .salvar("rs", CODIGO, Some(&n.id), &n.pergunta, &n.resposta)
            .unwrap();
        assert_eq!(f.chamadas.load(Ordering::SeqCst), 2);
        f.usuarios
            .salvar("rs", CODIGO, Some(&n.id), &n.pergunta, "Mudou.")
            .unwrap();
        assert_eq!(f.chamadas.load(Ordering::SeqCst), 3);
    }

    #[test]
    fn nota_apagada_some_da_busca() {
        let f = com_usuario();
        let notas = f
            .usuarios
            .salvar("rs", CODIGO, None, "IPVA?", "Sim.")
            .unwrap();
        f.usuarios.apagar("rs", CODIGO, &notas[0].id).unwrap();
        assert_eq!(f.usuarios.buscar("rs", CODIGO, &vetor("ipva")), Ok(None));
        let chave = chave(CODIGO).unwrap();
        let vetores: CollectionData<String> =
            vector_store::read_collection_file(f.usuarios.caminho_vetores("rs", &chave)).unwrap();
        assert!(vetores.records.is_empty());
    }

    #[test]
    fn vetorizacao_que_falha_nao_perde_a_nota_e_se_refaz_depois() {
        let f = com_usuario();
        f.ligado.store(false, Ordering::SeqCst);
        let notas = f
            .usuarios
            .salvar("rs", CODIGO, None, "IPVA?", "Sim.")
            .unwrap();
        assert_eq!(notas.len(), 1);
        assert_eq!(f.usuarios.listar("rs", CODIGO).unwrap().len(), 1);

        f.ligado.store(true, Ordering::SeqCst);
        let achada = f.usuarios.buscar("rs", CODIGO, &vetor("ipva")).unwrap();
        assert_eq!(achada.unwrap().0.resposta, "Sim.");
    }

    /// Vetor de outro modelo mora em outro espaço: a distância até ele não quer dizer nada, e a nota
    /// sumiria da busca em silêncio. Os packs do acervo são recusados no boot; este se refaz.
    #[test]
    fn vetor_de_outro_modelo_e_refeito() {
        let f = com_usuario();
        let notas = f
            .usuarios
            .salvar("rs", CODIGO, None, "IPVA?", "Sim.")
            .unwrap();
        let caminho = f.usuarios.caminho_vetores("rs", &chave(CODIGO).unwrap());
        let mut dados: CollectionData<String> =
            vector_store::read_collection_file(&caminho).unwrap();
        // O que um modelo anterior teria deixado: o hash do mesmo texto, outro vetor.
        dados.records[0].embedding = vec![0.0, -1.0, 0.0];
        dados.records[0].key_hash = Some(key_hash("modelo-anterior", &key(&notas[0])));
        vector_store::write_collection_file(&caminho, &dados).unwrap();

        let (_, d) = f
            .usuarios
            .buscar("rs", CODIGO, &vetor("ipva"))
            .unwrap()
            .unwrap();
        assert!(d < 0.05, "{d}");
        assert_eq!(f.chamadas.load(Ordering::SeqCst), 2, "vetorizou de novo");
    }

    #[test]
    fn arquivo_de_notas_ilegivel_e_erro_e_nunca_e_sobrescrito() {
        let f = com_usuario();
        let caminho = f.usuarios.caminho_notas("rs", &chave(CODIGO).unwrap());
        std::fs::write(&caminho, "{ quebrado").unwrap();
        assert_eq!(
            f.usuarios.salvar("rs", CODIGO, None, "P", "R"),
            Err(ErroUsuario::Falha)
        );
        assert_eq!(std::fs::read_to_string(&caminho).unwrap(), "{ quebrado");
    }

    #[test]
    fn gravacoes_simultaneas_nao_se_apagam() {
        let f = com_usuario();
        std::thread::scope(|s| {
            for i in 0..8 {
                let u = &f.usuarios;
                s.spawn(move || {
                    u.salvar("rs", CODIGO, None, &format!("P{i}"), "R").unwrap();
                });
            }
        });
        assert_eq!(f.usuarios.listar("rs", CODIGO).unwrap().len(), 8);
    }

    #[cfg(unix)]
    #[test]
    fn a_pasta_e_so_do_dono() {
        use std::os::unix::fs::PermissionsExt;
        let f = com_usuario();
        let modo = std::fs::metadata(&f.usuarios.dir).unwrap().permissions();
        assert_eq!(modo.mode() & 0o777, 0o700);
    }
}
