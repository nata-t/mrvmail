use super::CredentialError;

/// Runs a blocking keychain call (a D-Bus round trip) off the async threads.
pub(crate) async fn keychain<T, F>(call: F) -> Result<T, CredentialError>
where
    T: Send + 'static,
    F: FnOnce() -> Result<T, CredentialError> + Send + 'static,
{
    tokio::task::spawn_blocking(call)
        .await
        .map_err(|error| CredentialError::Failed(format!("the keychain call stopped: {error}")))?
}
