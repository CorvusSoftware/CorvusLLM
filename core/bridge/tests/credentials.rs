// SPDX-License-Identifier: AGPL-3.0-only

use std::cell::{Cell, RefCell};
use std::io::Write;
use std::process::{Command, Stdio};

use corvus_bridge::cloud::read_cloud_request_with_vault;
use corvus_bridge::credentials::{execute, response};
#[cfg(target_os = "linux")]
use corvus_security::SystemVault;
use corvus_security::{CredentialVault, Provider, VaultError};
use serde_json::{json, Value};

#[derive(Default)]
struct FixtureVault {
    key: RefCell<Option<String>>,
    calls: Cell<usize>,
}

impl CredentialVault for FixtureVault {
    fn save(&self, _: Provider, secret: &str) -> Result<(), VaultError> {
        self.calls.set(self.calls.get() + 1);
        *self.key.borrow_mut() = Some(secret.to_owned());
        Ok(())
    }

    fn load(&self, _: Provider) -> Result<String, VaultError> {
        self.calls.set(self.calls.get() + 1);
        self.key.borrow().clone().ok_or(VaultError::Missing)
    }

    fn delete(&self, _: Provider) -> Result<(), VaultError> {
        self.calls.set(self.calls.get() + 1);
        *self.key.borrow_mut() = None;
        Ok(())
    }
}

fn save(key: &str) -> Value {
    json!({"v":1,"confirmed":true,"provider":"openai","op":"save","key":key})
}

fn delete() -> Value {
    json!({"v":1,"confirmed":true,"provider":"openai","op":"delete"})
}

fn stored_request() -> Value {
    json!({"v":1,"mode":"cloud","consent":true,"model":"fixture","credential":"vault","prompt":"synthetic"})
}

#[test]
fn management_only_mutates_after_confirmation_and_never_returns_secret() {
    let vault = FixtureVault::default();
    let mut invalid = save("fixture");
    invalid["confirmed"] = json!(false);
    assert!(execute(invalid.to_string().as_bytes(), &vault).is_err());
    invalid = save("fixture");
    invalid["provider"] = json!("unknown");
    assert!(execute(invalid.to_string().as_bytes(), &vault).is_err());
    let mut invalid = delete();
    invalid["op"] = json!("read");
    assert!(execute(invalid.to_string().as_bytes(), &vault).is_err());
    assert!(execute(save("invalid key").to_string().as_bytes(), &vault).is_err());
    assert_eq!(vault.calls.get(), 0);
    for key in ["fixture-first", "fixture-rotated"] {
        assert_eq!(
            response(execute(save(key).to_string().as_bytes(), &vault)),
            json!({"v":1,"ok":true})
        );
        assert_eq!(vault.key.borrow().as_deref(), Some(key));
    }
    assert_eq!(
        response(execute(delete().to_string().as_bytes(), &vault)),
        json!({"v":1,"ok":true})
    );
    assert!(vault.key.borrow().is_none());
}

#[test]
fn saved_key_resolution_is_after_all_consent_and_input_checks() {
    let vault = FixtureVault::default();
    vault.save(Provider::OpenAi, "fixture-key").unwrap();
    vault.calls.set(0);
    for (field, invalid) in [
        ("consent", json!(false)),
        ("mode", json!("local")),
        ("model", json!("invalid model")),
        ("prompt", json!(" ")),
        ("credential", json!("other")),
    ] {
        let mut request = stored_request();
        request[field] = invalid;
        assert!(
            read_cloud_request_with_vault(request.to_string().as_bytes(), |provider| vault
                .load(provider))
            .is_err()
        );
    }
    let mut request = stored_request();
    request["key"] = json!("inline");
    assert!(
        read_cloud_request_with_vault(request.to_string().as_bytes(), |provider| vault
            .load(provider))
        .is_err()
    );
    assert_eq!(vault.calls.get(), 0);
    let request =
        read_cloud_request_with_vault(stored_request().to_string().as_bytes(), |provider| {
            vault.load(provider)
        })
        .unwrap();
    assert_eq!(vault.calls.get(), 1);
    assert_eq!(request.credential(), "fixture-key");
    assert!(
        read_cloud_request_with_vault(stored_request().to_string().as_bytes(), |_| Err(
            VaultError::Unavailable
        ))
        .is_err()
    );
}

fn run_worker(binary: &str, request: &Value, bus: Option<&str>) -> Value {
    let mut command = Command::new(binary);
    command.env_clear();
    if let Some(bus) = bus {
        command.env("DBUS_SESSION_BUS_ADDRESS", bus);
    }
    let mut child = command
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(request.to_string().as_bytes())
        .unwrap();
    let result = child.wait_with_output().unwrap();
    assert!(result.status.success());
    assert!(result.stderr.is_empty());
    serde_json::from_slice(&result.stdout).unwrap()
}

#[test]
fn missing_bus_fails_closed_in_both_real_workers() {
    assert_eq!(
        run_worker(
            env!("CARGO_BIN_EXE_corvus-credentials"),
            &save("fixture-key"),
            None
        ),
        json!({"v":1,"ok":false,"error":"unavailable"})
    );
    assert_eq!(
        run_worker(env!("CARGO_BIN_EXE_corvus-cloud"), &stored_request(), None),
        json!({"v":1,"type":"error"})
    );
}

#[cfg(target_os = "linux")]
#[test]
fn actual_isolated_secret_service_roundtrip() {
    if std::env::var("CORVUS_REQUIRE_VAULT_TEST").as_deref() != Ok("1") {
        return;
    }
    let bus = std::env::var("DBUS_SESSION_BUS_ADDRESS").unwrap();
    let worker = env!("CARGO_BIN_EXE_corvus-credentials");
    let vault = SystemVault;
    assert_eq!(
        vault.load(Provider::OpenAi).err(),
        Some(VaultError::Missing)
    );
    let mut gemini_save = save("gemini-fixture");
    gemini_save["provider"] = json!("gemini");
    assert_eq!(run_worker(worker, &gemini_save, Some(&bus)), json!({"v":1,"ok":true}));
    let mut anthropic_save = save("anthropic-fixture");
    anthropic_save["provider"] = json!("anthropic");
    assert_eq!(
        run_worker(worker, &anthropic_save, Some(&bus)),
        json!({"v":1,"ok":true})
    );
    let mut mistral_save = save("mistral-fixture");
    mistral_save["provider"] = json!("mistral");
    assert_eq!(
        run_worker(worker, &mistral_save, Some(&bus)),
        json!({"v":1,"ok":true})
    );
    for key in ["fixture-first", "fixture-rotated"] {
        assert_eq!(
            run_worker(worker, &save(key), Some(&bus)),
            json!({"v":1,"ok":true})
        );
        let request =
            read_cloud_request_with_vault(stored_request().to_string().as_bytes(), |provider| {
                vault.load(provider)
            })
            .unwrap();
        assert_eq!(request.credential(), key);
    }
    assert_eq!(
        run_worker(worker, &delete(), Some(&bus)),
        json!({"v":1,"ok":true})
    );
    assert_eq!(
        vault.load(Provider::OpenAi).err(),
        Some(VaultError::Missing)
    );
    assert_eq!(
        run_worker(worker, &delete(), Some(&bus)),
        json!({"v":1,"ok":true})
    );
    assert_eq!(
        run_worker(
            env!("CARGO_BIN_EXE_corvus-cloud"),
            &stored_request(),
            Some(&bus)
        ),
        json!({"v":1,"type":"error"})
    );
    assert_anthropic_vault(worker, &bus, &vault);
    gemini::assert_vault(worker, &bus, &vault);
    let mut request = stored_request();
    request["provider"] = json!("mistral");
    let parsed = read_cloud_request_with_vault(request.to_string().as_bytes(), |provider| {
        vault.load(provider)
    })
    .unwrap();
    assert_eq!(parsed.credential(), "mistral-fixture");
    let mut mistral_delete = delete();
    mistral_delete["provider"] = json!("mistral");
    assert_eq!(
        run_worker(worker, &mistral_delete, Some(&bus)),
        json!({"v":1,"ok":true})
    );
    assert_eq!(
        vault.load(Provider::Mistral).err(),
        Some(VaultError::Missing)
    );
}

#[test]
fn explicit_provider_is_validated_before_key_resolution() {
    let mut request = stored_request();
    request["provider"] = json!("mistral");
    let calls = Cell::new(0);
    for invalid in [
        json!("unknown"),
        json!(null),
        json!("https://example.invalid"),
    ] {
        request["provider"] = invalid;
        assert!(
            read_cloud_request_with_vault(request.to_string().as_bytes(), |_| {
                calls.set(calls.get() + 1);
                Ok("fixture".into())
            })
            .is_err()
        );
    }
    assert_eq!(calls.get(), 0);
    request["provider"] = json!("mistral");
    let parsed = read_cloud_request_with_vault(request.to_string().as_bytes(), |provider| {
        assert_eq!(provider, Provider::Mistral);
        calls.set(calls.get() + 1);
        Ok("mistral-fixture".into())
    })
    .unwrap();
    assert_eq!(parsed.provider(), Provider::Mistral);
    assert_eq!(parsed.credential(), "mistral-fixture");
    assert_eq!(calls.get(), 1);
}

#[cfg(target_os = "linux")]
fn assert_anthropic_vault(worker: &str, bus: &str, vault: &SystemVault) {
    let mut request = stored_request();
    request["provider"] = json!("anthropic");
    let parsed = read_cloud_request_with_vault(request.to_string().as_bytes(), |provider| {
        assert_eq!(provider, Provider::Anthropic);
        vault.load(provider)
    })
    .unwrap();
    assert_eq!(parsed.credential(), "anthropic-fixture");
    let mut remove = delete();
    remove["provider"] = json!("anthropic");
    assert_eq!(
        run_worker(worker, &remove, Some(bus)),
        json!({"v":1,"ok":true})
    );
    assert_eq!(
        vault.load(Provider::Anthropic).err(),
        Some(VaultError::Missing)
    );
}

#[test]
fn anthropic_consent_binds_vault_resolution_to_anthropic() {
    let mut request = stored_request();
    request["provider"] = json!("anthropic");
    request["consent"] = json!(false);
    assert!(
        read_cloud_request_with_vault(request.to_string().as_bytes(), |_| panic!(
            "unauthorized vault access"
        ))
        .is_err()
    );
    request["consent"] = json!(true);
    let parsed = read_cloud_request_with_vault(request.to_string().as_bytes(), |provider| {
        assert_eq!(provider, Provider::Anthropic);
        Ok("anthropic-fixture".into())
    })
    .unwrap();
    assert_eq!(parsed.provider(), Provider::Anthropic);
    assert_eq!(parsed.credential(), "anthropic-fixture");
}

mod gemini;
