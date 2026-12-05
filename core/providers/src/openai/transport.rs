// SPDX-License-Identifier: AGPL-3.0-only

use std::io::BufReader;
use std::time::{Duration, Instant};

use corvus_chat::{ChatError, Generation, StreamEvent};
use reqwest::blocking::{Client, RequestBuilder};
use reqwest::header::{HeaderValue, ACCEPT, CONTENT_TYPE};
use serde_json::{json, Value};

use super::request::ChatApi;
use super::{protocol, PreparedRequest};
use crate::{anthropic, gemini, sse::check, ProviderError};

const MAX_COMPLETION_TOKENS: u32 = 1024;
const IO_TIMEOUT: Duration = Duration::from_secs(30);
const STREAM_DEADLINE: Duration = Duration::from_secs(120);

pub(super) fn send(
    request: &PreparedRequest,
    endpoint: &str,
    https_only: bool,
    api_key: &str,
    emit: &mut impl FnMut(&Generation, StreamEvent<'_>) -> Result<(), ChatError>,
) -> Result<(), ProviderError> {
    if api_key.is_empty() || api_key.len() > 4096 || !api_key.bytes().all(|b| b.is_ascii_graphic())
    {
        return Err(ProviderError::InvalidCredential);
    }
    let deadline = Instant::now() + STREAM_DEADLINE;
    let client = Client::builder()
        .https_only(https_only)
        .no_proxy()
        .redirect(reqwest::redirect::Policy::none())
        .retry(reqwest::retry::never())
        .connect_timeout(Duration::from_secs(10))
        .timeout(IO_TIMEOUT)
        .build()
        .map_err(|_| ProviderError::Transport)?;
    check(&request.generation, deadline)?;
    let response = authenticate(client.post(endpoint), request.api, api_key)?
        .header(ACCEPT, "text/event-stream")
        .json(&body(request))
        .send()
        .map_err(|_| ProviderError::Transport)?;
    check(&request.generation, deadline)?;
    if !response.status().is_success() {
        return Err(ProviderError::Http(response.status().as_u16()));
    }
    let is_sse = response
        .headers()
        .get(CONTENT_TYPE)
        .and_then(|value| value.to_str().ok())
        .and_then(|value| value.split(';').next())
        .is_some_and(|mime| mime.trim().eq_ignore_ascii_case("text/event-stream"));
    if !is_sse {
        return Err(ProviderError::InvalidResponse);
    }
    let reader = BufReader::new(response);
    match request.api {
        ChatApi::Anthropic => anthropic::consume(reader, &request.generation, deadline, emit),
        ChatApi::Gemini => gemini::consume(reader, &request.generation, deadline, emit),
        _ => protocol::consume(
            reader,
            &request.generation,
            deadline,
            matches!(request.api, ChatApi::OpenRouter),
            emit,
        ),
    }
}

fn authenticate(
    builder: RequestBuilder,
    api: ChatApi,
    key: &str,
) -> Result<RequestBuilder, ProviderError> {
    match api {
        ChatApi::Anthropic => {
            let mut value =
                HeaderValue::from_str(key).map_err(|_| ProviderError::InvalidCredential)?;
            value.set_sensitive(true);
            Ok(builder
                .header("x-api-key", value)
                .header("anthropic-version", "2023-06-01"))
        }
        ChatApi::Gemini => {
            let mut value =
                HeaderValue::from_str(key).map_err(|_| ProviderError::InvalidCredential)?;
            value.set_sensitive(true);
            Ok(builder.header("x-goog-api-key", value))
        }
        _ => Ok(builder.bearer_auth(key)),
    }
}

fn body(request: &PreparedRequest) -> Value {
    let mut body = json!({
        "model": request.model,
        "messages": [{"role": "user", "content": request.user}],
        "stream": true
    });
    if matches!(request.api, ChatApi::OpenAi | ChatApi::Mistral) {
        body["n"] = json!(1);
    }
    match request.api {
        ChatApi::OpenAi => {
            body["store"] = json!(false);
            body["max_completion_tokens"] = json!(MAX_COMPLETION_TOKENS);
        }
        ChatApi::Mistral => {
            body["max_tokens"] = json!(MAX_COMPLETION_TOKENS);
            body["tool_choice"] = json!("none");
        }
        ChatApi::DeepSeek => {
            body["max_tokens"] = json!(MAX_COMPLETION_TOKENS);
            body["thinking"] = json!({"type": "disabled"});
        }
        ChatApi::Xai => {
            body["max_completion_tokens"] = json!(MAX_COMPLETION_TOKENS);
        }
        ChatApi::OpenRouter => {
            body["max_completion_tokens"] = json!(MAX_COMPLETION_TOKENS);
            body["provider"] = json!({
                "allow_fallbacks": false,
                "data_collection": "deny",
                "require_parameters": true
            });
        }
        ChatApi::Gemini => {
            return json!({
                "contents": [{"role": "user", "parts": [{"text": request.user}]}],
                "generationConfig": {"candidateCount": 1, "maxOutputTokens": MAX_COMPLETION_TOKENS}
            });
        }
        ChatApi::Anthropic => {
            return json!({
                "model": request.model,
                "messages": [{"role": "user", "content": request.user}],
                "stream": true,
                "max_tokens": MAX_COMPLETION_TOKENS
            });
        }
    }
    body
}
