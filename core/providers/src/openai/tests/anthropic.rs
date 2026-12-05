// SPDX-License-Identifier: AGPL-3.0-only

use super::*;
use serde_json::json;

const ID: &str = "anthropic:fixture-model";

fn allowed() -> RoutingRequest<'static> {
    RoutingRequest {
        allowed_remote_models: &[ID],
        ..permission()
    }
}

fn frame(value: Value) -> String {
    format!(
        "event: {}\ndata: {value}\n\n",
        value["type"].as_str().unwrap()
    )
}

fn start() -> String {
    frame(
        json!({"type":"message_start","message":{"role":"assistant","content":[],"stop_reason":null}}),
    )
}

fn block() -> String {
    frame(json!({"type":"content_block_start","index":0,"content_block":{"type":"text","text":""}}))
}

fn delta() -> String {
    frame(
        json!({"type":"content_block_delta","index":0,"delta":{"type":"text_delta","text":"Bonjour 世界"}}),
    )
}

fn close_block() -> String {
    frame(json!({"type":"content_block_stop","index":0}))
}

fn finish(reason: &str) -> String {
    frame(json!({"type":"message_delta","delta":{"stop_reason":reason}}))
}

fn stop() -> String {
    frame(json!({"type":"message_stop"}))
}

fn stream(reason: &str) -> String {
    [
        start(),
        block(),
        frame(json!({"type":"ping"})),
        delta(),
        close_block(),
        finish(reason),
        stop(),
    ]
    .concat()
}

#[test]
fn messages_api_uses_distinct_authentication_body_and_stream() {
    let (mut conversation, generation) = active_for(ID);
    let request = PreparedRequest::new_anthropic(&conversation, &generation, &allowed()).unwrap();
    let (endpoint, server) = fixture("200 OK", &stream("end_turn"));
    let endpoint = endpoint.replace("/v1/chat/completions", "/v1/messages");
    request
        .execute_to(&endpoint, false, "anthropic-fixture", |id, event| {
            conversation.apply(id, event)
        })
        .unwrap();
    let (headers, body) = server.join().unwrap();
    assert!(headers.starts_with("POST /v1/messages HTTP/"));
    let headers = headers.to_ascii_lowercase();
    assert!(headers.contains("x-api-key: anthropic-fixture"));
    assert!(headers.contains("anthropic-version: 2023-06-01"));
    assert!(!headers.contains("authorization:"));
    assert_eq!(
        body,
        json!({"model":"fixture-model","messages":[{"role":"user","content":"fixture prompt"}],"stream":true,"max_tokens":1024})
    );
    assert_eq!(conversation.turns()[0].assistant(), "Bonjour 世界");
    assert_eq!(conversation.turns()[0].status(), TurnStatus::Completed);
}

fn check_stream(body: &str, expected: ProviderError, partial: &str, status: TurnStatus) {
    let (mut conversation, generation) = active_for(ID);
    let request = PreparedRequest::new_anthropic(&conversation, &generation, &allowed()).unwrap();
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
fn truncated_and_out_of_order_streams_fail_closed() {
    let invalid = TurnStatus::Failed(Failure::InvalidResponse);
    check_stream(
        &[start(), block(), delta()].concat(),
        ProviderError::InvalidResponse,
        "Bonjour 世界",
        invalid,
    );
    check_stream(
        &[start(), block(), stop()].concat(),
        ProviderError::InvalidResponse,
        "",
        invalid,
    );
    check_stream(&[start(), block(), frame(json!({"type":"content_block_delta","index":1,"delta":{"type":"text_delta","text":"wrong block"}}))].concat(), ProviderError::InvalidResponse, "", invalid);
}

#[test]
fn tools_thinking_and_remote_errors_are_not_displayed() {
    for kind in ["tool_use", "thinking"] {
        check_stream(&[start(), frame(json!({"type":"content_block_start","index":0,"content_block":{"type":kind,"text":"private"}}))].concat(),
            ProviderError::InvalidResponse, "", TurnStatus::Failed(Failure::InvalidResponse));
    }
    check_stream(
        &[
            start(),
            frame(json!({"type":"error","error":{"type":"overloaded_error","message":"private"}})),
        ]
        .concat(),
        ProviderError::Transport,
        "",
        TurnStatus::Failed(Failure::Transport),
    );
}

#[test]
fn token_limit_preserves_partial_text_and_requires_message_stop() {
    check_stream(
        &stream("max_tokens"),
        ProviderError::OutputLimit,
        "Bonjour 世界",
        TurnStatus::Failed(Failure::OutputLimit),
    );
    check_stream(
        &[
            start(),
            block(),
            delta(),
            close_block(),
            finish("max_tokens"),
        ]
        .concat(),
        ProviderError::InvalidResponse,
        "Bonjour 世界",
        TurnStatus::Failed(Failure::InvalidResponse),
    );
}

#[test]
fn anthropic_preparation_rejects_other_providers_and_local_mode() {
    let (conversation, generation) = active_for(ID);
    assert_eq!(
        PreparedRequest::new(&conversation, &generation, &allowed()).err(),
        Some(ProviderError::UnsupportedModel)
    );
    assert_eq!(
        PreparedRequest::new_mistral(&conversation, &generation, &allowed()).err(),
        Some(ProviderError::UnsupportedModel)
    );
    let local = RoutingRequest {
        mode: ExecutionMode::Local,
        ..allowed()
    };
    assert_eq!(
        PreparedRequest::new_anthropic(&conversation, &generation, &local).err(),
        Some(ProviderError::NotAuthorized)
    );
    let (conversation, generation) = active();
    assert_eq!(
        PreparedRequest::new_anthropic(&conversation, &generation, &permission()).err(),
        Some(ProviderError::UnsupportedModel)
    );
}
