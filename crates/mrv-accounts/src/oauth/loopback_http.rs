//! The tiny HTTP side of the loopback redirect: read one request line, answer
//! with a static page (`ExternalRequest`'s `onInputStreamReady`, `_respond`;
//! `OAuth2PageGenerator`, simplified to two pages).
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;
use url::Url;

/// Longest request line accepted (`MAX_REQUEST_LINE_BYTES`).
pub(super) const MAX_REQUEST_LINE: usize = 8192;

/// Why a connection gave no usable request line.
#[derive(Debug, PartialEq, Eq)]
pub(super) enum LineError {
    /// Closed or failed before a full line; another connection may still
    /// succeed, so this one is just dropped.
    Closed,
    /// Too long, not `GET <target>`, or not a URL: the flow fails.
    Bad,
}

/// Reads up to the first CRLF, at most [`MAX_REQUEST_LINE`] bytes.
pub(super) async fn read_request_line(stream: &mut TcpStream) -> Result<String, LineError> {
    let mut buffer = Vec::new();
    let mut chunk = [0u8; 1024];
    loop {
        if let Some(end) = buffer.windows(2).position(|pair| pair == b"\r\n") {
            if end > MAX_REQUEST_LINE {
                return Err(LineError::Bad);
            }
            return String::from_utf8(buffer[..end].to_vec()).map_err(|_| LineError::Bad);
        }
        if buffer.len() > MAX_REQUEST_LINE {
            return Err(LineError::Bad);
        }
        match stream.read(&mut chunk).await {
            Ok(0) | Err(_) => return Err(LineError::Closed),
            Ok(read) => buffer.extend_from_slice(&chunk[..read]),
        }
    }
}

/// The full redirect URL from `GET <target> HTTP/1.1`, resolved against the
/// redirect URI.
pub(super) fn redirect_url(line: &str, base: &Url) -> Result<Url, LineError> {
    let mut parts = line.split_ascii_whitespace();
    match (parts.next(), parts.next()) {
        (Some("GET"), Some(target)) => base.join(target).map_err(|_| LineError::Bad),
        _ => Err(LineError::Bad),
    }
}

/// Which page the browser gets.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Page {
    Success,
    Error,
}

// ANCHOR: respond
/// Writes the page and closes: never cached, no scripts or outside resources.
pub(super) async fn respond(stream: &mut TcpStream, status: &str, page: Page) {
    let body = match page {
        Page::Success => SUCCESS_PAGE,
        Page::Error => ERROR_PAGE,
    };
    let response = format!(
        "HTTP/1.1 {status}\r\n\
         Content-Type: text/html; charset=utf-8\r\n\
         Content-Security-Policy: default-src 'none'; style-src 'unsafe-inline'\r\n\
         Cache-Control: no-store\r\n\
         Connection: close\r\n\
         Content-Length: {}\r\n\r\n{body}",
        body.len()
    );
    // The browser may already be gone; the flow's result doesn't depend on it.
    let _ = stream.write_all(response.as_bytes()).await;
    let _ = stream.shutdown().await;
}
// ANCHOR_END: respond

/// A small self-contained page; system colors follow the browser's theme.
macro_rules! page {
    ($title:literal, $body:literal) => {
        concat!(
            "<!DOCTYPE html><html lang=\"en\"><head><meta charset=\"utf-8\">",
            "<meta name=\"color-scheme\" content=\"light dark\">",
            "<title>",
            $title,
            "</title><style>body{font-family:system-ui,sans-serif;",
            "max-width:32rem;margin:20vh auto;padding:0 1rem;line-height:1.5}",
            "h1{font-size:1.5rem;font-weight:600}</style></head><body><h1>",
            $title,
            "</h1><p>",
            $body,
            "</p></body></html>"
        )
    };
}

const SUCCESS_PAGE: &str = page!(
    "Signed in",
    "You're signed in to mrvmail. You can close this tab and go back to the app."
);

const ERROR_PAGE: &str = page!(
    "Sign-in couldn't be completed",
    "mrvmail wasn't able to finish signing in. Go back to the app to try again."
);
