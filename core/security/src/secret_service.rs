// SPDX-License-Identifier: AGPL-3.0-only

use keyring::{Entry, Error};

use crate::{local_bus_address, valid_api_key, CredentialVault, Provider, SystemVault, VaultError};

const SERVICE: &str = "org.corvussoftware.corvusllm.api";

fn map_error(error: Error) -> VaultError {
    match error {
        Error::NoEntry => VaultError::Missing,
        _ => VaultError::Unavailable,
    }
}

fn entry(provider: Provider) -> Result<Entry, VaultError> {
    let bus = std::env::var("DBUS_SESSION_BUS_ADDRESS").map_err(|_| VaultError::Unavailable)?;
    if !local_bus_address(&bus) {
        return Err(VaultError::Unavailable);
    }
    // The pinned Linux dependency enables only sync-secret-service (not mock
    // or kernel keyutils); errors must never trigger another storage backend.
    Entry::new(SERVICE, provider.id()).map_err(map_error)
}

impl CredentialVault for SystemVault {
    fn save(&self, provider: Provider, secret: &str) -> Result<(), VaultError> {
        if !valid_api_key(secret) {
            return Err(VaultError::InvalidCredential);
        }
        entry(provider)?.set_password(secret).map_err(map_error)
    }

    fn load(&self, provider: Provider) -> Result<String, VaultError> {
        let secret = entry(provider)?.get_password().map_err(map_error)?;
        if !valid_api_key(&secret) {
            return Err(VaultError::InvalidCredential);
        }
        Ok(secret)
    }

    fn delete(&self, provider: Provider) -> Result<(), VaultError> {
        match entry(provider)?.delete_credential() {
            Ok(()) | Err(Error::NoEntry) => Ok(()),
            Err(error) => Err(map_error(error)),
        }
    }
}
