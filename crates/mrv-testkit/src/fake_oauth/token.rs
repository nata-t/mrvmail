//! `POST /token`: the code grant with a PKCE check, and the refresh grant
//! with optional rotation (`OAuth2Server.tokenHandler`).
use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use serde_json::{Map, Value, json};
use sha2::{Digest, Sha256};

use super::http::Request;
use super::state::State;

/// The status and JSON body to answer with.
pub(super) fn answer(state: &mut State, request: &Request) -> (u16, Value) {
    if !client_matches(state, request) {
        return (401, json!({"error": "invalid_client"}));
    }
    let granted = match request.param("grant_type") {
        Some("authorization_code") => code_grant(state, request),
        Some("refresh_token") => refresh_grant(state, request),
        _ => return (400, json!({"error": "unsupported_grant_type"})),
    };
    granted.map_or_else(
        || (400, json!({"error": "invalid_grant"})),
        |body| (200, body),
    )
}

fn client_matches(state: &State, request: &Request) -> bool {
    request.param("client_id") == Some(state.options.client_id.as_str())
        && request.param("client_secret") == state.options.client_secret.as_deref()
}

/// Trades a single-use code; the verifier must hash to the challenge and the
/// redirect URI must be the one the code was sent to.
fn code_grant(state: &mut State, request: &Request) -> Option<Value> {
    state.code_grants += 1;
    let pending = state.codes.remove(request.param("code")?)?;
    let verifier = request.param("code_verifier")?;
    let challenge = URL_SAFE_NO_PAD.encode(Sha256::digest(verifier.as_bytes()));
    if challenge != pending.challenge || request.param("redirect_uri")? != pending.redirect_uri {
        return None;
    }
    let refresh_token = state.issue_refresh_token(&pending.scope);
    Some(tokens(state, &pending.scope, Some(refresh_token)))
}

/// A valid refresh token gives a new access token, and with rotation a new
/// refresh token that replaces it.
fn refresh_grant(state: &mut State, request: &Request) -> Option<Value> {
    state.refresh_grants += 1;
    let old = request.param("refresh_token")?;
    let scope = state.refresh_tokens.get(old)?.clone();
    let rotated = state.options.rotate_tokens.then(|| {
        state.refresh_tokens.remove(old);
        state.issue_refresh_token(&scope)
    });
    Some(tokens(state, &scope, rotated))
}

fn tokens(state: &mut State, scope: &str, refresh_token: Option<String>) -> Value {
    let mut body = Map::new();
    body.insert(
        "access_token".into(),
        state.issue_access_token(scope).into(),
    );
    body.insert("token_type".into(), "Bearer".into());
    if let Some(token) = refresh_token {
        body.insert("refresh_token".into(), token.into());
    }
    if let Some(seconds) = state.options.expires_in {
        body.insert("expires_in".into(), seconds.into());
    }
    body.insert("scope".into(), scope.into());
    Value::Object(body)
}
