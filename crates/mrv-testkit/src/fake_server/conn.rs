use std::io;

use tokio::io::{AsyncBufReadExt, AsyncReadExt, AsyncWriteExt, BufReader};
use tokio::net::TcpStream;
use tokio_rustls::TlsAcceptor;
use tokio_rustls::server::TlsStream;

/// The longest command line a fake server reads.
const MAX_LINE: u64 = 8 * 1024;

/// One client connection, read and written a line at a time, plain or TLS.
pub(crate) enum Conn {
    Plain(BufReader<TcpStream>),
    Tls(Box<BufReader<TlsStream<TcpStream>>>),
    /// After a failed `STARTTLS` handshake.
    Closed,
}

impl Conn {
    /// Starts TLS right away (implicit TLS) or keeps the stream plain.
    pub(crate) async fn open(stream: TcpStream, tls: Option<&TlsAcceptor>) -> io::Result<Self> {
        match tls {
            Some(acceptor) => {
                let stream = acceptor.accept(stream).await?;
                Ok(Self::Tls(Box::new(BufReader::new(stream))))
            }
            None => Ok(Self::Plain(BufReader::new(stream))),
        }
    }

    pub(crate) fn is_tls(&self) -> bool {
        matches!(self, Self::Tls(_))
    }

    /// Switches a plain connection to TLS after `STARTTLS`. Anything the
    /// client sent before the handshake is dropped (RFC 3207 §5).
    pub(crate) async fn upgrade(&mut self, acceptor: &TlsAcceptor) -> io::Result<()> {
        let Self::Plain(reader) = std::mem::replace(self, Self::Closed) else {
            return Err(io::Error::other("TLS is already on"));
        };
        *self = Self::open(reader.into_inner(), Some(acceptor)).await?;
        Ok(())
    }

    /// The next line without its line ending; `None` when the client hung up.
    pub(crate) async fn read_line(&mut self) -> io::Result<Option<String>> {
        let mut line = String::new();
        let read = match self {
            Self::Plain(reader) => (&mut *reader).take(MAX_LINE).read_line(&mut line).await?,
            Self::Tls(reader) => (&mut **reader).take(MAX_LINE).read_line(&mut line).await?,
            Self::Closed => 0,
        };
        if read == 0 {
            return Ok(None);
        }
        Ok(Some(line.trim_end_matches(['\r', '\n']).to_owned()))
    }

    /// Sends `line` with CRLF.
    pub(crate) async fn write_line(&mut self, line: &str) -> io::Result<()> {
        let bytes = format!("{line}\r\n");
        match self {
            Self::Plain(reader) => write_all(reader.get_mut(), bytes.as_bytes()).await,
            Self::Tls(reader) => write_all(reader.get_mut(), bytes.as_bytes()).await,
            Self::Closed => Err(io::ErrorKind::NotConnected.into()),
        }
    }
}

async fn write_all<W: AsyncWriteExt + Unpin>(writer: &mut W, bytes: &[u8]) -> io::Result<()> {
    writer.write_all(bytes).await?;
    writer.flush().await
}
