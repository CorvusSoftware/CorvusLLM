// SPDX-License-Identifier: AGPL-3.0-only

use corvus_domain::model::{Capability, ExecutionLocation, Model};
use corvus_router::{select_model, ExecutionMode, RoutingError, RoutingRequest, SelectionReason};

fn model(id: &str, location: ExecutionLocation) -> Model {
    Model {
        id: id.into(),
        location,
        capabilities: vec![Capability::Text],
        max_context_tokens: 4096,
        available: true,
    }
}

fn request(mode: ExecutionMode) -> RoutingRequest<'static> {
    RoutingRequest {
        mode,
        allowed_remote_models: &[],
        required_capabilities: &[Capability::Text],
        context_tokens: 1024,
        manual_model_id: None,
    }
}

#[test]
fn local_mode_never_selects_remote_even_with_consent() {
    let catalog = [model("api:remote", ExecutionLocation::Remote)];
    let req = RoutingRequest {
        allowed_remote_models: &["api:remote"],
        ..request(ExecutionMode::Local)
    };
    assert_eq!(
        select_model(&catalog, &req),
        Err(RoutingError::NoEligibleModel)
    );
}

#[test]
fn auto_prefers_device_even_when_remote_is_first() {
    let catalog = [
        model("api:remote", ExecutionLocation::Remote),
        model("gguf:local", ExecutionLocation::Device),
    ];
    let req = RoutingRequest {
        allowed_remote_models: &["api:remote"],
        ..request(ExecutionMode::Auto)
    };
    let selected = select_model(&catalog, &req).unwrap();
    assert_eq!(selected.model.id, "gguf:local");
    assert_eq!(selected.reason, SelectionReason::LocalPreferred);
}

#[test]
fn auto_denies_remote_without_exact_model_consent() {
    let catalog = [model("api:remote", ExecutionLocation::Remote)];
    let req = RoutingRequest {
        allowed_remote_models: &["api:other"],
        ..request(ExecutionMode::Auto)
    };
    assert_eq!(
        select_model(&catalog, &req),
        Err(RoutingError::NoEligibleModel)
    );
}

#[test]
fn auto_allows_explicit_remote_when_device_is_unavailable() {
    let mut local = model("gguf:local", ExecutionLocation::Device);
    local.available = false;
    let catalog = [local, model("api:remote", ExecutionLocation::Remote)];
    let req = RoutingRequest {
        allowed_remote_models: &["api:remote"],
        ..request(ExecutionMode::Auto)
    };
    let selected = select_model(&catalog, &req).unwrap();
    assert_eq!(selected.model.id, "api:remote");
    assert_eq!(selected.reason, SelectionReason::RemoteAllowed);
}

#[test]
fn cloud_mode_does_not_authorize_remote_implicitly_or_use_device() {
    let catalog = [
        model("gguf:local", ExecutionLocation::Device),
        model("api:remote", ExecutionLocation::Remote),
    ];
    assert_eq!(
        select_model(&catalog, &request(ExecutionMode::Cloud)),
        Err(RoutingError::NoEligibleModel)
    );
    let req = RoutingRequest {
        allowed_remote_models: &["api:remote"],
        ..request(ExecutionMode::Cloud)
    };
    assert_eq!(select_model(&catalog, &req).unwrap().model.id, "api:remote");
}

#[test]
fn manual_selection_cannot_bypass_privacy() {
    let catalog = [
        model("api:remote", ExecutionLocation::Remote),
        model("gguf:local", ExecutionLocation::Device),
    ];
    let req = RoutingRequest {
        allowed_remote_models: &["api:remote"],
        manual_model_id: Some("api:remote"),
        ..request(ExecutionMode::Local)
    };
    assert_eq!(
        select_model(&catalog, &req),
        Err(RoutingError::ManualModelUnavailable)
    );
}

#[test]
fn unavailable_manual_selection_never_falls_back() {
    let mut unavailable = model("gguf:offline", ExecutionLocation::Device);
    unavailable.available = false;
    let catalog = [unavailable, model("gguf:ready", ExecutionLocation::Device)];
    let req = RoutingRequest {
        manual_model_id: Some("gguf:offline"),
        ..request(ExecutionMode::Auto)
    };
    assert_eq!(
        select_model(&catalog, &req),
        Err(RoutingError::ManualModelUnavailable)
    );
}

#[test]
fn eligible_manual_selection_wins_over_catalog_order() {
    let catalog = [
        model("gguf:first", ExecutionLocation::Device),
        model("gguf:second", ExecutionLocation::Device),
    ];
    let req = RoutingRequest {
        manual_model_id: Some("gguf:second"),
        ..request(ExecutionMode::Local)
    };
    let selected = select_model(&catalog, &req).unwrap();
    assert_eq!(selected.model.id, "gguf:second");
    assert_eq!(selected.reason, SelectionReason::Manual);
}

#[test]
fn filters_context_and_capabilities_before_selecting() {
    let mut short = model("gguf:short", ExecutionLocation::Device);
    short.max_context_tokens = 512;
    short.capabilities.push(Capability::Vision);
    let text = model("gguf:text", ExecutionLocation::Device);
    let mut vision = model("gguf:vision", ExecutionLocation::Device);
    vision.capabilities.push(Capability::Vision);
    let catalog = [short, text, vision];
    let req = RoutingRequest {
        required_capabilities: &[Capability::Text, Capability::Vision],
        ..request(ExecutionMode::Local)
    };
    let selected = select_model(&catalog, &req).unwrap();
    assert_eq!(selected.model.id, "gguf:vision");
    assert_eq!(selected.reason, SelectionReason::LocalOnly);
}

#[test]
fn duplicate_ids_are_rejected_even_across_locations() {
    let catalog = [
        model("duplicate", ExecutionLocation::Device),
        model("duplicate", ExecutionLocation::Remote),
    ];
    assert_eq!(
        select_model(&catalog, &request(ExecutionMode::Auto)),
        Err(RoutingError::InvalidCatalog)
    );
}

#[test]
fn invalid_inputs_and_empty_catalog_fail_explicitly() {
    let req = request(ExecutionMode::Local);
    assert_eq!(select_model(&[], &req), Err(RoutingError::NoEligibleModel));
    let invalid = [model(" ", ExecutionLocation::Device)];
    assert_eq!(
        select_model(&invalid, &req),
        Err(RoutingError::InvalidCatalog)
    );
    let zero = RoutingRequest {
        context_tokens: 0,
        ..req
    };
    assert_eq!(select_model(&[], &zero), Err(RoutingError::InvalidRequest));
}
