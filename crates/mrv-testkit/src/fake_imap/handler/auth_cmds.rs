//! The commands of the not-authenticated state, plus CAPABILITY, NOOP and
//! LOGOUT (`IMAP_RFC3501_handler`, `IMAP_RFC2195_extension`).
use std::io;
use std::sync::Arc;

use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use imap_codec::imap_types::command::CommandBody;

use super::session::{Flow, SessionCtx};
use super::state::State;
use crate::fake_imap::CramMd5Reply;
use crate::fake_server::{SaslExchange, SaslStep, TlsMode};

impl SessionCtx {
    /// Runs `body` if it's one of these commands; `None` otherwise.
    pub(crate) async fn auth_command(
        &mut self,
        tag: &str,
        body: &CommandBody<'static>,
    ) -> io::Result<Option<Flow>> {
        match body {
            CommandBody::Capability => self.capability(tag).await?,
            CommandBody::Noop => self.tagged(tag, "OK NOOP completed").await?,
            CommandBody::StartTLS => self.starttls(tag).await?,
            CommandBody::Login { username, password } => {
                let user = String::from_utf8_lossy(username.as_ref()).into_owned();
                let pass = String::from_utf8_lossy(password.declassify().as_ref()).into_owned();
                self.login(tag, &user, &pass).await?;
            }
            CommandBody::Authenticate {
                mechanism,
                initial_response,
            } => {
                // RFC 4959: an empty initial response is sent as `=`.
                let initial =
                    initial_response
                        .as_ref()
                        .map(|bytes| match bytes.declassify().as_ref() {
                            [] => "=".to_owned(),
                            bytes => STANDARD.encode(bytes),
                        });
                let mechanism = mechanism.as_ref().to_uppercase();
                self.authenticate(tag, &mechanism, initial.as_deref())
                    .await?;
            }
            CommandBody::Logout => {
                self.send("* BYE IMAP4rev1 Logging out").await?;
                self.tagged(tag, "OK LOGOUT completed").await?;
                return Ok(Some(Flow::Close));
            }
            _ => return Ok(None),
        }
        Ok(Some(Flow::Continue))
    }

    fn offers_starttls(&self) -> bool {
        self.session.mode == TlsMode::StartTls && !self.session.conn.is_tls()
    }

    async fn capability(&mut self, tag: &str) -> io::Result<()> {
        let mut capa = String::from("* CAPABILITY IMAP4rev1 CLIENTID");
        if self.options.login_disabled {
            capa.push_str(" LOGINDISABLED");
        }
        if self.offers_starttls() {
            capa.push_str(" STARTTLS");
        }
        if self.options.oauth.is_some() {
            capa.push_str(" SASL-IR");
        }
        for mechanism in &self.options.mechanisms {
            capa.push_str(" AUTH=");
            capa.push_str(mechanism);
        }
        self.send(&capa).await?;
        self.tagged(tag, "OK CAPABILITY completed").await
    }

    async fn starttls(&mut self, tag: &str) -> io::Result<()> {
        if !self.offers_starttls() {
            return self.tagged(tag, "BAD STARTTLS not supported").await;
        }
        self.tagged(tag, "OK Begin TLS negotiation now").await?;
        let acceptor = self.session.acceptor.clone();
        self.session.conn.upgrade(&acceptor).await
    }

    async fn login(&mut self, tag: &str, user: &str, pass: &str) -> io::Result<()> {
        if self.options.login_disabled {
            let text = "BAD old-style LOGIN is disabled, use AUTHENTICATE";
            return self.tagged(tag, text).await;
        }
        self.session.users.push(user.to_owned());
        let accepted = &self.options.accepted;
        if user == accepted.username && pass == accepted.password {
            self.state = State::Authenticated;
            return self.tagged(tag, "OK authenticated").await;
        }
        self.tagged(tag, "NO [AUTHENTICATIONFAILED] invalid password")
            .await
    }

    async fn authenticate(
        &mut self,
        tag: &str,
        mechanism: &str,
        initial: Option<&str>,
    ) -> io::Result<()> {
        if !self.options.mechanisms.iter().any(|m| m == mechanism) {
            return self
                .tagged(tag, &format!("NO AUTH {mechanism} not supported"))
                .await;
        }
        if let Some(reply) = self.cram_md5_quirk(mechanism) {
            return self.tagged(tag, reply).await;
        }
        let options = Arc::clone(&self.options);
        let started = SaslExchange::start(
            mechanism,
            initial,
            &options.accepted,
            options.oauth.as_ref(),
        );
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
    /// `*` or hung up.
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
            match self.session.conn.read_line().await? {
                Some(line) if line != "*" => step = exchange.next(&line),
                _ => return Ok(None),
            }
        }
    }
}
