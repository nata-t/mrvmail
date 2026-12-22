use zeroize::Zeroizing;

use super::{SaslMechanism, cram_md5_token, login_token, plain_token};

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
}

// ANCHOR: sasl_client
/// One SASL exchange from the client side: each server challenge gets the
/// mechanism's next response. Borrowing the password keeps it in one
/// place; every token is wiped when dropped.
pub struct SaslClient<'a> {
    mechanism: SaslMechanism,
    username: &'a str,
    password: &'a str,
    sent: u8,
}

impl<'a> SaslClient<'a> {
    #[must_use]
    pub fn new(mechanism: SaslMechanism, username: &'a str, password: &'a str) -> Self {
        Self {
            mechanism,
            username,
            password,
            sent: 0,
        }
    }

    /// The response that may go with the command itself (RFC 4954 §4):
    /// PLAIN has one, LOGIN and CRAM-MD5 wait for a challenge.
    #[must_use]
    pub fn initial_response(&self) -> Option<Zeroizing<String>> {
        (self.mechanism == SaslMechanism::Plain).then(|| plain_token(self.username, self.password))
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
}
