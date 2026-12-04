// SPDX-License-Identifier: AGPL-3.0-only

//! Opt-in native GGUF adapter. No network or fallback.

#![deny(unsafe_code)]
#![deny(unsafe_op_in_unsafe_fn)]

#[cfg(feature = "native")]
mod adapter;
#[cfg(feature = "native")]
mod error;
#[cfg(feature = "native")]
#[allow(unsafe_code)]
mod ffi;
#[cfg(any(feature = "native", test))]
mod utf8;

#[cfg(feature = "native")]
pub use adapter::{LocalModel, LocalOptions, PreparedLocal};
#[cfg(feature = "native")]
pub use error::LocalError;
