use base64::Engine;
use base64::engine::general_purpose::STANDARD;

use super::oauth2::{OAuthLogins, OAuthMechanism, accepts, decode, error_challenge};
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
    LoginPassword {
        username_ok: bool,
    },
    Cram {
        challenge: String,
    },
    /// After a refused token the client must answer the error report
    /// before the exchange ends (`failed`).
    OAuth {
        mechanism: OAuthMechanism,
        failed: bool,
    },
}

/// One SASL exchange on the server side (`IMAP_RFC2195_extension`,
/// `SMTP_RFC2821_handler` `auth*` functions).
pub(crate) struct SaslExchange<'a> {
    state: State,
    accepted: &'a Credentials,
    oauth: Option<&'a OAuthLogins>,
    /// The user name the client sent, once it did.
    username: Option<String>,
}

impl<'a> SaslExchange<'a> {
    /// Starts `mechanism`; `None` if the fake doesn't speak it. `initial` is
    /// the client's initial response, if it sent one. XOAUTH2 and
    /// OAUTHBEARER need `oauth`.
    pub(crate) fn start(
        mechanism: &str,
        initial: Option<&str>,
        accepted: &'a Credentials,
        oauth: Option<&'a OAuthLogins>,
    ) -> Option<(Self, SaslStep)> {
        let state = match mechanism {
            _ if oauth.is_some() && OAuthMechanism::from_name(mechanism).is_some() => {
                let mechanism = OAuthMechanism::from_name(mechanism)?;
                State::OAuth {
                    mechanism,
                    failed: false,
                }
            }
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
            oauth,
            username: None,
        };
        let step = match (initial, &exchange.state) {
            (Some(line), State::Plain | State::LoginUsername | State::OAuth { .. }) => {
                exchange.next(line)
            }
            _ => exchange.first_challenge(),
        };
        Some((exchange, step))
    }

    fn first_challenge(&self) -> SaslStep {
        match &self.state {
            State::Plain | State::OAuth { .. } => SaslStep::Challenge(String::new()),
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
            State::OAuth { mechanism, failed } => self.oauth_step(*mechanism, *failed, line),
        }
    }

    // ANCHOR: oauth_step
    /// A good token ends the exchange. A bad one gets the error report as a
    /// challenge; whatever the client answers, the login then fails.
    fn oauth_step(&mut self, mechanism: OAuthMechanism, failed: bool, line: &str) -> SaslStep {
        let Some(logins) = self.oauth else {
            return SaslStep::Done(false);
        };
        if failed {
            return SaslStep::Done(false);
        }
        let decoded = decode(mechanism, line);
        self.username = decoded.as_ref().map(|(user, _)| user.clone());
        let ok = decoded
            .is_some_and(|(user, token)| accepts(logins, &self.accepted.username, (&user, &token)));
        if ok {
            return SaslStep::Done(true);
        }
        self.state = State::OAuth {
            mechanism,
            failed: true,
        };
        SaslStep::Challenge(error_challenge(mechanism, &logins.scope))
    }
    // ANCHOR_END: oauth_step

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
#[path = "sasl_exchange_tests.rs"]
mod tests;
