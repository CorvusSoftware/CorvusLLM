// SPDX-License-Identifier: AGPL-3.0-only

//! Versioned local archive protocol. Only explicit snapshots, never credentials.

mod record;

use std::io::{self, Read};

use corvus_memory::{HistoryStore, StoreError};
use serde_json::{json, Map, Value};

use record::{decode_turns, encode_turns};

pub const MAX_WIRE_BYTES: usize = 8 * 1024 * 1024;
type Result<T> = std::result::Result<T, StoreError>;

pub fn read_request(input: impl Read) -> Result<Value> {
    let mut bytes = Vec::new();
    input
        .take((MAX_WIRE_BYTES + 1) as u64)
        .read_to_end(&mut bytes)
        .map_err(|_| StoreError::InvalidInput)?;
    if bytes.len() > MAX_WIRE_BYTES {
        return Err(StoreError::Capacity);
    }
    serde_json::from_slice(&bytes).map_err(|_| StoreError::InvalidInput)
}

fn field<'a>(object: &'a Map<String, Value>, key: &str) -> Result<&'a str> {
    object
        .get(key)
        .and_then(Value::as_str)
        .ok_or(StoreError::InvalidInput)
}

pub fn dispatch(store: &mut HistoryStore, request: &Value) -> Result<Value> {
    let object = request.as_object().ok_or(StoreError::InvalidInput)?;
    if object.get("v") != Some(&json!(1)) {
        return Err(StoreError::InvalidInput);
    }
    match (field(object, "op")?, object.len()) {
        ("list", 2) => Ok(json!({"ids": store.list_ids()?})),
        ("save", 4) => {
            let id = field(object, "id")?;
            let turns = decode_turns(object.get("turns").ok_or(StoreError::InvalidInput)?)?;
            let revision = store.save(id, None, &turns)?;
            Ok(json!({"revision": revision}))
        }
        ("load", 3) => {
            let id = field(object, "id")?;
            let snapshot = store.load(id)?.ok_or(StoreError::Conflict)?;
            let turns = encode_turns(&snapshot.turns)?;
            Ok(json!({"revision": snapshot.revision, "turns": turns}))
        }
        ("delete", 4) => {
            let id = field(object, "id")?;
            let revision = object
                .get("revision")
                .and_then(Value::as_i64)
                .ok_or(StoreError::InvalidInput)?;
            store.delete(id, revision)?;
            Ok(json!({}))
        }
        _ => Err(StoreError::InvalidInput),
    }
}

pub fn response(result: Result<Value>) -> io::Result<Vec<u8>> {
    let value = match result {
        Ok(value) => json!({"v": 1, "ok": true, "result": value}),
        Err(error) => {
            let code = match error {
                StoreError::Conflict => "conflict",
                StoreError::Capacity => "capacity",
                StoreError::InvalidInput => "invalid",
                _ => "storage",
            };
            json!({"v": 1, "ok": false, "error": code})
        }
    };
    let bytes = serde_json::to_vec(&value).map_err(io::Error::other)?;
    if bytes.len() > MAX_WIRE_BYTES {
        return Err(io::Error::new(io::ErrorKind::InvalidData, "archive limit"));
    }
    Ok(bytes)
}
