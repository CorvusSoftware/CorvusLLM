// SPDX-License-Identifier: AGPL-3.0-only

use std::fs::{self, File};
use std::io;
use std::os::unix::fs::{MetadataExt, PermissionsExt};
use std::path::Path;

use crate::import::{copy_checked, MAX_MODEL_BYTES};
use crate::{CatalogError, ImportedGguf, Sha256};

/// Reconstruct an imported model only after checking its managed bytes.
/// Directory and ancestors must be trusted and stable throughout use.
/// Integrity is not proof of compatibility; register_local starts unavailable.
pub fn verify_managed_gguf(
    directory: &Path,
    expected: Sha256,
    expected_bytes: u64,
    license: &str,
    cancelled: impl Fn() -> bool,
) -> Result<ImportedGguf, CatalogError> {
    if license.trim().is_empty() || license.len() > 512 {
        return Err(CatalogError::InvalidLicense);
    }
    if !(24..=MAX_MODEL_BYTES).contains(&expected_bytes) {
        return Err(CatalogError::SizeLimit);
    }
    if !directory.is_absolute() {
        return Err(CatalogError::InvalidPath);
    }
    let metadata = fs::symlink_metadata(directory).map_err(|_| CatalogError::InvalidPath)?;
    if !metadata.is_dir() || metadata.permissions().mode() & 0o077 != 0 {
        return Err(CatalogError::InvalidPath);
    }
    let path = directory.join(format!("{expected}.gguf"));
    let file = fs::symlink_metadata(&path).map_err(|_| CatalogError::InvalidPath)?;
    if !file.is_file()
        || file.nlink() != 1
        || file.uid() != metadata.uid()
        || file.permissions().mode() & 0o777 != 0o400
    {
        return Err(CatalogError::InvalidPath);
    }
    if file.len() != expected_bytes {
        return Err(CatalogError::ChecksumMismatch);
    }
    if cancelled() {
        return Err(CatalogError::Cancelled);
    }
    let mut input = File::open(&path)?;
    let (checksum, bytes) = copy_checked(&mut input, &mut io::sink(), &cancelled)?;
    if checksum != expected || bytes != expected_bytes {
        return Err(CatalogError::ChecksumMismatch);
    }
    if cancelled() {
        return Err(CatalogError::Cancelled);
    }
    Ok(ImportedGguf {
        path,
        checksum,
        bytes,
        license: license.to_owned(),
    })
}
