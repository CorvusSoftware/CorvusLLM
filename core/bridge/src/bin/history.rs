// SPDX-License-Identifier: AGPL-3.0-only

use std::io::{self, Write};
use std::path::Path;
use std::process::ExitCode;

use corvus_bridge::history::{dispatch, read_request, response};
use corvus_memory::{HistoryStore, StoreError};
use serde_json::Value;

fn run() -> Result<Value, StoreError> {
    let mut arguments = std::env::args_os().skip(1);
    let path = match (arguments.next(), arguments.next()) {
        (Some(path), None) => path,
        _ => return Err(StoreError::InvalidInput),
    };
    let request = read_request(io::stdin().lock())?;
    let mut store = HistoryStore::open(Path::new(&path))?;
    dispatch(&mut store, &request)
}

fn main() -> ExitCode {
    match response(run()).and_then(|bytes| io::stdout().lock().write_all(&bytes)) {
        Ok(()) => ExitCode::SUCCESS,
        Err(_) => ExitCode::FAILURE,
    }
}
