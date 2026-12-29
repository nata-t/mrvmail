//! TCP keepalive on mail sockets (10.3.4): an IDLE connection may sit quiet
//! for 29 minutes, and a NAT box or a suspend can drop it without a word.
//! Keepalive probes find that out within a couple of minutes, and the next
//! read fails instead of hanging.
use std::io;
use std::time::Duration;

use socket2::{SockRef, TcpKeepalive};
use tokio::net::TcpStream;

/// Quiet time before the first probe.
pub const KEEPALIVE_IDLE: Duration = Duration::from_secs(60);
/// Time between probes once they start.
pub const KEEPALIVE_INTERVAL: Duration = Duration::from_secs(10);

// ANCHOR: set_keepalive
/// Turns keepalive on for `stream`: first probe after 60 s of silence,
/// then every 10 s.
///
/// # Errors
///
/// When the system refuses the socket option.
pub fn set_keepalive(stream: &TcpStream) -> io::Result<()> {
    let params = TcpKeepalive::new()
        .with_time(KEEPALIVE_IDLE)
        .with_interval(KEEPALIVE_INTERVAL);
    SockRef::from(stream).set_tcp_keepalive(&params)
}
// ANCHOR_END: set_keepalive

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn keepalive_starts_after_60_s_of_silence() {
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let stream = TcpStream::connect(listener.local_addr().unwrap())
            .await
            .unwrap();
        set_keepalive(&stream).unwrap();
        let socket = SockRef::from(&stream);
        assert!(socket.keepalive().unwrap());
        assert_eq!(socket.tcp_keepalive_time().unwrap(), KEEPALIVE_IDLE);
        assert_eq!(socket.tcp_keepalive_interval().unwrap(), KEEPALIVE_INTERVAL);
    }
}
