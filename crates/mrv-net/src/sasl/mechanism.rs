use mrv_types::{AuthMethod, Protocol};

/// One way to prove a password. All but [`SaslMechanism::ImapLogin`] are
/// SASL mechanisms (`AUTHENTICATE` in IMAP, `AUTH` in SMTP).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SaslMechanism {
    /// RFC 2195: proves the password with an HMAC, never sends it.
    CramMd5,
    /// RFC 4616: the password in one base64 line.
    Plain,
    /// The old LOGIN mechanism: username and password in two lines.
    Login,
    /// IMAP's own `LOGIN user pass` command, not SASL; refused when the
    /// server says `LOGINDISABLED` (RFC 9051 §6.2.3).
    ImapLogin,
    /// RFC 7628: an `OAuth2` bearer token with the host and port.
    OAuthBearer,
    /// Google's pre-RFC mechanism for an `OAuth2` bearer token.
    XOAuth2,
}

impl SaslMechanism {
    /// The name in `AUTH=…` capabilities, the EHLO `AUTH` line and the
    /// command; `LOGIN` for the IMAP command too.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Self::CramMd5 => "CRAM-MD5",
            Self::Plain => "PLAIN",
            Self::Login | Self::ImapLogin => "LOGIN",
            Self::OAuthBearer => "OAUTHBEARER",
            Self::XOAuth2 => "XOAUTH2",
        }
    }
}

// ANCHOR: mechanisms_for
/// The mechanisms a sign-in method allows, in the order they are tried.
/// SMTP follows `SmtpClient._preferredAuthMethods` (PLAIN then LOGIN for a
/// cleartext password, CRAM-MD5 for an encrypted one). IMAP follows
/// `nsImapProtocol::ChooseAuthMethod` over the flags `InitPrefAuthMethods`
/// allows: CRAM-MD5, or PLAIN, LOGIN, then the `LOGIN` command. GSSAPI,
/// NTLM and EXTERNAL are not supported. `OAuth2` prefers the standard
/// OAUTHBEARER over XOAUTH2 when a server offers both (Thunderbird speaks
/// only XOAUTH2). No sign-in has no mechanism.
#[must_use]
pub fn mechanisms_for(auth: AuthMethod, protocol: Protocol) -> &'static [SaslMechanism] {
    use SaslMechanism::{CramMd5, ImapLogin, Login, OAuthBearer, Plain, XOAuth2};
    match (auth, protocol) {
        (AuthMethod::Password, Protocol::Imap) => &[Plain, Login, ImapLogin],
        (AuthMethod::Password, Protocol::Smtp) => &[Plain, Login],
        (AuthMethod::CramMd5, _) => &[CramMd5],
        (AuthMethod::OAuth2, _) => &[OAuthBearer, XOAuth2],
        (AuthMethod::None, _) => &[],
    }
}
// ANCHOR_END: mechanisms_for

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn smtp_follows_preferred_auth_methods() {
        use SaslMechanism::{CramMd5, Login, Plain};
        assert_eq!(
            mechanisms_for(AuthMethod::Password, Protocol::Smtp),
            [Plain, Login]
        );
        assert_eq!(
            mechanisms_for(AuthMethod::CramMd5, Protocol::Smtp),
            [CramMd5]
        );
        assert_eq!(mechanisms_for(AuthMethod::None, Protocol::Smtp), []);
    }

    #[test]
    fn imap_follows_choose_auth_method() {
        use SaslMechanism::{CramMd5, ImapLogin, Login, Plain};
        assert_eq!(
            mechanisms_for(AuthMethod::Password, Protocol::Imap),
            [Plain, Login, ImapLogin]
        );
        assert_eq!(
            mechanisms_for(AuthMethod::CramMd5, Protocol::Imap),
            [CramMd5]
        );
        assert_eq!(
            mechanisms_for(AuthMethod::OAuth2, Protocol::Imap),
            [SaslMechanism::OAuthBearer, SaslMechanism::XOAuth2]
        );
    }

    #[test]
    fn names_match_the_capabilities() {
        assert_eq!(SaslMechanism::CramMd5.name(), "CRAM-MD5");
        assert_eq!(SaslMechanism::ImapLogin.name(), "LOGIN");
        assert_eq!(SaslMechanism::OAuthBearer.name(), "OAUTHBEARER");
        assert_eq!(SaslMechanism::XOAuth2.name(), "XOAUTH2");
    }
}
