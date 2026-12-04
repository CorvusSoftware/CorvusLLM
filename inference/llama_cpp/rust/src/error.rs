// SPDX-License-Identifier: AGPL-3.0-only

use corvus_chat::{ChatError, Failure};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LocalError {
    NotAuthorized,
    ModelMismatch,
    UnsupportedCapability,
    InvalidPath,
    InvalidOptions,
    Inactive(ChatError),
    AlreadyStarted,
    Cancelled,
    AbiMismatch,
    InvalidModel,
    LoadFailed,
    ContextLimit,
    DecodeFailed,
    OutputLimit,
    Busy,
    Internal,
    InvalidUtf8,
    Sink(ChatError),
}

impl LocalError {
    pub(crate) fn from_status(status: i32) -> Result<(), Self> {
        match status {
            0 => Ok(()),
            1 => Err(Self::InvalidOptions),
            2 => Err(Self::InvalidModel),
            3 => Err(Self::LoadFailed),
            4 => Err(Self::ContextLimit),
            5 => Err(Self::DecodeFailed),
            6 => Err(Self::Cancelled),
            7 => Err(Self::OutputLimit),
            8 => Err(Self::Busy),
            _ => Err(Self::Internal),
        }
    }

    pub(crate) fn failure(self) -> Option<Failure> {
        match self {
            Self::OutputLimit => Some(Failure::OutputLimit),
            Self::InvalidUtf8 => Some(Failure::InvalidResponse),
            Self::AbiMismatch
            | Self::InvalidModel
            | Self::InvalidOptions
            | Self::LoadFailed
            | Self::ContextLimit
            | Self::DecodeFailed
            | Self::Busy
            | Self::Internal => Some(Failure::Transport),
            _ => None,
        }
    }
}
