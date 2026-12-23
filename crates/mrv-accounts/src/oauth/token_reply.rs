//! Reading a token endpoint's JSON answer (RFC 6749 §5.1, §5.2).
use serde_json::Value;

use super::{OAuthError, ScopeSet, TokenResponse};
use crate::Secret;

// ANCHOR: parse_reply
/// A success needs `access_token`; an `error` field wins over the status.
pub(super) fn parse_reply(status: u16, text: &str) -> Result<TokenResponse, OAuthError> {
    let Ok(Value::Object(json)) = serde_json::from_str::<Value>(text) else {
        return Err(server_error(format!("http_{status}"), None));
    };
    let field = |name: &str| json.get(name).and_then(Value::as_str);
    if let Some(error) = field("error") {
        if error == "invalid_grant" {
            return Err(OAuthError::InvalidGrant);
        }
        return Err(server_error(error.to_owned(), field("error_description")));
    }
    if !(200..300).contains(&status) {
        return Err(server_error(format!("http_{status}"), None));
    }
    let Some(access_token) = field("access_token").filter(|token| !token.is_empty()) else {
        return Err(server_error("no_access_token".to_owned(), None));
    };
    Ok(TokenResponse {
        access_token: Secret::new(access_token.to_owned()),
        refresh_token: field("refresh_token")
            .filter(|token| !token.is_empty())
            .map(|token| Secret::new(token.to_owned())),
        expires_in: json.get("expires_in").and_then(seconds),
        scope: field("scope").map(ScopeSet::parse),
    })
}
// ANCHOR_END: parse_reply

/// `expires_in` as a number, or as a string some servers send.
fn seconds(value: &Value) -> Option<u64> {
    value
        .as_u64()
        .or_else(|| value.as_str().and_then(|text| text.trim().parse().ok()))
}

fn server_error(error: String, description: Option<&str>) -> OAuthError {
    OAuthError::Server {
        error,
        description: description.map(str::to_owned),
    }
}
