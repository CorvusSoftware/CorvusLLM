// SPDX-License-Identifier: AGPL-3.0-only

use std::path::Path;

use corvus_catalog::Catalog;
use corvus_domain::model::Capability;
use corvus_memory::{CatalogStore, StoreError, StoredModel};
use corvus_router::{select_model, ExecutionMode, RoutingRequest};

fn remote(model_id: &str) -> StoredModel {
    StoredModel::OpenAi {
        model_id: model_id.to_owned(),
    }
}

#[test]
fn preference_and_metadata_do_not_restore_verification_or_consent() {
    let mut catalog = Catalog::default();
    let id = catalog.register_openai("fixture").unwrap();
    catalog.record_verified_text(&id, 512).unwrap();
    let mut store = CatalogStore::in_memory().unwrap();
    store
        .register(&StoredModel::from(&catalog.entries()[0]))
        .unwrap();
    store.set_preferred(Some(&id)).unwrap();
    assert_eq!(store.preferred().unwrap().as_deref(), Some(id.as_str()));
    let mut restored = Catalog::default();
    store.list().unwrap()[0]
        .restore_into(&mut restored, Path::new("/unused"), || false)
        .unwrap();
    let models = restored.routing_models();
    assert!(!models[0].available);
    assert!(models[0].capabilities.is_empty());
    assert_eq!(models[0].max_context_tokens, 0);
    let request = RoutingRequest {
        mode: ExecutionMode::Cloud,
        allowed_remote_models: &[id.as_str()],
        required_capabilities: &[Capability::Text],
        context_tokens: 128,
        manual_model_id: Some(&id),
    };
    assert!(select_model(&models, &request).is_err());
    restored.record_verified_text(&id, 512).unwrap();
    let denied = RoutingRequest {
        allowed_remote_models: &[],
        ..request
    };
    assert!(select_model(&restored.routing_models(), &denied).is_err());
}

#[test]
fn duplicates_and_unknown_preferences_are_rejected() {
    let mut store = CatalogStore::in_memory().unwrap();
    store.register(&remote("fixture")).unwrap();
    assert_eq!(
        store.register(&remote("fixture")),
        Err(StoreError::Conflict)
    );
    assert_eq!(
        store.register(&remote("../escape")),
        Err(StoreError::InvalidInput)
    );
    let invalid = StoredModel::Gguf {
        checksum: "ab".repeat(32).parse().unwrap(),
        bytes: 23,
        license: "fixture".into(),
    };
    assert_eq!(store.register(&invalid), Err(StoreError::InvalidInput));
    store.set_preferred(Some("openai:fixture")).unwrap();
    assert_eq!(
        store.set_preferred(Some("missing")),
        Err(StoreError::InvalidInput)
    );
    assert_eq!(
        store.preferred().unwrap().as_deref(),
        Some("openai:fixture")
    );
    assert_eq!(store.list().unwrap(), [remote("fixture")]);
    store.forget("openai:fixture").unwrap();
    assert_eq!(store.preferred().unwrap(), None);
    assert!(store.list().unwrap().is_empty());
}

#[test]
fn capacity_is_enforced_and_forgetting_frees_a_slot() {
    let mut store = CatalogStore::in_memory().unwrap();
    for index in 0..256 {
        store
            .register(&remote(&format!("fixture-{index}")))
            .unwrap();
    }
    assert_eq!(store.register(&remote("extra")), Err(StoreError::Capacity));
    store.forget("openai:fixture-0").unwrap();
    store.register(&remote("extra")).unwrap();
    assert_eq!(store.list().unwrap().len(), 256);
}
