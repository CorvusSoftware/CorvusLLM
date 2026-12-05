// SPDX-License-Identifier: AGPL-3.0-only

use super::*;
use crate::valid_gemini_model;
use serde_json::json;

const ID: &str = "gemini:fixture-2.5";

fn allowed() -> RoutingRequest<'static> {
    RoutingRequest {
        allowed_remote_models: &[ID],
        ..permission()
    }
}

fn frame(value: Value) -> String {
    format!("data: {value}\n\n")
}

fn delta() -> String {
    frame(
        json!({"candidates":[{"index":0,"content":{"role":"model","parts":[{"text":"Bonjour 世界"}]}}]}),
    )
}

fn finish(reason: &str) -> String {
    frame(
        json!({"candidates":[{"index":0,"finishReason":reason}],"usageMetadata":{"totalTokenCount":12}}),
    )
}

#[test]
fn native_request_uses_fixed_host_header_and_generation_config() {
    use super::super::request::ChatApi;
    assert_eq!(
        ChatApi::Gemini.endpoint("fixture-2.5"),
        "https://generativelanguage.googleapis.com/v1beta/models/fixture-2.5:streamGenerateContent?alt=sse"
    );
    let (mut conversation, generation) = active_for(ID);
    let request = PreparedRequest::new_gemini(&conversation, &generation, &allowed()).unwrap();
    let body = [delta(), finish("STOP")].concat();
    let (endpoint, server) = fixture("200 OK", &body);
    let endpoint = endpoint.replace(
        "/v1/chat/completions",
        "/v1beta/models/fixture-2.5:streamGenerateContent?alt=sse",
    );
    request
        .execute_to(&endpoint, false, "gemini-fixture", |id, event| {
            conversation.apply(id, event)
        })
        .unwrap();
    let (headers, body) = server.join().unwrap();
    assert!(
        headers.starts_with("POST /v1beta/models/fixture-2.5:streamGenerateContent?alt=sse HTTP/")
    );
    let headers = headers.to_ascii_lowercase();
    assert!(headers.contains("x-goog-api-key: gemini-fixture"));
    assert!(!headers.contains("authorization:"));
    assert_eq!(
        body,
        json!({"contents":[{"role":"user","parts":[{"text":"fixture prompt"}]}],"generationConfig":{"candidateCount":1,"maxOutputTokens":1024}})
    );
    assert_eq!(conversation.turns()[0].assistant(), "Bonjour 世界");
    assert_eq!(conversation.turns()[0].status(), TurnStatus::Completed);
}

fn check_stream(body: &str, expected: ProviderError, partial: &str, status: TurnStatus) {
    let (mut conversation, generation) = active_for(ID);
    let request = PreparedRequest::new_gemini(&conversation, &generation, &allowed()).unwrap();
    let (endpoint, server) = fixture("200 OK", body);
    assert_eq!(
        request.execute_to(&endpoint, false, "fixture", |id, event| {
            conversation.apply(id, event)
        }),
        Err(expected)
    );
    server.join().unwrap();
    assert_eq!(conversation.turns()[0].assistant(), partial);
    assert_eq!(conversation.turns()[0].status(), status);
}

#[test]
fn unfinished_stream_fails_and_max_tokens_preserves_text() {
    check_stream(
        &delta(),
        ProviderError::InvalidResponse,
        "Bonjour 世界",
        TurnStatus::Failed(Failure::InvalidResponse),
    );
    check_stream(
        &[delta(), finish("MAX_TOKENS")].concat(),
        ProviderError::OutputLimit,
        "Bonjour 世界",
        TurnStatus::Failed(Failure::OutputLimit),
    );
}

#[test]
fn blocked_prompt_and_invalid_candidate_are_rejected() {
    for value in [
        json!({"promptFeedback":{"blockReason":"SAFETY"},"candidates":[]}),
        json!({"candidates":[{"finishReason":"SAFETY","content":{"parts":[{"text":"hidden"}]}}]}),
        json!({"candidates":[{"index":1,"finishReason":"STOP"}]}),
        json!({"candidates":[{"finishReason":"STOP"},{"finishReason":"STOP"}]}),
    ] {
        check_stream(
            &frame(value),
            ProviderError::InvalidResponse,
            "",
            TurnStatus::Failed(Failure::InvalidResponse),
        );
    }
}

#[test]
fn mixed_nontext_or_thought_frame_does_not_emit_any_part() {
    for part in [
        json!({"functionCall":{"name":"fixture","args":{}}}),
        json!({"text":"hidden","thought":true}),
        json!({"inlineData":{"mimeType":"image/png","data":"fixture"}}),
    ] {
        let value = json!({"candidates":[{"content":{"parts":[{"text":"first"},part]},"finishReason":"STOP"}]});
        check_stream(
            &frame(value),
            ProviderError::InvalidResponse,
            "",
            TurnStatus::Failed(Failure::InvalidResponse),
        );
    }
    check_stream(
        &frame(json!({"error":{"message":"private"}})),
        ProviderError::Transport,
        "",
        TurnStatus::Failed(Failure::Transport),
    );
}

#[test]
fn bare_model_ids_and_provider_permissions_are_strict() {
    assert!(valid_gemini_model("fixture-2.5"));
    for id in [
        "",
        ".",
        "..",
        "models/fixture",
        "fixture:generateContent",
        "fixture?key=x",
        "https://example.invalid",
        "fixture%2fother",
    ] {
        assert!(!valid_gemini_model(id));
    }
    let long = "a".repeat(129);
    assert!(!valid_gemini_model(&long));
    let (conversation, generation) = active_for(ID);
    let local = RoutingRequest {
        mode: ExecutionMode::Local,
        ..allowed()
    };
    assert_eq!(
        PreparedRequest::new_gemini(&conversation, &generation, &local).err(),
        Some(ProviderError::NotAuthorized)
    );
    assert_eq!(
        PreparedRequest::new_anthropic(&conversation, &generation, &allowed()).err(),
        Some(ProviderError::UnsupportedModel)
    );
    let (conversation, generation) = active();
    assert_eq!(
        PreparedRequest::new_gemini(&conversation, &generation, &permission()).err(),
        Some(ProviderError::UnsupportedModel)
    );
}
