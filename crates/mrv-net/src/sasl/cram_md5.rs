use std::fmt::Write;

use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use hmac::{Hmac, KeyInit, Mac};
use md5::Md5;
use zeroize::Zeroizing;

use super::SaslError;

// ANCHOR: cram_md5_token
/// The CRAM-MD5 response to a base64 `challenge`: base64 of
/// `username SP hex(HMAC-MD5(password, challenge))` (RFC 2195,
/// `getCramMd5Token`). The password never crosses the wire.
///
/// # Errors
///
/// [`SaslError::BadChallenge`] when the challenge isn't base64 or is empty.
pub fn cram_md5_token(
    username: &str,
    password: &str,
    challenge: &str,
) -> Result<Zeroizing<String>, SaslError> {
    let challenge = STANDARD
        .decode(challenge.trim())
        .map_err(|_| SaslError::BadChallenge)?;
    if challenge.is_empty() {
        return Err(SaslError::BadChallenge);
    }
    // HMAC takes keys of any length, so this can't fail.
    let mut mac =
        Hmac::<Md5>::new_from_slice(password.as_bytes()).map_err(|_| SaslError::BadChallenge)?;
    mac.update(&challenge);
    let mut response = Zeroizing::new(format!("{username} "));
    for byte in mac.finalize().into_bytes() {
        let _ = write!(response, "{byte:02x}");
    }
    Ok(Zeroizing::new(STANDARD.encode(response.as_bytes())))
}
// ANCHOR_END: cram_md5_token

#[cfg(test)]
mod tests {
    use mrv_testkit::sasl_decode::{cram_challenge, cram_md5_digest, decode_cram};

    use super::*;

    #[test]
    fn the_rfc_2195_example() {
        let challenge = STANDARD.encode("<1896.697170952@postoffice.reston.mci.net>");
        let token = cram_md5_token("tim", "tanstaaftanstaaf", &challenge).unwrap();
        let response = STANDARD.decode(token.as_str()).unwrap();
        assert_eq!(response, b"tim b913a602c7eda7a495b4e6e7334d3890");
    }

    #[test]
    fn the_fake_servers_accept_it() {
        let challenge = cram_challenge("localhost");
        let token = cram_md5_token("user", "pässword", &challenge).unwrap();
        let response = decode_cram(&token).unwrap();
        assert_eq!(response.username, "user");
        assert_eq!(
            response.digest,
            cram_md5_digest(&challenge, "pässword").unwrap()
        );
    }

    #[test]
    fn a_missing_or_broken_challenge_is_refused() {
        assert_eq!(cram_md5_token("u", "p", ""), Err(SaslError::BadChallenge));
        assert_eq!(cram_md5_token("u", "p", "!!"), Err(SaslError::BadChallenge));
    }
}
