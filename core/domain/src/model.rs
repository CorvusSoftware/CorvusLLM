// SPDX-License-Identifier: AGPL-3.0-only

/// Where inference actually executes, not where the model was downloaded.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExecutionLocation {
    Device,
    Remote,
}

/// Capabilities must be confirmed by an adapter before advertising a model.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Capability {
    Text,
    Vision,
    Tools,
}

/// One catalog entry. IDs must be unique and identify both model and provider.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Model {
    pub id: String,
    pub location: ExecutionLocation,
    pub capabilities: Vec<Capability>,
    pub max_context_tokens: u32,
    pub available: bool,
}
