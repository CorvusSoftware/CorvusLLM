// SPDX-License-Identifier: AGPL-3.0-only

use super::*;
use serde_json::json;

type Prepare =
    fn(&Conversation, &Generation, &RoutingRequest<'_>) -> Result<PreparedRequest, ProviderError>;

#[test]
fn providers_send_one_bounded_request_to_a_fixed_destination() {
    let cases: [(&str, &str, Prepare); 3] = [
        (
            "deepseek:fixture",
            "https://api.deepseek.com/chat/completions",
            PreparedRequest::new_deepseek,
        ),
        (
            "xai:fixture",
            "https://api.x.ai/v1/chat/completions",
            PreparedRequest::new_xai,
        ),
        (
            "openrouter:publisher/model",
            "https://openrouter.ai/api/v1/chat/completions",
            PreparedRequest::new_openrouter,
        ),
    ];
    for (id, destination, prepare) in cases {
        let (mut conversation, generation) = active_for(id);
        assert!(matches!(
            prepare(&conversation, &generation, &permission()),
            Err(ProviderError::NotAuthorized)
        ));
        let allowed = RoutingRequest {
            allowed_remote_models: &[id],
            ..permission()
        };
        let request = prepare(&conversation, &generation, &allowed).unwrap();
        let (provider, model) = id.split_once(':').unwrap();
        assert_eq!(request.api.endpoint(&request.model), destination);
        let (endpoint, server) = fixture("200 OK", &format!("{DELTA}{STOP}"));
        request
            .execute_to(&endpoint, false, "fixture-key", |id, event| {
                conversation.apply(id, event)
            })
            .unwrap();
        let (headers, body) = server.join().unwrap();
        assert!(headers
            .to_ascii_lowercase()
            .contains("authorization: bearer fixture-key"));
        assert_eq!(body["model"], model);
        assert_eq!(
            body["messages"],
            json!([{"role":"user","content":"fixture prompt"}])
        );
        assert_eq!(body["stream"], true);
        assert!(body.get("tools").is_none());
        if provider == "deepseek" {
            assert_eq!(body["max_tokens"], 1024);
            assert_eq!(body["thinking"]["type"], "disabled");
        } else {
            assert_eq!(body["max_completion_tokens"], 1024);
        }
        if provider == "openrouter" {
            assert_eq!(body["provider"]["allow_fallbacks"], false);
            assert_eq!(body["provider"]["data_collection"], "deny");
            assert_eq!(body["provider"]["require_parameters"], true);
        }
        assert_eq!(conversation.turns()[0].status(), TurnStatus::Completed);
    }
}

#[test]
fn openrouter_accepts_usage_tail_but_does_not_hide_midstream_error() {
    let id = "openrouter:publisher/model";
    let tail = r#"data: {"choices":[{"index":0,"delta":{},"finish_reason":"stop"}],"usage":{"total_tokens":5}}"#;
    let error = r#"data: {"error":{"message":"private body"},"choices":[{"index":0,"delta":{},"finish_reason":"error"}]}"#;
    for (suffix, expected) in [(tail, Ok(())), (error, Err(ProviderError::InvalidResponse))] {
        let (mut conversation, generation) = active_for(id);
        let request = PreparedRequest::new_openrouter(
            &conversation,
            &generation,
            &RoutingRequest {
                allowed_remote_models: &[id],
                ..permission()
            },
        )
        .unwrap();
        let stop = STOP.strip_suffix("data: [DONE]\n\n").unwrap();
        let body = format!("{DELTA}{stop}{suffix}\n\ndata: [DONE]\n\n");
        let (endpoint, server) = fixture("200 OK", &body);
        let result = request.execute_to(&endpoint, false, "fixture-key", |id, event| {
            conversation.apply(id, event)
        });
        server.join().unwrap();
        assert_eq!(result, expected);
        assert_eq!(conversation.turns()[0].assistant(), "Bonjour 世界");
    }
}
