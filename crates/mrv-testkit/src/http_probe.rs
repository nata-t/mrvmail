//! A local HTTP server that only counts the requests it gets: the proof that
//! a blocked message loads nothing from the network (5.5.6).

use std::io::{BufRead, BufReader, Write};
use std::net::{SocketAddr, TcpListener, TcpStream};
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::thread::JoinHandle;

/// Asks for the count without adding to it.
pub const COUNT_PATH: &str = "/__count";

/// A 1×1 transparent GIF, so an `<img>` pointing here loads cleanly.
const PIXEL: &[u8] = b"GIF89a\x01\x00\x01\x00\x80\x00\x00\x00\x00\x00\xff\xff\xff!\xf9\x04\x01\x00\x00\x00\x00,\x00\x00\x00\x00\x01\x00\x01\x00\x00\x02\x02D\x01\x00;";

// ANCHOR: http_probe
/// Counts every request except [`COUNT_PATH`], answering each with a pixel.
pub struct HttpProbe {
    addr: SocketAddr,
    count: Arc<AtomicUsize>,
    _thread: JoinHandle<()>,
}

impl HttpProbe {
    /// Listens on `127.0.0.1:port` (`0` picks a free port).
    ///
    /// # Errors
    ///
    /// If the port can't be bound.
    pub fn start(port: u16) -> std::io::Result<Self> {
        let listener = TcpListener::bind(("127.0.0.1", port))?;
        let addr = listener.local_addr()?;
        let count = Arc::new(AtomicUsize::new(0));
        let seen = Arc::clone(&count);
        let thread = std::thread::spawn(move || {
            for stream in listener.incoming().flatten() {
                answer(stream, &seen);
            }
        });
        Ok(Self {
            addr,
            count,
            _thread: thread,
        })
    }

    #[must_use]
    pub fn addr(&self) -> SocketAddr {
        self.addr
    }

    /// Requests received so far, `__count` aside.
    #[must_use]
    pub fn requests(&self) -> usize {
        self.count.load(Ordering::SeqCst)
    }
}
// ANCHOR_END: http_probe

fn answer(mut stream: TcpStream, count: &AtomicUsize) {
    let mut first = String::new();
    let Ok(clone) = stream.try_clone() else {
        return;
    };
    let mut reader = BufReader::new(clone);
    if reader.read_line(&mut first).is_err() {
        return;
    }
    // Drain the headers.
    let mut line = String::new();
    while reader.read_line(&mut line).is_ok_and(|n| n > 2) {
        line.clear();
    }
    let path = first.split_whitespace().nth(1).unwrap_or_default();
    let (kind, body) = if path == COUNT_PATH {
        (
            "text/plain",
            count.load(Ordering::SeqCst).to_string().into_bytes(),
        )
    } else {
        count.fetch_add(1, Ordering::SeqCst);
        ("image/gif", PIXEL.to_vec())
    };
    let head = format!(
        "HTTP/1.1 200 OK\r\nContent-Type: {kind}\r\nContent-Length: {}\r\nAccess-Control-Allow-Origin: *\r\nConnection: close\r\n\r\n",
        body.len()
    );
    let _ = stream
        .write_all(head.as_bytes())
        .and_then(|()| stream.write_all(&body));
}

#[cfg(test)]
mod tests {
    use std::io::Read;

    use super::*;

    fn get(addr: SocketAddr, path: &str) -> String {
        let mut stream = TcpStream::connect(addr).unwrap();
        write!(stream, "GET {path} HTTP/1.1\r\nHost: x\r\n\r\n").unwrap();
        let mut out = Vec::new();
        stream.read_to_end(&mut out).unwrap();
        String::from_utf8_lossy(&out).into_owned()
    }

    #[test]
    fn counts_requests_but_not_count_queries() {
        let probe = HttpProbe::start(0).unwrap();
        assert!(get(probe.addr(), COUNT_PATH).ends_with("\r\n\r\n0"));
        assert!(get(probe.addr(), "/pixel.gif").contains("image/gif"));
        get(probe.addr(), "/again.gif");
        assert_eq!(probe.requests(), 2);
        assert!(get(probe.addr(), COUNT_PATH).ends_with("\r\n\r\n2"));
    }
}
