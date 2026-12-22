use std::future::Future;
use std::io;

use mrv_net::tls::upgrade_starttls;
use mrv_net::{Dialer, TlsPolicy, TlsStream};
use mrv_types::Security;
use tokio::io::{AsyncBufReadExt, AsyncReadExt, AsyncWriteExt, BufReader};
use tokio::net::TcpStream;

use super::{GREETING_TIMEOUT, VerifyError};
use crate::ServerConfig;

/// The longest reply line a login reads.
const MAX_LINE: u64 = 8 * 1024;

/// One mail server connection, read and written a line at a time, plain or
/// TLS. Lines that carry a token are never logged.
pub(super) enum Wire {
    Plain(BufReader<TcpStream>),
    Tls(Box<BufReader<TlsStream>>),
    /// After a failed `STARTTLS` handshake.
    Closed,
}

impl Wire {
    /// Dials `server` and, for implicit TLS, starts TLS before the greeting.
    pub(super) async fn open(
        dialer: &impl Dialer,
        server: &ServerConfig,
        tls: TlsPolicy,
    ) -> Result<Self, VerifyError> {
        let stream = dialer.dial(&server.host, server.port).await?;
        if server.security != Security::Tls {
            return Ok(Self::Plain(BufReader::new(stream)));
        }
        let stream = upgrade_starttls(stream, &server.host, tls).await?;
        Ok(Self::Tls(Box::new(BufReader::new(stream))))
    }

    /// Starts TLS after the server accepted `STARTTLS`. Anything it sent
    /// before the handshake is dropped (RFC 3207 §5).
    pub(super) async fn start_tls(
        &mut self,
        host: &str,
        tls: TlsPolicy,
    ) -> Result<(), VerifyError> {
        let Self::Plain(reader) = std::mem::replace(self, Self::Closed) else {
            return Err(VerifyError::protocol("TLS is already on"));
        };
        let stream = upgrade_starttls(reader.into_inner(), host, tls).await?;
        *self = Self::Tls(Box::new(BufReader::new(stream)));
        Ok(())
    }

    /// No TLS yet: an implicit-TLS server would stay silent here.
    pub(super) fn is_plain(&self) -> bool {
        matches!(self, Self::Plain(_))
    }

    /// The next line without its line ending.
    ///
    /// # Errors
    ///
    /// [`VerifyError::Network`] when the server hung up or the line is too long.
    pub(super) async fn read_line(&mut self) -> Result<String, VerifyError> {
        let mut line = String::new();
        let read = match self {
            Self::Plain(reader) => (&mut *reader).take(MAX_LINE).read_line(&mut line).await?,
            Self::Tls(reader) => (&mut **reader).take(MAX_LINE).read_line(&mut line).await?,
            Self::Closed => 0,
        };
        if read == 0 {
            return Err(io::Error::from(io::ErrorKind::UnexpectedEof).into());
        }
        Ok(line.trim_end_matches(['\r', '\n']).to_owned())
    }

    /// Sends `line` with CRLF.
    pub(super) async fn send(&mut self, line: &str) -> Result<(), VerifyError> {
        let bytes = zeroize::Zeroizing::new(format!("{line}\r\n"));
        match self {
            Self::Plain(reader) => write_all(reader.get_mut(), bytes.as_bytes()).await,
            Self::Tls(reader) => write_all(reader.get_mut(), bytes.as_bytes()).await,
            Self::Closed => Err(io::Error::from(io::ErrorKind::NotConnected).into()),
        }
    }
}

async fn write_all<W: AsyncWriteExt + Unpin>(
    writer: &mut W,
    bytes: &[u8],
) -> Result<(), VerifyError> {
    writer.write_all(bytes).await?;
    writer.flush().await?;
    Ok(())
}

// ANCHOR: greeting_within
/// Reads the greeting with `read`. On a `plain` connection a server that
/// says nothing for [`GREETING_TIMEOUT`] is most likely waiting for a TLS
/// handshake: the port expects SSL/TLS ([`VerifyError::NoGreeting`]).
pub(super) async fn greeting_within<T>(
    plain: bool,
    read: impl Future<Output = Result<T, VerifyError>>,
) -> Result<T, VerifyError> {
    if !plain {
        return read.await;
    }
    tokio::time::timeout(GREETING_TIMEOUT, read)
        .await
        .map_err(|_| VerifyError::NoGreeting)?
}
// ANCHOR_END: greeting_within
