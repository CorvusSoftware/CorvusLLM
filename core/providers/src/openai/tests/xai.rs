// SPDX-License-Identifier: AGPL-3.0-only

use super::*;
use serde_json::json;

#[test]
fn xai_streams_text_without_exposing_reasoning_content() {
    let id = "xai:fixture";
    let (mut conversation, generation) = active_for(id);
    assert!(matches!(
        PreparedRequest::new_xai(&conversation, &generation, &permission()),
        Err(ProviderError::NotAuthorized)
    ));
    let allowed = RoutingRequest {
        allowed_remote_models: &[id],
        ..permission()
    };
    let request = PreparedRequest::new_xai(&conversation, &generation, &allowed).unwrap();
    assert_eq!(
        request.api.endpoint(&request.model),
        "https://api.x.ai/v1/chat/completions"
    );
    let reasoning = r#"data: {"choices":[{"index":0,"delta":{"reasoning_content":"not visible"},"finish_reason":null}]}"#;
    let (endpoint, server) = fixture("200 OK", &format!("{reasoning}\n\n{DELTA}{STOP}"));
    request
        .execute_to(&endpoint, false, "fixture-key", |id, event| {
            conversation.apply(id, event)
        })
        .unwrap();
    let (headers, body) = server.join().unwrap();
    assert!(headers
        .to_ascii_lowercase()
        .contains("authorization: bearer fixture-key"));
    assert_eq!(body["model"], "fixture");
    assert_eq!(
        body["messages"],
        json!([{"role":"user","content":"fixture prompt"}])
    );
    assert_eq!(body["stream"], true);
    assert_eq!(body["max_completion_tokens"], 1024);
    assert!(body.get("max_tokens").is_none());
    assert!(body.get("thinking").is_none());
    assert!(body.get("tools").is_none());
    assert_eq!(conversation.turns()[0].assistant(), "Bonjour 世界");
    assert_eq!(conversation.turns()[0].status(), TurnStatus::Completed);
}
