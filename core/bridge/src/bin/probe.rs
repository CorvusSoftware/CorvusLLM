// SPDX-License-Identifier: AGPL-3.0-only

use std::io::{self, Write};
use std::path::Path;
use std::process::ExitCode;

use corvus_bridge::model_probe::{verify_registered_local, ProbeError};
use corvus_memory::CatalogStore;
use serde_json::{json, Value};

fn response() -> Value {
    let mut arguments = std::env::args_os().skip(1);
    let (Some(database), Some(directory), Some(id), None) = (
        arguments.next(),
        arguments.next(),
        arguments.next(),
        arguments.next(),
    ) else {
        return failure("invalid");
    };
    let Some(id) = id.to_str().filter(|id| id.len() <= 135) else {
        return failure("invalid");
    };
    let Ok(store) = CatalogStore::open(Path::new(&database)) else {
        return failure("storage");
    };
    match verify_registered_local(&store, Path::new(&directory), id) {
        Ok(verified) => json!({
            "v": 1,
            "ok": true,
            "model": verified.model().id,
            "context_tokens": verified.model().max_context_tokens,
            "capability": "text",
            "location": "device"
        }),
        Err(error) => failure(match error {
            ProbeError::NotFound => "not_found",
            ProbeError::NotLocal => "not_local",
            ProbeError::Storage(_) => "storage",
            ProbeError::Integrity(_) => "integrity",
            _ => "native",
        }),
    }
}

fn failure(code: &str) -> Value {
    json!({"v": 1, "ok": false, "error": code})
}

fn main() -> ExitCode {
    let mut output = io::stdout().lock();
    match serde_json::to_writer(&mut output, &response())
        .map_err(io::Error::other)
        .and_then(|()| output.write_all(b"\n"))
    {
        Ok(()) => ExitCode::SUCCESS,
        Err(_) => ExitCode::FAILURE,
    }
}
