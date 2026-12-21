use std::sync::{Arc, Mutex, PoisonError};

use keyring_core::{CredentialStore as Backend, Entry, Error as KeyringError};

use super::{CredentialError, CredentialKey, CredentialStore, Secret};

// ANCHOR: keyring_store
/// The system keychain through the Secret Service D-Bus API (GNOME Keyring or
/// `KWallet`). It connects on first use, not at startup, so the app opens
/// without a keychain and only password logins fail until one runs.
#[derive(Default)]
pub struct KeyringStore {
    backend: Mutex<Option<Arc<Backend>>>,
}
// ANCHOR_END: keyring_store

impl KeyringStore {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// The connection, made now if there was none or the last try failed.
    fn backend(&self) -> Result<Arc<Backend>, CredentialError> {
        let mut slot = self.backend.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(backend) = slot.as_ref() {
            return Ok(Arc::clone(backend));
        }
        let backend: Arc<Backend> =
            zbus_secret_service_keyring_store::Store::new().map_err(credential_error)?;
        *slot = Some(Arc::clone(&backend));
        Ok(backend)
    }

    fn entry(&self, key: &CredentialKey) -> Result<Entry, CredentialError> {
        Entry::new_in_store(&self.backend()?, key.service, &key.user).map_err(credential_error)
    }
}

impl CredentialStore for KeyringStore {
    fn get(&self, key: &CredentialKey) -> Result<Option<Secret>, CredentialError> {
        match self.entry(key)?.get_password() {
            Ok(password) => Ok(Some(Secret::new(password))),
            Err(KeyringError::NoEntry) => Ok(None),
            Err(error) => Err(credential_error(error)),
        }
    }

    fn set(&self, key: &CredentialKey, secret: &Secret) -> Result<(), CredentialError> {
        self.entry(key)?
            .set_password(secret.expose())
            .map_err(credential_error)
    }

    fn delete(&self, key: &CredentialKey) -> Result<bool, CredentialError> {
        match self.entry(key)?.delete_credential() {
            Ok(()) => Ok(true),
            Err(KeyringError::NoEntry) => Ok(false),
            Err(error) => Err(credential_error(error)),
        }
    }
}

// ANCHOR: credential_error
/// A keychain that can't be reached or stays locked is `Unavailable`; there
/// is no plaintext fallback (decision 0020). Anything else is `Failed`. The
/// messages come from the keychain library and never carry the secret.
fn credential_error(error: KeyringError) -> CredentialError {
    match error {
        KeyringError::PlatformFailure(_) | KeyringError::NoStorageAccess(_) => {
            CredentialError::Unavailable(error.to_string())
        }
        other => CredentialError::Failed(other.to_string()),
    }
}
// ANCHOR_END: credential_error

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn locked_or_missing_keychains_are_unavailable() {
        let platform = KeyringError::NoStorageAccess("collection is locked".into());
        assert!(matches!(
            credential_error(platform),
            CredentialError::Unavailable(_)
        ));
        let failure = KeyringError::PlatformFailure("no D-Bus session".into());
        assert!(matches!(
            credential_error(failure),
            CredentialError::Unavailable(_)
        ));
    }

    #[test]
    fn other_errors_fail_without_the_raw_bytes() {
        let error = credential_error(KeyringError::BadEncoding(b"hunter2\xff".to_vec()));
        assert!(matches!(error, CredentialError::Failed(_)));
        assert!(!error.to_string().contains("hunter2"));
    }
}
