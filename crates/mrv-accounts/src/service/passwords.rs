use std::sync::Arc;

use mrv_store::{ServerRow, get_server, set_credential_ref};
use mrv_types::ServerId;

use super::AccountService;
use crate::{AccountsError, CredentialError, CredentialKey, Secret};

impl AccountService {
    // ANCHOR: set_password
    /// Saves a server's password in the keychain, then records the entry's
    /// name in `servers.credential_ref`. The database never sees the secret.
    ///
    /// # Errors
    ///
    /// [`AccountsError::UnknownServer`], [`AccountsError::Credentials`] if the
    /// keychain is unavailable (nothing is recorded then), or
    /// [`AccountsError::Store`].
    pub async fn set_password(
        &self,
        server_id: ServerId,
        secret: Secret,
    ) -> Result<(), AccountsError> {
        let server = self.server(server_id).await?;
        let key = key_for(&server);
        let credentials = Arc::clone(&self.credentials);
        let entry = key.clone();
        keychain(move || credentials.set(&entry, &secret)).await?;
        let credential_ref = key.as_ref_str().to_owned();
        self.store
            .writer()
            .write(move |tx| set_credential_ref(tx, server_id, Some(&credential_ref)))
            .await?;
        tracing::info!(
            server = server_id.0,
            credential_ref = key.as_ref_str(),
            "saved a password in the keychain"
        );
        Ok(())
    }
    // ANCHOR_END: set_password

    /// The server's saved password, or `None` if none was saved or the
    /// keychain entry is gone.
    ///
    /// # Errors
    ///
    /// [`AccountsError::UnknownServer`], [`AccountsError::Credentials`] or
    /// [`AccountsError::Store`].
    pub async fn password_for(&self, server_id: ServerId) -> Result<Option<Secret>, AccountsError> {
        let server = self.server(server_id).await?;
        let Some(credential_ref) = server.credential_ref else {
            return Ok(None);
        };
        let key = CredentialKey::from_ref(&credential_ref);
        let credentials = Arc::clone(&self.credentials);
        Ok(keychain(move || credentials.get(&key)).await?)
    }

    async fn server(&self, id: ServerId) -> Result<ServerRow, AccountsError> {
        self.store
            .readers()
            .read(move |conn| get_server(conn, id))
            .await?
            .ok_or(AccountsError::UnknownServer(id))
    }
}

/// The keychain entry for a server: protocol, username, host and port.
pub(super) fn key_for(server: &ServerRow) -> CredentialKey {
    let username = server.username.as_deref().unwrap_or_default();
    CredentialKey::for_server(server.protocol, username, &server.host, server.port)
}

/// Runs a blocking keychain call off the async threads.
async fn keychain<T, F>(call: F) -> Result<T, CredentialError>
where
    T: Send + 'static,
    F: FnOnce() -> Result<T, CredentialError> + Send + 'static,
{
    tokio::task::spawn_blocking(call)
        .await
        .map_err(|error| CredentialError::Failed(format!("the keychain call stopped: {error}")))?
}
