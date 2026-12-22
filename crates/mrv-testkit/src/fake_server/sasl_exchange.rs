use base64::Engine;
use base64::engine::general_purpose::STANDARD;

use crate::sasl_decode::{
    cram_challenge, cram_md5_digest, decode_cram, decode_login, decode_plain,
};

/// The one user a fake server lets in.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Credentials {
    pub username: String,
    pub password: String,
}

impl Default for Credentials {
    /// `user` / `password`, the fake IMAP server's defaults in Thunderbird.
    fn default() -> Self {
        Self {
            username: "user".into(),
            password: "password".into(),
        }
    }
}

/// What the server says next during `AUTHENTICATE` / `AUTH`.
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum SaslStep {
    /// A base64 challenge (`+ …` in IMAP, `334 …` in SMTP).
    Challenge(String),
    /// The exchange is over; `true` when the credentials were right.
    Done(bool),
}

enum State {
    Plain,
    LoginUsername,
    LoginPassword { username_ok: bool },
    Cram { challenge: String },
}

/// One SASL exchange on the server side (`IMAP_RFC2195_extension`,
/// `SMTP_RFC2821_handler` `auth*` functions).
pub(crate) struct SaslExchange<'a> {
    state: State,
    accepted: &'a Credentials,
    /// The user name the client sent, once it did.
    username: Option<String>,
}

impl<'a> SaslExchange<'a> {
    /// Starts `mechanism`; `None` if the fake doesn't speak it. `initial` is
    /// the client's initial response, if it sent one.
    pub(crate) fn start(
        mechanism: &str,
        initial: Option<&str>,
        accepted: &'a Credentials,
    ) -> Option<(Self, SaslStep)> {
        let state = match mechanism {
            "PLAIN" => State::Plain,
            "LOGIN" => State::LoginUsername,
            "CRAM-MD5" => State::Cram {
                challenge: cram_challenge("localhost"),
            },
            _ => return None,
        };
        let mut exchange = Self {
            state,
            accepted,
            username: None,
        };
        let step = match (initial, &exchange.state) {
            (Some(line), State::Plain | State::LoginUsername) => exchange.next(line),
            _ => exchange.first_challenge(),
        };
        Some((exchange, step))
    }

    fn first_challenge(&self) -> SaslStep {
        match &self.state {
            State::Plain => SaslStep::Challenge(String::new()),
            State::LoginUsername => SaslStep::Challenge(STANDARD.encode("Username:")),
            State::LoginPassword { .. } => SaslStep::Challenge(STANDARD.encode("Password:")),
            State::Cram { challenge } => SaslStep::Challenge(challenge.clone()),
        }
    }

    /// The user name the client tried, once it was sent.
    pub(crate) fn username(&self) -> Option<&str> {
        self.username.as_deref()
    }

    /// Takes the client's next line.
    pub(crate) fn next(&mut self, line: &str) -> SaslStep {
        match &self.state {
            State::Plain => {
                let creds = decode_plain(line).ok();
                self.username = creds.as_ref().map(|c| c.username.clone());
                SaslStep::Done(creds.is_some_and(|c| {
                    c.username == self.accepted.username && c.password == self.accepted.password
                }))
            }
            State::LoginUsername => {
                // A wrong name is only reported after the password, so valid
                // names aren't revealed (`authLOGINUsername`).
                self.username = decode_login(line).ok();
                let username_ok = self.username.as_ref() == Some(&self.accepted.username);
                self.state = State::LoginPassword { username_ok };
                self.first_challenge()
            }
            State::LoginPassword { username_ok } => SaslStep::Done(
                *username_ok && decode_login(line).is_ok_and(|pass| pass == self.accepted.password),
            ),
            State::Cram { challenge } => {
                let challenge = challenge.clone();
                SaslStep::Done(self.cram_matches(&challenge, line))
            }
        }
    }

    fn cram_matches(&mut self, challenge: &str, line: &str) -> bool {
        let Ok(response) = decode_cram(line) else {
            return false;
        };
        self.username = Some(response.username.clone());
        let expected = cram_md5_digest(challenge, &self.accepted.password);
        response.username == self.accepted.username && expected.is_ok_and(|d| d == response.digest)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn b64(text: &str) -> String {
        STANDARD.encode(text)
    }

    #[test]
    fn plain_with_an_initial_response_finishes_at_once() {
        let accepted = Credentials::default();
        let (_, step) =
            SaslExchange::start("PLAIN", Some(&b64("\0user\0password")), &accepted).unwrap();
        assert_eq!(step, SaslStep::Done(true));
    }

    #[test]
    fn login_hides_a_wrong_name_until_the_password() {
        let accepted = Credentials::default();
        let (mut exchange, step) = SaslExchange::start("LOGIN", None, &accepted).unwrap();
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
            SaslExchange::start("CRAM-MD5", None, &accepted).unwrap()
        else {
            panic!("CRAM-MD5 starts with a challenge");
        };
        let digest = cram_md5_digest(&challenge, "password").unwrap();
        assert_eq!(
            exchange.next(&b64(&format!("user {digest}"))),
            SaslStep::Done(true)
        );
        let (mut wrong, _) = SaslExchange::start("CRAM-MD5", None, &accepted).unwrap();
        assert_eq!(
            wrong.next(&b64(&format!("user {digest}0"))),
            SaslStep::Done(false)
        );
    }

    #[test]
    fn unknown_mechanisms_are_refused() {
        assert!(SaslExchange::start("XOAUTH2", None, &Credentials::default()).is_none());
    }
}
