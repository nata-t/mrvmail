//! `GET /authorize`: auto-approve or deny, then redirect back with `code`
//! and `state` (`OAuth2Server.formHandler`, `getRedirectURL`, without the
//! login form).
use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use rand::Rng;
use url::Url;

use super::http::Request;
use super::state::{Decision, PendingCode, State};

/// Where to send the browser, or `None` for a malformed request (`400`).
pub(super) fn redirect_location(state: &mut State, request: &Request) -> Option<String> {
    state.authorize_requests += 1;
    let redirect_uri = request.param("redirect_uri")?;
    let mut location = Url::parse(redirect_uri).ok()?;
    let client_state = request.param("state")?;
    let valid = request.param("response_type") == Some("code")
        && request.param("client_id") == Some(state.options.client_id.as_str())
        && request.param("code_challenge_method") == Some("S256");
    let challenge = request.param("code_challenge").filter(|_| valid)?;
    let mut query = location.query_pairs_mut();
    if state.options.decision == Decision::Deny {
        query.append_pair("error", "access_denied");
    } else {
        let scope = state.options.granted_scope.clone();
        let scope = scope.unwrap_or_else(|| request.param("scope").unwrap_or("").to_owned());
        let code = random_code();
        let pending = PendingCode {
            challenge: challenge.to_owned(),
            redirect_uri: redirect_uri.to_owned(),
            scope,
        };
        state.codes.insert(code.clone(), pending);
        query.append_pair("code", &code);
    }
    query.append_pair("state", client_state);
    if let Some(issuer) = &state.options.issuer {
        query.append_pair("iss", issuer);
    }
    drop(query);
    Some(location.into())
}

fn random_code() -> String {
    let mut bytes = [0u8; 12];
    rand::rng().fill_bytes(&mut bytes);
    URL_SAFE_NO_PAD.encode(bytes)
}
