use mrv_net::{Dialer, SaslClient, SaslMechanism, TlsPolicy};
use mrv_types::Security;
use zeroize::Zeroizing;

use super::VerifyError;
use super::wire::{Wire, greeting_within};
use crate::{EHLO_NAME, ServerConfig};

/// The longest `AUTH` line with an initial response, CRLF included
/// (RFC 4954 §4, the 512-byte command-line limit of RFC 5321 §4.5.3.1.4).
const MAX_AUTH_LINE: usize = 512;

/// One SMTP reply: its code and the text of each line.
pub(super) struct Reply {
    pub code: u16,
    pub lines: Vec<String>,
}

/// An SMTP connection up to `AUTH`: greeting, `EHLO`, `STARTTLS`.
pub(super) struct SmtpSession {
    wire: Wire,
    /// The mechanisms on the `EHLO` `AUTH` line, uppercased.
    pub(super) auth_mechanisms: Vec<String>,
    capabilities: Vec<String>,
    /// The text of the last refused `AUTH`, for an `OAuth2` error.
    pub(super) refusal: Option<String>,
}

impl SmtpSession {
    // ANCHOR: smtp_connect
    /// Connects, expects the `220` greeting and says `EHLO`. A STARTTLS
    /// server must offer and accept `STARTTLS`; then `EHLO` is said again,
    /// since the capabilities may change (`SmtpClient._actionEHLO`).
    pub(super) async fn connect(
        dialer: &impl Dialer,
        server: &ServerConfig,
        tls: TlsPolicy,
    ) -> Result<Self, VerifyError> {
        let mut session = Self {
            wire: Wire::open(dialer, server, tls).await?,
            auth_mechanisms: Vec::new(),
            capabilities: Vec::new(),
            refusal: None,
        };
        let plain = session.wire.is_plain();
        if greeting_within(plain, session.read_reply()).await?.code != 220 {
            return Err(VerifyError::protocol("not an SMTP greeting"));
        }
        let starttls = server.security == Security::StartTls;
        session.hello(starttls).await?;
        if starttls {
            if !session.capabilities.iter().any(|c| c == "STARTTLS") {
                return Err(VerifyError::StartTlsMissing);
            }
            if session.command("STARTTLS").await?.code != 220 {
                return Err(VerifyError::StartTlsMissing);
            }
            session.wire.start_tls(&server.host, tls).await?;
            session.hello(starttls).await?;
        }
        Ok(session)
    }
    // ANCHOR_END: smtp_connect

    /// `EHLO`, or `HELO` for a server without ESMTP, unless STARTTLS is
    /// required: only `EHLO` can offer it.
    async fn hello(&mut self, starttls: bool) -> Result<(), VerifyError> {
        let reply = self.command(&format!("EHLO {EHLO_NAME}")).await?;
        if reply.code == 250 {
            self.read_capabilities(&reply.lines);
            return Ok(());
        }
        if !matches!(reply.code, 500 | 502) {
            return Err(VerifyError::protocol("EHLO was refused"));
        }
        if starttls {
            return Err(VerifyError::StartTlsMissing);
        }
        self.auth_mechanisms.clear();
        self.capabilities.clear();
        match self.command(&format!("HELO {EHLO_NAME}")).await?.code {
            250 => Ok(()),
            _ => Err(VerifyError::protocol("HELO was refused")),
        }
    }

    /// Every line but the first is a capability; `AUTH` lists mechanisms.
    fn read_capabilities(&mut self, lines: &[String]) {
        self.auth_mechanisms.clear();
        self.capabilities.clear();
        for line in lines.iter().skip(1).map(|line| line.to_uppercase()) {
            match line.strip_prefix("AUTH ") {
                Some(names) => self.auth_mechanisms = names.split(' ').map(String::from).collect(),
                None => self
                    .capabilities
                    .extend(line.split(' ').next().map(String::from)),
            }
        }
    }

    // ANCHOR: smtp_authenticate
    /// Runs `AUTH`, with the initial response inline when the line fits
    /// 512 bytes, then answers each `334` challenge. `true` on `235`.
    pub(super) async fn authenticate(
        &mut self,
        client: &mut SaslClient<'_>,
        mechanism: SaslMechanism,
    ) -> Result<bool, VerifyError> {
        let mut reply = self.command(&auth_command(client, mechanism)).await?;
        while reply.code == 334 {
            let challenge = reply.lines.first().map_or("", String::as_str);
            match client.respond(challenge) {
                Ok(token) => self.wire.send(&token).await?,
                // RFC 4954 §4: "*" cancels the exchange.
                Err(_) => self.wire.send("*").await?,
            }
            reply = self.read_reply().await?;
        }
        if reply.code != 235 {
            self.refusal = Some(format!("{} {}", reply.code, reply.lines.join(" ")));
        }
        Ok(reply.code == 235)
    }
    // ANCHOR_END: smtp_authenticate

    /// Says goodbye; errors don't matter any more.
    pub(super) async fn quit(&mut self) {
        let _ = self.command("QUIT").await;
    }

    async fn command(&mut self, line: &str) -> Result<Reply, VerifyError> {
        self.wire.send(line).await?;
        self.read_reply().await
    }

    /// Reads `250-…` lines up to the last `250 …` (RFC 5321 §4.2.1).
    async fn read_reply(&mut self) -> Result<Reply, VerifyError> {
        let mut lines = Vec::new();
        loop {
            let line = self.wire.read_line().await?;
            let code = line
                .get(..3)
                .and_then(|code| code.parse().ok())
                .ok_or_else(|| VerifyError::protocol("not an SMTP reply"))?;
            let more = line.as_bytes().get(3) == Some(&b'-');
            lines.push(line.get(4..).unwrap_or_default().to_owned());
            if !more {
                return Ok(Reply { code, lines });
            }
        }
    }
}

/// `AUTH <name>`, with the initial response when one exists and the line
/// stays within [`MAX_AUTH_LINE`] (`SmtpClient._authenticateUser`).
fn auth_command(client: &mut SaslClient<'_>, mechanism: SaslMechanism) -> Zeroizing<String> {
    let bare = Zeroizing::new(format!("AUTH {}", mechanism.name()));
    let Some(initial) = client.initial_response() else {
        return bare;
    };
    let inline = Zeroizing::new(format!("{} {}", bare.as_str(), initial.as_str()));
    if inline.len() + 2 <= MAX_AUTH_LINE {
        client.mark_initial_sent();
        inline
    } else {
        bare
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plain_goes_inline_only_when_it_fits() {
        let mut client = SaslClient::new(SaslMechanism::Plain, "user", "password");
        let line = auth_command(&mut client, SaslMechanism::Plain);
        assert_eq!(*line, "AUTH PLAIN AHVzZXIAcGFzc3dvcmQ=");
        let long = "x".repeat(400);
        let mut client = SaslClient::new(SaslMechanism::Plain, &long, "password");
        assert_eq!(
            *auth_command(&mut client, SaslMechanism::Plain),
            "AUTH PLAIN"
        );
    }

    #[test]
    fn login_and_cram_md5_wait_for_a_challenge() {
        for mechanism in [SaslMechanism::Login, SaslMechanism::CramMd5] {
            let mut client = SaslClient::new(mechanism, "user", "password");
            assert_eq!(
                *auth_command(&mut client, mechanism),
                format!("AUTH {}", mechanism.name())
            );
        }
    }
}
