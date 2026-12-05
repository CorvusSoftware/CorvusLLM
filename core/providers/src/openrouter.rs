// SPDX-License-Identifier: AGPL-3.0-only

//! OpenRouter's profile for the shared Chat Completions transport.

use serde_json::{json, Value};

pub(crate) const MODEL_PREFIX: &str = "openrouter:";
pub(crate) const ENDPOINT: &str = "https://openrouter.ai/api/v1/chat/completions";

/// Accept an explicit publisher/model slug, not a router, preset or variant.
pub fn valid_openrouter_model(id: &str) -> bool {
    fn valid_segment(segment: &str) -> bool {
        segment
            .as_bytes()
            .first()
            .is_some_and(u8::is_ascii_alphanumeric)
            && segment
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'_' | b'-'))
    }
    id.len() <= 128
        && id.split_once('/').is_some_and(|(publisher, model)| {
            !publisher.eq_ignore_ascii_case("openrouter")
                && valid_segment(publisher)
                && valid_segment(model)
        })
}

pub(crate) fn apply_text_options(body: &mut Value, max_completion_tokens: u32) {
    body["max_completion_tokens"] = json!(max_completion_tokens);
    body["provider"] = json!({
        "allow_fallbacks": false,
        "data_collection": "deny",
        "require_parameters": true
    });
}

// The accounting frame can repeat the finish reason but must add no content.
pub(crate) fn is_usage_tail(chunk: &Value) -> bool {
    if !chunk["usage"].is_object() {
        return false;
    }
    let Some(choices) = chunk["choices"].as_array() else {
        return false;
    };
    match choices.as_slice() {
        [] => true,
        [choice] => {
            choice["index"].as_u64() == Some(0)
                && choice["finish_reason"] == "stop"
                && choice["delta"].as_object().is_some_and(|delta| {
                    delta.iter().all(|(key, value)| match key.as_str() {
                        "content" => value.is_null() || value.as_str() == Some(""),
                        "role" => value.as_str() == Some("assistant"),
                        _ => false,
                    })
                })
        }
        _ => false,
    }
}
