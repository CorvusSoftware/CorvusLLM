// SPDX-License-Identifier: AGPL-3.0-only

use std::io::Write;
use std::process::{Command, Stdio};

#[test]
fn actual_worker_refuses_unconsented_request_without_exposing_secret() {
    let mut child = Command::new(env!("CARGO_BIN_EXE_corvus-cloud"))
        .env_clear()
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let envelope = r#"{"v":1,"mode":"cloud","consent":false,"model":"fixture","key":"fixture-secret","prompt":"private fixture"}"#;
    child
        .stdin
        .take()
        .unwrap()
        .write_all(envelope.as_bytes())
        .unwrap();
    let result = child.wait_with_output().unwrap();
    assert!(result.status.success());
    assert_eq!(
        serde_json::from_slice::<serde_json::Value>(&result.stdout).unwrap(),
        serde_json::json!({"v":1,"type":"error"})
    );
    assert!(result.stderr.is_empty());
}
