// SPDX-License-Identifier: AGPL-3.0-only

#![cfg(unix)]

use std::fs::{self, DirBuilder};
use std::os::unix::fs::{symlink, DirBuilderExt, PermissionsExt};
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};

use corvus_domain::model::ExecutionLocation;
use corvus_memory::{HistoryStore, StoreError, StoredStatus, StoredTurn};
use rusqlite::Connection;

static NEXT: AtomicU64 = AtomicU64::new(0);

struct Fixture(PathBuf);

impl Fixture {
    fn new() -> Self {
        let path = std::env::temp_dir().join(format!(
            "corvus-history-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        DirBuilder::new().mode(0o700).create(&path).unwrap();
        Self(path)
    }

    fn db(&self) -> PathBuf {
        self.0.join("history.sqlite3")
    }
}

impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[test]
fn real_disk_reopen_preserves_content_and_permissions() {
    let fixture = Fixture::new();
    let path = fixture.db();
    let turns = [StoredTurn {
        user: "Bonjour".into(),
        assistant: "Salut".into(),
        model_id: "gguf:fixture".into(),
        location: ExecutionLocation::Device,
        status: StoredStatus::Cancelled,
    }];
    {
        let mut store = HistoryStore::open(&path).unwrap();
        store.save("chat", None, &turns).unwrap();
    }
    let permissions = fs::metadata(&path).unwrap().permissions().mode();
    assert_eq!(permissions & 0o077, 0);
    let mut reopened = HistoryStore::open(&path).unwrap();
    assert!(reopened.load("chat").unwrap().unwrap().turns == turns);
    reopened.delete("chat", 1).unwrap();
    assert!(reopened.load("chat").unwrap().is_none());
    drop(reopened);
    let connection = Connection::open(&path).unwrap();
    let count: i64 = connection
        .query_row("SELECT COUNT(*) FROM turns", [], |row| row.get(0))
        .unwrap();
    assert_eq!(count, 0);
}

#[test]
fn rejects_future_schema_and_unrelated_database_without_migration() {
    let fixture = Fixture::new();
    let path = fixture.db();
    drop(HistoryStore::open(&path).unwrap());
    {
        let connection = Connection::open(&path).unwrap();
        connection
            .execute_batch("PRAGMA user_version = 99")
            .unwrap();
    }
    assert_eq!(
        HistoryStore::open(&path).err(),
        Some(StoreError::UnsupportedSchema)
    );
    let other = fixture.0.join("other.sqlite3");
    {
        let connection = Connection::open(&other).unwrap();
        connection
            .execute_batch("CREATE TABLE unrelated (id INTEGER)")
            .unwrap();
    }
    fs::set_permissions(&other, fs::Permissions::from_mode(0o600)).unwrap();
    assert_eq!(
        HistoryStore::open(&other).err(),
        Some(StoreError::UnsupportedSchema)
    );
}

#[test]
fn rejects_links_and_public_permissions() {
    let fixture = Fixture::new();
    let path = fixture.db();
    drop(HistoryStore::open(&path).unwrap());
    let link = fixture.0.join("link.sqlite3");
    symlink(&path, &link).unwrap();
    assert_eq!(
        HistoryStore::open(&link).err(),
        Some(StoreError::InvalidPath)
    );
    fs::set_permissions(&path, fs::Permissions::from_mode(0o644)).unwrap();
    assert_eq!(
        HistoryStore::open(&path).err(),
        Some(StoreError::InvalidPath)
    );
    fs::set_permissions(&path, fs::Permissions::from_mode(0o600)).unwrap();
    fs::set_permissions(&fixture.0, fs::Permissions::from_mode(0o755)).unwrap();
    assert_eq!(
        HistoryStore::open(&path).err(),
        Some(StoreError::InvalidPath)
    );
}

#[test]
fn independent_connections_detect_stale_revision() {
    let fixture = Fixture::new();
    let path = fixture.db();
    let mut first = HistoryStore::open(&path).unwrap();
    let mut second = HistoryStore::open(&path).unwrap();
    first.save("chat", None, &[]).unwrap();
    assert_eq!(second.save("chat", None, &[]), Err(StoreError::Conflict));
    second.save("chat", Some(1), &[]).unwrap();
    assert_eq!(first.delete("chat", 1), Err(StoreError::Conflict));
}
