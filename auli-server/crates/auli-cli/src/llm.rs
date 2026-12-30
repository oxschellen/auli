//! Wrapper do cliente compartilhado `auli-llm` com a config do servidor (chat do RAG).

use std::time::Duration;

use tracing::warn;

use crate::config::config;
use crate::error::Result;

/// Como começam os erros de API que o `auli-llm` devolve no lugar da resposta.
const ERRO_DA_API: &str = "Erro na chamada da API do modelo AI";

// O que a pessoa lê quando o modelo não responde. O erro cru, em inglês e com o identificador da
// conta no provedor, fica só no terminal do servidor.
const NAO_REDIGIU: &str =
    "Não foi possível redigir a resposta agora. Aguarde alguns instantes e tente novamente.";
const MUITAS_PERGUNTAS: &str =
    "Há muitas perguntas ao mesmo tempo. Aguarde um minuto e tente novamente.";
const LONGO_DEMAIS: &str = "Os documentos encontrados são longos demais para uma resposta só. \
Tente uma pergunta mais específica.";

/// Chama o LLM do chat do RAG. Os parâmetros são decisão do servidor:
/// - `temperature 0.1`, sem `top_p`: RAG tributário exige fidelidade ao contexto recuperado, não
///   diversidade — sampling controlado só pela temperature (top_p omitido = 1.0).
/// - `timeout 30 s` (20 s na triagem): ver o comentário completo do invariante em `auli-llm`.
/// - `max_completion_tokens 8192` (era 4096) e `reasoning_effort` do `.env` (D-SF-6): nos modelos de
///   raciocínio, os tokens de saída incluem o raciocínio. Com esforço alto, 4096 arriscaria o
///   modelo gastar a cota pensando e devolver conteúdo vazio — o mesmo defeito que o `Low` do lote
///   de sinopses existe para quebrar. Medido em 04/10/2026: com `high`, nem 8192 bastam ao
///   gpt-oss-120b (3 de 4 chamadas vazias) — use `medium`; o vazio vira erro em [`texto_ou_aviso`].
pub async fn chat(system_prompt: &str, user_message: &str) -> Result<String> {
    // O `Err` também vira a resposta na tela (ver `question_handler`), então leva o texto claro.
    chamar(system_prompt, user_message, Duration::from_secs(30))
        .await
        .map_err(|e| {
            warn!("a chamada ao LLM falhou: {e}");
            NAO_REDIGIU.into()
        })
}

/// A chamada da TRIAGEM de serviços+faqs (D-SF-9): mesmos parâmetros do [`chat`], teto menor.
///
/// O orçamento é o das duas chamadas somadas: 20 s aqui + 30 s na resposta ficam abaixo dos 70 s
/// do frontend (`callServerAPI.ts`). A triagem devolve um JSON curto, e se estourar o tempo a
/// consulta segue sem ela (fail-open — ver `triagem.rs`), então o teto mais apertado é dela.
///
/// Os 20 s são o teto do passo INTEIRO, não só de cada tentativa: o `auli-llm` repete até três
/// vezes em timeout, e sem o `tokio::time::timeout` por fora a triagem poderia consumir 60 s antes
/// de a resposta começar. Na triagem, desistir cedo é o certo — o contexto integral está à mão.
pub async fn triagem(system_prompt: &str, user_message: &str) -> Result<String> {
    let teto = Duration::from_secs(20);
    match tokio::time::timeout(teto, chamar(system_prompt, user_message, teto)).await {
        Ok(r) => r,
        Err(_) => Err(format!("excedeu o teto de {} s", teto.as_secs()).into()),
    }
}

async fn chamar(system_prompt: &str, user_message: &str, timeout: Duration) -> Result<String> {
    let params = auli_llm::LlmParams {
        api_url: config().llm_api_url.clone(),
        api_key: config().llm_api_key.clone(),
        model: config().llm_api_model.clone(),
        temperature: 0.1,
        max_completion_tokens: 8192,
        timeout,
        reasoning_effort: config().llm_reasoning_effort,
    };
    // O chat do RAG não usa o headroom de rate-limit (isso é do lote de sinopses offline).
    let resp = auli_llm::chat(&params, system_prompt, user_message).await?;
    Ok(texto_ou_aviso(resp.text, resp.finish_reason.as_deref()))
}

/// Troca pelo texto claro as duas falhas que chegam como resposta: o conteúdo vazio e o erro de API.
///
/// O vazio passava calado: com `reasoning_effort=high`, o gpt-oss-120b gastou os 8192 tokens
/// raciocinando (`finish_reason=length`) em 3 de 4 chamadas, e o usuário recebia uma resposta em
/// branco, sem erro nem aviso no log. Fica aqui, e não no `auli-llm`, porque os lotes offline
/// (sinopse, extração) contam com o vazio para cair na validação e re-tentar com `Low`, e reconhecem o
/// erro de API pelo prefixo — um texto claro os confundiria. Na triagem, o texto não é JSON: ela falha
/// aberta.
fn texto_ou_aviso(texto: String, finish_reason: Option<&str>) -> String {
    if texto.trim().is_empty() {
        let motivo = finish_reason.unwrap_or("ausente");
        warn!("o LLM devolveu conteúdo vazio (finish_reason={motivo})");
        return NAO_REDIGIU.to_string();
    }
    // Só o erro de API vem sem `finish_reason`: uma resposta que cite a frase não cai aqui.
    if finish_reason.is_none() && texto.starts_with(ERRO_DA_API) {
        warn!("{texto}");
        let claro = if texto.contains("rate_limit_exceeded") {
            MUITAS_PERGUNTAS
        } else if texto.contains("reduce the length") {
            LONGO_DEMAIS
        } else {
            NAO_REDIGIU
        };
        return claro.to_string();
    }
    texto
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn conteudo_vazio_vira_texto_claro() {
        assert_eq!(texto_ou_aviso("  \n".into(), Some("length")), NAO_REDIGIU);
        assert_eq!(texto_ou_aviso(String::new(), None), NAO_REDIGIU);
    }

    /// Os três erros vistos em produção em 30/12/2026, sem o identificador real da conta.
    #[test]
    fn erro_da_api_vira_texto_claro() {
        let erro = |json: &str| texto_ou_aviso(format!("{ERRO_DA_API}: {json}!"), None);
        assert_eq!(
            erro(
                r#"{"code":"rate_limit_exceeded","message":"Rate limit reached in organization `org_x`"}"#
            ),
            MUITAS_PERGUNTAS
        );
        // O mesmo excesso de texto chega com e sem o campo `code`.
        for json in [
            r#"{"code":"context_length_exceeded","message":"Please reduce the length of the messages or completion."}"#,
            r#"{"message":"Please reduce the length of the messages or completion.","param":"messages"}"#,
        ] {
            assert_eq!(erro(json), LONGO_DEMAIS);
        }
        assert_eq!(
            texto_ou_aviso(
                format!("{ERRO_DA_API} (HTTP 502): resposta não-JSON do provedor."),
                None
            ),
            NAO_REDIGIU
        );
    }

    #[test]
    fn conteudo_presente_passa_intacto() {
        assert_eq!(
            texto_ou_aviso("**Resumo**".into(), Some("stop")),
            "**Resumo**"
        );
        let cita = format!("{ERRO_DA_API} é a mensagem que aparece.");
        assert_eq!(texto_ou_aviso(cita.clone(), Some("stop")), cita);
    }
}
