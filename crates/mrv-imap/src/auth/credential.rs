use mrv_types::AuthMethod;
use zeroize::Zeroizing;

use crate::ImapError;

/// Where `OAuth2` access tokens come from. The account's `TokenManager`
/// (Phase 7) implements it in `mrv-sync`, so this crate never needs the
/// store or the keychain.
#[async_trait::async_trait]
pub trait AccessTokens: Send + Sync {
    /// A token that should still be valid, refreshed if needed.
    ///
    /// # Errors
    ///
    /// [`ImapError::Auth`] when no token can be had, for example after the
    /// grant was revoked.
    async fn access_token(&self) -> Result<Zeroizing<String>, ImapError>;

    /// Forgets the cached token after the server refused it, so the next
    /// [`AccessTokens::access_token`] refreshes.
    async fn invalidate(&self);
}

/// What a login proves itself with.
#[derive(Clone, Copy)]
pub enum Credential<'a> {
    Password(&'a str),
    OAuth(&'a dyn AccessTokens),
}

impl std::fmt::Debug for Credential<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Password(_) => f.write_str("Credential::Password(***)"),
            Self::OAuth(_) => f.write_str("Credential::OAuth"),
        }
    }
}

/// One account's login on one server.
#[derive(Debug, Clone, Copy)]
pub struct Login<'a> {
    pub username: &'a str,
    pub auth: AuthMethod,
    pub credential: Credential<'a>,
}
