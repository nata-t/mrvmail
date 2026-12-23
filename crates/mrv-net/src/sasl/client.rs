use zeroize::Zeroizing;

use super::{
    SaslMechanism, cram_md5_token, login_token, oauthbearer_error_ack, oauthbearer_initial,
    plain_token, xoauth2_initial,
};

/// Why the client can't answer a server's challenge.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum SaslError {
    /// The challenge isn't base64 or is empty where one is needed.
    #[error("the server's challenge isn't valid base64")]
    BadChallenge,
    /// The server asked for more than the mechanism has to say.
    #[error("the server sent a challenge after the last response")]
    UnexpectedChallenge,
    /// The IMAP `LOGIN` command isn't a SASL mechanism.
    #[error("LOGIN is a command here, not a SASL mechanism")]
    NotSasl,
    /// OAUTHBEARER names the server, but none was given.
    #[error("OAUTHBEARER needs the server's host and port")]
    NoServer,
}

// ANCHOR: sasl_client
/// One SASL exchange from the client side: each server challenge gets the
/// mechanism's next response. Borrowing the password keeps it in one
/// place; every token is wiped when dropped. For XOAUTH2 and OAUTHBEARER the
/// "password" is the access token.
pub struct SaslClient<'a> {
    mechanism: SaslMechanism,
    username: &'a str,
    password: &'a str,
    server: Option<(&'a str, u16)>,
    sent: u8,
}

impl<'a> SaslClient<'a> {
    #[must_use]
    pub fn new(mechanism: SaslMechanism, username: &'a str, password: &'a str) -> Self {
        Self {
            mechanism,
            username,
            password,
            server: None,
            sent: 0,
        }
    }

    /// The server's host and port, which OAUTHBEARER sends (RFC 7628 §3.1).
    #[must_use]
    pub fn with_server(mut self, host: &'a str, port: u16) -> Self {
        self.server = Some((host, port));
        self
    }

    /// The response that may go with the command itself (RFC 4954 §4):
    /// PLAIN, XOAUTH2 and OAUTHBEARER have one, LOGIN and CRAM-MD5 wait for a
    /// challenge. OAUTHBEARER without a server has none.
    #[must_use]
    pub fn initial_response(&self) -> Option<Zeroizing<String>> {
        match self.mechanism {
            SaslMechanism::Plain => Some(plain_token(self.username, self.password)),
            SaslMechanism::XOAuth2 => Some(xoauth2_initial(self.username, self.password)),
            SaslMechanism::OAuthBearer => self
                .server
                .map(|(host, port)| oauthbearer_initial(self.username, host, port, self.password)),
            _ => None,
        }
    }

    /// Records that the initial response went with the command (SASL-IR),
    /// so the next challenge gets the mechanism's following step: for
    /// XOAUTH2 and OAUTHBEARER, the answer to an error report.
    pub fn mark_initial_sent(&mut self) {
        self.sent = self.sent.max(1);
    }

    /// The answer to a base64 `challenge`.
    ///
    /// # Errors
    ///
    /// [`SaslError::UnexpectedChallenge`] after the last response,
    /// [`SaslError::BadChallenge`] for a CRAM-MD5 challenge that isn't
    /// base64, [`SaslError::NotSasl`] for the IMAP `LOGIN` command.
    pub fn respond(&mut self, challenge: &str) -> Result<Zeroizing<String>, SaslError> {
        let step = self.sent;
        self.sent = self.sent.saturating_add(1);
        match (self.mechanism, step) {
            (SaslMechanism::Plain, 0) => Ok(plain_token(self.username, self.password)),
            (SaslMechanism::Login, 0) => Ok(login_token(self.username)),
            (SaslMechanism::Login, 1) => Ok(login_token(self.password)),
            (SaslMechanism::CramMd5, 0) => cram_md5_token(self.username, self.password, challenge),
            (SaslMechanism::XOAuth2 | SaslMechanism::OAuthBearer, 0) => {
                self.initial_response().ok_or(SaslError::NoServer)
            }
            // A challenge after the token is the server's error report: XOAUTH2
            // answers with an empty line, OAUTHBEARER with ^A (RFC 7628 §3.2.3).
            (SaslMechanism::XOAuth2, 1) => Ok(Zeroizing::new(String::new())),
            (SaslMechanism::OAuthBearer, 1) => Ok(oauthbearer_error_ack()),
            (SaslMechanism::ImapLogin, _) => Err(SaslError::NotSasl),
            _ => Err(SaslError::UnexpectedChallenge),
        }
    }
}
// ANCHOR_END: sasl_client

#[cfg(test)]
mod tests {
    use base64::Engine;
    use base64::engine::general_purpose::STANDARD;

    use super::*;

    #[test]
    fn plain_answers_at_once_or_on_an_empty_challenge() {
        let mut client = SaslClient::new(SaslMechanism::Plain, "user", "pass");
        let initial = client.initial_response().unwrap();
        assert_eq!(client.respond("").unwrap(), initial);
        assert_eq!(client.respond(""), Err(SaslError::UnexpectedChallenge));
    }

    #[test]
    fn login_sends_the_name_then_the_password() {
        let mut client = SaslClient::new(SaslMechanism::Login, "user", "pass");
        assert!(client.initial_response().is_none());
        let username = STANDARD.encode("Username:");
        assert_eq!(*client.respond(&username).unwrap(), "dXNlcg==");
        assert_eq!(*client.respond("UGFzc3dvcmQ6").unwrap(), "cGFzcw==");
        assert_eq!(client.respond(""), Err(SaslError::UnexpectedChallenge));
    }

    #[test]
    fn cram_md5_needs_a_challenge() {
        let mut client = SaslClient::new(SaslMechanism::CramMd5, "user", "pass");
        assert_eq!(client.respond(""), Err(SaslError::BadChallenge));
        let mut command = SaslClient::new(SaslMechanism::ImapLogin, "user", "pass");
        assert_eq!(command.respond(""), Err(SaslError::NotSasl));
    }

    #[test]
    fn xoauth2_sends_the_token_then_an_empty_line_after_an_error() {
        let mut client = SaslClient::new(SaslMechanism::XOAuth2, "ann@gmail.com", "tok");
        let initial = client.initial_response().unwrap();
        assert_eq!(client.respond("").unwrap(), initial);
        assert_eq!(*client.respond("eyJzdGF0dXMiOiI0MDEifQ==").unwrap(), "");
        assert_eq!(client.respond(""), Err(SaslError::UnexpectedChallenge));
    }

    #[test]
    fn oauthbearer_needs_the_server_and_acks_an_error_with_ctrl_a() {
        let bare = SaslClient::new(SaslMechanism::OAuthBearer, "ann", "tok");
        assert!(bare.initial_response().is_none());
        let mut client = bare.with_server("imap.gmail.com", 993);
        let initial = client.initial_response().unwrap();
        let decoded = STANDARD.decode(initial.as_str()).unwrap();
        assert!(decoded.starts_with(b"n,a=ann,\x01host=imap.gmail.com\x01port=993\x01"));
        client.mark_initial_sent();
        assert_eq!(*client.respond("eyJzdGF0dXMiOiI0MDEifQ==").unwrap(), "AQ==");
    }

    #[test]
    fn oauthbearer_without_a_server_cannot_answer() {
        let mut client = SaslClient::new(SaslMechanism::OAuthBearer, "ann", "tok");
        assert_eq!(client.respond(""), Err(SaslError::NoServer));
    }
}
