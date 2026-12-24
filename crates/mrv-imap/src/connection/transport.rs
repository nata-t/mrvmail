//! The byte stream under the IMAP client: plain TCP or TLS. COMPRESS is
//! added on top in 8.2.4.
use std::io;

use mrv_net::tls::upgrade_starttls;
use mrv_net::{TlsPolicy, TlsStream};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;

use crate::ImapError;

pub(crate) enum Transport {
    Plain(TcpStream),
    Tls(Box<TlsStream>),
    /// After a failed upgrade.
    Closed,
}

impl Transport {
    /// TLS from the first byte (IMAPS) on a dialed stream.
    pub(crate) async fn tls(
        stream: TcpStream,
        host: &str,
        policy: TlsPolicy,
    ) -> Result<Self, ImapError> {
        Ok(Self::Tls(Box::new(
            upgrade_starttls(stream, host, policy).await?,
        )))
    }

    /// Starts TLS after the server accepted `STARTTLS`.
    pub(crate) async fn start_tls(
        &mut self,
        host: &str,
        policy: TlsPolicy,
    ) -> Result<(), ImapError> {
        let Self::Plain(stream) = std::mem::replace(self, Self::Closed) else {
            return Err(ImapError::protocol(
                "STARTTLS on a connection that isn't plain",
            ));
        };
        *self = Self::tls(stream, host, policy).await?;
        Ok(())
    }

    pub(crate) fn is_tls(&self) -> bool {
        matches!(self, Self::Tls(_))
    }

    /// Reads what's there; `Ok(0)` means the server closed the connection.
    pub(crate) async fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
        match self {
            Self::Plain(stream) => stream.read(buffer).await,
            Self::Tls(stream) => stream.read(buffer).await,
            Self::Closed => Ok(0),
        }
    }

    pub(crate) async fn write_all(&mut self, bytes: &[u8]) -> io::Result<()> {
        match self {
            Self::Plain(stream) => write_flushed(stream, bytes).await,
            Self::Tls(stream) => write_flushed(stream.as_mut(), bytes).await,
            Self::Closed => Err(io::ErrorKind::NotConnected.into()),
        }
    }
}

async fn write_flushed<W: AsyncWriteExt + Unpin>(writer: &mut W, bytes: &[u8]) -> io::Result<()> {
    writer.write_all(bytes).await?;
    writer.flush().await
}
