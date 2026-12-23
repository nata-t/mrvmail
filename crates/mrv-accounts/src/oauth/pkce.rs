//! PKCE (RFC 7636) and the `state` value (RFC 6749 §10.12), as
//! `OAuth2.requestAuthorization` makes them.
use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use rand::Rng;
use sha2::{Digest, Sha256};

use crate::Secret;

/// Random bytes in a verifier: 64 bytes give 86 characters, inside §4.1's
/// 43–128.
const VERIFIER_BYTES: usize = 64;
/// Random bytes in a `state` value.
const STATE_BYTES: usize = 32;

// ANCHOR: pkce
/// The secret half of PKCE: sent only to the token endpoint, so a stolen
/// authorization code is useless without it.
#[derive(Clone, Debug)]
pub struct PkceVerifier(Secret);

impl PkceVerifier {
    /// A fresh high-entropy verifier (§4.1).
    #[must_use]
    pub fn generate() -> Self {
        Self(Secret::new(random_url_token(VERIFIER_BYTES)))
    }

    /// A known verifier, for tests and the RFC vector.
    #[must_use]
    pub fn from_string(verifier: String) -> Self {
        Self(Secret::new(verifier))
    }

    /// The value for the token request's `code_verifier`.
    #[must_use]
    pub fn expose(&self) -> &str {
        self.0.expose()
    }

    /// `BASE64URL(SHA256(ASCII(code_verifier)))`, sent with
    /// `code_challenge_method=S256` (§4.2).
    #[must_use]
    pub fn challenge(&self) -> String {
        URL_SAFE_NO_PAD.encode(Sha256::digest(self.expose().as_bytes()))
    }
}
// ANCHOR_END: pkce

/// A fresh `state` value that the redirect must echo back.
#[must_use]
pub fn random_state() -> String {
    random_url_token(STATE_BYTES)
}

/// `len` bytes from the OS-seeded generator, base64url without padding.
fn random_url_token(len: usize) -> String {
    let mut bytes = vec![0u8; len];
    rand::rng().fill_bytes(&mut bytes);
    URL_SAFE_NO_PAD.encode(bytes)
}

#[cfg(test)]
mod tests {
    use super::*;

    // RFC 7636 Appendix B.
    #[test]
    fn the_rfc_vector_gives_the_rfc_challenge() {
        let verifier =
            PkceVerifier::from_string("dBjftJeZ4CVP-mB92K27uhbUJU1p1r_wW1gFWFOEjXk".into());
        assert_eq!(
            verifier.challenge(),
            "E9Melhoa2OwvFrEMTJguCHaoeK1t8URWbuGJSstw-cM"
        );
    }

    #[test]
    fn a_verifier_is_86_unreserved_characters() {
        let verifier = PkceVerifier::generate();
        let text = verifier.expose();
        assert_eq!(text.len(), 86);
        assert!((43..=128).contains(&text.len()));
        let unreserved = |c: char| c.is_ascii_alphanumeric() || "-._~".contains(c);
        assert!(text.chars().all(unreserved), "{text}");
    }

    #[test]
    fn values_are_fresh_each_time() {
        assert_ne!(
            PkceVerifier::generate().expose(),
            PkceVerifier::generate().expose()
        );
        assert_ne!(random_state(), random_state());
        assert_eq!(random_state().len(), 43);
    }

    #[test]
    fn the_verifier_never_prints() {
        let verifier = PkceVerifier::from_string("abc".into());
        assert!(!format!("{verifier:?}").contains("abc"));
    }
}
