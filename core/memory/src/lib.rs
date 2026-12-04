// SPDX-License-Identifier: AGPL-3.0-only

//! Local conversation snapshots and model registrations. No credentials, network or live generation handles.

mod catalog_record;
mod catalog_store;
mod record;
mod schema;
mod store;

#[cfg(unix)]
mod private_file;

pub use catalog_record::StoredModel;
pub use catalog_store::CatalogStore;
pub use record::{Snapshot, StoredStatus, StoredTurn};
pub use store::HistoryStore;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StoreError {
    InvalidInput,
    Conflict,
    UnsupportedSchema,
    InvalidPath,
    Storage,
    Corrupt,
    Capacity,
}

impl From<rusqlite::Error> for StoreError {
    fn from(_: rusqlite::Error) -> Self {
        Self::Storage
    }
}

fn open_private_database(path: &std::path::Path) -> Result<rusqlite::Connection, StoreError> {
    #[cfg(not(unix))]
    {
        let _ = path;
        Err(StoreError::InvalidPath)
    }
    #[cfg(unix)]
    {
        private_file::prepare(path)?;
        use rusqlite::OpenFlags;
        let flags = OpenFlags::SQLITE_OPEN_READ_WRITE
            | OpenFlags::SQLITE_OPEN_NO_MUTEX
            | OpenFlags::SQLITE_OPEN_NOFOLLOW;
        Ok(rusqlite::Connection::open_with_flags(path, flags)?)
    }
}
