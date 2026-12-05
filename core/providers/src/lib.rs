// SPDX-License-Identifier: AGPL-3.0-only

//! Remote inference adapters. No implicit network fallback.

mod anthropic;
mod error;
mod sse;

pub mod openai;

pub use error::ProviderError;
