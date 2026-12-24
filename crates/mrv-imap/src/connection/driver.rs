//! Drives `imap-next`'s sans-IO client over the transport: hands it the
//! bytes read, writes the bytes it produces, and returns its events.
use std::io;

use imap_next::client::{Client, Error as ClientError, Event, Options};
use imap_next::{Interrupt, Io, State};
use mrv_net::TlsPolicy;

use super::rectify::Rectifier;
use super::transport::Transport;
use crate::ImapError;

const READ_CHUNK: usize = 16 * 1024;

pub(crate) struct Wire {
    client: Client,
    transport: Transport,
    buffer: Vec<u8>,
    rectifier: Rectifier,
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
            rectifier: Rectifier::default(),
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
        Ok(())
    }

    /// The next event of the client, reading and writing as it needs.
    pub(crate) async fn next(&mut self) -> Result<Event, ImapError> {
        loop {
            match self.client.next() {
                Ok(event) => return Ok(event),
                Err(Interrupt::Io(Io::Output(bytes))) => self.transport.write_all(&bytes).await?,
                Err(Interrupt::Io(Io::NeedMoreInput)) => self.read_more().await?,
                Err(Interrupt::Error(error)) => skip_or_fail(&error)?,
            }
        }
    }

    async fn read_more(&mut self) -> Result<(), ImapError> {
        let read = self.transport.read(&mut self.buffer).await?;
        if read == 0 {
            return Err(ImapError::Network(io::ErrorKind::UnexpectedEof.into()));
        }
        let bytes = self.rectifier.feed(&self.buffer[..read]);
        self.client.enqueue_input(&bytes);
        Ok(())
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
