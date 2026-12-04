// SPDX-License-Identifier: AGPL-3.0-only

//! Deterministic model selection. No inference, network access or side effects.

mod policy;
mod selection;

pub use policy::{ExecutionMode, RoutingRequest};
pub use selection::{select_model, RoutingError, Selection, SelectionReason};
