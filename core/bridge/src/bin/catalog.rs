// SPDX-License-Identifier: AGPL-3.0-only

#[cfg(unix)]
fn main() -> std::process::ExitCode {
    use std::io::{self, Write};
    use std::process::ExitCode;

    let response = corvus_bridge::catalog_protocol::response(run());
    let mut output = io::stdout().lock();
    match serde_json::to_writer(&mut output, &response)
        .map_err(io::Error::other)
        .and_then(|()| output.write_all(b"\n"))
    {
        Ok(()) => ExitCode::SUCCESS,
        Err(_) => ExitCode::FAILURE,
    }
}

#[cfg(unix)]
fn run() -> Result<serde_json::Value, corvus_bridge::catalog_protocol::RequestError> {
    use std::io;
    use std::path::Path;

    use corvus_bridge::catalog_protocol::{dispatch, read_request, RequestError};
    use corvus_memory::CatalogStore;

    let mut arguments = std::env::args_os().skip(1);
    let (Some(database), Some(directory), None) =
        (arguments.next(), arguments.next(), arguments.next())
    else {
        return Err(RequestError::Invalid);
    };
    let request = read_request(io::stdin().lock())?;
    let mut store = CatalogStore::open(Path::new(&database))?;
    dispatch(&mut store, Path::new(&directory), &request)
}

#[cfg(not(unix))]
fn main() -> std::process::ExitCode {
    std::process::ExitCode::FAILURE
}
