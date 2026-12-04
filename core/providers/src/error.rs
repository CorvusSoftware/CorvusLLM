// SPDX-License-Identifier: AGPL-3.0-only

use corvus_chat::{ChatError, Failure};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProviderError {
    NotAuthorized,
    UnsupportedModel,
    UnsupportedCapability,
    Inactive(ChatError),
    AlreadyStarted,
    Cancelled,
    InvalidCredential,
    Transport,
    Http(u16),
    InvalidResponse,
    OutputLimit,
    Deadline,
    Sink(ChatError),
}

impl ProviderError {
    pub(crate) fn failure(self) -> Option<Failure> {
        match self {
            Self::InvalidCredential | Self::Transport | Self::Http(_) | Self::Deadline => {
                Some(Failure::Transport)
            }
            Self::InvalidResponse => Some(Failure::InvalidResponse),
            Self::OutputLimit => Some(Failure::OutputLimit),
            _ => None,
        }
    }
}
