use super::*;

fn b64(text: &str) -> String {
    STANDARD.encode(text)
}

#[test]
fn plain_reads_user_and_password() {
    let creds = decode_plain(&b64("\0alice\0s3cret")).unwrap();
    assert_eq!(
        creds,
        PlainCredentials {
            username: "alice".into(),
            password: "s3cret".into(),
        }
    );
}

#[test]
fn plain_accepts_a_matching_authzid_only() {
    assert!(decode_plain(&b64("alice\0alice\0pw")).is_ok());
    assert_eq!(
        decode_plain(&b64("bob\0alice\0pw")),
        Err(SaslDecodeError::PlainAuthzid)
    );
    assert_eq!(
        decode_plain(&b64("alice\0pw")),
        Err(SaslDecodeError::PlainParts)
    );
}

#[test]
fn plain_reads_utf8_credentials() {
    let creds = decode_plain(&b64("\0jürgen\0pässwörd")).unwrap();
    assert_eq!(creds.username, "jürgen");
    assert_eq!(creds.password, "pässwörd");
}

#[test]
fn non_utf8_bytes_become_latin1_chars() {
    let line = STANDARD.encode([b'a', 0xE9]);
    assert_eq!(decode_credential(&line).unwrap(), "aé");
}

#[test]
fn login_lines_are_plain_base64() {
    assert_eq!(decode_login(&b64("alice")).unwrap(), "alice");
    assert_eq!(decode_login("!!"), Err(SaslDecodeError::Base64));
}

// RFC 2195 §2: the example exchange.
#[test]
fn cram_md5_matches_the_rfc_example() {
    let challenge = b64("<1896.697170952@postoffice.reston.mci.net>");
    let digest = cram_md5_digest(&challenge, "tanstaaftanstaaf").unwrap();
    assert_eq!(digest, "b913a602c7eda7a495b4e6e7334d3890");
    let response = decode_cram(&b64(&format!("tim {digest}"))).unwrap();
    assert_eq!(response.username, "tim");
    assert_eq!(response.digest, digest);
}

#[test]
fn cram_needs_exactly_one_space() {
    assert_eq!(decode_cram(&b64("tim")), Err(SaslDecodeError::CramParts));
}

#[test]
fn a_challenge_names_the_domain() {
    let challenge = decode_credential(&cram_challenge("localhost")).unwrap();
    assert!(challenge.starts_with('<') && challenge.ends_with("@localhost>"));
}
