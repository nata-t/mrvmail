use std::io;
use std::sync::Arc;

use super::server::FakeSmtp;
use crate::fake_server::{SaslExchange, SaslStep, Session, TlsMode};

/// The longest `AUTH` command line, CRLF included (RFC 4954 §4).
const MAX_COMMAND_LINE: usize = 512;

/// What to do after a command.
enum Flow {
    Continue,
    Close,
}

struct SmtpSession {
    session: Session,
    options: Arc<FakeSmtp>,
    authenticated: bool,
}

/// Runs one SMTP connection until `QUIT` or the client hangs up.
pub(super) async fn serve(session: Session, options: Arc<FakeSmtp>) -> io::Result<()> {
    let mut smtp = SmtpSession {
        session,
        options,
        authenticated: false,
    };
    smtp.send("220 fakeserver ESMTP ready").await?;
    while let Some(line) = smtp.session.conn.read_line().await? {
        let (verb, rest) = line.split_once(' ').unwrap_or((&line, ""));
        if let Flow::Close = smtp.handle(&verb.to_uppercase(), rest).await? {
            break;
        }
    }
    Ok(())
}

impl SmtpSession {
    async fn send(&mut self, line: &str) -> io::Result<()> {
        self.session.conn.write_line(line).await
    }

    async fn handle(&mut self, verb: &str, rest: &str) -> io::Result<Flow> {
        let logged = match verb {
            "AUTH" => format!("AUTH {}", rest.split(' ').next().unwrap_or_default()),
            _ => verb.to_owned(),
        };
        self.session.log.push(logged);
        match verb {
            "EHLO" => self.ehlo().await?,
            "HELO" | "NOOP" | "RSET" => self.send("250 ok").await?,
            "STARTTLS" => self.starttls().await?,
            "AUTH" => self.auth(rest).await?,
            "QUIT" => {
                self.send("221 done").await?;
                return Ok(Flow::Close);
            }
            _ => self.send("502 5.5.1 command not implemented").await?,
        }
        Ok(Flow::Continue)
    }

    fn offers_starttls(&self) -> bool {
        self.session.mode == TlsMode::StartTls && !self.session.conn.is_tls()
    }

    async fn ehlo(&mut self) -> io::Result<()> {
        let mut lines = vec!["250-fakeserver greets you", "250-8BITMIME", "250-SIZE"];
        if self.offers_starttls() {
            lines.push("250-STARTTLS");
        }
        for line in lines {
            self.send(line).await?;
        }
        if !self.options.mechanisms.is_empty() {
            let auth = format!("250-AUTH {}", self.options.mechanisms.join(" "));
            self.send(&auth).await?;
        }
        // The odd one: no "-" on the last line (RFC 5321 §4.2.1).
        self.send("250 HELP").await
    }

    async fn starttls(&mut self) -> io::Result<()> {
        if !self.offers_starttls() {
            return self.send("454 4.7.0 TLS not available").await;
        }
        self.send("220 Ready to start TLS").await?;
        let acceptor = self.session.acceptor.clone();
        self.session.conn.upgrade(&acceptor).await
    }

    async fn auth(&mut self, rest: &str) -> io::Result<()> {
        if self.authenticated {
            return self.send("503 5.5.1 You're already authenticated").await;
        }
        // The command line limit; SASL responses after it are exempt
        // (RFC 4954 §4, `SMTP_OAUTH2_handler.AUTH`).
        if format!("AUTH {rest}\r\n").len() > MAX_COMMAND_LINE {
            return self.send("500 5.5.2 Line too long").await;
        }
        let mut args = rest.split(' ');
        let mechanism = args.next().unwrap_or_default().to_uppercase();
        // RFC 4954 §4: "=" is an empty initial response.
        let initial = args.next().map(|arg| if arg == "=" { "" } else { arg });
        let options = Arc::clone(&self.options);
        let exchange = options
            .mechanisms
            .contains(&mechanism)
            .then(|| {
                SaslExchange::start(
                    &mechanism,
                    initial,
                    &options.accepted,
                    options.oauth.as_ref(),
                )
            })
            .flatten();
        let Some((exchange, step)) = exchange else {
            return self
                .send(&format!("504 5.5.4 AUTH {mechanism} not supported"))
                .await;
        };
        match self.run_exchange(exchange, step).await? {
            Some(true) => {
                self.authenticated = true;
                self.send("235 2.7.0 Hello friend!").await
            }
            Some(false) => {
                self.send("535 5.7.8 Wrong username or password, crook!")
                    .await
            }
            None => self.send("501 5.0.0 AUTH cancelled").await,
        }
    }

    /// Sends `334` challenges until the exchange ends; `None` if the client
    /// sent `*` or hung up.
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
            self.send(&format!("334 {challenge}")).await?;
            match self.session.conn.read_line().await? {
                Some(line) if line != "*" => step = exchange.next(&line),
                _ => return Ok(None),
            }
        }
    }
}
