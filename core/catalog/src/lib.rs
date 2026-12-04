// SPDX-License-Identifier: AGPL-3.0-only

//! Shared model registry and controlled local GGUF import. No network.

mod catalog;
mod checksum;
mod gguf;
#[cfg(unix)]
mod import;
#[cfg(unix)]
mod managed;

pub use catalog::{valid_openai_id, Catalog, CatalogEntry, ModelSource};
pub use checksum::Sha256;
pub use gguf::ImportedGguf;
#[cfg(unix)]
pub use import::import_gguf;
#[cfg(unix)]
pub use managed::verify_managed_gguf;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CatalogError {
    InvalidId,
    InvalidChecksum,
    InvalidLicense,
    InvalidPath,
    InvalidHeader,
    SizeLimit,
    ChecksumMismatch,
    AlreadyExists,
    NotFound,
    InvalidContext,
    Capacity,
    Cancelled,
    Io,
}

impl From<std::io::Error> for CatalogError {
    fn from(_: std::io::Error) -> Self {
        Self::Io
    }
}
