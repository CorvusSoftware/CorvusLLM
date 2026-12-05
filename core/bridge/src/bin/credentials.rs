// SPDX-License-Identifier: AGPL-3.0-only

use std::io::{self, Write};
use std::process::ExitCode;

use corvus_bridge::credentials::{execute, response};
use corvus_security::{SystemVault, VaultError};

fn main() -> ExitCode {
    let result = if std::env::args_os().len() == 1 {
        execute(io::stdin().lock(), &SystemVault)
    } else {
        Err(VaultError::InvalidCredential)
    };
    let mut output = io::stdout().lock();
    match serde_json::to_writer(&mut output, &response(result))
        .map_err(io::Error::other)
        .and_then(|()| output.write_all(b"\n"))
    {
        Ok(()) => ExitCode::SUCCESS,
        Err(_) => ExitCode::FAILURE,
    }
}
