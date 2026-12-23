//! One user's access token: cached until it nearly expires, then refreshed
//! once for every caller (`OAuth2.connect`, `tokenExpired`;
//! `OAuth2Module._getAccessToken`).
use std::time::Duration;

use mrv_net::HttpClient;
use tokio::sync::Mutex;
use tokio::time::Instant;

use super::{
    FlowRequest, GrantKey, OAuthError, ScopeSet, TokenSet, TokenStore, granted_scope, refresh,
    token_endpoint,
};
use crate::{AccountEvents, NoEvents, Secret};
use std::sync::Arc;

/// A token counts as expired this long before it does: network delay and
/// clock drift (`OAUTH_GRACE_TIME_MS`).
pub const GRACE: Duration = Duration::from_secs(30);

/// A bearer token for one login. `Debug` never shows it.
#[derive(Clone, Debug)]
pub struct AccessToken(pub Secret);

#[derive(Debug)]
struct Cached {
    token: Secret,
    /// `None` never expires.
    expires_at: Option<Instant>,
}

impl Cached {
    fn new(token: Secret, expires_in: Option<u64>) -> Self {
        let expires_at = expires_in.map(|seconds| Instant::now() + Duration::from_secs(seconds));
        Self { token, expires_at }
    }

    // ANCHOR: expired
    /// Expired, or expiring within [`GRACE`] (`tokenExpired`).
    fn expired(&self) -> bool {
        self.expires_at
            .is_some_and(|expires_at| Instant::now() + GRACE >= expires_at)
    }
    // ANCHOR_END: expired
}

/// Hands out access tokens for one grant. Share it with `Arc`.
pub struct TokenManager {
    key: GrantKey,
    request: FlowRequest,
    /// What this account's logins need; the stored grant must cover it.
    required: ScopeSet,
    http: HttpClient,
    store: TokenStore,
    events: Arc<dyn AccountEvents>,
    cache: Mutex<Option<Cached>>,
}

impl TokenManager {
    /// `request` names the issuer and client; its scope (IMAP and SMTP
    /// together) is what the stored grant must cover.
    #[must_use]
    pub fn new(key: GrantKey, request: FlowRequest, http: HttpClient, store: TokenStore) -> Self {
        let required = request.scope.clone();
        Self {
            key,
            request,
            required,
            http,
            store,
            events: Arc::new(NoEvents),
            cache: Mutex::new(None),
        }
    }

    /// Where `AccountNeedsAuth` goes when the grant stops working.
    #[must_use]
    pub fn with_events(mut self, events: Arc<dyn AccountEvents>) -> Self {
        self.events = events;
        self
    }

    #[must_use]
    pub fn key(&self) -> &GrantKey {
        &self.key
    }

    // ANCHOR: access_token
    /// The cached token, or a fresh one. Concurrent callers wait for one
    /// refresh instead of each starting their own.
    ///
    /// # Errors
    /// `NoGrant` when nothing is stored (the user must sign in),
    /// `InvalidGrant` when the provider refused the stored grant, and the
    /// token and storage errors.
    pub async fn access_token(&self) -> Result<AccessToken, OAuthError> {
        let mut cache = self.cache.lock().await;
        if let Some(cached) = cache.as_ref().filter(|cached| !cached.expired()) {
            return Ok(AccessToken(cached.token.clone()));
        }
        *cache = None;
        let fresh = self.refresh_now().await?;
        let token = fresh.token.clone();
        *cache = Some(fresh);
        Ok(AccessToken(token))
    }
    // ANCHOR_END: access_token

    /// Gets a new access token now, even if the cached one is still good
    /// (refreshing ahead of expiry).
    ///
    /// # Errors
    /// As [`Self::access_token`].
    pub async fn refresh(&self) -> Result<(), OAuthError> {
        let mut cache = self.cache.lock().await;
        *cache = Some(self.refresh_now().await?);
        Ok(())
    }

    /// Forgets the cached token, so the next call refreshes: the server
    /// refused it (`_oAuthRecoveryStep` 1).
    pub async fn invalidate_access_token(&self) {
        *self.cache.lock().await = None;
    }

    /// When the cached token expires, if there is one that does.
    pub async fn expires_at(&self) -> Option<Instant> {
        self.cache
            .lock()
            .await
            .as_ref()
            .and_then(|cached| cached.expires_at)
    }

    /// Takes the tokens from a browser sign-in: saves the refresh token and
    /// caches the access token.
    ///
    /// # Errors
    /// `Keychain` or `Store` when the grant can't be saved.
    pub async fn adopt(&self, tokens: TokenSet) -> Result<(), OAuthError> {
        let mut cache = self.cache.lock().await;
        let refresh_token = tokens.refresh_token.as_ref();
        self.store
            .save(&self.key, refresh_token, &tokens.scope)
            .await?;
        self.store.clear_needs_auth(self.key.account).await?;
        *cache = Some(Cached::new(tokens.access_token, tokens.expires_in));
        Ok(())
    }

    /// Refreshes from the stored grant and saves any rotated token.
    async fn refresh_now(&self) -> Result<Cached, OAuthError> {
        let grant = self.store.load(&self.key, &self.required).await?;
        let grant = grant.ok_or(OAuthError::NoGrant)?;
        let endpoint = token_endpoint(&self.request);
        tracing::debug!(issuer = %self.key.issuer, "refreshing an access token");
        let reply = match refresh(&self.http, endpoint, &grant.refresh_token).await {
            Err(OAuthError::InvalidGrant) => return Err(self.lose_grant().await),
            reply => reply?,
        };
        let granted = granted_scope(&grant.scope, reply.scope.as_ref(), endpoint.url);
        self.store
            .save(&self.key, reply.refresh_token.as_ref(), &granted)
            .await?;
        Ok(Cached::new(reply.access_token, reply.expires_in))
    }
}

impl TokenManager {
    // ANCHOR: lose_grant
    /// The provider refused the grant: forget it, mark the account and tell
    /// the UI once. Later calls find no grant and fail with `NoGrant`, so the
    /// event isn't repeated. Unlike Thunderbird, the browser isn't opened
    /// from here; the UI asks first.
    async fn lose_grant(&self) -> OAuthError {
        let account = self.key.account;
        tracing::info!(issuer = %self.key.issuer, account = account.0, "the grant was refused");
        if let Err(error) = self.store.clear(&self.key).await {
            return error;
        }
        if let Err(error) = self.store.mark_needs_auth(account).await {
            return error;
        }
        self.events.account_needs_auth(account);
        OAuthError::InvalidGrant
    }
    // ANCHOR_END: lose_grant
}

#[cfg(test)]
#[path = "token_manager_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "invalid_grant_tests.rs"]
mod invalid_grant_tests;
