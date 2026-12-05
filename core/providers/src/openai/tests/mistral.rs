// SPDX-License-Identifier: AGPL-3.0-only

use super::*;

#[test]
fn mistral_stream_uses_its_own_request_contract() {
    let (mut conversation, generation) = active_for("mistral:fixture-model");
    let permission = RoutingRequest {
        allowed_remote_models: &["mistral:fixture-model"],
        ..permission()
    };
    let prepared = PreparedRequest::new_mistral(&conversation, &generation, &permission).unwrap();
    let (endpoint, server) = fixture("200 OK", &format!("{DELTA}{STOP}"));
    prepared
        .execute_to(&endpoint, false, "mistral-fixture", |id, event| {
            conversation.apply(id, event)
        })
        .unwrap();
    let (headers, body) = server.join().unwrap();
    assert!(headers
        .to_ascii_lowercase()
        .contains("authorization: bearer mistral-fixture"));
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
        RoutingRequest {
            mode: ExecutionMode::Local,
            ..allowed
        },
        RoutingRequest {
            allowed_remote_models: &[],
            ..allowed
        },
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
