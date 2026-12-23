//! The loopback redirect (RFC 8252 §7.3): a one-shot HTTP listener on a random
//! local port that catches the browser's redirect (`ExternalRequest`,
//! `startLoopbackRedirectListener`).
use std::net::{Ipv4Addr, Ipv6Addr, SocketAddr};
use std::time::Duration;

use futures_util::future::select_all;
use tokio::net::{TcpListener, TcpStream};
use tokio::task::JoinSet;
use url::Url;

use super::loopback_http::{LineError, Page, read_request_line, redirect_url, respond};
use super::{OAuthError, RedirectHost};

/// How long the user has to finish signing in.
pub const REDIRECT_TIMEOUT: Duration = Duration::from_mins(5);

/// Listening sockets waiting for the browser.
#[derive(Debug)]
pub struct LoopbackListener {
    listeners: Vec<TcpListener>,
    base: Url,
}

// ANCHOR: bind
impl LoopbackListener {
    /// Binds `127.0.0.1` on a free port; for `Localhost` also `[::1]` on the
    /// same port, because the browser may resolve `localhost` to IPv6.
    /// Returns the listener and the exact `redirect_uri` to send.
    ///
    /// # Errors
    /// `Listen` when no loopback port can be bound.
    pub async fn bind(host: RedirectHost) -> Result<(Self, String), OAuthError> {
        let v4 = TcpListener::bind((Ipv4Addr::LOCALHOST, 0))
            .await
            .map_err(OAuthError::Listen)?;
        let port = v4.local_addr().map_err(OAuthError::Listen)?.port();
        let mut listeners = vec![v4];
        let name = match host {
            RedirectHost::Loopback127 => "127.0.0.1",
            RedirectHost::Localhost => {
                // A machine without IPv6 still works through 127.0.0.1.
                if let Ok(v6) = TcpListener::bind((Ipv6Addr::LOCALHOST, port)).await {
                    listeners.push(v6);
                }
                "localhost"
            }
        };
        // No trailing "/": the registered redirect URI has none.
        let redirect_uri = format!("http://{name}:{port}");
        let base = Url::parse(&redirect_uri).map_err(|_| OAuthError::BadRedirect)?;
        Ok((Self { listeners, base }, redirect_uri))
    }
    // ANCHOR_END: bind

    /// The addresses being listened on.
    #[must_use]
    pub fn local_addrs(&self) -> Vec<SocketAddr> {
        self.listeners
            .iter()
            .filter_map(|listener| listener.local_addr().ok())
            .collect()
    }

    /// Waits for the first valid `GET`, answers it with the success page when
    /// `is_success` accepts the URL (the error page otherwise), and stops
    /// listening. Every other connection is closed.
    ///
    /// # Errors
    /// `TimedOut` after `timeout`; `BadRedirect` when the first complete
    /// request isn't `GET <target>` or its line is too long.
    pub async fn wait_for_redirect(
        self,
        timeout: Duration,
        is_success: impl Fn(&Url) -> bool,
    ) -> Result<Url, OAuthError> {
        tokio::time::timeout(timeout, self.serve(is_success))
            .await
            .map_err(|_| OAuthError::TimedOut)?
    }

    // ANCHOR: serve
    async fn serve(self, is_success: impl Fn(&Url) -> bool) -> Result<Url, OAuthError> {
        let mut reading = JoinSet::new();
        loop {
            tokio::select! {
                accepted = accept_any(&self.listeners) => {
                    if let Ok(mut stream) = accepted {
                        reading.spawn(async move {
                            let line = read_request_line(&mut stream).await;
                            (stream, line)
                        });
                    }
                }
                Some(Ok((mut stream, line))) = reading.join_next() => {
                    let url = match line {
                        Err(LineError::Closed) => continue,
                        Ok(line) => redirect_url(&line, &self.base),
                        Err(LineError::Bad) => Err(LineError::Bad),
                    };
                    return claim(&mut stream, url, &is_success).await;
                }
            }
        }
        // Returning drops the listeners and aborts the other readers.
    }
    // ANCHOR_END: serve
}

/// The first complete request claims the listener (`_claimConnection`).
async fn claim(
    stream: &mut TcpStream,
    url: Result<Url, LineError>,
    is_success: impl Fn(&Url) -> bool,
) -> Result<Url, OAuthError> {
    let Ok(url) = url else {
        respond(stream, "400 Bad Request", Page::Error).await;
        return Err(OAuthError::BadRedirect);
    };
    let page = if is_success(&url) {
        Page::Success
    } else {
        Page::Error
    };
    respond(stream, "200 OK", page).await;
    Ok(url)
}

/// The next connection on any of the listeners.
async fn accept_any(listeners: &[TcpListener]) -> std::io::Result<TcpStream> {
    let accepts = listeners.iter().map(|listener| Box::pin(listener.accept()));
    let (result, _, _) = select_all(accepts).await;
    result.map(|(stream, _)| stream)
}

#[cfg(test)]
#[path = "loopback_tests.rs"]
mod tests;
