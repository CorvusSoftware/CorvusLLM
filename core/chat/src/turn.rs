// SPDX-License-Identifier: AGPL-3.0-only

use corvus_domain::model::ExecutionLocation;

use crate::Generation;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Failure {
    Transport,
    InvalidResponse,
    OutputLimit,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TurnStatus {
    Streaming,
    Completed,
    Cancelled,
    Failed(Failure),
}

/// Content is intentionally not Debug-printable.
pub struct Turn {
    pub(crate) generation: Generation,
    pub(crate) user: String,
    pub(crate) assistant: String,
    pub(crate) model_id: String,
    pub(crate) location: ExecutionLocation,
    pub(crate) status: TurnStatus,
}

impl Turn {
    pub(crate) fn is_active(&self, generation: &Generation) -> bool {
        self.status == TurnStatus::Streaming && self.generation.matches(generation)
    }

    pub fn id(&self) -> u64 {
        self.generation.id()
    }

    pub fn user(&self) -> &str {
        &self.user
    }

    pub fn assistant(&self) -> &str {
        &self.assistant
    }

    pub fn model_id(&self) -> &str {
        &self.model_id
    }

    pub fn location(&self) -> ExecutionLocation {
        self.location
    }

    pub fn status(&self) -> TurnStatus {
        self.status
    }
}
