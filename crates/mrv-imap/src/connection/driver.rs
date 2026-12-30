//! Drives `imap-next`'s sans-IO client over the transport: hands it the
//! bytes read, writes the bytes it produces, and returns its events.
use std::io;
use std::time::{Duration, Instant};

use imap_next::client::{Client, Error as ClientError, Event, Options};
use imap_next::{Interrupt, Io, State};
use mrv_net::TlsPolicy;

use super::deflate::Deflate;
use super::rectify::Rectifier;
use super::timeouts;
use super::transport::Transport;
use crate::ImapError;

const READ_CHUNK: usize = 16 * 1024;

pub(crate) struct Wire {
    client: Client,
    transport: Transport,
    buffer: Vec<u8>,
    /// Bytes read but not yet given to the client, from `start` on.
    unread: Vec<u8>,
    start: usize,
    rectifier: Rectifier,
    deflate: Option<Deflate>,
    /// How long one read or write may wait (`timeouts.rs`).
    limit: Duration,
    /// When the last write went out, until the first read after it.
    wrote_at: Option<Instant>,
}

/// Thunderbird splits lines on LF alone too (`nsMsgLineStreamBuffer`).
fn options(discard_greeting: bool) -> Options {
    let mut options = Options::default();
    options.crlf_relaxed = true;
    options.discard_greeting = discard_greeting;
    options
}

impl Wire {
    pub(crate) fn new(transport: Transport) -> Self {
        Self {
            client: Client::new(options(false)),
            transport,
            buffer: vec![0; READ_CHUNK],
            unread: Vec::new(),
            start: 0,
            rectifier: Rectifier::default(),
            deflate: None,
            limit: timeouts::CONNECT,
            wrote_at: None,
        }
    }

    pub(crate) fn client_mut(&mut self) -> &mut Client {
        &mut self.client
    }

    pub(crate) fn is_tls(&self) -> bool {
        self.transport.is_tls()
    }

    /// Upgrades to TLS after `STARTTLS` was accepted. The client starts
    /// over, so nothing the server sent before the handshake is ever read
    /// (RFC 3207 §5, the STARTTLS command injection attack).
    pub(crate) async fn start_tls(
        &mut self,
        host: &str,
        policy: TlsPolicy,
    ) -> Result<(), ImapError> {
        self.transport.start_tls(host, policy).await?;
        self.client = Client::new(options(true));
        self.rectifier = Rectifier::default();
        (self.unread, self.start) = (Vec::new(), 0);
        Ok(())
    }

    // ANCHOR: start_compression
    /// Switches both directions to DEFLATE after the `OK` to COMPRESS. What
    /// was already read after that `OK` is compressed too: Dovecot sends its
    /// first block in the same packet (`BeginCompressing`).
    pub(crate) fn start_compression(&mut self) -> Result<(), ImapError> {
        let mut deflate = Deflate::new();
        let pending = self.unread.split_off(self.start);
        (self.unread, self.start) = (deflate.inflate(&pending)?, 0);
        self.deflate = Some(deflate);
        Ok(())
    }
    // ANCHOR_END: start_compression

    pub(crate) fn is_compressed(&self) -> bool {
        self.deflate.is_some()
    }

    pub(crate) fn is_open(&self) -> bool {
        !matches!(self.transport, Transport::Closed)
    }

    pub(crate) fn set_limit(&mut self, limit: Duration) {
        self.limit = limit;
    }

    /// Drops the connection: after a timeout or a reply out of step, the
    /// session can't be trusted.
    pub(crate) fn close(&mut self) {
        self.transport = Transport::Closed;
    }

    /// The next event of the client, reading and writing as it needs.
    pub(crate) async fn next(&mut self) -> Result<Event, ImapError> {
        loop {
            match self.client.next() {
                Ok(event) => return Ok(event),
                Err(Interrupt::Io(Io::Output(bytes))) => self.write(&bytes).await?,
                Err(Interrupt::Io(Io::NeedMoreInput)) => self.read_more().await?,
                Err(Interrupt::Error(error)) => skip_or_fail(&error)?,
            }
        }
    }

    pub(crate) async fn write(&mut self, bytes: &[u8]) -> Result<(), ImapError> {
        self.wrote_at = Some(Instant::now());
        match &mut self.deflate {
            Some(deflate) => {
                let compressed = deflate.deflate(bytes)?;
                within(self.limit, self.transport.write_all(&compressed)).await
            }
            None => within(self.limit, self.transport.write_all(bytes)).await,
        }
    }

    /// Gives the client its next line or literal run, reading from the
    /// server only when no whole one is waiting.
    async fn read_more(&mut self) -> Result<(), ImapError> {
        loop {
            if let Some((used, unit)) = self.rectifier.take_unit(&self.unread[self.start..]) {
                self.start += used;
                self.client.enqueue_input(&unit);
                return Ok(());
            }
            self.unread.drain(..self.start);
            self.start = 0;
            let read = within(self.limit, self.transport.read(&mut self.buffer)).await?;
            if read == 0 {
                return Err(ImapError::Network(io::ErrorKind::UnexpectedEof.into()));
            }
            if let Some(at) = self.wrote_at.take() {
                tracing::debug!(
                    ms = at.elapsed().as_millis(),
                    bytes = read,
                    compressed = self.deflate.is_some(),
                    "imap: first bytes after a write"
                );
            }
            match &mut self.deflate {
                Some(deflate) => self.unread.extend(deflate.inflate(&self.buffer[..read])?),
                None => self.unread.extend_from_slice(&self.buffer[..read]),
            }
        }
    }
}

/// `io` within `limit`, or [`ImapError::Timeout`].
async fn within<T>(
    limit: Duration,
    io: impl Future<Output = io::Result<T>>,
) -> Result<T, ImapError> {
    match tokio::time::timeout(limit, io).await {
        Ok(result) => Ok(result?),
        Err(_) => Err(ImapError::Timeout),
    }
}

/// A line the codec can't parse is dropped, as Thunderbird drops what its
/// parser doesn't know; the quirks it must understand were rewritten by the
/// [`Rectifier`] first. An overlong response ends the connection.
fn skip_or_fail(error: &ClientError) -> Result<(), ImapError> {
    match error {
        ClientError::MalformedMessage { discarded_bytes }
        | ClientError::ExpectedCrlfGotLf { discarded_bytes } => {
            let line = String::from_utf8_lossy(discarded_bytes.declassify());
            tracing::warn!(line = %line.trim_end(), "dropped an IMAP response that doesn't parse");
            Ok(())
        }
        ClientError::ResponseTooLong { .. } => Err(ImapError::protocol("response too long")),
    }
}
