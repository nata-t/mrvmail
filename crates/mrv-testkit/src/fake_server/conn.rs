use std::io;

use tokio::io::{AsyncBufReadExt, AsyncReadExt, AsyncWriteExt, BufReader};
use tokio::net::TcpStream;
use tokio_rustls::TlsAcceptor;
use tokio_rustls::server::TlsStream;

use super::deflate_conn::DeflateConn;

/// The longest command line a fake server reads.
pub(crate) const MAX_LINE: u64 = 8 * 1024;

/// One client connection, read and written a line at a time, plain or TLS.
pub(crate) enum Conn {
    Plain(BufReader<TcpStream>),
    Tls(Box<BufReader<TlsStream<TcpStream>>>),
    /// After COMPRESS=DEFLATE.
    Deflate(Box<DeflateConn>),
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
        match self {
            Self::Tls(_) => true,
            Self::Deflate(deflate) => deflate.is_tls(),
            Self::Plain(_) | Self::Closed => false,
        }
    }

    pub(crate) fn is_compressed(&self) -> bool {
        matches!(self, Self::Deflate(_))
    }

    /// Sends `last_plain` uncompressed, then compresses everything (RFC 4978).
    pub(crate) async fn start_deflate(&mut self, last_plain: &[u8]) -> io::Result<()> {
        let inner = std::mem::replace(self, Self::Closed);
        *self = Self::Deflate(Box::new(DeflateConn::start(inner, last_plain).await?));
        Ok(())
    }

    /// One read from the plain or TLS stream, under any compression.
    pub(crate) async fn raw_read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
        match self {
            Self::Plain(reader) => reader.read(buffer).await,
            Self::Tls(reader) => reader.read(buffer).await,
            Self::Deflate(_) | Self::Closed => Err(io::ErrorKind::NotConnected.into()),
        }
    }

    /// Writes to the plain or TLS stream, under any compression.
    pub(crate) async fn raw_write(&mut self, bytes: &[u8]) -> io::Result<()> {
        match self {
            Self::Plain(reader) => write_all(reader.get_mut(), bytes).await,
            Self::Tls(reader) => write_all(reader.get_mut(), bytes).await,
            Self::Deflate(_) | Self::Closed => Err(io::ErrorKind::NotConnected.into()),
        }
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
        if let Self::Deflate(deflate) = self {
            let line = deflate.read_raw_line().await?;
            return Ok(line.map(|l| {
                String::from_utf8_lossy(&l)
                    .trim_end_matches(['\r', '\n'])
                    .to_owned()
            }));
        }
        let mut line = String::new();
        let read = match self {
            Self::Plain(reader) => (&mut *reader).take(MAX_LINE).read_line(&mut line).await?,
            Self::Tls(reader) => (&mut **reader).take(MAX_LINE).read_line(&mut line).await?,
            Self::Deflate(_) | Self::Closed => 0,
        };
        if read == 0 {
            return Ok(None);
        }
        Ok(Some(line.trim_end_matches(['\r', '\n']).to_owned()))
    }

    /// The next line with its line ending, as bytes; `None` when the client
    /// hung up.
    pub(crate) async fn read_raw_line(&mut self) -> io::Result<Option<Vec<u8>>> {
        if let Self::Deflate(deflate) = self {
            return deflate.read_raw_line().await;
        }
        let mut line = Vec::new();
        let read = match self {
            Self::Plain(reader) => {
                (&mut *reader)
                    .take(MAX_LINE)
                    .read_until(b'\n', &mut line)
                    .await?
            }
            Self::Tls(reader) => {
                (&mut **reader)
                    .take(MAX_LINE)
                    .read_until(b'\n', &mut line)
                    .await?
            }
            Self::Deflate(_) | Self::Closed => 0,
        };
        Ok((read > 0).then_some(line))
    }

    /// Exactly `len` bytes: the data of a literal.
    pub(crate) async fn read_bytes(&mut self, len: usize) -> io::Result<Vec<u8>> {
        let mut bytes = vec![0; len];
        match self {
            Self::Plain(reader) => reader.read_exact(&mut bytes).await?,
            Self::Tls(reader) => reader.read_exact(&mut bytes).await?,
            Self::Deflate(deflate) => return deflate.read_bytes(len).await,
            Self::Closed => return Err(io::ErrorKind::NotConnected.into()),
        };
        Ok(bytes)
    }

    /// Sends bytes as they are.
    pub(crate) async fn write_bytes(&mut self, bytes: &[u8]) -> io::Result<()> {
        match self {
            Self::Deflate(deflate) => deflate.write_bytes(bytes).await,
            _ => self.raw_write(bytes).await,
        }
    }

    /// Sends `line` with CRLF.
    pub(crate) async fn write_line(&mut self, line: &str) -> io::Result<()> {
        self.write_bytes(format!("{line}\r\n").as_bytes()).await
    }
}

async fn write_all<W: AsyncWriteExt + Unpin>(writer: &mut W, bytes: &[u8]) -> io::Result<()> {
    writer.write_all(bytes).await?;
    writer.flush().await
}
