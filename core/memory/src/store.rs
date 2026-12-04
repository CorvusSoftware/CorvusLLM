// SPDX-License-Identifier: AGPL-3.0-only

use std::path::Path;

use corvus_chat::MAX_TURNS;
use rusqlite::{params, Connection, OpenFlags, OptionalExtension, TransactionBehavior};

use crate::record::{decode_location, valid_id};
use crate::{schema, Snapshot, StoreError, StoredStatus, StoredTurn};

const MAX_CONVERSATIONS: i64 = 1000;

pub struct HistoryStore {
    connection: Connection,
}

impl HistoryStore {
    /// File-backed history requires a trusted private directory on Unix.
    pub fn open(path: &Path) -> Result<Self, StoreError> {
        #[cfg(not(unix))]
        {
            let _ = path;
            Err(StoreError::InvalidPath)
        }
        #[cfg(unix)]
        {
            crate::private_file::prepare(path)?;
            let flags = OpenFlags::SQLITE_OPEN_READ_WRITE
                | OpenFlags::SQLITE_OPEN_NO_MUTEX
                | OpenFlags::SQLITE_OPEN_NOFOLLOW;
            let connection = Connection::open_with_flags(path, flags)?;
            Self::from_connection(connection)
        }
    }

    pub fn in_memory() -> Result<Self, StoreError> {
        Self::from_connection(Connection::open_in_memory()?)
    }

    fn from_connection(mut connection: Connection) -> Result<Self, StoreError> {
        schema::initialize(&mut connection)?;
        Ok(Self { connection })
    }

    /// Insert with None; replace only when the expected revision matches.
    /// No implicit overwrite of a conversation written by another owner.
    pub fn save(
        &mut self,
        id: &str,
        expected: Option<i64>,
        turns: &[StoredTurn],
    ) -> Result<i64, StoreError> {
        if !valid_id(id) || turns.len() > MAX_TURNS || !turns.iter().all(StoredTurn::valid) {
            return Err(StoreError::InvalidInput);
        }
        let transaction = self
            .connection
            .transaction_with_behavior(TransactionBehavior::Immediate)?;
        let current: Option<i64> = transaction
            .query_row(
                "SELECT revision FROM conversations WHERE id = ?1",
                [id],
                |row| row.get(0),
            )
            .optional()?;
        if expected != current {
            return Err(StoreError::Conflict);
        }
        let revision = next_revision(&transaction)?;
        match current {
            None => {
                let count: i64 =
                    transaction.query_row("SELECT COUNT(*) FROM conversations", [], |row| {
                        row.get(0)
                    })?;
                if count >= MAX_CONVERSATIONS {
                    return Err(StoreError::Capacity);
                }
                transaction.execute(
                    "INSERT INTO conversations VALUES (?1, ?2)",
                    params![id, revision],
                )?;
            }
            Some(_) => {
                transaction.execute(
                    "UPDATE conversations SET revision = ?2 WHERE id = ?1",
                    params![id, revision],
                )?;
                transaction.execute("DELETE FROM turns WHERE conversation_id = ?1", [id])?;
            }
        }
        {
            let mut statement =
                transaction.prepare("INSERT INTO turns VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)")?;
            for (position, turn) in turns.iter().enumerate() {
                statement.execute(params![
                    id,
                    position as i64,
                    turn.user,
                    turn.assistant,
                    turn.model_id,
                    turn.location_code(),
                    turn.status.code()
                ])?;
            }
        }
        transaction.commit()?;
        Ok(revision)
    }

    pub fn load(&mut self, id: &str) -> Result<Option<Snapshot>, StoreError> {
        if !valid_id(id) {
            return Err(StoreError::InvalidInput);
        }
        let transaction = self.connection.transaction()?;
        let revision: Option<i64> = transaction
            .query_row(
                "SELECT revision FROM conversations WHERE id = ?1",
                [id],
                |row| row.get(0),
            )
            .optional()?;
        let Some(revision) = revision else {
            return Ok(None);
        };
        let turns = {
            let mut statement = transaction.prepare(
                "SELECT position, user_text, assistant_text, model_id, location, status
                 FROM turns WHERE conversation_id = ?1 ORDER BY position LIMIT 129",
            )?;
            let mut rows = statement.query([id])?;
            let mut turns = Vec::new();
            while let Some(row) = rows.next()? {
                if turns.len() >= MAX_TURNS || row.get::<_, i64>(0)? != turns.len() as i64 {
                    return Err(StoreError::Corrupt);
                }
                let turn = StoredTurn {
                    user: row.get(1)?,
                    assistant: row.get(2)?,
                    model_id: row.get(3)?,
                    location: decode_location(row.get(4)?)?,
                    status: StoredStatus::decode(row.get(5)?)?,
                };
                if !turn.valid() {
                    return Err(StoreError::Corrupt);
                }
                turns.push(turn);
            }
            turns
        };
        transaction.commit()?;
        Ok(Some(Snapshot { revision, turns }))
    }

    /// Metadata-only enumeration; never loads message bodies.
    pub fn list_ids(&self) -> Result<Vec<String>, StoreError> {
        let mut statement = self
            .connection
            .prepare("SELECT id FROM conversations ORDER BY id LIMIT 1001")?;
        let ids = statement
            .query_map([], |row| row.get::<_, String>(0))?
            .collect::<Result<Vec<_>, _>>()?;
        if ids.len() > MAX_CONVERSATIONS as usize || !ids.iter().all(|id| valid_id(id)) {
            return Err(StoreError::Corrupt);
        }
        Ok(ids)
    }

    pub fn delete(&mut self, id: &str, expected: i64) -> Result<(), StoreError> {
        if !valid_id(id) || expected <= 0 {
            return Err(StoreError::InvalidInput);
        }
        let changed = self.connection.execute(
            "DELETE FROM conversations WHERE id = ?1 AND revision = ?2",
            params![id, expected],
        )?;
        if changed != 1 {
            return Err(StoreError::Conflict);
        }
        Ok(())
    }
}

fn next_revision(transaction: &rusqlite::Transaction<'_>) -> Result<i64, StoreError> {
    let current: i64 = transaction.query_row(
        "SELECT last_revision FROM history_metadata WHERE singleton = 1",
        [],
        |row| row.get(0),
    )?;
    let revision = current.checked_add(1).ok_or(StoreError::Capacity)?;
    transaction.execute(
        "UPDATE history_metadata SET last_revision = ?1 WHERE singleton = 1",
        [revision],
    )?;
    Ok(revision)
}
