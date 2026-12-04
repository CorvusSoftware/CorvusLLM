// SPDX-License-Identifier: AGPL-3.0-only

use std::fmt::Write as _;
use std::fs::{self, File, OpenOptions};
use std::io::{ErrorKind, Read, Write};
use std::os::unix::fs::{OpenOptionsExt, PermissionsExt};
use std::path::{Path, PathBuf};

use ring::digest::{Context, SHA256};
use ring::rand::{SecureRandom, SystemRandom};

use crate::gguf::validate_header;
use crate::{CatalogError, ImportedGguf, Sha256};

pub(crate) const MAX_MODEL_BYTES: u64 = 8 * 1024 * 1024 * 1024;

/// Copy into a trusted, existing private directory, checking the expected
/// digest during the copy. Never overwrite an existing content-addressed file.
/// Source and directory ancestors must be trusted and stable during import.
pub fn import_gguf(
    source: &Path,
    directory: &Path,
    expected: Sha256,
    license: &str,
    cancelled: impl Fn() -> bool,
) -> Result<ImportedGguf, CatalogError> {
    if license.trim().is_empty() || license.len() > 512 {
        return Err(CatalogError::InvalidLicense);
    }
    validate_paths(source, directory)?;
    if cancelled() {
        return Err(CatalogError::Cancelled);
    }
    let mut input = File::open(source)?;
    let metadata = input.metadata()?;
    if !metadata.is_file() || !(24..=MAX_MODEL_BYTES).contains(&metadata.len()) {
        return Err(CatalogError::SizeLimit);
    }
    let destination = directory.join(format!("{expected}.gguf"));
    let (temporary, mut output) = Temporary::create(directory)?;
    let (actual, bytes) = copy_checked(&mut input, &mut output, &cancelled)?;
    if actual != expected {
        return Err(CatalogError::ChecksumMismatch);
    }
    if cancelled() {
        return Err(CatalogError::Cancelled);
    }
    output.set_permissions(fs::Permissions::from_mode(0o400))?;
    output.sync_all()?;
    drop(output);
    if cancelled() {
        return Err(CatalogError::Cancelled);
    }
    fs::hard_link(&temporary.0, &destination).map_err(|error| {
        if error.kind() == ErrorKind::AlreadyExists {
            CatalogError::AlreadyExists
        } else {
            CatalogError::Io
        }
    })?;
    Ok(ImportedGguf {
        path: destination,
        checksum: actual,
        bytes,
        license: license.to_owned(),
    })
}

fn validate_paths(source: &Path, directory: &Path) -> Result<(), CatalogError> {
    if !source.is_absolute()
        || !directory.is_absolute()
        || source.extension().and_then(|value| value.to_str()) != Some("gguf")
    {
        return Err(CatalogError::InvalidPath);
    }
    let source = fs::symlink_metadata(source).map_err(|_| CatalogError::InvalidPath)?;
    let directory = fs::symlink_metadata(directory).map_err(|_| CatalogError::InvalidPath)?;
    if !source.is_file() || !directory.is_dir() || directory.permissions().mode() & 0o077 != 0 {
        return Err(CatalogError::InvalidPath);
    }
    Ok(())
}

pub(crate) fn copy_checked(
    input: &mut File,
    output: &mut impl Write,
    cancelled: &impl Fn() -> bool,
) -> Result<(Sha256, u64), CatalogError> {
    let mut header = [0; 24];
    input
        .read_exact(&mut header)
        .map_err(|_| CatalogError::InvalidHeader)?;
    validate_header(&header)?;
    let mut digest = Context::new(&SHA256);
    digest.update(&header);
    output.write_all(&header)?;
    let mut bytes = 24;
    let mut buffer = vec![0; 64 * 1024];
    loop {
        if cancelled() {
            return Err(CatalogError::Cancelled);
        }
        let count = input.read(&mut buffer)?;
        if count == 0 {
            break;
        }
        bytes += count as u64;
        if bytes > MAX_MODEL_BYTES {
            return Err(CatalogError::SizeLimit);
        }
        digest.update(&buffer[..count]);
        output.write_all(&buffer[..count])?;
    }
    Ok((Sha256::from_bytes(digest.finish().as_ref()), bytes))
}

struct Temporary(PathBuf);

impl Temporary {
    fn create(directory: &Path) -> Result<(Self, File), CatalogError> {
        let mut random = [0; 16];
        SystemRandom::new()
            .fill(&mut random)
            .map_err(|_| CatalogError::Io)?;
        let mut name = String::with_capacity(random.len() * 2);
        for byte in random {
            write!(&mut name, "{byte:02x}").map_err(|_| CatalogError::Io)?;
        }
        let path = directory.join(format!(".import-{name}"));
        let file = OpenOptions::new()
            .write(true)
            .create_new(true)
            .mode(0o600)
            .open(&path)?;
        Ok((Self(path), file))
    }
}

impl Drop for Temporary {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.0);
    }
}
