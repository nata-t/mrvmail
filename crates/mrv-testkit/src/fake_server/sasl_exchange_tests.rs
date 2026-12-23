use super::*;

fn b64(text: &str) -> String {
    STANDARD.encode(text)
}

#[test]
fn plain_with_an_initial_response_finishes_at_once() {
    let accepted = Credentials::default();
    let (_, step) =
        SaslExchange::start("PLAIN", Some(&b64("\0user\0password")), &accepted, None).unwrap();
    assert_eq!(step, SaslStep::Done(true));
}

#[test]
fn login_hides_a_wrong_name_until_the_password() {
    let accepted = Credentials::default();
    let (mut exchange, step) = SaslExchange::start("LOGIN", None, &accepted, None).unwrap();
    assert_eq!(step, SaslStep::Challenge(b64("Username:")));
    assert_eq!(
        exchange.next(&b64("mallory")),
        SaslStep::Challenge(b64("Password:"))
    );
    assert_eq!(exchange.next(&b64("password")), SaslStep::Done(false));
}

#[test]
fn cram_accepts_the_right_digest_only() {
    let accepted = Credentials::default();
    let (mut exchange, SaslStep::Challenge(challenge)) =
        SaslExchange::start("CRAM-MD5", None, &accepted, None).unwrap()
    else {
        panic!("CRAM-MD5 starts with a challenge");
    };
    let digest = cram_md5_digest(&challenge, "password").unwrap();
    assert_eq!(
        exchange.next(&b64(&format!("user {digest}"))),
        SaslStep::Done(true)
    );
    let (mut wrong, _) = SaslExchange::start("CRAM-MD5", None, &accepted, None).unwrap();
    assert_eq!(
        wrong.next(&b64(&format!("user {digest}0"))),
        SaslStep::Done(false)
    );
}

#[test]
fn unknown_mechanisms_are_refused() {
    assert!(SaslExchange::start("XOAUTH2", None, &Credentials::default(), None).is_none());
}
