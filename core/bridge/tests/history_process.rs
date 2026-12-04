// SPDX-License-Identifier: AGPL-3.0-only

use corvus_bridge::history::{dispatch, read_request};
use corvus_memory::{HistoryStore, StoreError};
use serde_json::{json, Value};

fn save() -> Value {
    json!({"v":1,"op":"save","id":"chat-1","turns":[{
        "user":"Bonjour 世界","assistant":"partial","model":"gguf:configured",
        "location":"device","status":"cancelled"
    }]})
}

#[test]
fn archive_protocol_roundtrip_and_revision_checked_delete() {
    let mut store = HistoryStore::in_memory().unwrap();
    let value = save();
    assert_eq!(dispatch(&mut store, &value).unwrap()["revision"], 1);
    assert_eq!(dispatch(&mut store, &value), Err(StoreError::Conflict));
    let loaded = dispatch(&mut store, &json!({"v":1,"op":"load","id":"chat-1"})).unwrap();
    assert_eq!(loaded["turns"], value["turns"]);
    assert_eq!(
        dispatch(
            &mut store,
            &json!({"v":1,"op":"delete","id":"chat-1","revision":2})
        ),
        Err(StoreError::Conflict)
    );
    dispatch(
        &mut store,
        &json!({"v":1,"op":"delete","id":"chat-1","revision":1}),
    )
    .unwrap();
    assert_eq!(
        dispatch(&mut store, &json!({"v":1,"op":"list"})).unwrap()["ids"],
        json!([])
    );
}

#[test]
fn refuses_extra_credentials_and_unknown_status() {
    let mut store = HistoryStore::in_memory().unwrap();
    let mut value = save();
    value["turns"][0]["key"] = json!("fixture-secret");
    assert_eq!(dispatch(&mut store, &value), Err(StoreError::InvalidInput));
    let mut value = save();
    value["turns"][0]["status"] = json!("streaming");
    assert_eq!(dispatch(&mut store, &value), Err(StoreError::InvalidInput));
    assert!(read_request(&[0xFF][..]).is_err());
    assert!(store.list_ids().unwrap().is_empty());
}

#[test]
fn refuses_oversized_snapshot_without_saving() {
    let mut store = HistoryStore::in_memory().unwrap();
    let mut value = save();
    let turns = value["turns"].as_array_mut().unwrap();
    let mut turn = turns[0].clone();
    turn["assistant"] = json!("a".repeat(256 * 1024));
    *turns = vec![turn; 5];
    assert_eq!(dispatch(&mut store, &value), Err(StoreError::Capacity));
    assert!(store.list_ids().unwrap().is_empty());
}
