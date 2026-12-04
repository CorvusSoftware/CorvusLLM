// SPDX-License-Identifier: AGPL-3.0-only

#![cfg(feature = "native")]

use std::path::{Path, PathBuf};

use corvus_chat::{Conversation, Failure, Generation, StreamEvent, TurnStatus};
use corvus_domain::model::{Capability, ExecutionLocation, Model};
use corvus_llama::{LocalError, LocalModel, LocalOptions, PreparedLocal};
use corvus_router::{ExecutionMode, RoutingRequest};

const ID: &str = "gguf:fixture";

fn permission() -> RoutingRequest<'static> {
    RoutingRequest {
        mode: ExecutionMode::Local,
        allowed_remote_models: &[],
        required_capabilities: &[Capability::Text],
        context_tokens: 128,
        manual_model_id: Some(ID),
    }
}

fn options() -> LocalOptions {
    LocalOptions {
        context_tokens: 128,
        max_new_tokens: 8,
        threads: 1,
    }
}

fn active() -> (Conversation, Generation) {
    let model = Model {
        id: ID.into(),
        location: ExecutionLocation::Device,
        capabilities: vec![Capability::Text],
        max_context_tokens: 128,
        available: true,
    };
    let mut chat = Conversation::new();
    let generation = chat
        .start("Once upon a time", &[model], &permission())
        .unwrap();
    (chat, generation)
}

fn fixture() -> LocalModel {
    let path = PathBuf::from(std::env::var_os("CORVUS_TEST_GGUF").expect("GGUF fixture required"));
    LocalModel::new(ID, &path).unwrap()
}

fn prepare(chat: &Conversation, generation: &Generation) -> PreparedLocal {
    PreparedLocal::new(chat, generation, &permission(), &fixture(), options()).unwrap()
}

#[test]
fn rejects_cloud_mode_and_mismatched_catalog_mapping() {
    let (chat, generation) = active();
    let model = fixture();
    let cloud = RoutingRequest {
        mode: ExecutionMode::Cloud,
        ..permission()
    };
    assert_eq!(
        PreparedLocal::new(&chat, &generation, &cloud, &model, options()).err(),
        Some(LocalError::NotAuthorized)
    );
    let other = LocalModel::new("gguf:other", Path::new("/other.gguf")).unwrap();
    assert_eq!(
        PreparedLocal::new(&chat, &generation, &permission(), &other, options()).err(),
        Some(LocalError::ModelMismatch)
    );
    assert!(LocalModel::new(ID, Path::new("relative.gguf")).is_err());
    let invalid = LocalOptions {
        max_new_tokens: 0,
        ..options()
    };
    assert_eq!(
        PreparedLocal::new(&chat, &generation, &permission(), &model, invalid).err(),
        Some(LocalError::InvalidOptions)
    );
}

#[test]
fn real_gguf_streams_into_routed_conversation() {
    let (mut chat, generation) = active();
    let prepared = prepare(&chat, &generation);
    let result = prepared.execute(|id, event| chat.apply(id, event));
    assert!(matches!(result, Ok(()) | Err(LocalError::OutputLimit)));
    let turn = &chat.turns()[0];
    assert!(!turn.assistant().is_empty());
    assert_eq!(turn.model_id(), ID);
    assert_eq!(turn.location(), ExecutionLocation::Device);
    assert!(matches!(
        turn.status(),
        TurnStatus::Completed | TurnStatus::Failed(Failure::OutputLimit)
    ));
}

#[test]
fn missing_model_becomes_terminal_failure() {
    let (mut chat, generation) = active();
    let model = LocalModel::new(ID, Path::new("/missing-corvus-model.gguf")).unwrap();
    let prepared =
        PreparedLocal::new(&chat, &generation, &permission(), &model, options()).unwrap();
    assert_eq!(
        prepared.execute(|id, event| chat.apply(id, event)),
        Err(LocalError::InvalidModel)
    );
    assert_eq!(
        chat.turns()[0].status(),
        TurnStatus::Failed(Failure::Transport)
    );
}

#[test]
fn cancellation_preserves_partial_response() {
    let (mut chat, generation) = active();
    let prepared = prepare(&chat, &generation);
    let result = prepared.execute(|id, event| {
        let delta = matches!(event, StreamEvent::Delta(_));
        chat.apply(id, event)?;
        if delta {
            chat.cancel(id)?;
        }
        Ok(())
    });
    assert_eq!(result, Err(LocalError::Cancelled));
    assert_eq!(chat.turns()[0].status(), TurnStatus::Cancelled);
    assert!(!chat.turns()[0].assistant().is_empty());
}

#[test]
fn duplicate_and_terminal_execution_are_rejected() {
    let (mut chat, generation) = active();
    let first = prepare(&chat, &generation);
    let mut second = Some(prepare(&chat, &generation));
    let third = prepare(&chat, &generation);
    let result = first.execute(|id, event| {
        if let Some(duplicate) = second.take() {
            assert_eq!(
                duplicate.execute(|_, _| panic!("duplicate event")),
                Err(LocalError::AlreadyStarted)
            );
        }
        chat.apply(id, event)
    });
    assert!(matches!(result, Ok(()) | Err(LocalError::OutputLimit)));
    assert!(second.is_none());
    assert_eq!(
        third.execute(|_, _| panic!("terminal event")),
        Err(LocalError::Cancelled)
    );
}

#[test]
fn rejects_foreign_and_cancelled_generation_before_loading() {
    let (mut chat, generation) = active();
    let (_other, foreign) = active();
    assert!(matches!(
        PreparedLocal::new(&chat, &foreign, &permission(), &fixture(), options()),
        Err(LocalError::Inactive(_))
    ));
    chat.cancel(&generation).unwrap();
    assert!(matches!(
        PreparedLocal::new(&chat, &generation, &permission(), &fixture(), options()),
        Err(LocalError::Inactive(_))
    ));
}

#[test]
fn callback_panic_does_not_cross_native_boundary() {
    let (chat, generation) = active();
    let prepared = prepare(&chat, &generation);
    let result = prepared.execute(|_, event| {
        if matches!(event, StreamEvent::Delta(_)) {
            panic!("synthetic callback panic");
        }
        Ok(())
    });
    assert_eq!(result, Err(LocalError::Internal));
}
