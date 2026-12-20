mod collections;
mod health;
mod log;
mod question;
mod retrieve;
mod usuarios;

pub use collections::list_handler;
pub use health::health_handler;
pub use log::log_handler;
pub use question::question_handler;
pub use retrieve::retrieve_handler;
pub use usuarios::{
    apagar_nota_handler, criar_handler, entrar_handler, listar_notas_handler, salvar_nota_handler,
};
