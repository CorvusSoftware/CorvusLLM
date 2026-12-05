// SPDX-License-Identifier: AGPL-3.0-only

//! Provider-scoped credentials; no file, environment or mock storage fallback.

#[cfg(target_os = "linux")]
mod secret_service;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Provider {
    OpenAi,
    Mistral,
    Anthropic,
    Gemini,
    DeepSeek,
    Xai,
    OpenRouter,
}

impl Provider {
    pub fn parse(name: &str) -> Option<Self> {
        match name {
            "openai" => Some(Self::OpenAi),
            "mistral" => Some(Self::Mistral),
            "anthropic" => Some(Self::Anthropic),
            "gemini" => Some(Self::Gemini),
            "deepseek" => Some(Self::DeepSeek),
            "xai" => Some(Self::Xai),
            "openrouter" => Some(Self::OpenRouter),
            _ => None,
        }
    }

    pub const fn id(self) -> &'static str {
        match self {
            Self::OpenAi => "openai",
            Self::Mistral => "mistral",
            Self::Anthropic => "anthropic",
            Self::Gemini => "gemini",
            Self::DeepSeek => "deepseek",
            Self::Xai => "xai",
            Self::OpenRouter => "openrouter",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VaultError {
    Unsupported,
    Unavailable,
    Missing,
    InvalidCredential,
}

/// A trusted local application service. Saving a credential never grants consent.
pub trait CredentialVault {
    fn save(&self, provider: Provider, secret: &str) -> Result<(), VaultError>;
    fn load(&self, provider: Provider) -> Result<String, VaultError>;
    fn delete(&self, provider: Provider) -> Result<(), VaultError>;
}

pub struct SystemVault;

pub fn valid_api_key(key: &str) -> bool {
    !key.is_empty() && key.len() <= 4096 && key.bytes().all(|byte| byte.is_ascii_graphic())
}

/// Only an explicitly provided local Unix D-Bus address is accepted.
pub fn local_bus_address(value: &str) -> bool {
    (value.starts_with("unix:path=") || value.starts_with("unix:abstract="))
        && value.len() <= 4096
        && !value.contains(';')
        && !value.chars().any(char::is_control)
}

#[cfg(not(target_os = "linux"))]
impl CredentialVault for SystemVault {
    fn save(&self, _: Provider, _: &str) -> Result<(), VaultError> {
        Err(VaultError::Unsupported)
    }

    fn load(&self, _: Provider) -> Result<String, VaultError> {
        Err(VaultError::Unsupported)
    }

    fn delete(&self, _: Provider) -> Result<(), VaultError> {
        Err(VaultError::Unsupported)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn provider_and_key_validation_are_bounded() {
        assert_eq!(Provider::parse("openai"), Some(Provider::OpenAi));
        assert_eq!(Provider::parse("mistral"), Some(Provider::Mistral));
        assert_eq!(Provider::Mistral.id(), "mistral");
        assert_eq!(Provider::parse("anthropic"), Some(Provider::Anthropic));
        assert_eq!(Provider::Anthropic.id(), "anthropic");
        assert_eq!(Provider::parse("gemini"), Some(Provider::Gemini));
        assert_eq!(Provider::Gemini.id(), "gemini");
        assert_eq!(Provider::parse("deepseek"), Some(Provider::DeepSeek));
        assert_eq!(Provider::DeepSeek.id(), "deepseek");
        assert_eq!(Provider::parse("xai"), Some(Provider::Xai));
        assert_eq!(Provider::Xai.id(), "xai");
        assert_eq!(Provider::parse("openrouter"), Some(Provider::OpenRouter));
        assert_eq!(Provider::OpenRouter.id(), "openrouter");
        assert_eq!(Provider::parse("other"), None);
        assert!(valid_api_key("fixture-key"));
        for key in ["", "with space", "bad\nkey", "世界"] {
            assert!(!valid_api_key(key));
        }
        assert!(!valid_api_key(&"a".repeat(4097)));
    }

    #[test]
    fn rejects_nonlocal_or_multiple_bus_addresses() {
        assert!(local_bus_address("unix:path=/run/user/1000/bus"));
        assert!(local_bus_address(
            "unix:abstract=/tmp/dbus-fixture,guid=123"
        ));
        for address in [
            "",
            "tcp:host=localhost",
            "unix:path=/tmp/bus;tcp:host=remote",
            "unix:path=/tmp/bus\n",
            "autolaunch:",
        ] {
            assert!(!local_bus_address(address));
        }
    }
}
