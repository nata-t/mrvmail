//! The account's `TokenManager` (Phase 7) as the IMAP client's token source.
use std::sync::Arc;

use mrv_accounts::{OAuthError, TokenManager};
use mrv_imap::{AccessTokens, ImapError};
use zeroize::Zeroizing;

/// Access tokens from the account's manager, refreshed as needed.
pub struct OAuthTokens(pub Arc<TokenManager>);

#[async_trait::async_trait]
impl AccessTokens for OAuthTokens {
    /// A token, or `Auth` when no grant is left: the manager has already
    /// marked the account as needing a sign-in (7.3.4).
    async fn access_token(&self) -> Result<Zeroizing<String>, ImapError> {
        match self.0.access_token().await {
            Ok(token) => Ok(Zeroizing::new(token.0.expose().to_owned())),
            Err(OAuthError::InvalidGrant | OAuthError::NoGrant) => Err(ImapError::Auth),
            Err(error) => {
                tracing::warn!(%error, "no access token for the IMAP login");
                Err(ImapError::Auth)
            }
        }
    }

    async fn invalidate(&self) {
        self.0.invalidate_access_token().await;
    }
}
