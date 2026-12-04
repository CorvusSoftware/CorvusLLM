// SPDX-License-Identifier: AGPL-3.0-only

use corvus_chat::{Conversation, StreamEvent, MAX_INPUT_BYTES};
use corvus_domain::model::{Capability, ExecutionLocation, Model};
use corvus_memory::{HistoryStore, StoreError, StoredStatus, StoredTurn};
use corvus_router::{ExecutionMode, RoutingRequest};

fn turn(text: &str) -> StoredTurn {
    StoredTurn {
        user: text.into(),
        assistant: "Réponse 世界".into(),
        model_id: "gguf:fixture".into(),
        location: ExecutionLocation::Device,
        status: StoredStatus::Completed,
    }
}

#[test]
fn roundtrip_preserves_order_unicode_and_provenance() {
    let mut store = HistoryStore::in_memory().unwrap();
    let mut remote = turn("Second");
    remote.location = ExecutionLocation::Remote;
    remote.model_id = "openai:fixture".into();
    remote.status = StoredStatus::OutputLimit;
    let turns = [turn("Premier"), remote];
    assert_eq!(store.save("chat-1", None, &turns), Ok(1));
    let snapshot = store.load("chat-1").unwrap().unwrap();
    assert_eq!(snapshot.revision, 1);
    assert!(snapshot.turns == turns);
    assert_eq!(store.list_ids().unwrap(), ["chat-1"]);
}

#[test]
fn stale_writers_cannot_replace_or_delete_history() {
    let mut store = HistoryStore::in_memory().unwrap();
    store.save("chat", None, &[turn("old")]).unwrap();
    assert_eq!(store.save("chat", None, &[]), Err(StoreError::Conflict));
    assert_eq!(store.save("chat", Some(1), &[turn("new")]), Ok(2));
    assert_eq!(store.save("chat", Some(1), &[]), Err(StoreError::Conflict));
    assert_eq!(store.delete("chat", 1), Err(StoreError::Conflict));
    assert_eq!(store.load("chat").unwrap().unwrap().turns[0].user, "new");
}

#[test]
fn invalid_snapshot_does_not_change_previous_revision() {
    let mut store = HistoryStore::in_memory().unwrap();
    store.save("chat", None, &[turn("original")]).unwrap();
    assert_eq!(
        store.save("chat", Some(1), &[turn(&"a".repeat(MAX_INPUT_BYTES + 1))]),
        Err(StoreError::InvalidInput)
    );
    assert_eq!(
        store.save("x'; DROP TABLE turns;--", None, &[]),
        Err(StoreError::InvalidInput)
    );
    let snapshot = store.load("chat").unwrap().unwrap();
    assert_eq!(snapshot.revision, 1);
    assert_eq!(snapshot.turns[0].user, "original");
}

#[test]
fn deletion_removes_turns_and_leaves_other_conversations() {
    let mut store = HistoryStore::in_memory().unwrap();
    store.save("a", None, &[turn("private")]).unwrap();
    store.save("b", None, &[turn("retained")]).unwrap();
    store.delete("a", 1).unwrap();
    assert!(store.load("a").unwrap().is_none());
    assert_eq!(store.list_ids().unwrap(), ["b"]);
    assert_eq!(store.save("a", None, &[]), Ok(3));
    assert_eq!(store.delete("a", 1), Err(StoreError::Conflict));
    assert!(store.load("a").unwrap().unwrap().turns.is_empty());
}

#[test]
fn active_turn_is_saved_as_interrupted_not_a_live_generation() {
    let mut conversation = Conversation::new();
    let catalog = [Model {
        id: "gguf:fixture".into(),
        location: ExecutionLocation::Device,
        capabilities: vec![Capability::Text],
        max_context_tokens: 512,
        available: true,
    }];
    let request = RoutingRequest {
        mode: ExecutionMode::Local,
        allowed_remote_models: &[],
        required_capabilities: &[Capability::Text],
        context_tokens: 128,
        manual_model_id: None,
    };
    let generation = conversation.start("hello", &catalog, &request).unwrap();
    conversation
        .apply(&generation, StreamEvent::Delta("partial"))
        .unwrap();
    let turns: Vec<_> = conversation.turns().iter().map(StoredTurn::from).collect();
    let mut store = HistoryStore::in_memory().unwrap();
    store.save("chat", None, &turns).unwrap();
    let snapshot = store.load("chat").unwrap().unwrap();
    assert_eq!(snapshot.turns[0].status, StoredStatus::Interrupted);
    assert_eq!(snapshot.turns[0].assistant, "partial");
    assert!(conversation.is_streaming());
}
