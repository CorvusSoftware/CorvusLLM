// SPDX-License-Identifier: AGPL-3.0-only

use corvus_chat::{Failure, Turn, TurnStatus, MAX_INPUT_BYTES, MAX_OUTPUT_BYTES};
use corvus_domain::model::ExecutionLocation;

use crate::StoreError;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StoredStatus {
    Interrupted,
    Completed,
    Cancelled,
    TransportFailure,
    InvalidResponse,
    OutputLimit,
}

impl StoredStatus {
    pub(crate) fn code(self) -> i64 {
        match self {
            Self::Interrupted => 0,
            Self::Completed => 1,
            Self::Cancelled => 2,
            Self::TransportFailure => 3,
            Self::InvalidResponse => 4,
            Self::OutputLimit => 5,
        }
    }

    pub(crate) fn decode(code: i64) -> Result<Self, StoreError> {
        match code {
            0 => Ok(Self::Interrupted),
            1 => Ok(Self::Completed),
            2 => Ok(Self::Cancelled),
            3 => Ok(Self::TransportFailure),
            4 => Ok(Self::InvalidResponse),
            5 => Ok(Self::OutputLimit),
            _ => Err(StoreError::Corrupt),
        }
    }
}

/// Content deliberately has no Debug implementation.
#[derive(PartialEq, Eq)]
pub struct StoredTurn {
    pub user: String,
    pub assistant: String,
    pub model_id: String,
    pub location: ExecutionLocation,
    pub status: StoredStatus,
}

impl From<&Turn> for StoredTurn {
    fn from(turn: &Turn) -> Self {
        let status = match turn.status() {
            TurnStatus::Streaming => StoredStatus::Interrupted,
            TurnStatus::Completed => StoredStatus::Completed,
            TurnStatus::Cancelled => StoredStatus::Cancelled,
            TurnStatus::Failed(Failure::Transport) => StoredStatus::TransportFailure,
            TurnStatus::Failed(Failure::InvalidResponse) => StoredStatus::InvalidResponse,
            TurnStatus::Failed(Failure::OutputLimit) => StoredStatus::OutputLimit,
        };
        Self {
            user: turn.user().to_owned(),
            assistant: turn.assistant().to_owned(),
            model_id: turn.model_id().to_owned(),
            location: turn.location(),
            status,
        }
    }
}

impl StoredTurn {
    pub(crate) fn valid(&self) -> bool {
        !self.user.trim().is_empty()
            && self.user.len() <= MAX_INPUT_BYTES
            && self.assistant.len() <= MAX_OUTPUT_BYTES
            && !self.model_id.trim().is_empty()
            && self.model_id.len() <= 256
    }

    pub(crate) fn location_code(&self) -> i64 {
        match self.location {
            ExecutionLocation::Device => 0,
            ExecutionLocation::Remote => 1,
        }
    }
}

pub(crate) fn decode_location(code: i64) -> Result<ExecutionLocation, StoreError> {
    match code {
        0 => Ok(ExecutionLocation::Device),
        1 => Ok(ExecutionLocation::Remote),
        _ => Err(StoreError::Corrupt),
    }
}

pub struct Snapshot {
    pub revision: i64,
    pub turns: Vec<StoredTurn>,
}

pub(crate) fn valid_id(id: &str) -> bool {
    !id.is_empty()
        && id.len() <= 128
        && id
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_'))
}
