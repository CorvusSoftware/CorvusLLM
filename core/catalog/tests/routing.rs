// SPDX-License-Identifier: AGPL-3.0-only

use corvus_catalog::{Catalog, CatalogError, Sha256};
use corvus_domain::model::Capability;
use corvus_router::{select_model, ExecutionMode, RoutingError, RoutingRequest};

fn request() -> RoutingRequest<'static> {
    RoutingRequest {
        mode: ExecutionMode::Cloud,
        allowed_remote_models: &["openai:fixture"],
        required_capabilities: &[Capability::Text],
        context_tokens: 128,
        manual_model_id: Some("openai:fixture"),
    }
}

#[test]
fn registered_remote_model_is_not_routable_until_verified() {
    let mut catalog = Catalog::default();
    let id = catalog.register_openai("fixture").unwrap();
    assert_eq!(id, "openai:fixture");
    assert_eq!(
        select_model(&catalog.routing_models(), &request()).err(),
        Some(RoutingError::ManualModelUnavailable)
    );
    catalog.record_verified_text(&id, 512).unwrap();
    assert!(select_model(&catalog.routing_models(), &request()).is_ok());
    let denied = RoutingRequest {
        allowed_remote_models: &[],
        ..request()
    };
    assert!(select_model(&catalog.routing_models(), &denied).is_err());
    let local = RoutingRequest {
        mode: ExecutionMode::Local,
        ..request()
    };
    assert!(select_model(&catalog.routing_models(), &local).is_err());
    catalog.invalidate(&id).unwrap();
    assert!(select_model(&catalog.routing_models(), &request()).is_err());
}

#[test]
fn catalog_rejects_bad_ids_duplicates_and_invalid_context() {
    let mut catalog = Catalog::default();
    for invalid in ["", "bad id", "https://example.invalid", "../escape"] {
        assert_eq!(
            catalog.register_openai(invalid),
            Err(CatalogError::InvalidId)
        );
    }
    let id = catalog.register_openai("fixture").unwrap();
    assert_eq!(
        catalog.register_openai("fixture"),
        Err(CatalogError::AlreadyExists)
    );
    assert_eq!(
        catalog.record_verified_text(&id, 0),
        Err(CatalogError::InvalidContext)
    );
    assert_eq!(catalog.invalidate("missing"), Err(CatalogError::NotFound));
    assert!(!catalog.entries()[0].model().available);
}

#[test]
fn checksum_parser_is_strict_and_normalizes_case() {
    let text = "AB".repeat(32);
    let digest: Sha256 = text.parse().unwrap();
    assert_eq!(digest.to_string(), text.to_ascii_lowercase());
    assert_eq!(
        "x".repeat(64).parse::<Sha256>(),
        Err(CatalogError::InvalidChecksum)
    );
    assert!("é".repeat(32).parse::<Sha256>().is_err());
    assert!("ab".parse::<Sha256>().is_err());
}

#[test]
fn catalog_has_a_fixed_capacity() {
    let mut catalog = Catalog::default();
    for index in 0..256 {
        catalog
            .register_openai(&format!("fixture-{index}"))
            .unwrap();
    }
    assert_eq!(
        catalog.register_openai("extra"),
        Err(CatalogError::Capacity)
    );
}
