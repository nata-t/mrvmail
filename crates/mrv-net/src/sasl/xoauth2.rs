use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use zeroize::Zeroizing;

// ANCHOR: xoauth2
/// The XOAUTH2 initial response: base64 of
/// `user=<user>^Aauth=Bearer <token>^A^A` (Google's XOAUTH2 protocol,
/// `OAuth2Module._getAccessToken`).
#[must_use]
pub fn xoauth2_initial(user: &str, token: &str) -> Zeroizing<String> {
    let message = Zeroizing::new(format!("user={user}\x01auth=Bearer {token}\x01\x01"));
    Zeroizing::new(STANDARD.encode(message.as_bytes()))
}
// ANCHOR_END: xoauth2

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_string_matches_googles_example() {
        // https://developers.google.com/gmail/imap/xoauth2-protocol: the
        // example for someuser@example.com and the token ya29.vF9dft4qmTc2Nvb3RlckBhdHRhdmlzdGEuY29tCg.
        let token = xoauth2_initial(
            "someuser@example.com",
            "ya29.vF9dft4qmTc2Nvb3RlckBhdHRhdmlzdGEuY29tCg",
        );
        assert_eq!(
            *token,
            "dXNlcj1zb21ldXNlckBleGFtcGxlLmNvbQFhdXRoPUJlYXJlciB5YTI5LnZGOWRmdDRxbVRjMk52YjNSbGNrQmhkSFJoZG1semRHRXVZMjl0Q2cBAQ=="
        );
    }

    #[test]
    fn the_decoded_form_uses_ctrl_a_separators() {
        let token = xoauth2_initial("ann@gmail.com", "t0k");
        let decoded = STANDARD.decode(token.as_str()).unwrap();
        assert_eq!(decoded, b"user=ann@gmail.com\x01auth=Bearer t0k\x01\x01");
    }
}
