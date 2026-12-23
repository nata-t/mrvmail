//! The authorization request and its redirect (RFC 6749 §4.1.1–4.1.2,
//! RFC 7636 §4.3, RFC 9207): `OAuth2.requestAuthorization`,
//! `checkResultURL` and `onAuthorizationReceived`.
use url::Url;

use super::{OAuthError, ScopeSet};
use crate::Secret;

/// What goes into the authorization URL.
#[derive(Debug)]
pub struct AuthRequest<'a> {
    pub auth_endpoint: &'a str,
    pub client_id: &'a str,
    pub scope: &'a ScopeSet,
    pub state: &'a str,
    /// The PKCE `code_challenge` (S256).
    pub challenge: &'a str,
    pub redirect_uri: &'a str,
    /// Pre-fills the account on the consent page.
    pub login_hint: Option<&'a str>,
}

// ANCHOR: authorization_url
/// The URL the browser opens.
///
/// # Errors
/// `BadEndpoint` when the endpoint isn't a URL.
pub fn authorization_url(request: &AuthRequest<'_>) -> Result<Url, OAuthError> {
    let mut url = Url::parse(request.auth_endpoint).map_err(|_| OAuthError::BadEndpoint)?;
    {
        let mut query = url.query_pairs_mut();
        query
            .append_pair("response_type", "code")
            .append_pair("client_id", request.client_id);
        if !request.scope.is_empty() {
            query.append_pair("scope", &request.scope.to_string());
        }
        query
            .append_pair("state", request.state)
            .append_pair("code_challenge_method", "S256")
            .append_pair("code_challenge", request.challenge)
            .append_pair("redirect_uri", request.redirect_uri);
        if let Some(hint) = request.login_hint {
            query.append_pair("login_hint", hint);
        }
    }
    Ok(url)
}
// ANCHOR_END: authorization_url

/// What the redirect must match.
#[derive(Clone, Copy, Debug)]
pub struct RedirectCheck<'a> {
    pub expected_state: &'a str,
    /// The RFC 9207 issuer, when the provider declares one.
    pub issuer_identifier: Option<&'a str>,
    pub auth_endpoint: &'a str,
}

/// The one-time code the redirect carries.
#[derive(Clone, Debug)]
pub struct AuthCode(pub Secret);

// ANCHOR: parse_redirect
/// The code from the redirect, after checking `state` and `iss`.
///
/// # Errors
/// `StateMismatch`, `WrongIssuer`, `Denied` for `error=access_denied`, and
/// `Server` for any other error or a missing code.
pub fn parse_redirect(url: &Url, check: RedirectCheck<'_>) -> Result<AuthCode, OAuthError> {
    let param = |name: &str| {
        url.query_pairs()
            .find(|(key, _)| key == name)
            .map(|(_, value)| value.into_owned())
    };
    if param("state").as_deref() != Some(check.expected_state) {
        return Err(OAuthError::StateMismatch);
    }
    if !issuer_matches(param("iss").as_deref(), check) {
        return Err(OAuthError::WrongIssuer);
    }
    if let Some(code) = param("code") {
        return Ok(AuthCode(Secret::new(code)));
    }
    match param("error").as_deref() {
        Some("access_denied") => Err(OAuthError::Denied),
        error => Err(OAuthError::Server {
            error: error.unwrap_or("no_code").to_owned(),
            description: param("error_description"),
        }),
    }
}
// ANCHOR_END: parse_redirect

/// RFC 9207: a declared issuer must match exactly. An undeclared `iss` must at
/// least share the authorization endpoint's origin, as Thunderbird allows
/// for providers that added RFC 9207 later.
fn issuer_matches(iss: Option<&str>, check: RedirectCheck<'_>) -> bool {
    match (check.issuer_identifier, iss) {
        (Some(expected), found) => found == Some(expected),
        (None, None) => true,
        (None, Some(found)) => {
            let origin = |text: &str| Url::parse(text).ok().map(|url| url.origin());
            origin(found).is_some() && origin(found) == origin(check.auth_endpoint)
        }
    }
}

#[cfg(test)]
#[path = "authorize_tests.rs"]
mod tests;
