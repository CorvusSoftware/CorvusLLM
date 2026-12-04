// SPDX-License-Identifier: AGPL-3.0-only

//! Local conversation snapshots. No credentials, network or live generation handles.

mod record;
mod schema;
mod store;

#[cfg(unix)]
mod private_file;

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
