//! Testes de ponta das rotas de Minhas Notas (D-USR-\*), com o Router de verdade — rate limit
//! incluído — e um embedder de mentira: as rotas têm estado próprio, então nada aqui carrega o
//! modelo.
//!
//! As entidades vêm do `config/registry.toml` do repositório. O `AULI_DATA_DIR` é setado uma vez,
//! antes da primeira requisição, pelo mesmo motivo do `LOG_DIR` em `log_api.rs`.

use std::net::SocketAddr;
use std::sync::{Arc, LazyLock};

use auli_cli::api::usuario_routes;
use auli_cli::usuarios::Usuarios;
use axum::Router;
use axum::body::Body;
use axum::extract::ConnectInfo;
use axum::http::{Request, StatusCode};
use serde_json::{Value, json};
use tower::ServiceExt; // for `oneshot`

static REGISTRY: LazyLock<()> = LazyLock::new(|| {
    let data = concat!(env!("CARGO_MANIFEST_DIR"), "/../../../data");
    unsafe { std::env::set_var("AULI_DATA_DIR", data) };
});

fn app() -> Router {
    LazyLock::force(&REGISTRY);
    let dir = std::env::temp_dir().join(format!("auli-users-api-{}", uuid::Uuid::now_v7()));
    usuario_routes(Arc::new(Usuarios::new(dir, Box::new(|_| Ok(vec![1.0])))))
}

async fn post(app: &Router, rota: &str, corpo: Value) -> (StatusCode, Value) {
    let mut req = Request::builder()
        .method("POST")
        .uri(rota)
        .header("Content-Type", "application/json")
        .body(Body::from(corpo.to_string()))
        .unwrap();
    req.extensions_mut()
        .insert(ConnectInfo(SocketAddr::from(([127, 0, 0, 1], 40000))));
    let resp = app.clone().oneshot(req).await.unwrap();
    let status = resp.status();
    let bytes = axum::body::to_bytes(resp.into_body(), usize::MAX)
        .await
        .unwrap();
    (
        status,
        serde_json::from_slice(&bytes).unwrap_or(Value::Null),
    )
}

#[tokio::test]
async fn o_caminho_inteiro_criar_entrar_salvar_listar_apagar() {
    let app = app();
    let eu = json!({ "codigo": "farolazul77", "entity": "rs" });

    let (s, _) = post(&app, "/v1/usuario/entrar", eu.clone()).await;
    assert_eq!(s, StatusCode::NOT_FOUND, "ainda não existe");
    let (s, _) = post(&app, "/v1/usuario/criar", eu.clone()).await;
    assert_eq!(s, StatusCode::OK);
    let (s, _) = post(&app, "/v1/usuario/entrar", eu.clone()).await;
    assert_eq!(s, StatusCode::OK);

    let (s, r) = post(
        &app,
        "/v1/notas/salvar",
        json!({ "codigo": "farolazul77", "entity": "rs", "pergunta": "P?", "resposta": "R." }),
    )
    .await;
    assert_eq!(s, StatusCode::OK);
    assert_eq!(r["notas"][0]["pergunta"], "P?");
    let id = r["notas"][0]["id"].clone();

    let (_, r) = post(&app, "/v1/notas/listar", eu).await;
    assert_eq!(r["notas"].as_array().unwrap().len(), 1);

    let (s, r) = post(
        &app,
        "/v1/notas/apagar",
        json!({ "codigo": "farolazul77", "entity": "rs", "id": id }),
    )
    .await;
    assert_eq!((s, &r["notas"]), (StatusCode::OK, &json!([])));
}

#[tokio::test]
async fn codigo_repetido_e_409_com_a_mensagem_neutra() {
    let app = app();
    let eu = json!({ "codigo": "1234567890", "entity": "rs" });
    post(&app, "/v1/usuario/criar", eu.clone()).await;
    let (s, r) = post(&app, "/v1/usuario/criar", eu).await;
    assert_eq!(s, StatusCode::CONFLICT);
    assert_eq!(r["error"], "Escolha outro código.");
}

/// A entidade vai para o NOME do arquivo: só a que está no registry passa, e nada é gravado antes.
#[tokio::test]
async fn entidade_fora_do_registry_e_400() {
    let app = app();
    for hostil in ["xx", "../../etc", "rs/../sc"] {
        let (s, _) = post(
            &app,
            "/v1/usuario/criar",
            json!({ "codigo": "farolazul77", "entity": hostil }),
        )
        .await;
        assert_eq!(s, StatusCode::BAD_REQUEST, "{hostil}");
    }
    let (s, _) = post(
        &app,
        "/v1/usuario/entrar",
        json!({ "codigo": "farolazul77" }),
    )
    .await;
    assert_eq!(s, StatusCode::NOT_FOUND, "nenhuma tentativa criou o código");
}

#[tokio::test]
async fn sem_codigo_valido_nao_ha_notas() {
    let app = app();
    for (codigo, esperado) in [
        ("curto", StatusCode::BAD_REQUEST),
        ("desconhecido", StatusCode::NOT_FOUND),
    ] {
        let (s, r) = post(
            &app,
            "/v1/notas/listar",
            json!({ "codigo": codigo, "entity": "rs" }),
        )
        .await;
        assert_eq!(s, esperado);
        assert!(r.get("notas").is_none());
    }
}

/// O freio de quem tenta adivinhar códigos: burst 20 por IP.
#[tokio::test]
async fn tentativas_em_volume_batem_no_limite() {
    let app = app();
    let mut ultimo = StatusCode::OK;
    for i in 0..25 {
        (ultimo, _) = post(
            &app,
            "/v1/usuario/entrar",
            json!({ "codigo": format!("tentativa{i:02}") }),
        )
        .await;
    }
    assert_eq!(ultimo, StatusCode::TOO_MANY_REQUESTS);
}
