// SPDX-License-Identifier: AGPL-3.0-only

use corvus_chat::{MAX_INPUT_BYTES, MAX_OUTPUT_BYTES, MAX_TURNS};
use corvus_domain::model::ExecutionLocation;
use corvus_memory::{StoreError, StoredStatus, StoredTurn};
use serde_json::{json, Value};

const MAX_ARCHIVE_BYTES: usize = 1024 * 1024;

fn decode_status(value: &Value) -> Result<StoredStatus, StoreError> {
    match value.as_str() {
        Some("interrupted") => Ok(StoredStatus::Interrupted),
        Some("done") => Ok(StoredStatus::Completed),
        Some("cancelled") => Ok(StoredStatus::Cancelled),
        Some("error") => Ok(StoredStatus::TransportFailure),
        Some("invalid") => Ok(StoredStatus::InvalidResponse),
        Some("limit") => Ok(StoredStatus::OutputLimit),
        _ => Err(StoreError::InvalidInput),
    }
}

fn encode_status(status: StoredStatus) -> &'static str {
    match status {
        StoredStatus::Interrupted => "interrupted",
        StoredStatus::Completed => "done",
        StoredStatus::Cancelled => "cancelled",
        StoredStatus::TransportFailure => "error",
        StoredStatus::InvalidResponse => "invalid",
        StoredStatus::OutputLimit => "limit",
    }
}

fn decode_turn(value: &Value) -> Result<StoredTurn, StoreError> {
    let object = value.as_object().ok_or(StoreError::InvalidInput)?;
    if object.len() != 5 {
        return Err(StoreError::InvalidInput);
    }
    let text = |key| {
        object
            .get(key)
            .and_then(Value::as_str)
            .map(str::to_owned)
            .ok_or(StoreError::InvalidInput)
    };
    let location = match object.get("location").and_then(Value::as_str) {
        Some("device") => ExecutionLocation::Device,
        Some("remote") => ExecutionLocation::Remote,
        _ => return Err(StoreError::InvalidInput),
    };
    let status = decode_status(object.get("status").ok_or(StoreError::InvalidInput)?)?;
    Ok(StoredTurn {
        user: text("user")?,
        assistant: text("assistant")?,
        model_id: text("model")?,
        location,
        status,
    })
}

fn check_limits(turns: &[StoredTurn]) -> Result<(), StoreError> {
    if turns.is_empty() || turns.len() > MAX_TURNS {
        return Err(StoreError::InvalidInput);
    }
    let mut total = 0;
    for turn in turns {
        if turn.user.len() > MAX_INPUT_BYTES
            || turn.assistant.len() > MAX_OUTPUT_BYTES
            || turn.model_id.len() > 256
        {
            return Err(StoreError::Capacity);
        }
        total += turn.user.len() + turn.assistant.len() + turn.model_id.len();
        if total > MAX_ARCHIVE_BYTES {
            return Err(StoreError::Capacity);
        }
    }
    Ok(())
}

pub(super) fn decode_turns(value: &Value) -> Result<Vec<StoredTurn>, StoreError> {
    let values = value.as_array().ok_or(StoreError::InvalidInput)?;
    if values.len() > MAX_TURNS {
        return Err(StoreError::Capacity);
    }
    let turns = values
        .iter()
        .map(decode_turn)
        .collect::<Result<Vec<_>, _>>()?;
    check_limits(&turns)?;
    Ok(turns)
}

pub(super) fn encode_turns(turns: &[StoredTurn]) -> Result<Vec<Value>, StoreError> {
    check_limits(turns)?;
    Ok(turns
        .iter()
        .map(|turn| {
            json!({
                "user": turn.user,
                "assistant": turn.assistant,
                "model": turn.model_id,
                "location": match turn.location {
                    ExecutionLocation::Device => "device",
                    ExecutionLocation::Remote => "remote",
                },
                "status": encode_status(turn.status),
            })
        })
        .collect())
}
