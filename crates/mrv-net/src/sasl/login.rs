use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use zeroize::Zeroizing;

// ANCHOR: login_token
/// One LOGIN response, the username or the password. LOGIN has no standard
/// encoding, so as Thunderbird does (`_getLoginToken` with
/// `mail.smtp_login_pop3_user_pass_auth_is_latin1` on), text that fits
/// Latin-1 is sent as Latin-1 bytes and anything else as UTF-8.
#[must_use]
pub fn login_token(credential: &str) -> Zeroizing<String> {
    let latin1: Option<Vec<u8>> = credential
        .chars()
        .map(|c| u8::try_from(u32::from(c)).ok())
        .collect();
    let bytes = Zeroizing::new(latin1.unwrap_or_else(|| credential.as_bytes().to_vec()));
    Zeroizing::new(STANDARD.encode(bytes.as_slice()))
}
// ANCHOR_END: login_token

#[cfg(test)]
mod tests {
    use super::*;

    fn decoded(token: &str) -> Vec<u8> {
        STANDARD.decode(token).unwrap()
    }

    #[test]
    fn ascii_is_sent_as_is() {
        assert_eq!(*login_token("user"), "dXNlcg==");
    }

    #[test]
    fn latin1_text_is_one_byte_per_letter() {
        assert_eq!(decoded(&login_token("pässwörd"))[1], 0xE4);
        assert_eq!(decoded(&login_token("pässwörd")).len(), 8);
    }

    #[test]
    fn other_text_falls_back_to_utf8() {
        assert_eq!(decoded(&login_token("пароль")), "пароль".as_bytes());
    }
}
