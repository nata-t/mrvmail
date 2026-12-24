//! The commands of the not-authenticated state, plus CAPABILITY, NOOP and
//! LOGOUT (`IMAP_RFC3501_handler`).
use std::io;

use imap_codec::imap_types::command::CommandBody;

use super::sasl::AuthRequest;
use super::session::{Flow, SessionCtx};
use super::state::State;
use crate::fake_server::TlsMode;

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
                let mechanism = mechanism.as_ref().to_uppercase();
                let request = AuthRequest {
                    tag,
                    mechanism: &mechanism,
                    initial: initial_response.as_ref(),
                };
                self.authenticate(request, None).await?;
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

    /// The base capabilities, then each extension's, then the mechanisms.
    async fn capability(&mut self, tag: &str) -> io::Result<()> {
        let mut capa = String::from("* CAPABILITY IMAP4rev1 CLIENTID");
        if self.options.login_disabled {
            capa.push_str(" LOGINDISABLED");
        }
        if self.offers_starttls() {
            capa.push_str(" STARTTLS");
        }
        for name in self
            .options
            .extensions
            .iter()
            .flat_map(|e| e.capabilities())
        {
            capa.push(' ');
            capa.push_str(&name);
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
}
