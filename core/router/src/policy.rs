// SPDX-License-Identifier: AGPL-3.0-only

use corvus_domain::model::{Capability, ExecutionLocation, Model};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExecutionMode {
    Local,
    Cloud,
    Auto,
}

/// Remote consent is scoped to exact model IDs for the current request.
/// Adapters must independently enforce authorization at the network boundary.
#[derive(Debug, Clone, Copy)]
pub struct RoutingRequest<'a> {
    pub mode: ExecutionMode,
    pub allowed_remote_models: &'a [&'a str],
    pub required_capabilities: &'a [Capability],
    pub context_tokens: u32,
    pub manual_model_id: Option<&'a str>,
}

impl RoutingRequest<'_> {
    pub(crate) fn permits(&self, model: &Model) -> bool {
        let location_allowed = match model.location {
            ExecutionLocation::Device => self.mode != ExecutionMode::Cloud,
            ExecutionLocation::Remote => {
                self.mode != ExecutionMode::Local
                    && self.allowed_remote_models.contains(&model.id.as_str())
            }
        };

        location_allowed
            && model.available
            && model.max_context_tokens >= self.context_tokens
            && self
                .required_capabilities
                .iter()
                .all(|capability| model.capabilities.contains(capability))
    }
}
