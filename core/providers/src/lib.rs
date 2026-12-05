// SPDX-License-Identifier: AGPL-3.0-only

//! Remote inference adapters. No implicit network fallback.

mod anthropic;
mod deepseek;
mod error;
mod gemini;
mod openrouter;
mod sse;
mod xai;

pub mod openai;

pub use error::ProviderError;
pub use gemini::valid_gemini_model;
pub use openrouter::valid_openrouter_model;
