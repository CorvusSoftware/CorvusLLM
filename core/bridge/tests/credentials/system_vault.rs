// SPDX-License-Identifier: AGPL-3.0-only

use super::*;

pub(super) fn roundtrip() {
    if std::env::var("CORVUS_REQUIRE_VAULT_TEST").as_deref() != Ok("1") {
        return;
    }
    let bus = std::env::var("DBUS_SESSION_BUS_ADDRESS").unwrap();
    let worker = env!("CARGO_BIN_EXE_corvus-credentials");
    let vault = SystemVault;
    for provider in [
        Provider::OpenAi,
        Provider::Mistral,
        Provider::Anthropic,
        Provider::Gemini,
        Provider::DeepSeek,
        Provider::Xai,
        Provider::OpenRouter,
    ] {
        assert_eq!(vault.load(provider).err(), Some(VaultError::Missing));
    }
    let other_providers = [
        (Provider::Mistral, "mistral-fixture"),
        (Provider::Anthropic, "anthropic-fixture"),
        (Provider::Gemini, "gemini-fixture"),
        (Provider::DeepSeek, "deepseek-fixture"),
        (Provider::Xai, "xai-fixture"),
        (Provider::OpenRouter, "openrouter-fixture"),
    ];
    for (provider, key) in other_providers {
        let mut request = save(key);
        request["provider"] = json!(provider.id());
        assert_eq!(
            run_worker(worker, &request, Some(&bus)),
            json!({"v":1,"ok":true})
        );
    }
    assert_openai_rotation(worker, &bus, &vault);
    for (provider, key) in other_providers {
        let mut request = stored_request();
        if provider == Provider::OpenRouter {
            request["model"] = json!("publisher/model");
        }
        request["provider"] = json!(provider.id());
        let parsed = read_cloud_request_with_vault(request.to_string().as_bytes(), |resolved| {
            assert_eq!(resolved, provider);
            vault.load(resolved)
        })
        .unwrap();
        assert_eq!(parsed.credential(), key);
        let mut remove = delete();
        remove["provider"] = json!(provider.id());
        assert_eq!(
            run_worker(worker, &remove, Some(&bus)),
            json!({"v":1,"ok":true})
        );
        assert_eq!(vault.load(provider).err(), Some(VaultError::Missing));
    }
}

fn assert_openai_rotation(worker: &str, bus: &str, vault: &SystemVault) {
    for key in ["fixture-first", "fixture-rotated"] {
        assert_eq!(
            run_worker(worker, &save(key), Some(bus)),
            json!({"v":1,"ok":true})
        );
        let request =
            read_cloud_request_with_vault(stored_request().to_string().as_bytes(), |provider| {
                vault.load(provider)
            })
            .unwrap();
        assert_eq!(request.credential(), key);
    }
    assert_eq!(
        run_worker(worker, &delete(), Some(bus)),
        json!({"v":1,"ok":true})
    );
    assert_eq!(
        vault.load(Provider::OpenAi).err(),
        Some(VaultError::Missing)
    );
    assert_eq!(
        run_worker(worker, &delete(), Some(bus)),
        json!({"v":1,"ok":true})
    );
    assert_eq!(
        run_worker(
            env!("CARGO_BIN_EXE_corvus-cloud"),
            &stored_request(),
            Some(bus)
        ),
        json!({"v":1,"type":"error"})
    );
}
