//! A line client for the fakes' own tests: plain, or TLS trusting the fake's
//! certificate as a root.

use std::sync::Arc;

use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::net::TcpStream;
use tokio_rustls::TlsConnector;
use tokio_rustls::client::TlsStream;
use tokio_rustls::rustls::crypto::aws_lc_rs;
use tokio_rustls::rustls::pki_types::{CertificateDer, ServerName};
use tokio_rustls::rustls::{ClientConfig, RootCertStore};

use super::{FakeCert, FakeServer};

pub(crate) enum TestClient {
    Plain(BufReader<TcpStream>),
    Tls(Box<BufReader<TlsStream<TcpStream>>>),
}

fn connector(cert: &FakeCert) -> TlsConnector {
    let mut roots = RootCertStore::empty();
    roots
        .add(CertificateDer::from(cert.der().to_vec()))
        .unwrap();
    let provider = Arc::new(aws_lc_rs::default_provider());
    let config = ClientConfig::builder_with_provider(provider)
        .with_safe_default_protocol_versions()
        .unwrap()
        .with_root_certificates(roots)
        .with_no_client_auth();
    TlsConnector::from(Arc::new(config))
}

async fn handshake(stream: TcpStream, cert: &FakeCert) -> TestClient {
    let name = ServerName::try_from("localhost").unwrap();
    let tls = connector(cert).connect(name, stream).await.unwrap();
    TestClient::Tls(Box::new(BufReader::new(tls)))
}

impl TestClient {
    pub(crate) async fn plain(server: &FakeServer) -> Self {
        Self::Plain(BufReader::new(
            TcpStream::connect(server.addr()).await.unwrap(),
        ))
    }

    pub(crate) async fn tls(server: &FakeServer) -> Self {
        let stream = TcpStream::connect(server.addr()).await.unwrap();
        handshake(stream, server.cert()).await
    }

    pub(crate) async fn upgrade(self, server: &FakeServer) -> Self {
        let Self::Plain(reader) = self else {
            panic!("already TLS");
        };
        handshake(reader.into_inner(), server.cert()).await
    }

    pub(crate) async fn line(&mut self) -> String {
        let mut line = String::new();
        match self {
            Self::Plain(reader) => reader.read_line(&mut line).await.unwrap(),
            Self::Tls(reader) => reader.read_line(&mut line).await.unwrap(),
        };
        line.trim_end().to_owned()
    }

    pub(crate) async fn send(&mut self, line: &str) {
        let bytes = format!("{line}\r\n");
        match self {
            Self::Plain(reader) => reader.get_mut().write_all(bytes.as_bytes()).await.unwrap(),
            Self::Tls(reader) => reader.get_mut().write_all(bytes.as_bytes()).await.unwrap(),
        }
    }

    /// Sends `line` and reads the reply up to the first line starting with
    /// `last`.
    pub(crate) async fn ask(&mut self, line: &str, last: &str) -> Vec<String> {
        self.send(line).await;
        let mut lines = Vec::new();
        loop {
            let reply = self.line().await;
            let done = reply.starts_with(last) || reply.is_empty();
            lines.push(reply);
            if done {
                return lines;
            }
        }
    }
}
