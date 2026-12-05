// SPDX-License-Identifier: AGPL-3.0-only

//! Text-only GenerateContent SSE adapter. Never interpret tools or thoughts.

use std::io::BufRead;
use std::time::Instant;

use corvus_chat::{ChatError, Generation, StreamEvent};
use serde_json::Value;

use crate::sse::{check, SseReader};
use crate::ProviderError;

/// A bare model ID, not a resource name, path, operation or URL.
pub fn valid_gemini_model(id: &str) -> bool {
    id.len() <= 128
        && id.as_bytes().first().is_some_and(u8::is_ascii_alphanumeric)
        && id
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.'))
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Finish {
    Continue,
    Stop,
    Limit,
}

pub(crate) fn consume(
    reader: impl BufRead,
    generation: &Generation,
    deadline: Instant,
    emit: &mut impl FnMut(&Generation, StreamEvent<'_>) -> Result<(), ChatError>,
) -> Result<(), ProviderError> {
    let mut reader = SseReader::new(reader);
    loop {
        let data = reader.next(generation, deadline)?;
        check(generation, deadline)?;
        let value: Value =
            serde_json::from_str(&data).map_err(|_| ProviderError::InvalidResponse)?;
        let (texts, finish) = parse(&value)?;
        for text in texts {
            if !text.is_empty() {
                emit(generation, StreamEvent::Delta(text)).map_err(ProviderError::Sink)?;
            }
        }
        match finish {
            Finish::Continue => {}
            Finish::Stop => {
                return emit(generation, StreamEvent::Finished).map_err(ProviderError::Sink)
            }
            Finish::Limit => return Err(ProviderError::OutputLimit),
        }
    }
}

fn parse(value: &Value) -> Result<(Vec<&str>, Finish), ProviderError> {
    let invalid = ProviderError::InvalidResponse;
    if !value.is_object() {
        return Err(invalid);
    }
    if !value["error"].is_null() {
        return Err(ProviderError::Transport);
    }
    if !value["promptFeedback"]["blockReason"].is_null() {
        return Err(invalid);
    }
    let candidates = match value.get("candidates") {
        Some(Value::Array(candidates)) => candidates.as_slice(),
        None if value["usageMetadata"].is_object() => &[],
        _ => return Err(invalid),
    };
    if candidates.is_empty() && value["usageMetadata"].is_object() {
        return Ok((Vec::new(), Finish::Continue));
    }
    let [candidate] = candidates else {
        return Err(invalid);
    };
    if !candidate.is_object()
        || candidate
            .get("index")
            .is_some_and(|index| index.as_u64() != Some(0))
    {
        return Err(invalid);
    }
    let finish = match &candidate["finishReason"] {
        Value::Null => Finish::Continue,
        Value::String(reason) if reason == "STOP" => Finish::Stop,
        Value::String(reason) if reason == "MAX_TOKENS" => Finish::Limit,
        _ => return Err(invalid),
    };
    let texts = match candidate.get("content") {
        Some(content) => parse_content(content, finish)?,
        None if finish != Finish::Continue => Vec::new(),
        _ => return Err(invalid),
    };
    Ok((texts, finish))
}

fn parse_content(content: &Value, finish: Finish) -> Result<Vec<&str>, ProviderError> {
    let invalid = ProviderError::InvalidResponse;
    if !content.is_object() || content.get("role").is_some_and(|role| role != "model") {
        return Err(invalid);
    }
    let parts = match content.get("parts") {
        Some(Value::Array(parts)) => parts.as_slice(),
        None if finish != Finish::Continue => &[],
        _ => return Err(invalid),
    };
    parts
        .iter()
        .map(|part| {
            let object = part.as_object().ok_or(invalid)?;
            if object
                .keys()
                .any(|key| !matches!(key.as_str(), "text" | "thought" | "thoughtSignature"))
                || object.get("thought").is_some_and(|value| value != false)
                || object
                    .get("thoughtSignature")
                    .is_some_and(|value| !value.is_string())
            {
                return Err(invalid);
            }
            part["text"].as_str().ok_or(invalid)
        })
        .collect()
}
