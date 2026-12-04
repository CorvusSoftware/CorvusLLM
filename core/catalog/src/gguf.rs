// SPDX-License-Identifier: AGPL-3.0-only

use std::path::{Path, PathBuf};

#[cfg(unix)]
use crate::CatalogError;
use crate::Sha256;

pub struct ImportedGguf {
    pub(crate) path: PathBuf,
    pub(crate) checksum: Sha256,
    pub(crate) bytes: u64,
    pub(crate) license: String,
}

impl ImportedGguf {
    pub fn path(&self) -> &Path {
        &self.path
    }

    pub fn checksum(&self) -> Sha256 {
        self.checksum
    }

    pub fn bytes(&self) -> u64 {
        self.bytes
    }

    /// Caller-provided license reference; not a legal verification.
    pub fn license(&self) -> &str {
        &self.license
    }

    pub fn model_id(&self) -> String {
        format!("gguf:{}", self.checksum)
    }
}

/// Minimal fixed-header check, not a full GGUF parser or compatibility test.
#[cfg(unix)]
pub(crate) fn validate_header(header: &[u8; 24]) -> Result<(), CatalogError> {
    let version = u32::from_le_bytes([header[4], header[5], header[6], header[7]]);
    let tensors = u64::from_le_bytes(header[8..16].try_into().unwrap());
    if &header[..4] != b"GGUF" || !matches!(version, 2 | 3) || tensors == 0 {
        return Err(CatalogError::InvalidHeader);
    }
    Ok(())
}
