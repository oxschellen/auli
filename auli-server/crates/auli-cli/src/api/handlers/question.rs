use std::sync::Arc;
use std::time::Instant;

use axum::{Json, extract::State, http::StatusCode, response::IntoResponse};
use tracing::debug;

use crate::api::dto::{Answer, Question};
use crate::rag::{QueryType, RespostaChat, Usuario, exec_all_question};
use crate::state::AppState;

pub async fn question_handler(
    State(state): State<Arc<AppState>>,
    Json(req): Json<Question>,
) -> impl IntoResponse {
    let started = Instant::now();

    let entity = req.entity;
    let question = req.question;
    let query_type = QueryType::from_code(req.query_type);
    let usuario = req.codigo.map(|codigo| Usuario {
        usuarios: state.usuarios.clone(),
        codigo,
    });

    // A anonimização (pergunta → LLM/log) e a restauração da resposta vivem em `exec_all_question`,
    // onde o `mapping` fica no escopo da requisição. O handler devolve a pergunta ORIGINAL ao front.
    // `log_id` só existe no caminho feliz: quando `exec_all_question` devolve `Err`, a mensagem de
    // erro VIRA a resposta (contrato antigo desta rota) e não há registro a oferecer.
    let resposta = exec_all_question(
        state.engine.clone(),
        state.anonimizador.clone(),
        question.clone(),
        entity,
        query_type,
        usuario,
    )
    .await
    .unwrap_or_else(|e| RespostaChat::so_texto(e.to_string()));

    debug!("Consulta concluída em {} ms", started.elapsed().as_millis());

    (
        StatusCode::OK,
        Json(Answer {
            question,
            answer: resposta.answer,
            log_id: resposta.log_id.map(|id| id.to_string()),
            fontes: resposta.fontes,
            nota: resposta.nota,
        }),
    )
}
