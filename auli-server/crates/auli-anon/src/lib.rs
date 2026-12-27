//! `auli-anon` — anonimização de PII das perguntas do Chat da Auli.
//!
//! Substitui identificadores estruturados (CPF, CNPJ, e-mail, …) por placeholders
//! numerados (`[CPF_1]`) **antes** de a pergunta (a) ser gravada no log de
//! pergunta/resposta e (b) sair do processo rumo ao LLM externo. Determinístico,
//! sem rede, in-process.
//!
//! ## Garantias e não-garantias
//! - O `mapping` devolvido em [`Anonimizado`] contém os **valores originais**: vive apenas
//!   em memória, no escopo da requisição, e **nunca** deve ser serializado em disco.
//! - Falha do sanitizer deve ser tratada pelo chamador como **fail-closed** — descartar o
//!   texto cru e persistir/enviar [`TEXTO_FALLBACK_ERRO`], nunca o original.
//! - O embedding da pergunta continua sendo calculado sobre o **texto original** (é local,
//!   in-process — não há vazamento) para não degradar a busca vetorial.
//! - Nome de pessoa, razão social e endereço são cobertos por **heurística** (Fase 4), com recall
//!   parcial assumido: sem o gatilho/porteiro esperado, a entidade passa. Ver
//!   `docs/auli-anon_pendencias.md`.
//!
//! ## Estado (Fases 0–4)
//! O motor é nosso (`motor.rs`), sem biblioteca de anonimização de terceiros. Os reconhecedores
//! entram na lista de [`Anonimizador::novo`]:
//! - **Identificador estruturado** (validação por DV ou formato inequívoco): CPF, CNPJ numérico e
//!   alfanumérico, e-mail, telefone, IE, protocolo, GA, RENAVAM, placa, CEP, data de nascimento,
//!   e o endereço da internet que leva um desses.
//! - **Fase 4, entidade sem forma canônica** (heurística, confiança 0.7): razão social, endereço
//!   e nome de pessoa.
//!
//! ## CPF e CNPJ também nos documentos
//! O módulo [`documentos`] é a regra única de CPF e CNPJ, para o chat e para os coletores. Ainda não
//! é usado por nenhum dos dois: o chat segue com os reconhecedores acima.

pub mod documentos;
mod motor;
mod reconhecedores;

use motor::Recognizer;
pub use motor::{Entrada, Mapa};

/// Placeholder gravado no lugar da pergunta quando a anonimização falha. A biblioteca nunca
/// decide sozinha deixar o texto cru passar; o chamador aplica esta política *fail-closed*.
pub const TEXTO_FALLBACK_ERRO: &str = "[ERRO DE ANONIMIZAÇÃO — pergunta descartada do log]";

/// Resultado de [`Anonimizador::anonimizar`].
pub struct Anonimizado {
    /// Texto com a PII substituída por placeholders (`[CPF_1]`, `[EMAIL_1]`, …).
    pub texto: String,
    /// Mapeamento placeholder → valor original, para [`Anonimizador::restaurar`].
    /// **Nunca persistir**: contém os valores originais.
    pub mapping: Mapa,
}

/// Erros de anonimização.
#[derive(Debug, thiserror::Error)]
pub enum AnonError {
    /// Um reconhecedor devolveu um trecho que não cai em fronteira de caractere.
    #[error("falha ao anonimizar o texto: trecho fora de fronteira de caractere")]
    Sanitizacao,
}

/// Anonimizador reutilizável. Construir **uma vez** na inicialização do server e compartilhar
/// (os reconhecedores compilam suas regexes no construtor).
pub struct Anonimizador {
    reconhecedores: Vec<Box<dyn Recognizer>>,
}

impl Anonimizador {
    /// Monta a lista de reconhecedores.
    pub fn novo() -> Result<Self, AnonError> {
        Ok(Self {
            reconhecedores: vec![
                Box::new(reconhecedores::CpfRecognizer),
                Box::new(reconhecedores::CnpjRecognizer),
                Box::new(reconhecedores::EmailRecognizer),
                Box::new(reconhecedores::UrlRecognizer),
                Box::new(reconhecedores::CnpjAlfanumericoRecognizer::novo()),
                Box::new(reconhecedores::TelefoneBrRecognizer::novo()),
                Box::new(reconhecedores::InscricaoEstadualRecognizer::novo()),
                Box::new(reconhecedores::CepRecognizer::novo()),
                Box::new(reconhecedores::ProtocoloRecognizer::novo()),
                Box::new(reconhecedores::GaRecognizer::novo()),
                Box::new(reconhecedores::RenavamRecognizer::novo()),
                Box::new(reconhecedores::PlacaRecognizer::novo()),
                Box::new(reconhecedores::DataNascimentoRecognizer::novo()),
                Box::new(reconhecedores::RazaoSocialRecognizer::novo()),
                Box::new(reconhecedores::EnderecoRecognizer::novo()),
                Box::new(reconhecedores::NomePessoaRecognizer::novo()),
            ],
        })
    }

    /// Anonimiza `texto`. Determinístico, sem rede, in-process.
    pub fn anonimizar(&self, texto: &str) -> Result<Anonimizado, AnonError> {
        let (texto, mapping) =
            motor::mascarar(&self.reconhecedores, texto).ok_or(AnonError::Sanitizacao)?;
        Ok(Anonimizado { texto, mapping })
    }

    /// Restaura os placeholders de uma resposta do LLM usando o `mapping` da pergunta.
    pub fn restaurar(&self, texto: &str, mapping: &Mapa) -> String {
        mapping.restaurar(texto)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn constroi_e_anonimiza_cpf() {
        let anon = Anonimizador::novo().expect("construir");
        let r = anon
            .anonimizar("O contribuinte de CPF 529.982.247-25 pediu certidão.")
            .expect("anonimizar");
        assert!(
            !r.texto.contains("529.982.247-25"),
            "CPF vazou: {}",
            r.texto
        );
        assert!(!r.mapping.entries.is_empty(), "nenhuma entidade detectada");
    }

    /// O ciclo é **identidade**, não "o valor reaparece em algum lugar".
    ///
    /// A asserção era `contains` até 12/08/2026, e por isso não podia pegar um defeito real: quando
    /// o trecho trocado cobre um caractere que o valor guardado não tem, a restauração devolve o
    /// valor **e come o caractere**. Com `contains`, o texto ainda "contém" o valor e o teste passa;
    /// com igualdade, não passa. Um teste mais fraco que a propriedade que ele guarda é um teste que
    /// mente.
    #[test]
    fn ciclo_restore_recupera_o_original() {
        let anon = Anonimizador::novo().expect("construir");
        let original = "A empresa de CNPJ 11.222.333/0001-81 pode compensar?";
        let r = anon.anonimizar(original).expect("anonimizar");
        assert_ne!(
            r.texto, original,
            "nada foi mascarado — a fixture perdeu o sentido"
        );
        // O LLM ecoa o placeholder na resposta; o restore devolve o texto EXATO de entrada.
        assert_eq!(
            anon.restaurar(&r.texto, &r.mapping),
            original,
            "o ciclo anonimizar → restaurar não é identidade"
        );
    }

    /// O `cloakrs` tomava uma lista de quantidades por cartão de crédito
    /// (`RELATORIO-ANON-TARF.md` §1). Aqui ela não é dado pessoal: sai como entrou.
    #[test]
    fn lista_de_quantidades_nao_e_marcada() {
        let anon = Anonimizador::novo().expect("construir");
        let original = "Produto: ROST OFF WURTH 300 ML 27101932 6910 12 UN";
        assert_eq!(
            anon.anonimizar(original).expect("anonimizar").texto,
            original
        );
    }

    /// 1 em cada 10 CNPJs corridos também passa na conta do cartão, e com o `cloakrs` saía como
    /// `[CREDIT_CARD_1]`.
    #[test]
    fn cnpj_que_passa_por_cartao_e_cnpj() {
        let anon = Anonimizador::novo().expect("construir");
        let r = anon
            .anonimizar("CNPJ 11222333003520 pode compensar?")
            .expect("anonimizar");
        assert_eq!(r.texto, "CNPJ [CNPJ_1] pode compensar?");
    }

    #[test]
    fn endereco_com_dado_sai_inteiro_e_o_comum_fica() {
        let anon = Anonimizador::novo().expect("construir");
        let r = anon
            .anonimizar(
                "Abri https://exemplo.test/doc_52998224725.pdf em https://exemplo.test/icms.",
            )
            .expect("anonimizar");
        assert_eq!(r.texto, "Abri [URL_1] em https://exemplo.test/icms.");
    }

    #[test]
    fn controle_sem_pii_nao_detecta_nada() {
        let anon = Anonimizador::novo().expect("construir");
        let r = anon
            .anonimizar("Qual o período de inadimplência para cancelar um parcelamento?")
            .expect("anonimizar");
        assert!(
            r.mapping.entries.is_empty(),
            "falso positivo: {:?}",
            r.texto
        );
    }
}
