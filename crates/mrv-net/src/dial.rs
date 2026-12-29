//! Opening TCP connections to mail servers, behind a trait so tests can send
//! made-up host names to local fake servers.

use std::future::Future;
use std::io;

use tokio::net::TcpStream;

// ANCHOR: dialer
/// Opens a TCP connection to `host:port`. The real one asks DNS; tests map
/// names to fake servers on 127.0.0.1.
pub trait Dialer: Send + Sync {
    fn dial(&self, host: &str, port: u16) -> impl Future<Output = io::Result<TcpStream>> + Send;
}
// ANCHOR_END: dialer

/// A borrowed dialer dials the same way, so callers can lend theirs.
impl<T: Dialer> Dialer for &T {
    fn dial(&self, host: &str, port: u16) -> impl Future<Output = io::Result<TcpStream>> + Send {
        (**self).dial(host, port)
    }
}

/// [`Dialer`] through the system's resolver.
#[derive(Debug, Clone, Copy, Default)]
pub struct TcpDialer;

impl Dialer for TcpDialer {
    async fn dial(&self, host: &str, port: u16) -> io::Result<TcpStream> {
        let stream = TcpStream::connect((host, port)).await?;
        // A connection without keepalive still works; it just notices a
        // dead peer later.
        if let Err(error) = crate::tcp::set_keepalive(&stream) {
            tracing::debug!(%error, "couldn't turn TCP keepalive on");
        }
        Ok(stream)
    }
}
