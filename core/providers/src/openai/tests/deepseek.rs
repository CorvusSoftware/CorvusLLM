// SPDX-License-Identifier: AGPL-3.0-only

use super::*;
use serde_json::json;

#[test]
fn deepseek_sends_one_bounded_request_without_thinking() {
    let id = "deepseek:fixture";
    let (mut conversation, generation) = active_for(id);
    assert!(matches!(
        PreparedRequest::new_deepseek(&conversation, &generation, &permission()),
        Err(ProviderError::NotAuthorized)
    ));
    let allowed = RoutingRequest {
        allowed_remote_models: &[id],
        ..permission()
    };
    let request = PreparedRequest::new_deepseek(&conversation, &generation, &allowed).unwrap();
    assert_eq!(
        request.api.endpoint(&request.model),
        "https://api.deepseek.com/chat/completions"
    );
    let (endpoint, server) = fixture("200 OK", &format!(": keep-alive\n\n{DELTA}{STOP}"));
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
    assert_eq!(body["max_tokens"], 1024);
    assert_eq!(body["thinking"]["type"], "disabled");
    assert!(body.get("tools").is_none());
    assert_eq!(conversation.turns()[0].assistant(), "Bonjour 世界");
    assert_eq!(conversation.turns()[0].status(), TurnStatus::Completed);
}
