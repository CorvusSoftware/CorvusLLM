// SPDX-License-Identifier: AGPL-3.0-only

use std::path::Path;

use corvus_catalog::{valid_openai_id, Catalog, CatalogEntry, CatalogError, ModelSource, Sha256};

use crate::StoreError;

/// Registration metadata only. No path, verification, permissions or secrets.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StoredModel {
    Gguf {
        checksum: Sha256,
        bytes: u64,
        license: String,
    },
    OpenAi {
        model_id: String,
    },
}

impl From<&CatalogEntry> for StoredModel {
    fn from(entry: &CatalogEntry) -> Self {
        match entry.source() {
            ModelSource::Local(model) => Self::Gguf {
                checksum: model.checksum(),
                bytes: model.bytes(),
                license: model.license().to_owned(),
            },
            ModelSource::OpenAi { model_id } => Self::OpenAi {
                model_id: model_id.clone(),
            },
        }
    }
}

impl StoredModel {
    pub fn id(&self) -> String {
        match self {
            Self::Gguf { checksum, .. } => format!("gguf:{checksum}"),
            Self::OpenAi { model_id } => format!("openai:{model_id}"),
        }
    }

    /// Rebuild one registration, never its earlier verification or consent.
    /// Local weights are checked again before the catalog can reference them.
    pub fn restore_into(
        &self,
        catalog: &mut Catalog,
        directory: &Path,
        cancelled: impl Fn() -> bool,
    ) -> Result<String, CatalogError> {
        if cancelled() {
            return Err(CatalogError::Cancelled);
        }
        match self {
            Self::OpenAi { model_id } => catalog.register_openai(model_id),
            Self::Gguf {
                checksum,
                bytes,
                license,
            } => {
                #[cfg(unix)]
                {
                    let imported = corvus_catalog::verify_managed_gguf(
                        directory, *checksum, *bytes, license, cancelled,
                    )?;
                    catalog.register_local(imported)
                }
                #[cfg(not(unix))]
                {
                    let _ = (directory, checksum, bytes, license);
                    Err(CatalogError::InvalidPath)
                }
            }
        }
    }

    pub(crate) fn validate(&self) -> Result<(), StoreError> {
        let valid = match self {
            Self::Gguf { bytes, license, .. } => {
                (24..=8 * 1024 * 1024 * 1024).contains(bytes)
                    && !license.trim().is_empty()
                    && license.len() <= 512
            }
            Self::OpenAi { model_id } => valid_openai_id(model_id),
        };
        if valid {
            Ok(())
        } else {
            Err(StoreError::InvalidInput)
        }
    }

    pub(crate) fn columns(&self) -> (i64, String, Option<i64>, Option<&str>) {
        match self {
            Self::Gguf {
                checksum,
                bytes,
                license,
            } => (
                0,
                checksum.to_string(),
                i64::try_from(*bytes).ok(),
                Some(license),
            ),
            Self::OpenAi { model_id } => (1, model_id.clone(), None, None),
        }
    }

    pub(crate) fn decode(
        id: &str,
        kind: i64,
        source: String,
        bytes: Option<i64>,
        license: Option<String>,
    ) -> Result<Self, StoreError> {
        let model = match (kind, bytes, license) {
            (0, Some(bytes), Some(license)) => Self::Gguf {
                checksum: source.parse().map_err(|_| StoreError::Corrupt)?,
                bytes: u64::try_from(bytes).map_err(|_| StoreError::Corrupt)?,
                license,
            },
            (1, None, None) => Self::OpenAi { model_id: source },
            _ => return Err(StoreError::Corrupt),
        };
        model.validate().map_err(|_| StoreError::Corrupt)?;
        if model.id() != id {
            return Err(StoreError::Corrupt);
        }
        Ok(model)
    }
}
