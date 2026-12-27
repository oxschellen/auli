//! Os reconhecedores do anonimizador, um por entidade. Cada um implementa
//! [`Recognizer`](crate::motor::Recognizer) e entra na lista de `Anonimizador::novo`.

mod cep;
mod cnpj_alfanumerico;
mod comum;
mod cpf_cnpj;
mod data_nascimento;
mod email;
mod endereco;
mod ga;
mod ie;
mod nome_pessoa;
mod placa;
mod protocolo;
mod razao_social;
mod renavam;
mod telefone;
mod url;

pub use cep::CepRecognizer;
pub use cnpj_alfanumerico::CnpjAlfanumericoRecognizer;
pub use cpf_cnpj::{CnpjRecognizer, CpfRecognizer};
pub use data_nascimento::DataNascimentoRecognizer;
pub use email::EmailRecognizer;
pub use endereco::EnderecoRecognizer;
pub use ga::GaRecognizer;
pub use ie::InscricaoEstadualRecognizer;
pub use nome_pessoa::NomePessoaRecognizer;
pub use placa::PlacaRecognizer;
pub use protocolo::ProtocoloRecognizer;
pub use razao_social::RazaoSocialRecognizer;
pub use renavam::RenavamRecognizer;
pub use telefone::TelefoneBrRecognizer;
pub use url::UrlRecognizer;
