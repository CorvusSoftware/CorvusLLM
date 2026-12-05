// SPDX-License-Identifier: AGPL-3.0-only

use std::io::BufRead;
use std::time::Instant;

use corvus_chat::{ChatError, Generation, StreamEvent};
use serde_json::Value;

use crate::sse::{check, SseReader};
use crate::{openrouter, ProviderError};

pub(super) fn consume(
    reader: impl BufRead,
    generation: &Generation,
    deadline: Instant,
    mut allow_usage_tail: bool,
    emit: &mut impl FnMut(&Generation, StreamEvent<'_>) -> Result<(), ChatError>,
) -> Result<(), ProviderError> {
    let mut reader = SseReader::new(reader);
    let mut stopped = false;
    loop {
        let data = reader.next(generation, deadline)?;
        check(generation, deadline)?;
        if data == "[DONE]" {
            if !stopped {
                return Err(ProviderError::InvalidResponse);
            }
            return emit(generation, StreamEvent::Finished).map_err(ProviderError::Sink);
        }
        let chunk: Value =
            serde_json::from_str(&data).map_err(|_| ProviderError::InvalidResponse)?;
        if chunk.get("error").is_some_and(|error| !error.is_null()) {
            return Err(ProviderError::InvalidResponse);
        }
        if stopped {
            if allow_usage_tail && openrouter::is_usage_tail(&chunk) {
                allow_usage_tail = false;
                continue;
            }
            return Err(ProviderError::InvalidResponse);
        }
        stopped = apply_chunk(&chunk, generation, emit)?;
    }
}

fn apply_chunk(
    chunk: &Value,
    generation: &Generation,
    emit: &mut impl FnMut(&Generation, StreamEvent<'_>) -> Result<(), ChatError>,
) -> Result<bool, ProviderError> {
    let choices = chunk["choices"]
        .as_array()
        .filter(|choices| choices.len() == 1)
        .ok_or(ProviderError::InvalidResponse)?;
    let choice = &choices[0];
    if choice["index"].as_u64() != Some(0) {
        return Err(ProviderError::InvalidResponse);
    }
    let delta = choice["delta"]
        .as_object()
        .ok_or(ProviderError::InvalidResponse)?;
    for unsupported in ["tool_calls", "function_call", "audio", "refusal"] {
        if delta.get(unsupported).is_some_and(|value| !value.is_null()) {
            return Err(ProviderError::InvalidResponse);
        }
    }
    if let Some(content) = delta.get("content").filter(|value| !value.is_null()) {
        let text = content.as_str().ok_or(ProviderError::InvalidResponse)?;
        if !text.is_empty() {
            emit(generation, StreamEvent::Delta(text)).map_err(ProviderError::Sink)?;
        }
    }
    match &choice["finish_reason"] {
        Value::Null => Ok(false),
        Value::String(reason) if reason == "stop" => Ok(true),
        Value::String(reason) if reason == "length" => Err(ProviderError::OutputLimit),
        _ => Err(ProviderError::InvalidResponse),
    }
}
