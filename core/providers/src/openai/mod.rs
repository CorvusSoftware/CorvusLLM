// SPDX-License-Identifier: AGPL-3.0-only

//! Text-only Chat Completions adapter with explicit per-turn remote consent.

mod protocol;
mod request;
mod transport;

#[cfg(test)]
mod tests;

pub use request::valid_openrouter_model;
pub use request::PreparedRequest;
