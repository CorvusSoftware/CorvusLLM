// SPDX-License-Identifier: AGPL-3.0-only

#![cfg(feature = "native")]

use std::fs::{self, DirBuilder};
use std::os::unix::fs::{DirBuilderExt, PermissionsExt};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicU64, Ordering};

use corvus_bridge::model_probe::{verify_registered_local, ProbeError, PROBE_CONTEXT_TOKENS};
use corvus_catalog::{import_gguf, CatalogError};
use corvus_domain::model::{Capability, ExecutionLocation};
use corvus_memory::{CatalogStore, StoredModel};
use corvus_router::{select_model, ExecutionMode, RoutingRequest};
use serde_json::{json, Value};

static NEXT: AtomicU64 = AtomicU64::new(0);
const FIXTURE_HASH: &str = "047bf46455a544931cff6fef14d7910154c56afbc23ab1c5e56a72e69912c04b";

struct Fixture(PathBuf);

impl Fixture {
    fn new() -> Self {
        let path = std::env::temp_dir().join(format!(
            "corvus-probe-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        DirBuilder::new().mode(0o700).create(&path).unwrap();
        DirBuilder::new()
            .mode(0o700)
            .create(path.join("managed"))
            .unwrap();
        Self(path)
    }

    fn database(&self) -> PathBuf {
        self.0.join("catalog.sqlite3")
    }

    fn managed(&self) -> PathBuf {
        self.0.join("managed")
    }

    fn register(&self, source: &Path, hash: &str) -> StoredModel {
        let imported = import_gguf(
            source,
            &self.managed(),
            hash.parse().unwrap(),
            "fixture",
            || false,
        )
        .unwrap();
        let record = StoredModel::Gguf {
            checksum: imported.checksum(),
            bytes: imported.bytes(),
            license: imported.license().into(),
        };
        CatalogStore::open(&self.database())
            .unwrap()
            .register(&record)
            .unwrap();
        record
    }

    fn probe_command(&self, id: &str) -> Command {
        let mut command = Command::new(env!("CARGO_BIN_EXE_corvus-probe"));
        command
            .env_clear()
            .env(
                "LD_LIBRARY_PATH",
                std::env::var_os("CORVUS_LLAMA_LIB_DIR").unwrap(),
            )
            .arg(self.database())
            .arg(self.managed())
            .arg(id);
        command
    }

    fn probe_process(&self, id: &str) -> Value {
        let result = self.probe_command(id).output().unwrap();
        assert!(result.status.success());
        assert!(result.stderr.is_empty());
        serde_json::from_slice(&result.stdout).unwrap()
    }
}

impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn actual_model() -> PathBuf {
    PathBuf::from(std::env::var_os("CORVUS_TEST_GGUF").expect("real GGUF fixture required"))
}

#[test]
fn actual_registered_model_is_routable_only_after_native_probe() {
    let fixture = Fixture::new();
    let record = fixture.register(&actual_model(), FIXTURE_HASH);
    let id = record.id();
    let store = CatalogStore::open(&fixture.database()).unwrap();
    let verified = verify_registered_local(&store, &fixture.managed(), &id).unwrap();
    let model = verified.model();
    assert!(model.available);
    assert_eq!(model.id, id);
    assert_eq!(model.location, ExecutionLocation::Device);
    assert_eq!(model.capabilities, [Capability::Text]);
    assert_eq!(model.max_context_tokens, PROBE_CONTEXT_TOKENS);
    let request = RoutingRequest {
        mode: ExecutionMode::Local,
        allowed_remote_models: &[],
        required_capabilities: &[Capability::Text],
        context_tokens: PROBE_CONTEXT_TOKENS,
        manual_model_id: Some(&id),
    };
    assert!(select_model(std::slice::from_ref(model), &request).is_ok());
    let cloud = RoutingRequest {
        mode: ExecutionMode::Cloud,
        ..request
    };
    assert!(select_model(std::slice::from_ref(model), &cloud).is_err());
    assert_eq!(store.list().unwrap(), [record]);
    assert_eq!(store.preferred().unwrap(), None);
    assert_eq!(
        fixture.probe_process(&id),
        json!({"v":1,"ok":true,"model":id,"context_tokens":512,
            "capability":"text","location":"device"})
    );
}

#[test]
fn unknown_and_remote_registrations_do_not_reach_native_inference() {
    let fixture = Fixture::new();
    let mut store = CatalogStore::open(&fixture.database()).unwrap();
    store
        .register(&StoredModel::OpenAi {
            model_id: "fixture".into(),
        })
        .unwrap();
    assert_eq!(
        verify_registered_local(&store, &fixture.managed(), "openai:fixture").err(),
        Some(ProbeError::NotLocal)
    );
    assert_eq!(
        fixture.probe_process("unknown"),
        json!({"v":1,"ok":false,"error":"not_found"})
    );
    assert_eq!(
        fixture.probe_process("openai:fixture"),
        json!({"v":1,"ok":false,"error":"not_local"})
    );
}

#[test]
fn valid_checksum_without_loadable_weights_is_not_compatibility() {
    let fixture = Fixture::new();
    let source = fixture.0.join("header.gguf");
    let mut bytes = b"GGUF".to_vec();
    bytes.extend_from_slice(&3u32.to_le_bytes());
    bytes.extend_from_slice(&1u64.to_le_bytes());
    bytes.extend_from_slice(&0u64.to_le_bytes());
    bytes.extend_from_slice(b"fixture");
    fs::write(&source, bytes).unwrap();
    let record = fixture.register(
        &source,
        "3a6b887d5a342f16fbfd81b58aa7f01eb23550e665aaf72f7eb368948738b7df",
    );
    // The pinned GGUF parser writes malformed-file diagnostics directly
    // to stderr, bypassing llama_log_set. Production launchers must discard
    // that untrusted stream, not display or persist it.
    let result = fixture
        .probe_command(&record.id())
        .stderr(Stdio::null())
        .output()
        .unwrap();
    assert!(result.status.success());
    assert_eq!(
        serde_json::from_slice::<Value>(&result.stdout).unwrap(),
        json!({"v":1,"ok":false,"error":"native"})
    );
    let store = CatalogStore::open(&fixture.database()).unwrap();
    assert_eq!(store.list().unwrap(), [record]);
    assert_eq!(store.preferred().unwrap(), None);
}

#[test]
fn modified_or_missing_managed_file_is_refused_before_probe() {
    let fixture = Fixture::new();
    let record = fixture.register(&actual_model(), FIXTURE_HASH);
    let path = fixture.managed().join(format!("{FIXTURE_HASH}.gguf"));
    let store = CatalogStore::open(&fixture.database()).unwrap();
    fs::set_permissions(&path, fs::Permissions::from_mode(0o600)).unwrap();
    assert_eq!(
        verify_registered_local(&store, &fixture.managed(), &record.id()).err(),
        Some(ProbeError::Integrity(CatalogError::InvalidPath))
    );
    fs::remove_file(path).unwrap();
    assert_eq!(
        fixture.probe_process(&record.id()),
        json!({"v":1,"ok":false,"error":"integrity"})
    );
}
