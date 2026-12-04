// SPDX-License-Identifier: AGPL-3.0-only

use std::time::Duration;

use rusqlite::{Connection, TransactionBehavior};

use crate::StoreError;

const APPLICATION_ID: i64 = 1129271894;
const SCHEMA_VERSION: i64 = 1;
const MIGRATION: &str = include_str!("../migrations/0001_history.sql");

pub(crate) fn initialize(connection: &mut Connection) -> Result<(), StoreError> {
    initialize_database(connection, APPLICATION_ID, MIGRATION)
}

pub(crate) fn initialize_database(
    connection: &mut Connection,
    application_id: i64,
    migration: &str,
) -> Result<(), StoreError> {
    connection.busy_timeout(Duration::from_secs(3))?;
    connection.execute_batch(
        "PRAGMA foreign_keys = ON;
         PRAGMA trusted_schema = OFF;
         PRAGMA secure_delete = ON;
         PRAGMA temp_store = MEMORY;",
    )?;
    let transaction = connection.transaction_with_behavior(TransactionBehavior::Immediate)?;
    let application: i64 = transaction.query_row("PRAGMA application_id", [], |row| row.get(0))?;
    let version: i64 = transaction.query_row("PRAGMA user_version", [], |row| row.get(0))?;
    match (application, version) {
        (0, 0) => {
            let objects: i64 =
                transaction
                    .query_row("SELECT COUNT(*) FROM sqlite_schema", [], |row| row.get(0))?;
            if objects != 0 {
                return Err(StoreError::UnsupportedSchema);
            }
            transaction.execute_batch(migration)?;
        }
        (id, SCHEMA_VERSION) if id == application_id => {}
        _ => return Err(StoreError::UnsupportedSchema),
    }
    transaction.commit()?;
    Ok(())
}
