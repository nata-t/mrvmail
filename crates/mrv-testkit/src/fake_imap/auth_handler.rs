use std::io;
use std::sync::Arc;

use super::command::{imap_args, split_command};
use super::server::{CramMd5Reply, FakeImap};
use crate::fake_server::{SaslExchange, SaslStep, Session, TlsMode};

/// What to do after a command.
enum Flow {
    Continue,
    Close,
}

struct ImapSession {
    session: Session,
    options: Arc<FakeImap>,
}

/// Runs one IMAP connection until `LOGOUT` or the client hangs up.
pub(super) async fn serve(session: Session, options: Arc<FakeImap>) -> io::Result<()> {
    let mut imap = ImapSession { session, options };
    imap.send("* OK IMAP4rev1 Fakeserver started up").await?;
    while let Some(line) = imap.session.conn.read_line().await? {
        let Some((tag, command, rest)) = split_command(&line) else {
            imap.send("* BAD missing tag or command").await?;
            continue;
        };
        if let Flow::Close = imap.handle(tag, &command, rest).await? {
            break;
        }
    }
    Ok(())
}

impl ImapSession {
    async fn send(&mut self, line: &str) -> io::Result<()> {
        self.session.conn.write_line(line).await
    }

    async fn handle(&mut self, tag: &str, command: &str, rest: &str) -> io::Result<Flow> {
        let logged = match command {
            // The mechanism only: an initial response (SASL-IR) is a credential.
            "AUTHENTICATE" => {
                let mechanism = rest.split(' ').next().unwrap_or_default();
                format!("AUTHENTICATE {}", mechanism.to_uppercase())
            }
            _ => command.to_owned(),
        };
        self.session.log.push(logged);
        match command {
            "CAPABILITY" => self.capability(tag).await?,
            "NOOP" => self.send(&format!("{tag} OK NOOP completed")).await?,
            "STARTTLS" => self.starttls(tag).await?,
            "LOGIN" => self.login(tag, rest).await?,
            "AUTHENTICATE" => self.authenticate(tag, rest).await?,
            "LOGOUT" => {
                self.send("* BYE IMAP4rev1 Logging out").await?;
                self.send(&format!("{tag} OK LOGOUT completed")).await?;
                return Ok(Flow::Close);
            }
            _ => self.send(&format!("{tag} BAD unknown command")).await?,
        }
        Ok(Flow::Continue)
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
        self.send(&format!("{tag} OK CAPABILITY completed")).await
    }

    async fn starttls(&mut self, tag: &str) -> io::Result<()> {
        if !self.offers_starttls() {
            return self
                .send(&format!("{tag} BAD STARTTLS not supported"))
                .await;
        }
        self.send(&format!("{tag} OK Begin TLS negotiation now"))
            .await?;
        let acceptor = self.session.acceptor.clone();
        self.session.conn.upgrade(&acceptor).await
    }

    async fn login(&mut self, tag: &str, rest: &str) -> io::Result<()> {
        if self.options.login_disabled {
            let reply = format!("{tag} BAD old-style LOGIN is disabled, use AUTHENTICATE");
            return self.send(&reply).await;
        }
        let args = imap_args(rest);
        if let Some(user) = args.first() {
            self.session.users.push(user.clone());
        }
        let accepted = &self.options.accepted;
        let reply = match args.as_slice() {
            [user, pass] if *user == accepted.username && *pass == accepted.password => {
                format!("{tag} OK authenticated")
            }
            _ => format!("{tag} NO [AUTHENTICATIONFAILED] invalid password"),
        };
        self.send(&reply).await
    }

    async fn authenticate(&mut self, tag: &str, rest: &str) -> io::Result<()> {
        let mut args = rest.split(' ');
        let mechanism = args.next().unwrap_or_default().to_uppercase();
        let initial = args.next();
        if !self.options.mechanisms.contains(&mechanism) {
            let reply = format!("{tag} NO AUTH {mechanism} not supported");
            return self.send(&reply).await;
        }
        if let Some(reply) = self.cram_md5_quirk(tag, &mechanism) {
            return self.send(&reply).await;
        }
        let options = Arc::clone(&self.options);
        let oauth = options.oauth.as_ref();
        let Some((exchange, step)) =
            SaslExchange::start(&mechanism, initial, &options.accepted, oauth)
        else {
            return self
                .send(&format!("{tag} NO AUTH {mechanism} not supported"))
                .await;
        };
        let accepted = self.run_exchange(exchange, step).await?;
        match accepted {
            Some(true) => self.send(&format!("{tag} OK Hello friend!")).await,
            Some(false) => {
                self.send(&format!(
                    "{tag} NO [AUTHENTICATIONFAILED] Wrong username or password"
                ))
                .await
            }
            None => {
                self.send(&format!("{tag} BAD AUTHENTICATE cancelled"))
                    .await
            }
        }
    }

    /// The reply that replaces the CRAM-MD5 challenge, if the options ask
    /// for one.
    fn cram_md5_quirk(&self, tag: &str, mechanism: &str) -> Option<String> {
        if mechanism != "CRAM-MD5" {
            return None;
        }
        match self.options.cram_md5_reply {
            CramMd5Reply::Challenge => None,
            CramMd5Reply::TaggedNo => Some(format!("{tag} NO CRAM-MD5 isn't available")),
            CramMd5Reply::TaggedOk => Some(format!("{tag} OK")),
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
