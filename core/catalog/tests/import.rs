// SPDX-License-Identifier: AGPL-3.0-only

#![cfg(unix)]

use std::cell::Cell;
use std::fmt::Write as _;
use std::fs::{self, DirBuilder};
use std::os::unix::fs::{symlink, DirBuilderExt, PermissionsExt};
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};

use corvus_catalog::{import_gguf, verify_managed_gguf, Catalog, CatalogError, Sha256};
use corvus_domain::model::Capability;
use corvus_router::{select_model, ExecutionMode, RoutingRequest};
use ring::digest::{digest, SHA256};

static NEXT: AtomicU64 = AtomicU64::new(0);

struct Fixture(PathBuf);

impl Fixture {
    fn new() -> Self {
        let path = std::env::temp_dir().join(format!(
            "corvus-catalog-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        DirBuilder::new().mode(0o700).create(&path).unwrap();
        Self(path)
    }

    fn input(&self, bytes: &[u8]) -> PathBuf {
        let path = self.0.join("source.gguf");
        fs::write(&path, bytes).unwrap();
        path
    }

    fn empty_managed(&self) -> PathBuf {
        let path = self.0.join("managed");
        DirBuilder::new().mode(0o700).create(&path).unwrap();
        path
    }
}

impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

// Synthetic header, not a loadable model. Tests import checks only.
fn header() -> Vec<u8> {
    let mut bytes = b"GGUF".to_vec();
    bytes.extend_from_slice(&3u32.to_le_bytes());
    bytes.extend_from_slice(&1u64.to_le_bytes());
    bytes.extend_from_slice(&0u64.to_le_bytes());
    bytes.extend_from_slice(b"fixture");
    bytes
}

fn checksum(bytes: &[u8]) -> Sha256 {
    let mut text = String::with_capacity(64);
    for byte in digest(&SHA256, bytes).as_ref() {
        write!(&mut text, "{byte:02x}").unwrap();
    }
    text.parse().unwrap()
}

#[test]
fn import_copies_exact_bytes_and_never_overwrites() {
    let fixture = Fixture::new();
    let bytes = header();
    let source = fixture.input(&bytes);
    let directory = fixture.empty_managed();
    let expected = checksum(&bytes);
    let imported = import_gguf(&source, &directory, expected, "fixture only", || false).unwrap();
    assert_eq!(fs::read(imported.path()).unwrap(), bytes);
    assert_eq!(imported.bytes(), bytes.len() as u64);
    assert_eq!(imported.checksum(), expected);
    assert_eq!(imported.license(), "fixture only");
    assert_eq!(
        fs::metadata(imported.path()).unwrap().permissions().mode() & 0o777,
        0o400
    );
    assert_eq!(
        import_gguf(&source, &directory, expected, "fixture only", || false).err(),
        Some(CatalogError::AlreadyExists)
    );
    assert_eq!(fs::read_dir(&directory).unwrap().count(), 1);
    let mut catalog = Catalog::default();
    let id = catalog.register_local(imported).unwrap();
    assert_eq!(id, format!("gguf:{expected}"));
    let request = RoutingRequest {
        mode: ExecutionMode::Local,
        allowed_remote_models: &[],
        required_capabilities: &[Capability::Text],
        context_tokens: 128,
        manual_model_id: Some(&id),
    };
    assert!(select_model(&catalog.routing_models(), &request).is_err());
    assert_eq!(
        catalog.record_verified_text(&id, 4097),
        Err(CatalogError::InvalidContext)
    );
}

#[test]
fn mismatch_invalid_header_and_cancel_remove_temporary_files() {
    let fixture = Fixture::new();
    let bytes = header();
    let source = fixture.input(&bytes);
    let directory = fixture.empty_managed();
    assert_eq!(
        import_gguf(&source, &directory, checksum(b"other"), "fixture", || false).err(),
        Some(CatalogError::ChecksumMismatch)
    );
    let checks = Cell::new(0);
    let cancelled = || {
        checks.set(checks.get() + 1);
        checks.get() >= 2
    };
    assert_eq!(
        import_gguf(&source, &directory, checksum(&bytes), "fixture", cancelled).err(),
        Some(CatalogError::Cancelled)
    );
    let mut invalid = bytes;
    invalid[0] = b'X';
    fs::write(&source, &invalid).unwrap();
    assert_eq!(
        import_gguf(&source, &directory, checksum(&invalid), "fixture", || false).err(),
        Some(CatalogError::InvalidHeader)
    );
    assert_eq!(fs::read_dir(&directory).unwrap().count(), 0);
}

#[test]
fn rejects_symlink_public_directory_and_missing_license() {
    let fixture = Fixture::new();
    let bytes = header();
    let source = fixture.input(&bytes);
    let directory = fixture.empty_managed();
    let expected = checksum(&bytes);
    let link = fixture.0.join("link.gguf");
    symlink(&source, &link).unwrap();
    assert_eq!(
        import_gguf(&link, &directory, expected, "fixture", || false).err(),
        Some(CatalogError::InvalidPath)
    );
    assert_eq!(
        import_gguf(&source, &directory, expected, "", || false).err(),
        Some(CatalogError::InvalidLicense)
    );
    fs::set_permissions(&directory, fs::Permissions::from_mode(0o755)).unwrap();
    assert_eq!(
        import_gguf(&source, &directory, expected, "fixture", || false).err(),
        Some(CatalogError::InvalidPath)
    );
}

#[test]
fn imports_real_pinned_gguf_fixture() {
    let Some(path) = std::env::var_os("CORVUS_TEST_GGUF") else {
        assert_ne!(
            std::env::var("CORVUS_REQUIRE_CATALOG_FIXTURE").as_deref(),
            Ok("1")
        );
        return;
    };
    let fixture = Fixture::new();
    let directory = fixture.empty_managed();
    let expected = "047bf46455a544931cff6fef14d7910154c56afbc23ab1c5e56a72e69912c04b"
        .parse()
        .unwrap();
    let imported = import_gguf(
        &PathBuf::from(path),
        &directory,
        expected,
        "TinyStories fixture; upstream terms documented",
        || false,
    )
    .unwrap();
    assert_eq!(imported.checksum(), expected);
    assert!(imported.bytes() > 24);
    let restored = verify_managed_gguf(
        &directory,
        expected,
        imported.bytes(),
        imported.license(),
        || false,
    )
    .unwrap();
    let mut catalog = Catalog::default();
    catalog.register_local(restored).unwrap();
    assert!(!catalog.entries()[0].model().available);
}

#[test]
fn managed_recheck_refuses_tampering_links_and_cancellation() {
    let fixture = Fixture::new();
    let bytes = header();
    let source = fixture.input(&bytes);
    let directory = fixture.empty_managed();
    let expected = checksum(&bytes);
    let imported = import_gguf(&source, &directory, expected, "fixture", || false).unwrap();
    let recheck =
        || verify_managed_gguf(&directory, expected, imported.bytes(), "fixture", || false);
    assert_eq!(recheck().unwrap().checksum(), expected);
    assert_eq!(
        verify_managed_gguf(&directory, expected, imported.bytes(), "fixture", || true).err(),
        Some(CatalogError::Cancelled)
    );
    let link = directory.join("second-link.gguf");
    fs::hard_link(imported.path(), &link).unwrap();
    assert_eq!(recheck().err(), Some(CatalogError::InvalidPath));
    fs::remove_file(link).unwrap();
    fs::set_permissions(imported.path(), fs::Permissions::from_mode(0o600)).unwrap();
    assert_eq!(recheck().err(), Some(CatalogError::InvalidPath));
    let mut modified = bytes;
    *modified.last_mut().unwrap() ^= 1;
    fs::write(imported.path(), modified).unwrap();
    fs::set_permissions(imported.path(), fs::Permissions::from_mode(0o400)).unwrap();
    assert_eq!(recheck().err(), Some(CatalogError::ChecksumMismatch));
    fs::remove_file(imported.path()).unwrap();
    assert_eq!(recheck().err(), Some(CatalogError::InvalidPath));
    symlink(source, imported.path()).unwrap();
    assert_eq!(recheck().err(), Some(CatalogError::InvalidPath));
}
