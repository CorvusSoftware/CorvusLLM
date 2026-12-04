// SPDX-License-Identifier: AGPL-3.0-only

//! A fresh native smoke test, never a persisted authorization or benchmark.

use std::path::Path;

use corvus_catalog::{Catalog, CatalogError, ModelSource};
use corvus_chat::{ChatError, Conversation, Failure, TurnStatus};
use corvus_domain::model::{Capability, ExecutionLocation, Model};
use corvus_llama::{LocalError, LocalModel, LocalOptions, PreparedLocal};
use corvus_memory::{CatalogStore, StoreError, StoredModel};
use corvus_router::{ExecutionMode, RoutingRequest};

pub const PROBE_CONTEXT_TOKENS: u32 = 512;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProbeError {
    NotFound,
    NotLocal,
    Storage(StoreError),
    Integrity(CatalogError),
    Native(LocalError),
    Chat(ChatError),
    NoText,
}

/// Ephemeral evidence for the exact registered local model and tested context.
/// The trusted caller must keep the managed file stable and revalidate on use.
pub struct VerifiedLocal {
    model: Model,
    local: LocalModel,
}

impl VerifiedLocal {
    pub fn model(&self) -> &Model {
        &self.model
    }

    pub fn local_model(&self) -> &LocalModel {
        &self.local
    }
}

/// Reopen only the selected registration, then exercise the actual native
/// adapter. No fallback, network, user text, or saved verification state.
pub fn verify_registered_local(
    store: &CatalogStore,
    directory: &Path,
    id: &str,
) -> Result<VerifiedLocal, ProbeError> {
    let record = store
        .list()
        .map_err(ProbeError::Storage)?
        .into_iter()
        .find(|record| record.id() == id)
        .ok_or(ProbeError::NotFound)?;
    if !matches!(record, StoredModel::Gguf { .. }) {
        return Err(ProbeError::NotLocal);
    }
    let mut catalog = Catalog::default();
    record
        .restore_into(&mut catalog, directory, || false)
        .map_err(ProbeError::Integrity)?;
    let ModelSource::Local(imported) = catalog.entries()[0].source() else {
        return Err(ProbeError::NotLocal);
    };
    let local = LocalModel::new(id, imported.path()).map_err(ProbeError::Native)?;
    smoke_test(id, &local)?;
    catalog
        .record_verified_text(id, PROBE_CONTEXT_TOKENS)
        .map_err(ProbeError::Integrity)?;
    Ok(VerifiedLocal {
        model: catalog.entries()[0].model().clone(),
        local,
    })
}

fn smoke_test(id: &str, local: &LocalModel) -> Result<(), ProbeError> {
    // This provisional route exists ONLY within the isolated synthetic test.
    // It is never exposed as a usable production catalog entry.
    let candidate = Model {
        id: id.into(),
        location: ExecutionLocation::Device,
        capabilities: vec![Capability::Text],
        max_context_tokens: PROBE_CONTEXT_TOKENS,
        available: true,
    };
    let request = RoutingRequest {
        mode: ExecutionMode::Local,
        allowed_remote_models: &[],
        required_capabilities: &[Capability::Text],
        context_tokens: PROBE_CONTEXT_TOKENS,
        manual_model_id: Some(id),
    };
    let mut conversation = Conversation::new();
    let generation = conversation
        .start("Once upon a time", &[candidate], &request)
        .map_err(ProbeError::Chat)?;
    let options = LocalOptions {
        context_tokens: PROBE_CONTEXT_TOKENS,
        max_new_tokens: 8,
        threads: 2,
    };
    let prepared = PreparedLocal::new(&conversation, &generation, &request, local, options)
        .map_err(ProbeError::Native)?;
    let result = prepared.execute(|id, event| conversation.apply(id, event));
    let turn = &conversation.turns()[0];
    match (result, turn.status()) {
        (Ok(()), TurnStatus::Completed)
        | (Err(LocalError::OutputLimit), TurnStatus::Failed(Failure::OutputLimit)) => {
            if turn.assistant().trim().is_empty() {
                Err(ProbeError::NoText)
            } else {
                Ok(())
            }
        }
        (Err(error), _) => Err(ProbeError::Native(error)),
        _ => Err(ProbeError::NoText),
    }
}
