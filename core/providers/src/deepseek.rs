// SPDX-License-Identifier: AGPL-3.0-only

//! DeepSeek's profile for the shared Chat Completions transport.

use serde_json::{json, Value};

pub(crate) const MODEL_PREFIX: &str = "deepseek:";
pub(crate) const ENDPOINT: &str = "https://api.deepseek.com/chat/completions";

pub(crate) fn apply_text_options(body: &mut Value, max_tokens: u32) {
    body["max_tokens"] = json!(max_tokens);
    body["thinking"] = json!({"type": "disabled"});
}
