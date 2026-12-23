//! The token endpoint: trade a code for tokens (RFC 6749 §4.1.3) or refresh
//! them (§6), and read the answer or the error (§5.1, §5.2)
//! (`OAuth2.requestAccessToken`).
use std::time::Duration;

use mrv_net::HttpClient;
use url::Url;

use super::token_reply::parse_reply;
use super::{AuthCode, OAuthError, PkceVerifier, ScopeSet};
use crate::Secret;

/// How long a token request may take.
pub const TOKEN_TIMEOUT: Duration = Duration::from_secs(30);

/// Where to ask, and as which client.
#[derive(Clone, Copy, Debug)]
pub struct TokenEndpoint<'a> {
    pub url: &'a str,
    pub client_id: &'a str,
    /// Sent only when configured (RFC 6749 §2.3.1 lets an empty one be
    /// left out).
    pub client_secret: Option<&'a Secret>,
}

/// A successful answer. `Debug` never shows the tokens.
#[derive(Clone, Debug)]
pub struct TokenResponse {
    pub access_token: Secret,
    /// Present when the provider issues or rotates one.
    pub refresh_token: Option<Secret>,
    /// Seconds; `None` means the token doesn't expire.
    pub expires_in: Option<u64>,
    /// The granted scope, when the provider says.
    pub scope: Option<ScopeSet>,
}

// ANCHOR: exchange_code
/// Trades the authorization code for tokens; `redirect_uri` must be the one
/// the authorization request used.
///
/// # Errors
/// `InvalidGrant`, `Server` for any other refusal, `Http` when the endpoint
/// can't be reached.
pub async fn exchange_code(
    http: &HttpClient,
    endpoint: TokenEndpoint<'_>,
    code: &AuthCode,
    (verifier, redirect_uri): (&PkceVerifier, &str),
) -> Result<TokenResponse, OAuthError> {
    let grant = [
        ("grant_type", "authorization_code"),
        ("code", code.0.expose()),
        ("redirect_uri", redirect_uri),
        ("code_verifier", verifier.expose()),
    ];
    post(http, endpoint, &grant).await
}
// ANCHOR_END: exchange_code

/// Gets a new access token from a refresh token.
///
/// # Errors
/// As [`exchange_code`]; `InvalidGrant` means the grant was revoked or
/// expired.
pub async fn refresh(
    http: &HttpClient,
    endpoint: TokenEndpoint<'_>,
    refresh_token: &Secret,
) -> Result<TokenResponse, OAuthError> {
    let grant = [
        ("grant_type", "refresh_token"),
        ("refresh_token", refresh_token.expose()),
    ];
    post(http, endpoint, &grant).await
}

async fn post(
    http: &HttpClient,
    endpoint: TokenEndpoint<'_>,
    grant: &[(&str, &str)],
) -> Result<TokenResponse, OAuthError> {
    let url = Url::parse(endpoint.url).map_err(|_| OAuthError::BadEndpoint)?;
    let mut form = vec![("client_id", endpoint.client_id)];
    if let Some(secret) = endpoint.client_secret {
        form.push(("client_secret", secret.expose()));
    }
    form.extend_from_slice(grant);
    let reply = http.post_form(&url, &form, TOKEN_TIMEOUT).await?;
    parse_reply(reply.status, &reply.text)
}

// ANCHOR: granted_scope
/// What was actually granted: the reply's scope, or the requested one when
/// the reply has none. Microsoft leaves `offline_access` out of its reply
/// even when it grants it, so it counts as granted there.
#[must_use]
pub fn granted_scope(requested: &ScopeSet, reply: Option<&ScopeSet>, token_url: &str) -> ScopeSet {
    let Some(reply) = reply else {
        return requested.clone();
    };
    let mut granted = reply.clone();
    if token_url.starts_with("https://login.microsoftonline.com/") {
        granted.insert("offline_access");
    }
    if !granted.covers(requested) {
        tracing::warn!(%requested, %granted, "fewer scopes granted than requested");
    }
    granted
}
// ANCHOR_END: granted_scope

#[cfg(test)]
#[path = "token_client_tests.rs"]
mod tests;
