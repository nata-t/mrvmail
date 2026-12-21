use mrv_types::{AuthMethod, Protocol};

// ANCHOR: advertised_auth_methods
/// The sign-in methods a capability reply claims, best first
/// (`_advertisesAuthMethods`): CRAM-MD5, then a password sent as PLAIN or
/// LOGIN. A password is always added at the end, since IMAP `LOGIN` and
/// plain SMTP `AUTH` usually work anyway, unless IMAP says `LOGINDISABLED`.
/// GSSAPI and NTLM aren't supported, so they are ignored.
#[must_use]
pub fn advertised_auth_methods(protocol: Protocol, lines: &[String]) -> Vec<AuthMethod> {
    let reply = lines.join("\n").to_uppercase();
    let offers = |mechanism: &str| advertises(protocol, &reply, mechanism);
    let mut methods = Vec::new();
    if offers("CRAM-MD5") {
        methods.push(AuthMethod::CramMd5);
    }
    let login_disabled = protocol == Protocol::Imap && reply.contains("LOGINDISABLED");
    if offers("LOGIN") || offers("PLAIN") || !login_disabled {
        methods.push(AuthMethod::Password);
    }
    methods
}
// ANCHOR_END: advertised_auth_methods

/// IMAP lists `AUTH=<mechanism>`; SMTP lists mechanisms after `AUTH` on one
/// line (Thunderbird's patterns `AUTH=` and `AUTH.*`).
fn advertises(protocol: Protocol, reply: &str, mechanism: &str) -> bool {
    match protocol {
        Protocol::Imap => reply.contains(&format!("AUTH={mechanism}")),
        Protocol::Smtp => reply.lines().any(|line| {
            line.find("AUTH")
                .is_some_and(|at| line[at + "AUTH".len()..].contains(mechanism))
        }),
    }
}

/// The method to use first and the rest to fall back on
/// (`chooseBestAuthMethod`): a password when the server named none.
#[must_use]
pub fn choose_best_auth_method(methods: &[AuthMethod]) -> (AuthMethod, Vec<AuthMethod>) {
    match methods.split_first() {
        Some((best, rest)) => (*best, rest.to_vec()),
        None => (AuthMethod::Password, Vec::new()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lines(text: &[&str]) -> Vec<String> {
        text.iter().map(|&line| line.to_owned()).collect()
    }

    // The fakes' replies in test_guessConfig.js give
    // [passwordEncrypted, passwordCleartext] (subtestHostDetectorGivenValues).
    #[test]
    fn imap_cram_md5_comes_before_the_password() {
        let reply = lines(&["* CAPABILITY IMAP4rev1 CLIENTID AUTH=CRAM-MD5 AUTH=PLAIN AUTH=LOGIN"]);
        let methods = advertised_auth_methods(Protocol::Imap, &reply);
        assert_eq!(methods, [AuthMethod::CramMd5, AuthMethod::Password]);
    }

    #[test]
    fn smtp_reads_the_auth_line() {
        let reply = lines(&[
            "250-fakeserver greets you",
            "250-AUTH CRAM-MD5 PLAIN LOGIN",
            "250 HELP",
        ]);
        let methods = advertised_auth_methods(Protocol::Smtp, &reply);
        assert_eq!(methods, [AuthMethod::CramMd5, AuthMethod::Password]);
    }

    #[test]
    fn smtp_needs_the_mechanism_after_auth_on_the_same_line() {
        let reply = lines(&["250-CRAM-MD5 is great", "250-AUTH PLAIN"]);
        let methods = advertised_auth_methods(Protocol::Smtp, &reply);
        assert_eq!(methods, [AuthMethod::Password]);
    }

    #[test]
    fn a_password_is_assumed_without_auth_lines() {
        let reply = lines(&["* CAPABILITY IMAP4rev1"]);
        assert_eq!(
            advertised_auth_methods(Protocol::Imap, &reply),
            [AuthMethod::Password]
        );
        assert_eq!(
            advertised_auth_methods(Protocol::Smtp, &[]),
            [AuthMethod::Password]
        );
    }

    #[test]
    fn logindisabled_drops_the_assumed_password() {
        let reply = lines(&["* CAPABILITY IMAP4rev1 LOGINDISABLED AUTH=CRAM-MD5"]);
        assert_eq!(
            advertised_auth_methods(Protocol::Imap, &reply),
            [AuthMethod::CramMd5]
        );
        let plain = lines(&["* CAPABILITY IMAP4rev1 LOGINDISABLED AUTH=PLAIN"]);
        assert_eq!(
            advertised_auth_methods(Protocol::Imap, &plain),
            [AuthMethod::Password]
        );
    }

    #[test]
    fn gssapi_and_ntlm_are_ignored() {
        let reply = lines(&["* CAPABILITY IMAP4rev1 LOGINDISABLED AUTH=GSSAPI AUTH=NTLM"]);
        assert_eq!(
            advertised_auth_methods(Protocol::Imap, &reply),
            Vec::<AuthMethod>::new()
        );
    }

    #[test]
    fn the_best_method_is_the_first() {
        let (best, rest) = choose_best_auth_method(&[AuthMethod::CramMd5, AuthMethod::Password]);
        assert_eq!(
            (best, rest),
            (AuthMethod::CramMd5, vec![AuthMethod::Password])
        );
        assert_eq!(choose_best_auth_method(&[]), (AuthMethod::Password, vec![]));
    }
}
