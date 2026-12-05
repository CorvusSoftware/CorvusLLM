// SPDX-License-Identifier: AGPL-3.0-only

use std::io::{BufRead, BufReader, Read, Write};
use std::net::TcpListener;
use std::thread::{self, JoinHandle};
use std::time::Duration;

use corvus_chat::{Conversation, Failure, Generation, StreamEvent, TurnStatus};
use corvus_domain::model::{Capability, ExecutionLocation, Model};
use corvus_router::{ExecutionMode, RoutingRequest};
use serde_json::Value;

use super::PreparedRequest;
use crate::ProviderError;

const MODEL_ID: &str = "openai:fixture-model";
const STOP: &str = "data: {\"choices\":[{\"index\":0,\"delta\":{},\"finish_reason\":\"stop\"}]}\n\ndata: [DONE]\n\n";
const DELTA: &str = "data: {\"choices\":[{\"index\":0,\"delta\":{\"content\":\"Bonjour 世界\"},\"finish_reason\":null}]}\r\n\r\n";

fn permission() -> RoutingRequest<'static> {
    RoutingRequest {
        mode: ExecutionMode::Cloud,
        allowed_remote_models: &[MODEL_ID],
        required_capabilities: &[Capability::Text],
        context_tokens: 1024,
        manual_model_id: None,
    }
}

fn active() -> (Conversation, Generation) {
    active_for(MODEL_ID)
}

fn active_for(id: &str) -> (Conversation, Generation) {
    let mut conversation = Conversation::new();
    let model = Model {
        id: id.into(),
        location: ExecutionLocation::Remote,
        capabilities: vec![Capability::Text],
        max_context_tokens: 4096,
        available: true,
    };
    let generation = conversation
        .start("fixture prompt", &[model], &RoutingRequest {
            allowed_remote_models: &[id],
            ..permission()
        })
        .unwrap();
    (conversation, generation)
}

fn fixture(status: &str, body: &str) -> (String, JoinHandle<(String, Value)>) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let endpoint = format!(
        "http://{}/v1/chat/completions",
        listener.local_addr().unwrap()
    );
    let response = format!(
        "HTTP/1.1 {status}\r\nContent-Type: text/event-stream\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
        body.len()
    );
    let thread = thread::spawn(move || {
        let (mut socket, _) = listener.accept().unwrap();
        socket
            .set_read_timeout(Some(Duration::from_secs(5)))
            .unwrap();
        socket
            .set_write_timeout(Some(Duration::from_secs(5)))
            .unwrap();
        let mut reader = BufReader::new(&mut socket);
        let mut headers = String::new();
        loop {
            let mut line = String::new();
            assert!(reader.read_line(&mut line).unwrap() > 0);
            if line == "\r\n" {
                break;
            }
            headers.push_str(&line);
        }
        let length: usize = headers
            .lines()
            .find_map(|line| {
                let (name, value) = line.split_once(':')?;
                if name.eq_ignore_ascii_case("content-length") {
                    value.trim().parse().ok()
                } else {
                    None
                }
            })
            .unwrap();
        let mut body = vec![0; length];
        reader.read_exact(&mut body).unwrap();
        let request = serde_json::from_slice(&body).unwrap();
        drop(reader);
        socket.write_all(response.as_bytes()).unwrap();
        (headers, request)
    });
    (endpoint, thread)
}

#[test]
fn rejects_local_mode_and_missing_consent() {
    let (conversation, generation) = active();
    for denied in [
        RoutingRequest {
            mode: ExecutionMode::Local,
            ..permission()
        },
        RoutingRequest {
            allowed_remote_models: &[],
            ..permission()
        },
    ] {
        assert_eq!(
            PreparedRequest::new(&conversation, &generation, &denied).err(),
            Some(ProviderError::NotAuthorized)
        );
    }
}

#[test]
fn rejects_foreign_and_cancelled_generations() {
    let (mut conversation, generation) = active();
    let (_, foreign) = active();
    assert!(matches!(
        PreparedRequest::new(&conversation, &foreign, &permission()),
        Err(ProviderError::Inactive(_))
    ));
    conversation.cancel(&generation).unwrap();
    assert!(matches!(
        PreparedRequest::new(&conversation, &generation, &permission()),
        Err(ProviderError::Inactive(_))
    ));
}

#[test]
fn streams_real_http_fixture_and_checks_request_body() {
    let (mut conversation, generation) = active();
    let prepared = PreparedRequest::new(&conversation, &generation, &permission()).unwrap();
    let (endpoint, server) = fixture("200 OK", &format!("{DELTA}{STOP}"));
    prepared
        .execute_to(&endpoint, false, "fixture-key", |id, event| {
            conversation.apply(id, event)
        })
        .unwrap();

    let (headers, body) = server.join().unwrap();
    assert!(headers.starts_with("POST /v1/chat/completions HTTP/"));
    assert!(headers
        .to_ascii_lowercase()
        .contains("authorization: bearer fixture-key"));
    assert_eq!(body["model"], "fixture-model");
    assert_eq!(body["messages"][0]["content"], "fixture prompt");
    assert_eq!(body["messages"].as_array().unwrap().len(), 1);
    assert_eq!(body["store"], false);
    assert_eq!(body["stream"], true);
    assert_eq!(body["max_completion_tokens"], 1024);
    assert_eq!(conversation.turns()[0].assistant(), "Bonjour 世界");
    assert_eq!(conversation.turns()[0].status(), TurnStatus::Completed);
}

#[test]
fn truncated_stream_preserves_partial_response_and_fails() {
    let (mut conversation, generation) = active();
    let prepared = PreparedRequest::new(&conversation, &generation, &permission()).unwrap();
    let (endpoint, server) = fixture("200 OK", DELTA);
    let error = prepared
        .execute_to(&endpoint, false, "fixture-key", |id, event| {
            conversation.apply(id, event)
        })
        .unwrap_err();
    server.join().unwrap();
    assert_eq!(error, ProviderError::InvalidResponse);
    assert_eq!(conversation.turns()[0].assistant(), "Bonjour 世界");
    assert_eq!(
        conversation.turns()[0].status(),
        TurnStatus::Failed(Failure::InvalidResponse)
    );
}

#[test]
fn rate_limit_is_not_retried_or_logged_as_provider_text() {
    let (mut conversation, generation) = active();
    let prepared = PreparedRequest::new(&conversation, &generation, &permission()).unwrap();
    let (endpoint, server) = fixture("429 Too Many Requests", "private error body");
    let result = prepared.execute_to(&endpoint, false, "fixture-key", |id, event| {
        conversation.apply(id, event)
    });
    server.join().unwrap();
    assert_eq!(result, Err(ProviderError::Http(429)));
    assert_eq!(
        conversation.turns()[0].status(),
        TurnStatus::Failed(Failure::Transport)
    );
    assert!(conversation.turns()[0].assistant().is_empty());
}

#[test]
fn cancellation_between_events_stops_the_stream() {
    let (mut conversation, generation) = active();
    let prepared = PreparedRequest::new(&conversation, &generation, &permission()).unwrap();
    let (endpoint, server) = fixture("200 OK", &format!("{DELTA}{STOP}"));
    let result = prepared.execute_to(&endpoint, false, "fixture-key", |id, event| {
        let is_delta = matches!(event, StreamEvent::Delta(_));
        conversation.apply(id, event)?;
        if is_delta {
            conversation.cancel(id)?;
        }
        Ok(())
    });
    server.join().unwrap();
    assert_eq!(result, Err(ProviderError::Cancelled));
    assert_eq!(conversation.turns()[0].status(), TurnStatus::Cancelled);
}

#[test]
fn duplicate_execution_claim_cannot_send_again() {
    let (mut conversation, generation) = active();
    let first = PreparedRequest::new(&conversation, &generation, &permission()).unwrap();
    let mut second = Some(PreparedRequest::new(&conversation, &generation, &permission()).unwrap());
    let (endpoint, server) = fixture("200 OK", &format!("{DELTA}{STOP}"));
    first
        .execute_to(&endpoint, false, "fixture-key", |id, event| {
            if let Some(duplicate) = second.take() {
                assert_eq!(
                    duplicate.execute_to(&endpoint, false, "fixture-key", |_, _| {
                        panic!("duplicate event")
                    }),
                    Err(ProviderError::AlreadyStarted)
                );
            }
            conversation.apply(id, event)
        })
        .unwrap();
    server.join().unwrap();
}

#[test]
fn oversized_event_is_rejected_before_accumulation() {
    let (mut conversation, generation) = active();
    let prepared = PreparedRequest::new(&conversation, &generation, &permission()).unwrap();
    let body = format!("data: {}\n\n", "a".repeat(70 * 1024));
    let (endpoint, server) = fixture("200 OK", &body);
    let result = prepared.execute_to(&endpoint, false, "fixture-key", |id, event| {
        conversation.apply(id, event)
    });
    server.join().unwrap();
    assert_eq!(result, Err(ProviderError::OutputLimit));
    assert_eq!(
        conversation.turns()[0].status(),
        TurnStatus::Failed(Failure::OutputLimit)
    );
}

#[test]
fn prepared_request_cannot_execute_after_conversation_finishes() {
    let (mut conversation, generation) = active();
    let prepared = PreparedRequest::new(&conversation, &generation, &permission()).unwrap();
    conversation
        .apply(&generation, StreamEvent::Finished)
        .unwrap();
    assert_eq!(
        prepared.execute_to("http://127.0.0.1:0", false, "fixture-key", |_, _| {
            panic!("terminal generation emitted an event")
        }),
        Err(ProviderError::Cancelled)
    );
}

#[test]
fn malformed_json_is_not_accepted_as_completion() {
    let (mut conversation, generation) = active();
    let prepared = PreparedRequest::new(&conversation, &generation, &permission()).unwrap();
    let (endpoint, server) = fixture("200 OK", "data: {broken}\n\n");
    let result = prepared.execute_to(&endpoint, false, "fixture-key", |id, event| {
        conversation.apply(id, event)
    });
    server.join().unwrap();
    assert_eq!(result, Err(ProviderError::InvalidResponse));
    assert_eq!(
        conversation.turns()[0].status(),
        TurnStatus::Failed(Failure::InvalidResponse)
    );
}

#[test]
fn mistral_stream_uses_its_own_request_contract() {
    let (mut conversation, generation) = active_for("mistral:fixture-model");
    let permission = RoutingRequest {
        allowed_remote_models: &["mistral:fixture-model"],
        ..permission()
    };
    let prepared = PreparedRequest::new_mistral(&conversation, &generation, &permission).unwrap();
    let (endpoint, server) = fixture("200 OK", &format!("{DELTA}{STOP}"));
    prepared.execute_to(&endpoint, false, "mistral-fixture", |id, event| {
        conversation.apply(id, event)
    }).unwrap();
    let (headers, body) = server.join().unwrap();
    assert!(headers.to_ascii_lowercase().contains("authorization: bearer mistral-fixture"));
    assert_eq!(body["model"], "fixture-model");
    assert_eq!(body["max_tokens"], 1024);
    assert_eq!(body["tool_choice"], "none");
    assert_eq!(body["messages"].as_array().unwrap().len(), 1);
    assert_eq!(body["messages"][0]["content"], "fixture prompt");
    assert_eq!(body["stream"], true);
    assert!(body.get("store").is_none());
    assert!(body.get("max_completion_tokens").is_none());
    assert_eq!(conversation.turns()[0].status(), TurnStatus::Completed);
    assert_eq!(conversation.turns()[0].assistant(), "Bonjour 世界");
}

#[test]
fn providers_cannot_prepare_each_others_models_or_bypass_local_mode() {
    let (conversation, generation) = active_for("mistral:fixture-model");
    let allowed = RoutingRequest {
        allowed_remote_models: &["mistral:fixture-model"],
        ..permission()
    };
    assert_eq!(
        PreparedRequest::new(&conversation, &generation, &allowed).err(),
        Some(ProviderError::UnsupportedModel)
    );
    for denied in [
        RoutingRequest { mode: ExecutionMode::Local, ..allowed },
        RoutingRequest { allowed_remote_models: &[], ..allowed },
    ] {
        assert_eq!(
            PreparedRequest::new_mistral(&conversation, &generation, &denied).err(),
            Some(ProviderError::NotAuthorized)
        );
    }
    let (conversation, generation) = active();
    assert_eq!(
        PreparedRequest::new_mistral(&conversation, &generation, &permission()).err(),
        Some(ProviderError::UnsupportedModel)
    );
}
