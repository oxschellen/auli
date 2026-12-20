//! As rotas de Minhas Notas (D-USR-\*). Só casca: valida a entidade, tira o trabalho da thread
//! assíncrona (há disco e embedder no caminho) e traduz o erro em status.
//!
//! **Tudo é `POST` com o código no CORPO**, inclusive as leituras: na URL ele pararia no histórico
//! do navegador e nos logs de acesso. De quebra, o CORS de sempre já serve — sem método nem header
//! novo.

use std::sync::Arc;

use axum::{
    Json,
    extract::State,
    http::StatusCode,
    response::{IntoResponse, Response},
};
use serde::Serialize;
use serde_json::json;
use tracing::warn;

use crate::api::dto::{ApagarNotaReq, CodigoReq, SalvarNotaReq};
use crate::entities::get_entity;
use crate::usuarios::{ErroUsuario, Nota, Usuarios};

type Estado = State<Arc<Usuarios>>;

#[derive(Serialize)]
struct Lista {
    notas: Vec<Nota>,
}

fn erro(status: StatusCode, mensagem: String) -> Response {
    (status, Json(json!({ "error": mensagem }))).into_response()
}

fn status(e: &ErroUsuario) -> StatusCode {
    match e {
        ErroUsuario::CodigoInvalido | ErroUsuario::NotaInvalida(_) => StatusCode::BAD_REQUEST,
        ErroUsuario::CodigoEmUso => StatusCode::CONFLICT,
        ErroUsuario::CodigoDesconhecido | ErroUsuario::NotaInexistente => StatusCode::NOT_FOUND,
        ErroUsuario::Falha => StatusCode::INTERNAL_SERVER_ERROR,
    }
}

/// Resolve a entidade — que vai para o NOME do arquivo, então só entra a do registry — e roda
/// `f` fora da thread assíncrona.
async fn executar<T: Serialize + Send + 'static>(
    entity: Option<&str>,
    f: impl FnOnce(&'static str) -> Result<T, ErroUsuario> + Send + 'static,
) -> Response {
    let entidade = match get_entity(entity) {
        Ok(cfg) => cfg.id.as_str(),
        Err(e) => return erro(StatusCode::BAD_REQUEST, e),
    };
    match tokio::task::spawn_blocking(move || f(entidade)).await {
        Ok(Ok(v)) => Json(v).into_response(),
        Ok(Err(e)) => erro(status(&e), e.to_string()),
        Err(e) => {
            warn!("minhas notas: {e}");
            erro(
                StatusCode::INTERNAL_SERVER_ERROR,
                ErroUsuario::Falha.to_string(),
            )
        }
    }
}

/// `POST /v1/usuario/criar`
pub async fn criar_handler(State(u): Estado, Json(r): Json<CodigoReq>) -> Response {
    executar(r.entity.clone().as_deref(), move |e| {
        u.criar(e, &r.codigo).map(|_| json!({ "ok": true }))
    })
    .await
}

/// `POST /v1/usuario/entrar`
pub async fn entrar_handler(State(u): Estado, Json(r): Json<CodigoReq>) -> Response {
    executar(r.entity.clone().as_deref(), move |_| {
        u.entrar(&r.codigo).map(|_| json!({ "ok": true }))
    })
    .await
}

/// `POST /v1/notas/listar`
pub async fn listar_notas_handler(State(u): Estado, Json(r): Json<CodigoReq>) -> Response {
    executar(r.entity.clone().as_deref(), move |e| {
        u.listar(e, &r.codigo).map(|notas| Lista { notas })
    })
    .await
}

/// `POST /v1/notas/salvar` — cria (sem `id`) ou altera; devolve a lista atualizada.
pub async fn salvar_nota_handler(State(u): Estado, Json(r): Json<SalvarNotaReq>) -> Response {
    executar(r.entity.clone().as_deref(), move |e| {
        u.salvar(e, &r.codigo, r.id.as_deref(), &r.pergunta, &r.resposta)
            .map(|notas| Lista { notas })
    })
    .await
}

/// `POST /v1/notas/apagar` — devolve a lista atualizada.
pub async fn apagar_nota_handler(State(u): Estado, Json(r): Json<ApagarNotaReq>) -> Response {
    executar(r.entity.clone().as_deref(), move |e| {
        u.apagar(e, &r.codigo, &r.id).map(|notas| Lista { notas })
    })
    .await
}
