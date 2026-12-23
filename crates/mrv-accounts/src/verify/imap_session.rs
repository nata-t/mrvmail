use mrv_net::{Dialer, SaslClient, SaslMechanism, TlsPolicy};
use mrv_types::Security;
use zeroize::Zeroizing;

use super::VerifyError;
use super::wire::{Wire, greeting_within};
use crate::ServerConfig;

/// How a tagged IMAP reply ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Status {
    Ok,
    No,
    Bad,
}

/// An IMAP connection up to the login: greeting, capabilities, STARTTLS.
pub(super) struct ImapSession {
    wire: Wire,
    next_tag: u32,
    capabilities: Vec<String>,
    /// The server greeted with `PREAUTH`: already signed in.
    pub(super) preauth: bool,
    /// The text of the last refused `AUTHENTICATE`, for an `OAuth2` error.
    pub(super) refusal: Option<String>,
}

impl ImapSession {
    // ANCHOR: imap_connect
    /// Connects, reads the greeting and the capabilities and, for a
    /// STARTTLS server, upgrades and asks for them again: they may change
    /// once TLS is on (RFC 9051 §6.2.1).
    pub(super) async fn connect(
        dialer: &impl Dialer,
        server: &ServerConfig,
        tls: TlsPolicy,
    ) -> Result<Self, VerifyError> {
        let wire = Wire::open(dialer, server, tls).await?;
        let mut session = Self {
            wire,
            next_tag: 1,
            capabilities: Vec::new(),
            preauth: false,
            refusal: None,
        };
        let plain = session.wire.is_plain();
        let greeting = greeting_within(plain, session.wire.read_line()).await?;
        session.preauth = greeting.starts_with("* PREAUTH");
        if !session.preauth && !greeting.starts_with("* OK") {
            return Err(VerifyError::protocol("not an IMAP greeting"));
        }
        session.refresh_capabilities().await?;
        if server.security == Security::StartTls {
            session.start_tls(&server.host, tls).await?;
        }
        Ok(session)
    }
    // ANCHOR_END: imap_connect

    async fn start_tls(&mut self, host: &str, tls: TlsPolicy) -> Result<(), VerifyError> {
        if !self.has("STARTTLS") {
            return Err(VerifyError::StartTlsMissing);
        }
        if self.command("STARTTLS").await? != Status::Ok {
            return Err(VerifyError::StartTlsMissing);
        }
        self.wire.start_tls(host, tls).await?;
        self.refresh_capabilities().await
    }

    async fn refresh_capabilities(&mut self) -> Result<(), VerifyError> {
        let tag = self.send_tagged("CAPABILITY").await?;
        let (status, lines) = self.tagged_reply(&tag).await?;
        if status != Status::Ok {
            return Err(VerifyError::protocol("CAPABILITY failed"));
        }
        self.capabilities = lines
            .iter()
            .filter_map(|line| line.strip_prefix("* CAPABILITY "))
            .flat_map(str::split_whitespace)
            .map(str::to_uppercase)
            .collect();
        Ok(())
    }

    /// The server listed `capability`, such as `AUTH=PLAIN`.
    pub(super) fn has(&self, capability: &str) -> bool {
        self.capabilities.iter().any(|c| c == capability)
    }

    /// Sends a command and waits for its tagged reply. The line is wiped
    /// after sending, as it may be `LOGIN` with the password.
    pub(super) async fn command(&mut self, command: &str) -> Result<Status, VerifyError> {
        let tag = self.send_tagged(command).await?;
        Ok(self.tagged_reply(&tag).await?.0)
    }

    // ANCHOR: imap_authenticate
    /// Runs `AUTHENTICATE`, with the initial response inline when the
    /// server says `SASL-IR` (RFC 4959), answering each `+` challenge. A
    /// tagged `OK` before the client said anything isn't a login:
    /// Thunderbird's `test_imapCramMD5NoChallenge.js` server does exactly that.
    pub(super) async fn authenticate(
        &mut self,
        client: &mut SaslClient<'_>,
        mechanism: SaslMechanism,
    ) -> Result<Status, VerifyError> {
        let mut command = Zeroizing::new(format!("AUTHENTICATE {}", mechanism.name()));
        let mut answered = false;
        if let Some(initial) = client.initial_response().filter(|_| self.has("SASL-IR")) {
            command.push(' ');
            command.push_str(&initial);
            client.mark_initial_sent();
            answered = true;
        }
        let tag = self.send_tagged(&command).await?;
        loop {
            let line = self.wire.read_line().await?;
            if let Some(status) = tagged_status(&line, &tag) {
                if status != Status::Ok {
                    self.refusal = Some(line.splitn(3, ' ').nth(2).unwrap_or_default().to_owned());
                }
                return Ok(if answered { status } else { Status::No });
            }
            let Some(challenge) = line.strip_prefix('+') else {
                continue;
            };
            match client.respond(challenge.trim_start()) {
                Ok(token) => self.wire.send(&token).await?,
                // RFC 9051 §6.2.2: "*" cancels the exchange.
                Err(_) => self.wire.send("*").await?,
            }
            answered = true;
        }
    }
    // ANCHOR_END: imap_authenticate

    /// Says goodbye; errors don't matter any more.
    pub(super) async fn logout(&mut self) {
        let _ = self.command("LOGOUT").await;
    }

    async fn send_tagged(&mut self, command: &str) -> Result<String, VerifyError> {
        let tag = self.next_tag.to_string();
        self.next_tag += 1;
        let line = Zeroizing::new(format!("{tag} {command}"));
        self.wire.send(&line).await?;
        Ok(tag)
    }

    async fn tagged_reply(&mut self, tag: &str) -> Result<(Status, Vec<String>), VerifyError> {
        let mut untagged = Vec::new();
        loop {
            let line = self.wire.read_line().await?;
            if let Some(status) = tagged_status(&line, tag) {
                return Ok((status, untagged));
            }
            untagged.push(line);
        }
    }
}

/// The status of `line` if it is the tagged reply to `tag`.
fn tagged_status(line: &str, tag: &str) -> Option<Status> {
    let rest = line.strip_prefix(tag)?.strip_prefix(' ')?;
    let word = rest.split(' ').next().unwrap_or_default().to_uppercase();
    Some(match word.as_str() {
        "OK" => Status::Ok,
        "NO" => Status::No,
        _ => Status::Bad,
    })
}
