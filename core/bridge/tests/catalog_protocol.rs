// SPDX-License-Identifier: AGPL-3.0-only

#![cfg(unix)]

use std::path::Path;

use corvus_bridge::catalog_protocol::{dispatch, read_request, RequestError};
use corvus_memory::{CatalogStore, StoreError, StoredModel};
use serde_json::json;

#[test]
fn preference_is_only_a_registration_and_remote_selection_is_refused() {
    let mut store = CatalogStore::in_memory().unwrap();
    let record = StoredModel::Gguf {
        checksum: "ab".repeat(32).parse().unwrap(),
        bytes: 24,
        license: "fixture".into(),
    };
    store.register(&record).unwrap();
    store
        .register(&StoredModel::OpenAi {
            model_id: "fixture".into(),
        })
        .unwrap();
    let directory = Path::new("/unused");
    let id = record.id();
    let list = dispatch(&mut store, directory, &json!({"v":1,"op":"list"})).unwrap();
    assert_eq!(
        list["entries"][0],
        json!({"id":id,"kind":"gguf","bytes":24,"license":"fixture"})
    );
    assert_eq!(list["preferred"], json!(null));
    dispatch(&mut store, directory, &json!({"v":1,"op":"prefer","id":id})).unwrap();
    assert_eq!(store.preferred().unwrap().as_deref(), Some(id.as_str()));
    assert_eq!(
        dispatch(
            &mut store,
            directory,
            &json!({"v":1,"op":"prefer","id":"openai:fixture"})
        ),
        Err(RequestError::Invalid)
    );
    assert_eq!(store.preferred().unwrap().as_deref(), Some(id.as_str()));
}

#[test]
fn rejects_extra_fields_bad_checksum_and_oversized_input() {
    let mut store = CatalogStore::in_memory().unwrap();
    let directory = Path::new("/unused");
    assert_eq!(
        dispatch(
            &mut store,
            directory,
            &json!({"v":1,"op":"list","key":"fixture"})
        ),
        Err(RequestError::Invalid)
    );
    assert!(dispatch(
        &mut store,
        directory,
        &json!({
            "v":1,"op":"import","path":"/unused.gguf","checksum":"bad","license":"fixture"
        })
    )
    .is_err());
    assert_eq!(
        dispatch(
            &mut store,
            directory,
            &json!({"v":1,"op":"prefer","id":"gguf:missing"})
        ),
        Err(RequestError::Storage(StoreError::InvalidInput))
    );
    assert!(read_request(&vec![b' '; 16 * 1024 + 1][..]).is_err());
    assert!(store.list().unwrap().is_empty());
}
