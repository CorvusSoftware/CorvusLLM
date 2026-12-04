// SPDX-License-Identifier: AGPL-3.0-only

use std::ffi::CString;
use std::path::Path;

use corvus_chat::{ChatError, Conversation, Generation, StreamEvent};
use corvus_domain::model::{Capability, ExecutionLocation};
use corvus_router::{ExecutionMode, RoutingRequest};

use crate::utf8::{Utf8Buffer, Utf8Error};
use crate::{ffi, LocalError};

/// A trusted catalog mapping, not a path taken from model output or user text.
/// The caller must ensure the file and its directory cannot change during use.
pub struct LocalModel {
    id: String,
    path: CString,
}

impl LocalModel {
    pub fn new(id: &str, path: &Path) -> Result<Self, LocalError> {
        if !id.starts_with("gguf:") || id.len() <= 5 || id.len() > 128 {
            return Err(LocalError::ModelMismatch);
        }
        if !path.is_absolute() || path.extension().and_then(|value| value.to_str()) != Some("gguf")
        {
            return Err(LocalError::InvalidPath);
        }
        let path = CString::new(path.as_os_str().as_encoded_bytes())
            .map_err(|_| LocalError::InvalidPath)?;
        Ok(Self {
            id: id.to_owned(),
            path,
        })
    }
}

#[derive(Clone, Copy)]
pub struct LocalOptions {
    pub context_tokens: u32,
    pub max_new_tokens: u32,
    pub threads: u32,
}

impl LocalOptions {
    fn valid(self, required_context: u32) -> bool {
        (32..=4096).contains(&self.context_tokens)
            && (1..=1024).contains(&self.max_new_tokens)
            && self.max_new_tokens < self.context_tokens
            && self.context_tokens >= required_context
            && (1..=16).contains(&self.threads)
    }
}

/// One active routed text turn. No history is sent to the native engine.
pub struct PreparedLocal {
    generation: Generation,
    path: CString,
    prompt: String,
    options: LocalOptions,
}

impl PreparedLocal {
    pub fn new(
        conversation: &Conversation,
        generation: &Generation,
        permission: &RoutingRequest<'_>,
        model: &LocalModel,
        options: LocalOptions,
    ) -> Result<Self, LocalError> {
        let turn = conversation
            .active_turn(generation)
            .map_err(LocalError::Inactive)?;
        if permission.mode == ExecutionMode::Cloud || turn.location() != ExecutionLocation::Device {
            return Err(LocalError::NotAuthorized);
        }
        if turn.model_id() != model.id
            || permission.manual_model_id.is_some_and(|id| id != model.id)
        {
            return Err(LocalError::ModelMismatch);
        }
        if permission.required_capabilities != [Capability::Text] {
            return Err(LocalError::UnsupportedCapability);
        }
        if !options.valid(permission.context_tokens) {
            return Err(LocalError::InvalidOptions);
        }
        Ok(Self {
            generation: generation.clone(),
            path: model.path.clone(),
            prompt: turn.user().to_owned(),
            options,
        })
    }

    /// Synchronous; run on a worker thread. The owner serializes events and
    /// must apply cancellation to the conversation. Never retries or falls back.
    pub fn execute(
        self,
        mut emit: impl FnMut(&Generation, StreamEvent<'_>) -> Result<(), ChatError> + Send,
    ) -> Result<(), LocalError> {
        if !self.generation.try_claim_execution() {
            return Err(if self.generation.is_stop_requested() {
                LocalError::Cancelled
            } else {
                LocalError::AlreadyStarted
            });
        }
        let result = self.stream(&mut emit);
        if let Err(error) = result {
            if let Some(failure) = error.failure() {
                if !self.generation.is_stop_requested() {
                    emit(&self.generation, StreamEvent::Failed(failure))
                        .map_err(LocalError::Sink)?;
                }
            }
        }
        result
    }

    fn stream(
        &self,
        emit: &mut (impl FnMut(&Generation, StreamEvent<'_>) -> Result<(), ChatError> + Send),
    ) -> Result<(), LocalError> {
        let mut utf8 = Utf8Buffer::default();
        let mut callback_error = None;
        let result = ffi::run(
            &self.path,
            &self.prompt,
            self.options,
            &self.generation,
            |piece| {
                if self.generation.is_stop_requested() {
                    return false;
                }
                if let Err(error) = utf8.push(piece, |text| {
                    emit(&self.generation, StreamEvent::Delta(text))
                }) {
                    callback_error = Some(match error {
                        Utf8Error::Invalid => LocalError::InvalidUtf8,
                        Utf8Error::Sink(error) => LocalError::Sink(error),
                    });
                    return false;
                }
                !self.generation.is_stop_requested()
            },
        );
        if let Some(error) = callback_error {
            return Err(error);
        }
        if self.generation.is_stop_requested() {
            return Err(LocalError::Cancelled);
        }
        result?;
        if !utf8.is_complete() {
            return Err(LocalError::InvalidUtf8);
        }
        emit(&self.generation, StreamEvent::Finished).map_err(LocalError::Sink)
    }
}
