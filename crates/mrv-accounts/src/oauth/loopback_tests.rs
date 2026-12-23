use std::net::SocketAddr;
use std::time::Duration;

use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;

use super::*;

const WAIT: Duration = Duration::from_secs(10);

async fn listen(host: RedirectHost) -> (LoopbackListener, String, SocketAddr) {
    let (listener, uri) = LoopbackListener::bind(host).await.unwrap();
    let v4 = listener.local_addrs()[0];
    (listener, uri, v4)
}

/// Sends raw bytes and returns everything the server answers.
async fn raw(addr: SocketAddr, request: &[u8]) -> String {
    let mut stream = TcpStream::connect(addr).await.unwrap();
    stream.write_all(request).await.unwrap();
    let mut reply = String::new();
    let _ = stream.read_to_string(&mut reply).await;
    reply
}

#[tokio::test]
async fn the_redirect_uri_names_the_registered_host_and_port() {
    let (listener, uri, v4) = listen(RedirectHost::Loopback127).await;
    assert_eq!(uri, format!("http://127.0.0.1:{}", v4.port()));
    drop(listener);
    let (_listener, uri, v4) = listen(RedirectHost::Localhost).await;
    assert_eq!(uri, format!("http://localhost:{}", v4.port()));
}

#[tokio::test]
async fn a_get_returns_the_full_url_and_the_success_page() {
    let (listener, uri, _) = listen(RedirectHost::Loopback127).await;
    let wait = tokio::spawn(listener.wait_for_redirect(WAIT, |url| url.query().is_some()));
    let reply = reqwest::get(format!("{uri}/?code=abc&state=xyz"))
        .await
        .unwrap();
    assert_eq!(reply.status(), 200);
    let headers = reply.headers().clone();
    assert_eq!(headers["cache-control"], "no-store");
    assert_eq!(headers["connection"], "close");
    assert!(
        headers["content-security-policy"]
            .to_str()
            .unwrap()
            .starts_with("default-src 'none'")
    );
    assert!(
        reply
            .text()
            .await
            .unwrap()
            .contains("You can close this tab")
    );
    let url = wait.await.unwrap().unwrap();
    assert_eq!(url.as_str(), format!("{uri}/?code=abc&state=xyz"));
}

#[tokio::test]
async fn a_rejected_url_still_returns_but_shows_the_error_page() {
    let (listener, uri, _) = listen(RedirectHost::Loopback127).await;
    let wait = tokio::spawn(listener.wait_for_redirect(WAIT, |_| false));
    let reply = reqwest::get(format!("{uri}/?error=access_denied"))
        .await
        .unwrap();
    assert_eq!(reply.status(), 200);
    assert!(
        reply
            .text()
            .await
            .unwrap()
            .contains("couldn't be completed")
    );
    assert!(
        wait.await
            .unwrap()
            .unwrap()
            .query()
            .unwrap()
            .contains("access_denied")
    );
}

#[tokio::test]
async fn the_first_complete_request_wins_and_others_are_closed() {
    let (listener, _, v4) = listen(RedirectHost::Loopback127).await;
    let wait = tokio::spawn(listener.wait_for_redirect(WAIT, |_| true));
    // A browser preconnect that never sends a line.
    let mut idle = TcpStream::connect(v4).await.unwrap();
    // One that hangs up early is ignored.
    drop(TcpStream::connect(v4).await.unwrap());
    let reply = raw(v4, b"GET /?code=second HTTP/1.1\r\nHost: x\r\n\r\n").await;
    assert!(reply.starts_with("HTTP/1.1 200 OK"));
    assert_eq!(wait.await.unwrap().unwrap().query(), Some("code=second"));
    let mut buffer = [0u8; 8];
    let read = tokio::time::timeout(WAIT, idle.read(&mut buffer))
        .await
        .unwrap();
    assert!(matches!(read, Ok(0) | Err(_)), "{read:?}");
}

#[tokio::test]
async fn the_port_stops_listening_after_the_redirect() {
    let (listener, uri, v4) = listen(RedirectHost::Loopback127).await;
    let wait = tokio::spawn(listener.wait_for_redirect(WAIT, |_| true));
    reqwest::get(format!("{uri}/?code=a")).await.unwrap();
    wait.await.unwrap().unwrap();
    assert!(TcpStream::connect(v4).await.is_err());
}

#[tokio::test]
async fn a_request_line_over_8192_bytes_fails_the_flow() {
    let (listener, _, v4) = listen(RedirectHost::Loopback127).await;
    let wait = tokio::spawn(listener.wait_for_redirect(WAIT, |_| true));
    let long = format!("GET /?{} HTTP/1.1\r\n", "a".repeat(9000));
    let reply = raw(v4, long.as_bytes()).await;
    assert!(reply.starts_with("HTTP/1.1 400 Bad Request"), "{reply}");
    assert!(matches!(wait.await.unwrap(), Err(OAuthError::BadRedirect)));
}

#[tokio::test]
async fn a_request_line_of_exactly_8192_bytes_is_accepted() {
    let (listener, _, v4) = listen(RedirectHost::Loopback127).await;
    let wait = tokio::spawn(listener.wait_for_redirect(WAIT, |_| true));
    let prefix = "GET /?";
    let suffix = " HTTP/1.1";
    let filler = "a".repeat(8192 - prefix.len() - suffix.len());
    let line = format!("{prefix}{filler}{suffix}\r\n\r\n");
    assert!(
        raw(v4, line.as_bytes())
            .await
            .starts_with("HTTP/1.1 200 OK")
    );
    assert!(wait.await.unwrap().is_ok());
}

#[tokio::test]
async fn anything_but_get_fails_the_flow() {
    let (listener, _, v4) = listen(RedirectHost::Loopback127).await;
    let wait = tokio::spawn(listener.wait_for_redirect(WAIT, |_| true));
    let reply = raw(v4, b"POST /?code=a HTTP/1.1\r\n\r\n").await;
    assert!(reply.starts_with("HTTP/1.1 400"));
    assert!(matches!(wait.await.unwrap(), Err(OAuthError::BadRedirect)));
}

#[tokio::test]
async fn nothing_arriving_times_out() {
    let (listener, _, _) = listen(RedirectHost::Loopback127).await;
    let result = listener
        .wait_for_redirect(Duration::from_millis(50), |_| true)
        .await;
    assert!(matches!(result, Err(OAuthError::TimedOut)));
}

#[tokio::test]
async fn localhost_also_answers_on_ipv6_when_the_machine_has_it() {
    let (listener, _, v4) = listen(RedirectHost::Localhost).await;
    let addrs = listener.local_addrs();
    let Some(v6) = addrs.iter().copied().find(SocketAddr::is_ipv6) else {
        eprintln!("no IPv6 loopback on this machine; skipping");
        return;
    };
    assert_eq!(v6.port(), v4.port());
    let wait = tokio::spawn(listener.wait_for_redirect(WAIT, |_| true));
    let reply = raw(v6, b"GET /?code=six HTTP/1.1\r\n\r\n").await;
    assert!(reply.starts_with("HTTP/1.1 200 OK"));
    assert_eq!(wait.await.unwrap().unwrap().query(), Some("code=six"));
}
