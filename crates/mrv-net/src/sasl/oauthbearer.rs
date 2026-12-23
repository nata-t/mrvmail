//! OAUTHBEARER (RFC 7628). Thunderbird only speaks XOAUTH2; this follows the
//! RFC.
use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use serde::Deserialize;
use zeroize::Zeroizing;

use super::SaslError;

// ANCHOR: oauthbearer
/// The initial client response (RFC 7628 §3.1): a GS2 header naming the
/// user, then `host`, `port` and `auth` key-value pairs, each ended by
/// `^A`, and a final `^A`.
#[must_use]
pub fn oauthbearer_initial(user: &str, host: &str, port: u16, token: &str) -> Zeroizing<String> {
    let message = Zeroizing::new(format!(
        "n,a={},\x01host={host}\x01port={port}\x01auth=Bearer {token}\x01\x01",
        gs2_escape(user)
    ));
    Zeroizing::new(STANDARD.encode(message.as_bytes()))
}
// ANCHOR_END: oauthbearer

/// GS2 `saslname` escaping (RFC 5801 §4): `=` and `,` would end the field.
fn gs2_escape(name: &str) -> String {
    name.replace('=', "=3D").replace(',', "=2C")
}

/// The client's answer to an error challenge (§3.2.3): a single `^A`, after
/// which the server ends the exchange with a failure.
#[must_use]
pub fn oauthbearer_error_ack() -> Zeroizing<String> {
    Zeroizing::new(STANDARD.encode(b"\x01"))
}

/// What a failed OAUTHBEARER or XOAUTH2 login says (§3.2.2): an HTTP-like
/// status, and the scope or discovery URL the server wanted.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct OAuthErrorStatus {
    /// `invalid_token`, `insufficient_scope`, or an HTTP status such as `401`.
    pub status: String,
    #[serde(default)]
    pub scope: Option<String>,
    #[serde(default, rename = "openid-configuration")]
    pub openid_configuration: Option<String>,
}

/// Reads a base64 error challenge, as Gmail and RFC 7628 servers send.
///
/// # Errors
///
/// [`SaslError::BadChallenge`] when it isn't base64 JSON with a `status`.
pub fn parse_error_challenge(challenge: &str) -> Result<OAuthErrorStatus, SaslError> {
    let json = STANDARD
        .decode(challenge.trim())
        .map_err(|_| SaslError::BadChallenge)?;
    serde_json::from_slice(&json).map_err(|_| SaslError::BadChallenge)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn decoded(token: &str) -> String {
        String::from_utf8(STANDARD.decode(token).unwrap()).unwrap()
    }

    #[test]
    fn the_initial_response_matches_rfc_7628() {
        // RFC 7628 §4.1, without the line break the RFC adds for print.
        let token = oauthbearer_initial(
            "user@example.com",
            "server.example.com",
            143,
            "vF9dft4qmTc2Nvb3RlckBhbHRhdmlzdGEuY29tCg==",
        );
        assert_eq!(
            decoded(&token),
            "n,a=user@example.com,\x01host=server.example.com\x01port=143\x01auth=Bearer vF9dft4qmTc2Nvb3RlckBhbHRhdmlzdGEuY29tCg==\x01\x01"
        );
    }

    #[test]
    fn commas_and_equals_in_the_user_are_escaped() {
        let token = oauthbearer_initial("a,b=c", "h", 1, "t");
        assert!(decoded(&token).starts_with("n,a=a=2Cb=3Dc,\x01"));
    }

    #[test]
    fn the_error_challenge_is_read() {
        // RFC 7628 §4.3.
        let challenge = STANDARD.encode(
            r#"{"status":"invalid_token","scope":"example_scope","openid-configuration":"https://example.com/.well-known/openid-configuration"}"#,
        );
        let status = parse_error_challenge(&challenge).unwrap();
        assert_eq!(status.status, "invalid_token");
        assert_eq!(status.scope.as_deref(), Some("example_scope"));
        assert!(status.openid_configuration.is_some());
    }

    #[test]
    fn a_gmail_style_challenge_is_read_and_junk_is_refused() {
        let gmail = STANDARD
            .encode(r#"{"status":"400","schemes":"Bearer","scope":"https://mail.google.com/"}"#);
        assert_eq!(parse_error_challenge(&gmail).unwrap().status, "400");
        assert_eq!(parse_error_challenge("%%%"), Err(SaslError::BadChallenge));
        assert_eq!(
            parse_error_challenge(&STANDARD.encode("{}")),
            Err(SaslError::BadChallenge)
        );
    }

    #[test]
    fn the_error_ack_is_one_ctrl_a() {
        assert_eq!(*oauthbearer_error_ack(), "AQ==");
    }
}
