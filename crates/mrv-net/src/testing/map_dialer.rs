use std::collections::HashMap;
use std::io;
use std::net::SocketAddr;
use std::sync::Mutex;

use tokio::net::TcpStream;

use crate::dial::Dialer;

/// A [`Dialer`] that sends chosen `host:port` pairs to local addresses and
/// refuses everything else, as Thunderbird's tests do with
/// `NetworkTestUtils.configureProxy`. It remembers what was dialed.
#[derive(Default)]
pub struct MapDialer {
    routes: HashMap<(String, u16), SocketAddr>,
    dialed: Mutex<Vec<(String, u16)>>,
}

impl MapDialer {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Sends `host:port` to `addr`.
    #[must_use]
    pub fn route(mut self, host: &str, port: u16, addr: SocketAddr) -> Self {
        self.routes.insert((host.to_lowercase(), port), addr);
        self
    }

    /// Every `host:port` dialed so far, in order.
    #[must_use]
    pub fn dialed(&self) -> Vec<(String, u16)> {
        self.dialed
            .lock()
            .map_or_else(|_| Vec::new(), |dialed| dialed.clone())
    }
}

impl Dialer for MapDialer {
    async fn dial(&self, host: &str, port: u16) -> io::Result<TcpStream> {
        let key = (host.to_lowercase(), port);
        if let Ok(mut dialed) = self.dialed.lock() {
            dialed.push(key.clone());
        }
        match self.routes.get(&key) {
            Some(addr) => TcpStream::connect(addr).await,
            None => Err(io::ErrorKind::ConnectionRefused.into()),
        }
    }
}
