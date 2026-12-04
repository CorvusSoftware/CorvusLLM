// SPDX-License-Identifier: AGPL-3.0-only

use std::path::Path;

use rusqlite::{params, Connection, TransactionBehavior};

use crate::{schema, StoreError, StoredModel};

const APPLICATION_ID: i64 = 1129271895;
const MIGRATION: &str = include_str!("../migrations/0001_catalog.sql");
const MAX_ENTRIES: i64 = 256;

pub struct CatalogStore {
    connection: Connection,
}

impl CatalogStore {
    /// Separate SQLite file; never initialize a history database as a catalog.
    pub fn open(path: &Path) -> Result<Self, StoreError> {
        Self::from_connection(crate::open_private_database(path)?)
    }

    pub fn in_memory() -> Result<Self, StoreError> {
        Self::from_connection(Connection::open_in_memory()?)
    }

    fn from_connection(mut connection: Connection) -> Result<Self, StoreError> {
        schema::initialize_database(&mut connection, APPLICATION_ID, MIGRATION)?;
        Ok(Self { connection })
    }

    /// Insert only; concurrent registrations cannot exceed capacity or overwrite.
    pub fn register(&mut self, model: &StoredModel) -> Result<(), StoreError> {
        model.validate()?;
        let id = model.id();
        let transaction = self
            .connection
            .transaction_with_behavior(TransactionBehavior::Immediate)?;
        let exists: bool = transaction.query_row(
            "SELECT EXISTS(SELECT 1 FROM model_registrations WHERE id = ?1)",
            [&id],
            |row| row.get(0),
        )?;
        if exists {
            return Err(StoreError::Conflict);
        }
        let count: i64 = transaction.query_row(
            "SELECT COUNT(*) FROM model_registrations",
            [],
            |row| row.get(0),
        )?;
        if count >= MAX_ENTRIES {
            return Err(StoreError::Capacity);
        }
        let (kind, source, bytes, license) = model.columns();
        transaction.execute(
            "INSERT INTO model_registrations VALUES (?1, ?2, ?3, ?4, ?5)",
            params![id, kind, source, bytes, license],
        )?;
        transaction.commit()?;
        Ok(())
    }

    pub fn list(&self) -> Result<Vec<StoredModel>, StoreError> {
        let mut statement = self.connection.prepare(
            "SELECT id, kind, source, bytes, license
             FROM model_registrations ORDER BY id LIMIT 257",
        )?;
        let mut rows = statement.query([])?;
        let mut models = Vec::new();
        while let Some(row) = rows.next()? {
            if models.len() >= MAX_ENTRIES as usize {
                return Err(StoreError::Corrupt);
            }
            let id: String = row.get(0)?;
            models.push(StoredModel::decode(
                &id,
                row.get(1)?,
                row.get(2)?,
                row.get(3)?,
                row.get(4)?,
            )?);
        }
        Ok(models)
    }

    /// A preference is not an available model, a permission or a routing decision.
    pub fn set_preferred(&mut self, id: Option<&str>) -> Result<(), StoreError> {
        let transaction = self
            .connection
            .transaction_with_behavior(TransactionBehavior::Immediate)?;
        if let Some(id) = id {
            let exists: bool = transaction.query_row(
                "SELECT EXISTS(SELECT 1 FROM model_registrations WHERE id = ?1)",
                [id],
                |row| row.get(0),
            )?;
            if !exists {
                return Err(StoreError::InvalidInput);
            }
        }
        transaction.execute(
            "UPDATE catalog_preference SET model_id = ?1 WHERE singleton = 1",
            [id],
        )?;
        transaction.commit()?;
        Ok(())
    }

    pub fn preferred(&self) -> Result<Option<String>, StoreError> {
        Ok(self.connection.query_row(
            "SELECT model_id FROM catalog_preference WHERE singleton = 1",
            [],
            |row| row.get(0),
        )?)
    }

    /// Forget the registration only; model weights are not removed.
    pub fn forget(&mut self, id: &str) -> Result<(), StoreError> {
        let changed = self
            .connection
            .execute("DELETE FROM model_registrations WHERE id = ?1", [id])?;
        if changed != 1 {
            return Err(StoreError::Conflict);
        }
        Ok(())
    }
}
