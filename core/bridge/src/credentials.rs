// SPDX-License-Identifier: AGPL-3.0-only

//! Local management protocol; deliberately has no read/export operation.

use std::io::Read;

use corvus_security::{valid_api_key, CredentialVault, Provider, VaultError};
use serde_json::{json, Value};

const MAX_REQUEST: usize = 32 * 1024;

pub fn execute(input: impl Read, vault: &impl CredentialVault) -> Result<(), VaultError> {
    let mut bytes = Vec::new();
    let result = input
        .take((MAX_REQUEST + 1) as u64)
        .read_to_end(&mut bytes);
    if result.is_err() || bytes.len() > MAX_REQUEST {
        bytes.fill(0);
        return Err(VaultError::InvalidCredential);
    }
    let decoded = serde_json::from_slice::<Value>(&bytes);
    bytes.fill(0);
    let value = decoded.map_err(|_| VaultError::InvalidCredential)?;
    let object = value.as_object().ok_or(VaultError::InvalidCredential)?;
    if object.get("v") != Some(&json!(1)) || object.get("confirmed") != Some(&json!(true)) {
        return Err(VaultError::InvalidCredential);
    }
    let provider = object
        .get("provider")
        .and_then(Value::as_str)
        .and_then(Provider::parse)
        .ok_or(VaultError::InvalidCredential)?;
    match (object.get("op").and_then(Value::as_str), object.len()) {
        (Some("save"), 5) => {
            let key = object
                .get("key")
                .and_then(Value::as_str)
                .filter(|key| valid_api_key(key))
                .ok_or(VaultError::InvalidCredential)?;
            vault.save(provider, key)
        }
        (Some("delete"), 4) => vault.delete(provider),
        _ => Err(VaultError::InvalidCredential),
    }
}

pub fn response(result: Result<(), VaultError>) -> Value {
    match result {
        Ok(()) => json!({"v":1,"ok":true}),
        Err(error) => {
            let code = match error {
                VaultError::InvalidCredential => "invalid",
                VaultError::Missing => "missing",
                VaultError::Unsupported | VaultError::Unavailable => "unavailable",
            };
            json!({"v":1,"ok":false,"error":code})
        }
    }
}
