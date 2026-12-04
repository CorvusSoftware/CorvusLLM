// SPDX-License-Identifier: AGPL-3.0-only

//! In-memory conversation state and transport-independent streaming contract.

mod conversation;
mod generation;
mod turn;

pub use conversation::{
    ChatError, Conversation, StreamEvent, MAX_INPUT_BYTES, MAX_OUTPUT_BYTES, MAX_TURNS,
};
pub use generation::Generation;
pub use turn::{Failure, Turn, TurnStatus};
