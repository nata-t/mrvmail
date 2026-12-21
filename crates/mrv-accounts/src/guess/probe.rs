use std::io;
use std::time::Duration;

use mrv_net::tls::upgrade_starttls;
use mrv_net::{Dialer, TlsPolicy};
use mrv_types::{Protocol, Security};
use tokio::io::{AsyncBufReadExt, AsyncRead, AsyncReadExt, AsyncWrite, AsyncWriteExt, BufReader};

use super::{HostTry, ProbeError};

/// The name we give in `EHLO`: an address literal that tells the server
/// nothing (Thunderbird sends `we-guess.mozilla.org`).
pub const EHLO_NAME: &str = "[127.0.0.1]";

/// The longest line and the most lines a probe reads.
const MAX_LINE: u64 = 4096;
const MAX_LINES: usize = 200;

// ANCHOR: probe
/// Connects to one try and runs the capability chat (`CMDS`): IMAP
/// `1 CAPABILITY` and `2 LOGOUT`, SMTP `EHLO` and `QUIT`. Returns every line
/// the server sent. Implicit TLS starts before the greeting with `tls`;
/// a STARTTLS try stays plain, as Thunderbird's does, and only checks that
/// `STARTTLS` is offered.
///
/// # Errors
///
/// [`ProbeError::Cert`] for a refused certificate, `Timeout` after
/// `timeout`, `StartTlsMissing`, `Greeting`, or `Io`.
pub async fn probe(
    dialer: &impl Dialer,
    try_: &HostTry,
    tls: TlsPolicy,
    timeout: Duration,
) -> Result<Vec<String>, ProbeError> {
    let lines = tokio::time::timeout(timeout, connect_and_chat(dialer, try_, tls))
        .await
        .map_err(|_| ProbeError::Timeout)??;
    if try_.security == Security::StartTls && !has_starttls(&lines) {
        return Err(ProbeError::StartTlsMissing);
    }
    Ok(lines)
}
// ANCHOR_END: probe

async fn connect_and_chat(
    dialer: &impl Dialer,
    try_: &HostTry,
    tls: TlsPolicy,
) -> Result<Vec<String>, ProbeError> {
    let stream = dialer.dial(&try_.host, try_.port).await?;
    if try_.security == Security::Tls {
        let stream = upgrade_starttls(stream, &try_.host, tls).await?;
        return chat(stream, try_.protocol).await;
    }
    chat(stream, try_.protocol).await
}

/// The server offers `STARTTLS` somewhere in its reply (`_hasSTARTTLS`).
#[must_use]
pub fn has_starttls(lines: &[String]) -> bool {
    lines
        .iter()
        .any(|line| line.to_uppercase().contains("STARTTLS"))
}

fn commands(protocol: Protocol) -> [String; 2] {
    match protocol {
        Protocol::Imap => ["1 CAPABILITY".into(), "2 LOGOUT".into()],
        Protocol::Smtp => [format!("EHLO {EHLO_NAME}"), "QUIT".into()],
    }
}

fn greets(protocol: Protocol, line: &str) -> bool {
    match protocol {
        Protocol::Imap => line.starts_with("* OK") || line.starts_with("* PREAUTH"),
        Protocol::Smtp => line.starts_with("220"),
    }
}

/// `line` ends the reply to the command at `index` (`None`: the greeting).
fn ends_reply(protocol: Protocol, index: Option<usize>, line: &str) -> bool {
    match (protocol, index) {
        (Protocol::Imap, None) => true,
        (Protocol::Imap, Some(index)) => line.starts_with(&format!("{} ", index + 1)),
        // "250-…" continues a reply, "250 …" ends it (RFC 5321 §4.2.1).
        (Protocol::Smtp, _) => line.as_bytes().get(3).is_none_or(|&byte| byte == b' '),
    }
}

async fn chat<S: AsyncRead + AsyncWrite + Unpin>(
    stream: S,
    protocol: Protocol,
) -> Result<Vec<String>, ProbeError> {
    let mut wire = Wire {
        reader: BufReader::new(stream),
        lines: Vec::new(),
    };
    wire.read_reply(protocol, None).await?;
    if !wire
        .lines
        .first()
        .is_some_and(|line| greets(protocol, line))
    {
        return Err(ProbeError::Greeting(wire.lines.concat()));
    }
    let [capability, goodbye] = commands(protocol);
    wire.send(&capability).await?;
    wire.read_reply(protocol, Some(0)).await?;
    wire.send(&goodbye).await?;
    // The server may hang up instead of answering the goodbye.
    match wire.read_reply(protocol, Some(1)).await {
        Err(error) if error.kind() == io::ErrorKind::UnexpectedEof => {}
        other => other?,
    }
    Ok(wire.lines)
}

struct Wire<S> {
    reader: BufReader<S>,
    lines: Vec<String>,
}

impl<S: AsyncRead + AsyncWrite + Unpin> Wire<S> {
    async fn send(&mut self, command: &str) -> io::Result<()> {
        let stream = self.reader.get_mut();
        stream
            .write_all(format!("{command}\r\n").as_bytes())
            .await?;
        stream.flush().await
    }

    async fn read_reply(&mut self, protocol: Protocol, index: Option<usize>) -> io::Result<()> {
        loop {
            let mut line = String::new();
            let read = (&mut self.reader)
                .take(MAX_LINE)
                .read_line(&mut line)
                .await?;
            if read == 0 {
                return Err(io::ErrorKind::UnexpectedEof.into());
            }
            if self.lines.len() >= MAX_LINES {
                return Err(io::Error::new(io::ErrorKind::InvalidData, "reply too long"));
            }
            let line = line.trim_end_matches(['\r', '\n']).to_owned();
            let done = ends_reply(protocol, index, &line);
            self.lines.push(line);
            if done {
                return Ok(());
            }
        }
    }
}

#[cfg(test)]
#[path = "probe_tests.rs"]
mod tests;
