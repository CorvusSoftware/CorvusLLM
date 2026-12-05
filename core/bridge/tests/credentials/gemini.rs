// SPDX-License-Identifier: AGPL-3.0-only

use super::*;

#[cfg(target_os = "linux")]
pub(super) fn assert_vault(worker: &str, bus: &str, vault: &SystemVault) {
    let mut request = stored_request();
    request["provider"] = json!("gemini");
    let parsed = read_cloud_request_with_vault(request.to_string().as_bytes(), |provider| {
        assert_eq!(provider, Provider::Gemini);
        vault.load(provider)
    }).unwrap();
    assert_eq!(parsed.credential(), "gemini-fixture");
    let mut remove = delete();
    remove["provider"] = json!("gemini");
    assert_eq!(run_worker(worker, &remove, Some(bus)), json!({"v":1,"ok":true}));
    assert_eq!(vault.load(Provider::Gemini).err(), Some(VaultError::Missing));
}

#[test]
fn invalid_gemini_model_or_missing_consent_cannot_read_the_vault() {
    let mut request = stored_request();
    request["provider"] = json!("gemini");
    for id in ["models/fixture", "fixture:generateContent", "..", "fixture?key=x"] {
        request["model"] = json!(id);
        assert!(read_cloud_request_with_vault(request.to_string().as_bytes(), |_| panic!("invalid model read vault")).is_err());
    }
    request["model"] = json!("fixture-2.5");
    request["consent"] = json!(false);
    assert!(read_cloud_request_with_vault(request.to_string().as_bytes(), |_| panic!("unauthorized vault access")).is_err());
    request["consent"] = json!(true);
    let parsed = read_cloud_request_with_vault(request.to_string().as_bytes(), |provider| {
        assert_eq!(provider, Provider::Gemini);
        Ok("gemini-fixture".into())
    }).unwrap();
    assert_eq!(parsed.provider(), Provider::Gemini);
    assert_eq!(parsed.credential(), "gemini-fixture");
}
