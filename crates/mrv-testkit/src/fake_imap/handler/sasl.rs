//! AUTHENTICATE: the SASL exchange of `fake_server`, plus the CRAM-MD5
//! quirks of `test_imapCramMD5NoChallenge.js` (`IMAP_RFC2195_extension`).
use std::borrow::Cow;
use std::io;
use std::sync::Arc;

use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use imap_codec::imap_types::secret::Secret;

use super::session::SessionCtx;
use super::state::State;
use crate::OAuthLogins;
use crate::fake_imap::CramMd5Reply;
use crate::fake_server::{SaslExchange, SaslStep};

/// One AUTHENTICATE command: its tag, mechanism (uppercase) and initial
/// response.
pub(crate) struct AuthRequest<'a> {
    pub(crate) tag: &'a str,
    pub(crate) mechanism: &'a str,
    pub(crate) initial: Option<&'a Secret<Cow<'static, [u8]>>>,
}

impl SessionCtx {
    /// Runs one AUTHENTICATE. `oauth` lets the `OAuth2` extension accept
    /// tokens; the base server passes `None`.
    pub(crate) async fn authenticate(
        &mut self,
        request: AuthRequest<'_>,
        oauth: Option<&OAuthLogins>,
    ) -> io::Result<()> {
        let AuthRequest {
            tag,
            mechanism,
            initial,
        } = request;
        if !self.options.mechanisms.iter().any(|m| m == mechanism) {
            return self
                .tagged(tag, &format!("NO AUTH {mechanism} not supported"))
                .await;
        }
        if let Some(reply) = self.cram_md5_quirk(mechanism) {
            return self.tagged(tag, reply).await;
        }
        // RFC 4959: an empty initial response is sent as `=`.
        let initial = initial.map(|bytes| match bytes.declassify().as_ref() {
            [] => "=".to_owned(),
            bytes => STANDARD.encode(bytes),
        });
        let options = Arc::clone(&self.options);
        let started = SaslExchange::start(mechanism, initial.as_deref(), &options.accepted, oauth);
        let Some((exchange, step)) = started else {
            return self
                .tagged(tag, &format!("NO AUTH {mechanism} not supported"))
                .await;
        };
        match self.run_exchange(exchange, step).await? {
            Some(true) => {
                self.state = State::Authenticated;
                self.tagged(tag, "OK Hello friend!").await
            }
            Some(false) => {
                self.tagged(tag, "NO [AUTHENTICATIONFAILED] Wrong username or password")
                    .await
            }
            None => self.tagged(tag, "BAD AUTHENTICATE cancelled").await,
        }
    }

    /// The reply that replaces the CRAM-MD5 challenge, if the options ask
    /// for one.
    fn cram_md5_quirk(&self, mechanism: &str) -> Option<&'static str> {
        if mechanism != "CRAM-MD5" {
            return None;
        }
        match self.options.cram_md5_reply {
            CramMd5Reply::Challenge => None,
            CramMd5Reply::TaggedNo => Some("NO CRAM-MD5 isn't available"),
            // test_imapCramMD5NoChallenge.js: a client must not take it as a login.
            CramMd5Reply::TaggedOk => Some("OK"),
        }
    }

    /// Sends challenges until the exchange ends; `None` if the client sent
    /// `*` or hung up. Client lines are masked in the transcript.
    async fn run_exchange(
        &mut self,
        mut exchange: SaslExchange<'_>,
        mut step: SaslStep,
    ) -> io::Result<Option<bool>> {
        loop {
            let challenge = match step {
                SaslStep::Done(accepted) => {
                    if let Some(name) = exchange.username() {
                        self.session.users.push(name.to_owned());
                    }
                    return Ok(Some(accepted));
                }
                SaslStep::Challenge(challenge) => challenge,
            };
            self.send(format!("+ {challenge}").trim_end()).await?;
            let line = self.session.conn.read_line().await?;
            self.options.transcript.client("***");
            match line {
                Some(line) if line != "*" => step = exchange.next(&line),
                _ => return Ok(None),
            }
        }
    }
}
