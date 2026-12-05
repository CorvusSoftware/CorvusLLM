// SPDX-License-Identifier: AGPL-3.0-only

use super::*;
use serde_json::json;

const ID: &str = "openrouter:publisher/model";
const USAGE: &str = r#"data: {"choices":[{"index":0,"delta":{"content":"","role":"assistant"},"finish_reason":"stop","native_finish_reason":"stop"}],"usage":{"total_tokens":5}}"#;
const ERROR: &str = r#"data: {"error":{"message":"provider diagnostics"},"choices":[{"index":0,"delta":{"content":""},"finish_reason":"error"}]}"#;

fn allowed() -> RoutingRequest<'static> {
    RoutingRequest {
        allowed_remote_models: &[ID],
        ..permission()
    }
}

#[test]
fn sends_one_bounded_request_after_consent_and_handles_usage() {
    let (mut conversation, generation) = active_for(ID);
    assert!(matches!(
        PreparedRequest::new_openrouter(&conversation, &generation, &permission()),
        Err(ProviderError::NotAuthorized)
    ));
    let request = PreparedRequest::new_openrouter(&conversation, &generation, &allowed()).unwrap();
    assert_eq!(
        request.api.endpoint(&request.model),
        "https://openrouter.ai/api/v1/chat/completions"
    );
    let stop = STOP.strip_suffix("data: [DONE]\n\n").unwrap();
    let (endpoint, server) = fixture(
        "200 OK",
        &format!("{DELTA}{stop}{USAGE}\n\ndata: [DONE]\n\n"),
    );
    request
        .execute_to(&endpoint, false, "fixture-key", |id, event| {
            conversation.apply(id, event)
        })
        .unwrap();
    let (headers, body) = server.join().unwrap();
    assert!(headers
        .to_ascii_lowercase()
        .contains("authorization: bearer fixture-key"));
    assert_eq!(
        body,
        json!({
            "model": "publisher/model",
            "messages": [{"role":"user","content":"fixture prompt"}],
            "stream": true,
            "max_completion_tokens": 1024,
            "provider": {
                "allow_fallbacks": false,
                "data_collection": "deny",
                "require_parameters": true
            }
        })
    );
    assert_eq!(conversation.turns()[0].assistant(), "Bonjour 世界");
    assert_eq!(conversation.turns()[0].status(), TurnStatus::Completed);
}

#[test]
fn rejects_stream_errors_content_after_stop_and_duplicate_usage() {
    let stop = STOP.strip_suffix("data: [DONE]\n\n").unwrap();
    let invalid_usage = USAGE.replace("\"content\":\"\"", "\"content\":\"extra\"");
    for (stream, expected_text) in [
        (format!("{ERROR}\n\n"), ""),
        (format!("{DELTA}{ERROR}\n\n"), "Bonjour 世界"),
        (format!("{DELTA}{stop}{invalid_usage}\n\n"), "Bonjour 世界"),
        (
            format!("{DELTA}{stop}{USAGE}\n\n{USAGE}\n\n"),
            "Bonjour 世界",
        ),
    ] {
        let (mut conversation, generation) = active_for(ID);
        let request =
            PreparedRequest::new_openrouter(&conversation, &generation, &allowed()).unwrap();
        let (endpoint, server) = fixture("200 OK", &format!("{stream}data: [DONE]\n\n"));
        let result = request.execute_to(&endpoint, false, "fixture-key", |id, event| {
            conversation.apply(id, event)
        });
        server.join().unwrap();
        assert_eq!(result, Err(ProviderError::InvalidResponse));
        assert_eq!(conversation.turns()[0].assistant(), expected_text);
        assert!(matches!(
            conversation.turns()[0].status(),
            TurnStatus::Failed(_)
        ));
    }
}

#[test]
fn removes_automatic_routes_and_variants_at_preparation() {
    assert!(crate::valid_openrouter_model("publisher/model-2.0"));
    for id in [
        "openrouter/auto",
        "OpenRouter/free",
        "p/a:free",
        "p/a/b",
        "p/..",
        "p/a\n",
        "/a",
        "p/",
    ] {
        assert!(!crate::valid_openrouter_model(id), "{id:?}");
    }
    let id = "openrouter:openrouter/auto";
    let (conversation, generation) = active_for(id);
    let allowed = RoutingRequest {
        allowed_remote_models: &[id],
        ..permission()
    };
    assert!(matches!(
        PreparedRequest::new_openrouter(&conversation, &generation, &allowed),
        Err(ProviderError::UnsupportedModel)
    ));
}
