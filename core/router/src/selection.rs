// SPDX-License-Identifier: AGPL-3.0-only

use std::collections::HashSet;

use corvus_domain::model::{ExecutionLocation, Model};

use crate::policy::{ExecutionMode, RoutingRequest};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SelectionReason {
    Manual,
    LocalOnly,
    LocalPreferred,
    RemoteAllowed,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Selection<'a> {
    pub model: &'a Model,
    pub reason: SelectionReason,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RoutingError {
    InvalidCatalog,
    InvalidRequest,
    ManualModelUnavailable,
    NoEligibleModel,
}

/// Catalog order represents caller preference within the same location.
/// A manual selection never silently falls back to another model.
pub fn select_model<'a>(
    catalog: &'a [Model],
    request: &RoutingRequest<'_>,
) -> Result<Selection<'a>, RoutingError> {
    validate_catalog(catalog)?;
    if request.context_tokens == 0
        || request
            .manual_model_id
            .is_some_and(|id| id.trim().is_empty())
    {
        return Err(RoutingError::InvalidRequest);
    }

    let eligible = || catalog.iter().filter(|model| request.permits(model));

    if let Some(id) = request.manual_model_id {
        return eligible()
            .find(|model| model.id.as_str() == id)
            .map(|model| Selection {
                model,
                reason: SelectionReason::Manual,
            })
            .ok_or(RoutingError::ManualModelUnavailable);
    }

    if request.mode == ExecutionMode::Auto {
        if let Some(model) = eligible().find(|model| model.location == ExecutionLocation::Device) {
            return Ok(Selection {
                model,
                reason: SelectionReason::LocalPreferred,
            });
        }
    }

    let model = eligible().next().ok_or(RoutingError::NoEligibleModel)?;
    let reason = match model.location {
        ExecutionLocation::Device => SelectionReason::LocalOnly,
        ExecutionLocation::Remote => SelectionReason::RemoteAllowed,
    };
    Ok(Selection { model, reason })
}

fn validate_catalog(catalog: &[Model]) -> Result<(), RoutingError> {
    let mut ids = HashSet::with_capacity(catalog.len());
    for model in catalog {
        if model.id.trim().is_empty() || !ids.insert(model.id.as_str()) {
            return Err(RoutingError::InvalidCatalog);
        }
    }
    Ok(())
}
