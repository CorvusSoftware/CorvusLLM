// SPDX-License-Identifier: AGPL-3.0-only

//! One explicitly authorized text request to the fixed API provider.

use std::io::{self, Read};

use corvus_chat::MAX_INPUT_BYTES;
use corvus_security::{valid_api_key, Provider, VaultError};
use serde_json::Value;

const MAX_REQUEST_BYTES: usize = MAX_INPUT_BYTES * 6 + 8192;

/// No Debug implementation: this envelope contains a secret and private text.
pub struct CloudRequest {
    provider: Provider,
    model: String,
    credential: String,
    prompt: String,
}

impl CloudRequest {
    pub fn provider(&self) -> Provider {
        self.provider
    }

    pub fn model(&self) -> &str {
        &self.model
    }

    pub fn credential(&self) -> &str {
        &self.credential
    }

    pub fn prompt(&self) -> &str {
        &self.prompt
    }
}

fn invalid() -> io::Error {
    io::Error::new(io::ErrorKind::InvalidInput, "invalid cloud request")
}

pub fn read_cloud_request(input: impl Read) -> io::Result<CloudRequest> {
    read_cloud_request_with_vault(input, |_| Err(VaultError::Unavailable))
}

/// Resolve a saved key only after validating the complete consent envelope.
pub fn read_cloud_request_with_vault(
    input: impl Read,
    load: impl FnOnce(Provider) -> Result<String, VaultError>,
) -> io::Result<CloudRequest> {
    let mut bytes = Vec::new();
    let result = input
        .take((MAX_REQUEST_BYTES + 1) as u64)
        .read_to_end(&mut bytes);
    if result.is_err() || bytes.len() > MAX_REQUEST_BYTES {
        bytes.fill(0);
        return Err(invalid());
    }
    let decoded = serde_json::from_slice(&bytes);
    bytes.fill(0);
    let mut value: Value = decoded.map_err(|_| invalid())?;
    let object = value.as_object_mut().ok_or_else(invalid)?;
    // Legacy v1 without a provider is OpenAI only. Explicit provider is
    // required for all other destinations and must be allowlisted.
    let provider = match object.remove("provider") {
        None => Provider::OpenAi,
        Some(Value::String(name)) => Provider::parse(&name).ok_or_else(invalid)?,
        _ => return Err(invalid()),
    };
    if object.len() != 6
        || object.remove("v") != Some(Value::from(1))
        || object.remove("mode") != Some(Value::from("cloud"))
        || object.remove("consent") != Some(Value::Bool(true))
    {
        return Err(invalid());
    }
    let model = take_string(object.remove("model"))?;
    let prompt = take_string(object.remove("prompt"))?;
    let valid_model = match provider {
        Provider::Gemini => corvus_providers::valid_gemini_model(&model),
        Provider::OpenRouter => corvus_providers::valid_openrouter_model(&model),
        _ => {
            !model.is_empty()
                && model.len() <= 128
                && model.bytes().all(|byte| {
                    byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.' | b':')
                })
        }
    };
    if !valid_model || prompt.trim().is_empty() || prompt.len() > MAX_INPUT_BYTES {
        return Err(invalid());
    }
    let credential = match (object.remove("key"), object.remove("credential")) {
        (Some(Value::String(key)), None) => key,
        (None, Some(Value::String(source))) if source == "vault" => {
            load(provider).map_err(|_| invalid())?
        }
        _ => return Err(invalid()),
    };
    if !valid_api_key(&credential) {
        return Err(invalid());
    }
    Ok(CloudRequest {
        provider,
        model,
        credential,
        prompt,
    })
}

fn take_string(value: Option<Value>) -> io::Result<String> {
    match value {
        Some(Value::String(text)) => Ok(text),
        _ => Err(invalid()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn fixture() -> Value {
        json!({
            "v": 1, "mode": "cloud", "consent": true,
            "model": "fixture-model", "key": "fixture-key", "prompt": "Bonjour 世界"
        })
    }

    fn parse(value: &Value) -> io::Result<CloudRequest> {
        read_cloud_request(value.to_string().as_bytes())
    }

    #[test]
    fn exact_authorized_envelope_is_accepted() {
        let request = parse(&fixture()).unwrap();
        assert_eq!(request.model(), "fixture-model");
        assert_eq!(request.credential(), "fixture-key");
        assert_eq!(request.prompt(), "Bonjour 世界");
    }

    #[test]
    fn refuses_missing_or_false_consent_and_local_mode() {
        let mut value = fixture();
        value["consent"] = json!(false);
        assert!(parse(&value).is_err());
        value.as_object_mut().unwrap().remove("consent");
        assert!(parse(&value).is_err());
        value["consent"] = json!(true);
        value["mode"] = json!("local");
        assert!(parse(&value).is_err());
    }

    #[test]
    fn refuses_unknown_fields_and_invalid_values() {
        let mut value = fixture();
        value["endpoint"] = json!("https://example.invalid");
        assert!(parse(&value).is_err());
        for (field, invalid_value) in [
            ("model", json!("model with spaces")),
            ("key", json!("")),
            ("key", json!("bad\nkey")),
            ("prompt", json!(" ")),
            ("prompt", json!("a".repeat(MAX_INPUT_BYTES + 1))),
            ("v", json!(2)),
        ] {
            let mut value = fixture();
            value[field] = invalid_value;
            assert!(parse(&value).is_err());
        }
    }

    #[test]
    fn deepseek_loads_its_own_key_only_after_consent() {
        let mut value = fixture();
        value.as_object_mut().unwrap().remove("key");
        value["credential"] = json!("vault");
        value["provider"] = json!("deepseek");
        let request = read_cloud_request_with_vault(value.to_string().as_bytes(), |provider| {
            assert_eq!(provider, Provider::DeepSeek);
            Ok("deepseek-fixture".into())
        })
        .unwrap();
        assert_eq!(request.provider(), Provider::DeepSeek);
        assert_eq!(request.credential(), "deepseek-fixture");
        value["consent"] = json!(false);
        assert!(
            read_cloud_request_with_vault(value.to_string().as_bytes(), |_| {
                panic!("denied request must not access the vault")
            })
            .is_err()
        );
    }

    #[test]
    fn xai_loads_its_own_key_only_after_consent() {
        let mut value = fixture();
        value.as_object_mut().unwrap().remove("key");
        value["credential"] = json!("vault");
        value["provider"] = json!("xai");
        let request = read_cloud_request_with_vault(value.to_string().as_bytes(), |provider| {
            assert_eq!(provider, Provider::Xai);
            Ok("xai-fixture".into())
        })
        .unwrap();
        assert_eq!(request.provider(), Provider::Xai);
        assert_eq!(request.credential(), "xai-fixture");
        value["consent"] = json!(false);
        assert!(
            read_cloud_request_with_vault(value.to_string().as_bytes(), |_| {
                panic!("denied request must not access the vault")
            })
            .is_err()
        );
    }

    #[test]
    fn openrouter_checks_model_and_consent_before_loading_its_key() {
        let mut value = fixture();
        value.as_object_mut().unwrap().remove("key");
        value["credential"] = json!("vault");
        value["provider"] = json!("openrouter");
        value["model"] = json!("publisher/model");
        let request = read_cloud_request_with_vault(value.to_string().as_bytes(), |provider| {
            assert_eq!(provider, Provider::OpenRouter);
            Ok("openrouter-fixture".into())
        })
        .unwrap();
        assert_eq!(request.provider(), Provider::OpenRouter);
        assert_eq!(request.model(), "publisher/model");
        assert_eq!(request.credential(), "openrouter-fixture");
        for (field, invalid_value) in [
            ("model", json!("openrouter/auto")),
            ("model", json!("publisher/model:online")),
            ("consent", json!(false)),
            ("mode", json!("local")),
        ] {
            let mut denied = value.clone();
            denied[field] = invalid_value;
            assert!(
                read_cloud_request_with_vault(denied.to_string().as_bytes(), |_| {
                    panic!("denied request must not access the vault")
                })
                .is_err()
            );
        }
    }

    #[test]
    fn refuses_oversized_and_non_utf8_input() {
        assert!(read_cloud_request(&[0xFF][..]).is_err());
        let oversized = vec![b' '; MAX_REQUEST_BYTES + 1];
        assert!(read_cloud_request(oversized.as_slice()).is_err());
    }
}
