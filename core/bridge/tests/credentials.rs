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
    let request = read_cloud_request_with_vault(stored_request().to_string().as_bytes(), |provider| {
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
}
