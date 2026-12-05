// SPDX-License-Identifier: AGPL-3.0-only

use corvus_chat::{ChatError, Conversation, Generation, StreamEvent};
use corvus_domain::model::{Capability, ExecutionLocation};
use corvus_router::{ExecutionMode, RoutingRequest};

use super::transport;
use crate::ProviderError;

#[derive(Clone, Copy)]
pub(super) enum ChatApi {
    OpenAi,
    Mistral,
    Anthropic,
    Gemini,
    DeepSeek,
    Xai,
    OpenRouter,
}

impl ChatApi {
    fn prefix(self) -> &'static str {
        match self {
            Self::OpenAi => "openai:",
            Self::Mistral => "mistral:",
            Self::Anthropic => "anthropic:",
            Self::Gemini => "gemini:",
            Self::DeepSeek => "deepseek:",
            Self::Xai => "xai:",
            Self::OpenRouter => "openrouter:",
        }
    }

    pub(super) fn endpoint(self, model: &str) -> String {
        match self {
            Self::OpenAi => "https://api.openai.com/v1/chat/completions".into(),
            Self::DeepSeek => "https://api.deepseek.com/chat/completions".into(),
            Self::Xai => "https://api.x.ai/v1/chat/completions".into(),
            Self::OpenRouter => "https://openrouter.ai/api/v1/chat/completions".into(),
            Self::Mistral => "https://api.mistral.ai/v1/chat/completions".into(),
            Self::Anthropic => "https://api.anthropic.com/v1/messages".into(),
            Self::Gemini => format!("https://generativelanguage.googleapis.com/v1beta/models/{model}:streamGenerateContent?alt=sse"),
        }
    }
}

/// Holds the one explicitly authorized user message, not conversation history.
/// No Debug implementation, credentials, or configurable destination.
pub struct PreparedRequest {
    pub(super) api: ChatApi,
    pub(super) generation: Generation,
    pub(super) model: String,
    pub(super) user: String,
}

impl PreparedRequest {
    pub fn new(
        conversation: &Conversation,
        generation: &Generation,
        permission: &RoutingRequest<'_>,
    ) -> Result<Self, ProviderError> {
        Self::prepare(ChatApi::OpenAi, conversation, generation, permission)
    }

    pub fn new_mistral(
        conversation: &Conversation,
        generation: &Generation,
        permission: &RoutingRequest<'_>,
    ) -> Result<Self, ProviderError> {
        Self::prepare(ChatApi::Mistral, conversation, generation, permission)
    }

    pub fn new_anthropic(
        conversation: &Conversation,
        generation: &Generation,
        permission: &RoutingRequest<'_>,
    ) -> Result<Self, ProviderError> {
        Self::prepare(ChatApi::Anthropic, conversation, generation, permission)
    }

    pub fn new_gemini(
        conversation: &Conversation,
        generation: &Generation,
        permission: &RoutingRequest<'_>,
    ) -> Result<Self, ProviderError> {
        Self::prepare(ChatApi::Gemini, conversation, generation, permission)
    }

    pub fn new_deepseek(
        conversation: &Conversation,
        generation: &Generation,
        permission: &RoutingRequest<'_>,
    ) -> Result<Self, ProviderError> {
        Self::prepare(ChatApi::DeepSeek, conversation, generation, permission)
    }

    pub fn new_xai(
        conversation: &Conversation,
        generation: &Generation,
        permission: &RoutingRequest<'_>,
    ) -> Result<Self, ProviderError> {
        Self::prepare(ChatApi::Xai, conversation, generation, permission)
    }

    pub fn new_openrouter(
        conversation: &Conversation,
        generation: &Generation,
        permission: &RoutingRequest<'_>,
    ) -> Result<Self, ProviderError> {
        Self::prepare(ChatApi::OpenRouter, conversation, generation, permission)
    }

    fn prepare(
        api: ChatApi,
        conversation: &Conversation,
        generation: &Generation,
        permission: &RoutingRequest<'_>,
    ) -> Result<Self, ProviderError> {
        let turn = conversation
            .active_turn(generation)
            .map_err(ProviderError::Inactive)?;
        if permission.mode == ExecutionMode::Local
            || turn.location() != ExecutionLocation::Remote
            || !permission.allowed_remote_models.contains(&turn.model_id())
        {
            return Err(ProviderError::NotAuthorized);
        }
        if permission.required_capabilities != [Capability::Text] {
            return Err(ProviderError::UnsupportedCapability);
        }
        let model = turn
            .model_id()
            .strip_prefix(api.prefix())
            .filter(|id| match api {
                ChatApi::Gemini => crate::valid_gemini_model(id),
                ChatApi::OpenRouter => valid_openrouter_model(id),
                _ => valid_model_id(id),
            })
            .ok_or(ProviderError::UnsupportedModel)?;
        Ok(Self {
            api,
            generation: generation.clone(),
            model: model.to_owned(),
            user: turn.user().to_owned(),
        })
    }

    /// Run on a worker thread. The sink must serialize events into the owning
    /// conversation. Cancellation is cooperative between blocking operations.
    pub fn execute(
        self,
        api_key: &str,
        emit: impl FnMut(&Generation, StreamEvent<'_>) -> Result<(), ChatError>,
    ) -> Result<(), ProviderError> {
        let endpoint = self.api.endpoint(&self.model);
        self.execute_to(&endpoint, true, api_key, emit)
    }

    pub(super) fn execute_to(
        self,
        endpoint: &str,
        https_only: bool,
        api_key: &str,
        mut emit: impl FnMut(&Generation, StreamEvent<'_>) -> Result<(), ChatError>,
    ) -> Result<(), ProviderError> {
        if !self.generation.try_claim_execution() {
            return Err(if self.generation.is_stop_requested() {
                ProviderError::Cancelled
            } else {
                ProviderError::AlreadyStarted
            });
        }
        let result = transport::send(&self, endpoint, https_only, api_key, &mut emit);
        if let Err(error) = result {
            if let Some(failure) = error.failure() {
                if !self.generation.is_stop_requested() {
                    emit(&self.generation, StreamEvent::Failed(failure))
                        .map_err(ProviderError::Sink)?;
                }
            }
        }
        result
    }
}

fn valid_model_id(id: &str) -> bool {
    !id.is_empty()
        && id.len() <= 128
        && id
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.' | b':'))
}

pub fn valid_openrouter_model(id: &str) -> bool {
    if id.len() > 128 {
        return false;
    }
    id.split_once('/').is_some_and(|(owner, model)| {
        !owner.eq_ignore_ascii_case("openrouter")
            && [owner, model].into_iter().all(|part| {
                part.as_bytes()
                    .first()
                    .is_some_and(u8::is_ascii_alphanumeric)
                    && part.bytes().all(|byte| {
                        byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.')
                    })
            })
    })
}
