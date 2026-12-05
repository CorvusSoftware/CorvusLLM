// SPDX-License-Identifier: AGPL-3.0-only

//! Strict text-only Messages API state machine, using the bounded SSE reader.

use std::io::BufRead;
use std::time::Instant;

use corvus_chat::{ChatError, Generation, StreamEvent};
use serde_json::Value;

use crate::sse::{check, SseReader};
use crate::ProviderError;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Phase {
    Start,
    Between(u64),
    Block(u64),
    End(bool),
}

pub(crate) fn consume(
    reader: impl BufRead,
    generation: &Generation,
    deadline: Instant,
    emit: &mut impl FnMut(&Generation, StreamEvent<'_>) -> Result<(), ChatError>,
) -> Result<(), ProviderError> {
    let mut reader = SseReader::new(reader);
    let mut phase = Phase::Start;
    loop {
        let data = reader.next(generation, deadline)?;
        check(generation, deadline)?;
        let value: Value =
            serde_json::from_str(&data).map_err(|_| ProviderError::InvalidResponse)?;
        if value["type"] == "message_stop" {
            return match phase {
                Phase::End(false) => {
                    emit(generation, StreamEvent::Finished).map_err(ProviderError::Sink)
                }
                Phase::End(true) => Err(ProviderError::OutputLimit),
                _ => Err(ProviderError::InvalidResponse),
            };
        }
        phase = advance(phase, &value, generation, emit)?;
    }
}

fn advance(
    phase: Phase,
    value: &Value,
    generation: &Generation,
    emit: &mut impl FnMut(&Generation, StreamEvent<'_>) -> Result<(), ChatError>,
) -> Result<Phase, ProviderError> {
    let invalid = ProviderError::InvalidResponse;
    match (phase, value["type"].as_str()) {
        (_, Some("ping")) => Ok(phase),
        (Phase::Start, Some("message_start"))
            if value["message"]["role"] == "assistant"
                && value["message"]["content"]
                    .as_array()
                    .is_some_and(Vec::is_empty)
                && value["message"]["stop_reason"].is_null() =>
        {
            Ok(Phase::Between(0))
        }
        (Phase::Between(index), Some("content_block_start"))
            if value["index"].as_u64() == Some(index)
                && value["content_block"]["type"] == "text" =>
        {
            emit_text(&value["content_block"]["text"], generation, emit)?;
            Ok(Phase::Block(index))
        }
        (Phase::Block(index), Some("content_block_delta"))
            if value["index"].as_u64() == Some(index) && value["delta"]["type"] == "text_delta" =>
        {
            emit_text(&value["delta"]["text"], generation, emit)?;
            Ok(phase)
        }
        (Phase::Block(index), Some("content_block_stop"))
            if value["index"].as_u64() == Some(index) =>
        {
            Ok(Phase::Between(index.checked_add(1).ok_or(invalid)?))
        }
        (Phase::Between(_), Some("message_delta")) if value["delta"].is_object() => {
            match &value["delta"]["stop_reason"] {
                Value::Null => Ok(phase),
                Value::String(reason) if reason == "end_turn" || reason == "stop_sequence" => {
                    Ok(Phase::End(false))
                }
                Value::String(reason) if reason == "max_tokens" => Ok(Phase::End(true)),
                _ => Err(invalid),
            }
        }
        (_, Some("error")) => Err(ProviderError::Transport),
        _ => Err(invalid),
    }
}

fn emit_text(
    value: &Value,
    generation: &Generation,
    emit: &mut impl FnMut(&Generation, StreamEvent<'_>) -> Result<(), ChatError>,
) -> Result<(), ProviderError> {
    let text = value.as_str().ok_or(ProviderError::InvalidResponse)?;
    if !text.is_empty() {
        emit(generation, StreamEvent::Delta(text)).map_err(ProviderError::Sink)?;
    }
    Ok(())
}
