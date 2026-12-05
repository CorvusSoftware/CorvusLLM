// SPDX-License-Identifier: AGPL-3.0-only

//! xAI's profile for the shared Chat Completions transport.

use serde_json::{json, Value};

pub(crate) const MODEL_PREFIX: &str = "xai:";
pub(crate) const ENDPOINT: &str = "https://api.x.ai/v1/chat/completions";

pub(crate) fn apply_text_options(body: &mut Value, max_completion_tokens: u32) {
    body["max_completion_tokens"] = json!(max_completion_tokens);
}
