// SPDX-License-Identifier: AGPL-3.0-only

//! Explicit local model registrations; no network, credentials or availability.

use std::io::Read;
use std::path::Path;

use corvus_catalog::{import_gguf, CatalogError};
use corvus_memory::{CatalogStore, StoreError, StoredModel};
use serde_json::{json, Map, Value};

const MAX_REQUEST: usize = 16 * 1024;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RequestError {
    Invalid,
    Storage(StoreError),
    Import(CatalogError),
}

impl From<StoreError> for RequestError {
    fn from(error: StoreError) -> Self {
        Self::Storage(error)
    }
}

impl From<CatalogError> for RequestError {
    fn from(error: CatalogError) -> Self {
        Self::Import(error)
    }
}

pub fn read_request(input: impl Read) -> Result<Value, RequestError> {
    let mut bytes = Vec::new();
    input
        .take((MAX_REQUEST + 1) as u64)
        .read_to_end(&mut bytes)
        .map_err(|_| RequestError::Invalid)?;
    if bytes.len() > MAX_REQUEST {
        return Err(RequestError::Invalid);
    }
    serde_json::from_slice(&bytes).map_err(|_| RequestError::Invalid)
}

fn field<'a>(object: &'a Map<String, Value>, name: &str) -> Result<&'a str, RequestError> {
    object
        .get(name)
        .and_then(Value::as_str)
        .ok_or(RequestError::Invalid)
}

pub fn dispatch(
    store: &mut CatalogStore,
    directory: &Path,
    request: &Value,
) -> Result<Value, RequestError> {
    let object = request.as_object().ok_or(RequestError::Invalid)?;
    if object.get("v") != Some(&json!(1)) {
        return Err(RequestError::Invalid);
    }
    match (field(object, "op")?, object.len()) {
        ("list", 2) => {
            let entries: Vec<_> = store.list()?.iter().map(entry).collect();
            Ok(json!({"entries": entries, "preferred": store.preferred()?}))
        }
        ("import", 5) => import(store, directory, object),
        ("prefer", 3) => {
            let id = field(object, "id")?;
            if !id.starts_with("gguf:") {
                return Err(RequestError::Invalid);
            }
            store.set_preferred(Some(id))?;
            Ok(json!({}))
        }
        _ => Err(RequestError::Invalid),
    }
}

fn entry(model: &StoredModel) -> Value {
    match model {
        StoredModel::Gguf { bytes, license, .. } => {
            json!({"id":model.id(),"kind":"gguf","bytes":bytes,"license":license})
        }
        StoredModel::OpenAi { .. } => json!({"id":model.id(),"kind":"openai"}),
    }
}

fn import(
    store: &mut CatalogStore,
    directory: &Path,
    object: &Map<String, Value>,
) -> Result<Value, RequestError> {
    let source = field(object, "path")?;
    if source.len() > 4096 {
        return Err(RequestError::Invalid);
    }
    let checksum = field(object, "checksum")?.parse()?;
    let license = field(object, "license")?;
    let imported = import_gguf(Path::new(source), directory, checksum, license, || false)?;
    let model = StoredModel::Gguf {
        checksum: imported.checksum(),
        bytes: imported.bytes(),
        license: imported.license().to_owned(),
    };
    store.register(&model)?;
    Ok(json!({"id":model.id()}))
}

pub fn response(result: Result<Value, RequestError>) -> Value {
    match result {
        Ok(value) => json!({"v":1,"ok":true,"result":value}),
        Err(error) => {
            let code = match error {
                RequestError::Invalid => "invalid",
                RequestError::Storage(StoreError::Conflict)
                | RequestError::Import(CatalogError::AlreadyExists) => "conflict",
                RequestError::Storage(StoreError::Capacity) => "capacity",
                RequestError::Storage(_) => "storage",
                RequestError::Import(_) => "import",
            };
            json!({"v":1,"ok":false,"error":code})
        }
    }
}
