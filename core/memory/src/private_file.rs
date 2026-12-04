// SPDX-License-Identifier: AGPL-3.0-only

use std::fs::{self, OpenOptions};
use std::io::ErrorKind;
use std::os::unix::fs::{MetadataExt, OpenOptionsExt, PermissionsExt};
use std::path::Path;

use crate::StoreError;

/// The caller owns a trusted private directory and must keep it stable.
/// Reject links and group/world-accessible files rather than repairing them.
pub(crate) fn prepare(path: &Path) -> Result<(), StoreError> {
    if !path.is_absolute() || path.extension().and_then(|value| value.to_str()) != Some("sqlite3") {
        return Err(StoreError::InvalidPath);
    }
    let parent = path.parent().ok_or(StoreError::InvalidPath)?;
    let directory = fs::symlink_metadata(parent).map_err(|_| StoreError::InvalidPath)?;
    if !directory.is_dir() || directory.permissions().mode() & 0o077 != 0 {
        return Err(StoreError::InvalidPath);
    }
    match OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(0o600)
        .open(path)
    {
        Ok(_) => {}
        Err(error) if error.kind() == ErrorKind::AlreadyExists => {}
        Err(_) => return Err(StoreError::InvalidPath),
    }
    let file = fs::symlink_metadata(path).map_err(|_| StoreError::InvalidPath)?;
    if !file.is_file()
        || file.nlink() != 1
        || file.uid() != directory.uid()
        || file.permissions().mode() & 0o077 != 0
    {
        return Err(StoreError::InvalidPath);
    }
    Ok(())
}
