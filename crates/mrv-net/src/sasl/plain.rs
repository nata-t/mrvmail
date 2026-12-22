use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use zeroize::Zeroizing;

// ANCHOR: plain_token
/// The PLAIN response: base64 of `NUL username NUL password` with both in
/// UTF-8 and no authorization identity (RFC 4616 §2, `getPlainToken`).
#[must_use]
pub fn plain_token(username: &str, password: &str) -> Zeroizing<String> {
    let mut message = Zeroizing::new(Vec::with_capacity(username.len() + password.len() + 2));
    message.push(0);
    message.extend_from_slice(username.as_bytes());
    message.push(0);
    message.extend_from_slice(password.as_bytes());
    Zeroizing::new(STANDARD.encode(message.as_slice()))
}
// ANCHOR_END: plain_token

#[cfg(test)]
mod tests {
    use mrv_testkit::sasl_decode::decode_plain;

    use super::*;

    #[test]
    fn plain_is_nul_user_nul_password() {
        // RFC 4616 §4, the first example without an authorization identity.
        assert_eq!(
            *plain_token("tim", "tanstaaftanstaaf"),
            "AHRpbQB0YW5zdGFhZnRhbnN0YWFm"
        );
    }

    #[test]
    fn non_ascii_names_and_passwords_are_utf8() {
        let token = plain_token("jösé", "pässwörd");
        let decoded = decode_plain(&token).unwrap();
        assert_eq!(
            (decoded.username.as_str(), decoded.password.as_str()),
            ("jösé", "pässwörd")
        );
        assert_eq!(STANDARD.decode(token.as_str()).unwrap()[1..3], [b'j', 0xC3]);
    }
}
