// SPDX-License-Identifier: AGPL-3.0-only

#![cfg(unix)]

use std::fs::{self, DirBuilder};
use std::os::unix::fs::{DirBuilderExt, PermissionsExt};
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};

use corvus_catalog::Catalog;
use corvus_memory::{CatalogStore, HistoryStore, StoreError, StoredModel};

static NEXT: AtomicU64 = AtomicU64::new(0);

struct Fixture(PathBuf);

impl Fixture {
    fn new() -> Self {
        let path = std::env::temp_dir().join(format!(
            "corvus-model-registry-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        DirBuilder::new().mode(0o700).create(&path).unwrap();
        Self(path)
    }

    fn db(&self) -> PathBuf {
        self.0.join("catalog.sqlite3")
    }
}

impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[test]
fn reopen_preserves_registration_and_preference_but_not_availability() {
    let fixture = Fixture::new();
    let path = fixture.db();
    let model = StoredModel::Gguf {
        checksum: "ab".repeat(32).parse().unwrap(),
        bytes: 1024,
        license: "Fixture licence".into(),
    };
    let remote = StoredModel::OpenAi {
        model_id: "fixture".into(),
    };
    {
        let mut store = CatalogStore::open(&path).unwrap();
        store.register(&model).unwrap();
        store.register(&remote).unwrap();
        store.set_preferred(Some(&model.id())).unwrap();
    }
    let mut store = CatalogStore::open(&path).unwrap();
    assert_eq!(store.list().unwrap(), [model.clone(), remote]);
    assert_eq!(store.preferred().unwrap(), Some(model.id()));
    assert_eq!(fs::metadata(&path).unwrap().permissions().mode() & 0o077, 0);
    let mut catalog = Catalog::default();
    assert!(model.restore_into(&mut catalog, &fixture.0, || false).is_err());
    assert!(catalog.entries().is_empty());
    store.forget(&model.id()).unwrap();
    assert_eq!(store.preferred().unwrap(), None);
}

#[test]
fn catalog_and_history_refuse_each_others_schema() {
    let fixture = Fixture::new();
    let path = fixture.db();
    drop(CatalogStore::open(&path).unwrap());
    assert_eq!(HistoryStore::open(&path).err(), Some(StoreError::UnsupportedSchema));
    let history = fixture.0.join("history.sqlite3");
    drop(HistoryStore::open(&history).unwrap());
    assert_eq!(CatalogStore::open(&history).err(), Some(StoreError::UnsupportedSchema));
}

#[test]
fn separate_connections_never_overwrite_an_existing_model() {
    let fixture = Fixture::new();
    let path = fixture.db();
    let mut first = CatalogStore::open(&path).unwrap();
    let mut second = CatalogStore::open(&path).unwrap();
    let model = StoredModel::OpenAi { model_id: "fixture".into() };
    first.register(&model).unwrap();
    assert_eq!(second.register(&model), Err(StoreError::Conflict));
    second.set_preferred(Some(&model.id())).unwrap();
    assert_eq!(first.preferred().unwrap(), Some(model.id()));
    first.forget(&model.id()).unwrap();
    assert_eq!(second.preferred().unwrap(), None);
}
