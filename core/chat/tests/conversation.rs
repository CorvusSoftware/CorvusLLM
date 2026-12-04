// SPDX-License-Identifier: AGPL-3.0-only

use corvus_chat::{
    ChatError, Conversation, Failure, Generation, StreamEvent, TurnStatus, MAX_INPUT_BYTES,
    MAX_OUTPUT_BYTES, MAX_TURNS,
};
use corvus_domain::model::{Capability, ExecutionLocation, Model};
use corvus_router::{ExecutionMode, RoutingError, RoutingRequest};

fn model(id: &str, location: ExecutionLocation) -> Model {
    Model {
        id: id.into(),
        location,
        capabilities: vec![Capability::Text],
        max_context_tokens: 4096,
        available: true,
    }
}

fn request() -> RoutingRequest<'static> {
    RoutingRequest {
        mode: ExecutionMode::Local,
        allowed_remote_models: &[],
        required_capabilities: &[Capability::Text],
        context_tokens: 1024,
        manual_model_id: None,
    }
}

fn start(conversation: &mut Conversation) -> Generation {
    conversation
        .start(
            "Bonjour",
            &[model("gguf:local", ExecutionLocation::Device)],
            &request(),
        )
        .unwrap()
}

#[test]
fn streams_unicode_and_preserves_model_provenance() {
    let mut chat = Conversation::new();
    let generation = start(&mut chat);
    chat.apply(&generation, StreamEvent::Delta("Salut "))
        .unwrap();
    chat.apply(&generation, StreamEvent::Delta("世界")).unwrap();
    assert!(chat.is_streaming());
    chat.apply(&generation, StreamEvent::Finished).unwrap();

    let turn = &chat.turns()[0];
    assert_eq!(turn.id(), 1);
    assert_eq!(turn.user(), "Bonjour");
    assert_eq!(turn.assistant(), "Salut 世界");
    assert_eq!(turn.model_id(), "gguf:local");
    assert_eq!(turn.location(), ExecutionLocation::Device);
    assert_eq!(turn.status(), TurnStatus::Completed);
    assert!(!chat.is_streaming());
}

#[test]
fn rejects_remote_without_permission_without_mutating_history() {
    let mut chat = Conversation::new();
    let catalog = [model("api:remote", ExecutionLocation::Remote)];
    let error = chat.start("hello", &catalog, &request()).err();
    assert_eq!(
        error,
        Some(ChatError::Routing(RoutingError::NoEligibleModel))
    );
    assert!(chat.turns().is_empty());
}

#[test]
fn authorized_remote_records_actual_location() {
    let mut chat = Conversation::new();
    let catalog = [model("api:remote", ExecutionLocation::Remote)];
    let req = RoutingRequest {
        mode: ExecutionMode::Cloud,
        allowed_remote_models: &["api:remote"],
        ..request()
    };
    chat.start("hello", &catalog, &req).unwrap();
    assert_eq!(chat.turns()[0].location(), ExecutionLocation::Remote);
    assert_eq!(chat.turns()[0].model_id(), "api:remote");
}

#[test]
fn invalid_inputs_leave_history_empty() {
    let mut chat = Conversation::new();
    let catalog = [model("gguf:local", ExecutionLocation::Device)];
    assert_eq!(
        chat.start("  ", &catalog, &request()).err(),
        Some(ChatError::EmptyInput)
    );
    let oversized = "a".repeat(MAX_INPUT_BYTES + 1);
    assert_eq!(
        chat.start(&oversized, &catalog, &request()).err(),
        Some(ChatError::InputLimit)
    );
    let req = RoutingRequest {
        required_capabilities: &[],
        ..request()
    };
    assert_eq!(
        chat.start("hello", &catalog, &req).err(),
        Some(ChatError::TextCapabilityRequired)
    );
    assert!(chat.turns().is_empty());
}

#[test]
fn concurrent_start_is_rejected_without_overwriting_active_turn() {
    let mut chat = Conversation::new();
    let first = start(&mut chat);
    let catalog = [model("gguf:local", ExecutionLocation::Device)];
    assert_eq!(
        chat.start("another", &catalog, &request()).err(),
        Some(ChatError::Busy)
    );
    assert_eq!(chat.turns().len(), 1);
    assert_eq!(chat.turns()[0].id(), first.id());
}

#[test]
fn cancellation_preserves_partial_text_and_rejects_late_events() {
    let mut chat = Conversation::new();
    let first = start(&mut chat);
    let worker = first.clone();
    chat.apply(&first, StreamEvent::Delta("partial")).unwrap();
    chat.cancel(&first).unwrap();
    assert!(worker.is_stop_requested());
    assert_eq!(chat.turns()[0].status(), TurnStatus::Cancelled);
    assert_eq!(chat.turns()[0].assistant(), "partial");

    let second = start(&mut chat);
    assert_eq!(second.id(), 2);
    assert_eq!(
        chat.apply(&first, StreamEvent::Delta("late")),
        Err(ChatError::StaleGeneration)
    );
    assert_eq!(chat.turns()[1].assistant(), "");
    assert!(!second.is_stop_requested());
}

#[test]
fn rejects_generation_from_another_conversation_even_with_same_id() {
    let mut left = Conversation::new();
    let mut right = Conversation::new();
    let left_generation = start(&mut left);
    let right_generation = start(&mut right);
    assert_eq!(left_generation.id(), right_generation.id());
    assert_eq!(
        right.cancel(&left_generation),
        Err(ChatError::StaleGeneration)
    );
    assert!(right.is_streaming());
    assert!(!right_generation.is_stop_requested());
}

#[test]
fn terminal_events_cannot_change_completed_turn() {
    let mut chat = Conversation::new();
    let generation = start(&mut chat);
    chat.apply(&generation, StreamEvent::Finished).unwrap();
    assert_eq!(
        chat.cancel(&generation),
        Err(ChatError::StaleGeneration)
    );
    assert_eq!(
        chat.apply(&generation, StreamEvent::Failed(Failure::Transport)),
        Err(ChatError::StaleGeneration)
    );
    assert_eq!(chat.turns()[0].status(), TurnStatus::Completed);
}

#[test]
fn failure_preserves_partial_text_and_allows_next_turn() {
    let mut chat = Conversation::new();
    let generation = start(&mut chat);
    chat.apply(&generation, StreamEvent::Delta("partial"))
        .unwrap();
    chat.apply(&generation, StreamEvent::Failed(Failure::Transport))
        .unwrap();
    assert_eq!(
        chat.turns()[0].status(),
        TurnStatus::Failed(Failure::Transport)
    );
    assert_eq!(chat.turns()[0].assistant(), "partial");
    assert!(generation.is_stop_requested());
    assert_eq!(start(&mut chat).id(), 2);
}

#[test]
fn output_limit_stops_generation_without_truncating_utf8() {
    let mut chat = Conversation::new();
    let generation = start(&mut chat);
    let text = "a".repeat(MAX_OUTPUT_BYTES - 1);
    chat.apply(&generation, StreamEvent::Delta(&text)).unwrap();
    assert_eq!(
        chat.apply(&generation, StreamEvent::Delta("é")),
        Err(ChatError::OutputLimit)
    );
    assert_eq!(chat.turns()[0].assistant(), text);
    assert_eq!(
        chat.turns()[0].status(),
        TurnStatus::Failed(Failure::OutputLimit)
    );
    assert!(generation.is_stop_requested());
}

#[test]
fn history_limit_is_explicit_and_preserves_existing_turns() {
    let mut chat = Conversation::new();
    for _ in 0..MAX_TURNS {
        let generation = start(&mut chat);
        chat.apply(&generation, StreamEvent::Finished).unwrap();
    }
    let catalog = [model("gguf:local", ExecutionLocation::Device)];
    assert_eq!(
        chat.start("extra", &catalog, &request()).err(),
        Some(ChatError::HistoryLimit)
    );
    assert_eq!(chat.turns().len(), MAX_TURNS);
}

#[test]
fn dropping_conversation_signals_active_worker() {
    let generation = {
        let mut chat = Conversation::new();
        start(&mut chat)
    };
    assert!(generation.is_stop_requested());
}
