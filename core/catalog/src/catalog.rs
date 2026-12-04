// SPDX-License-Identifier: AGPL-3.0-only

use corvus_domain::model::{Capability, ExecutionLocation, Model};

use crate::{CatalogError, ImportedGguf};

const MAX_ENTRIES: usize = 256;

pub enum ModelSource {
    Local(ImportedGguf),
    OpenAi { model_id: String },
}

pub struct CatalogEntry {
    model: Model,
    source: ModelSource,
}

impl CatalogEntry {
    pub fn model(&self) -> &Model {
        &self.model
    }

    pub fn source(&self) -> &ModelSource {
        &self.source
    }
}

/// Registration is not verification, availability or remote consent.
/// A trusted runtime must record actual adapter verification separately.
#[derive(Default)]
pub struct Catalog {
    entries: Vec<CatalogEntry>,
}

impl Catalog {
    pub fn entries(&self) -> &[CatalogEntry] {
        &self.entries
    }

    pub fn register_local(&mut self, imported: ImportedGguf) -> Result<String, CatalogError> {
        let id = imported.model_id();
        self.insert(id, ExecutionLocation::Device, ModelSource::Local(imported))
    }

    /// Only the implemented fixed-destination provider is represented.
    /// The caller supplies an exact identifier; no invented model list.
    pub fn register_openai(&mut self, model_id: &str) -> Result<String, CatalogError> {
        if !valid_openai_id(model_id) {
            return Err(CatalogError::InvalidId);
        }
        self.insert(
            format!("openai:{model_id}"),
            ExecutionLocation::Remote,
            ModelSource::OpenAi {
                model_id: model_id.to_owned(),
            },
        )
    }

    fn insert(
        &mut self,
        id: String,
        location: ExecutionLocation,
        source: ModelSource,
    ) -> Result<String, CatalogError> {
        if self.entries.iter().any(|entry| entry.model.id == id) {
            return Err(CatalogError::AlreadyExists);
        }
        if self.entries.len() >= MAX_ENTRIES {
            return Err(CatalogError::Capacity);
        }
        self.entries.push(CatalogEntry {
            model: Model {
                id: id.clone(),
                location,
                capabilities: Vec::new(),
                max_context_tokens: 0,
                available: false,
            },
            source,
        });
        Ok(id)
    }

    /// Trust boundary: call only after the actual adapter verifies text
    /// capability, availability and the supported context for this model.
    /// This does not grant authorization to transmit any user content.
    pub fn record_verified_text(
        &mut self,
        id: &str,
        context_tokens: u32,
    ) -> Result<(), CatalogError> {
        let entry = self.entry_mut(id)?;
        if context_tokens == 0
            || (entry.model.location == ExecutionLocation::Device && context_tokens > 4096)
        {
            return Err(CatalogError::InvalidContext);
        }
        entry.model.capabilities = vec![Capability::Text];
        entry.model.max_context_tokens = context_tokens;
        entry.model.available = true;
        Ok(())
    }

    pub fn invalidate(&mut self, id: &str) -> Result<(), CatalogError> {
        let entry = self.entry_mut(id)?;
        entry.model.available = false;
        entry.model.max_context_tokens = 0;
        entry.model.capabilities.clear();
        Ok(())
    }

    pub fn routing_models(&self) -> Vec<Model> {
        self.entries
            .iter()
            .map(|entry| entry.model.clone())
            .collect()
    }

    fn entry_mut(&mut self, id: &str) -> Result<&mut CatalogEntry, CatalogError> {
        self.entries
            .iter_mut()
            .find(|entry| entry.model.id == id)
            .ok_or(CatalogError::NotFound)
    }
}

pub fn valid_openai_id(model_id: &str) -> bool {
    !model_id.is_empty()
        && model_id.len() <= 128
        && model_id
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.' | b':'))
}
