//! A local stand-in for web sites, for tests that must not touch the
//! network (Thunderbird's `HttpsProxy` plus `NetworkTestUtils.configureProxy`).
//!
//! [`MockSite`] runs a `wiremock` server behind one front port on 127.0.0.1
//! that speaks both plain HTTP and HTTPS (it looks at the first byte), with a
//! throwaway certificate for the given host names. Its client sends every one
//! of those names to the front port, so `https://autoconfig.example.com/…` and
//! `http://example.com/…` both reach the mock.

use std::io;
use std::net::SocketAddr;
use std::sync::Arc;

use rcgen::CertifiedKey;
use tokio::io::copy_bidirectional;
use tokio::net::{TcpListener, TcpStream};
use tokio::task::JoinHandle;
use tokio_rustls::TlsAcceptor;
use tokio_rustls::rustls::ServerConfig;
use tokio_rustls::rustls::crypto::aws_lc_rs;
use tokio_rustls::rustls::pki_types::{CertificateDer, PrivateKeyDer, PrivatePkcs8KeyDer};
use wiremock::MockServer;

use crate::{HttpClient, HttpClientBuilder, HttpError};

/// The first byte of a TLS handshake record.
const TLS_HANDSHAKE: u8 = 0x16;

/// A mock web server reachable under made-up host names, over http and https.
pub struct MockSite {
    server: MockServer,
    front: SocketAddr,
    hosts: Vec<String>,
    ca_pem: String,
    task: JoinHandle<()>,
}

impl MockSite {
    /// Starts the mock and its front for `hosts`, over http and https.
    ///
    /// # Errors
    ///
    /// When the certificate can't be made or no local port is free.
    pub async fn start(hosts: &[&str]) -> io::Result<Self> {
        Self::start_split(hosts, &[]).await
    }

    /// Like [`MockSite::start`], but `http_only` hosts get no certificate:
    /// https requests to them fail as they would against a server without
    /// TLS, while plain http works.
    ///
    /// # Errors
    ///
    /// When the certificate can't be made or no local port is free.
    pub async fn start_split(https: &[&str], http_only: &[&str]) -> io::Result<Self> {
        let mut names: Vec<String> = https.iter().map(|&host| host.to_owned()).collect();
        if names.is_empty() {
            names.push("localhost".to_owned());
        }
        let hosts = https
            .iter()
            .chain(http_only)
            .map(|&host| host.to_owned())
            .collect();
        let CertifiedKey { cert, signing_key } =
            rcgen::generate_simple_self_signed(names).map_err(io::Error::other)?;
        let key = PrivateKeyDer::Pkcs8(PrivatePkcs8KeyDer::from(signing_key.serialize_der()));
        let provider = Arc::new(aws_lc_rs::default_provider());
        let config = ServerConfig::builder_with_provider(provider)
            .with_safe_default_protocol_versions()
            .map_err(io::Error::other)?
            .with_no_client_auth()
            .with_single_cert(vec![CertificateDer::from(cert.der().to_vec())], key)
            .map_err(io::Error::other)?;
        let server = MockServer::start().await;
        let listener = TcpListener::bind("127.0.0.1:0").await?;
        let front = listener.local_addr()?;
        let acceptor = TlsAcceptor::from(Arc::new(config));
        let task = tokio::spawn(serve(listener, acceptor, *server.address()));
        Ok(Self {
            server,
            front,
            hosts,
            ca_pem: cert.pem(),
            task,
        })
    }

    /// The `wiremock` server behind the front, to mount mocks on and to read
    /// the requests it received.
    #[must_use]
    pub fn server(&self) -> &MockServer {
        &self.server
    }

    /// A client builder that sends the site's host names to the front and
    /// trusts its certificate. Add more `resolve` entries before building.
    ///
    /// # Errors
    ///
    /// [`HttpError::Setup`] if the certificate can't be added.
    pub fn client_builder(&self) -> Result<HttpClientBuilder, HttpError> {
        let mut builder = HttpClient::builder().add_root_pem(self.ca_pem.as_bytes())?;
        for host in &self.hosts {
            builder = builder.resolve(host, self.front);
        }
        Ok(builder)
    }

    /// A client for this site; see [`MockSite::client_builder`].
    ///
    /// # Errors
    ///
    /// [`HttpError::Setup`] if the client can't be built.
    pub fn client(&self) -> Result<HttpClient, HttpError> {
        self.client_builder()?.build()
    }
}

impl Drop for MockSite {
    fn drop(&mut self) {
        self.task.abort();
    }
}

async fn serve(listener: TcpListener, acceptor: TlsAcceptor, backend: SocketAddr) {
    while let Ok((stream, _)) = listener.accept().await {
        tokio::spawn(relay(stream, acceptor.clone(), backend));
    }
}

/// Passes one connection through to the mock, ending TLS first if the client
/// started a handshake.
async fn relay(mut stream: TcpStream, acceptor: TlsAcceptor, backend: SocketAddr) {
    let mut first = [0_u8; 1];
    let Ok(mut upstream) = TcpStream::connect(backend).await else {
        return;
    };
    if stream.peek(&mut first).await.is_err() {
        return;
    }
    if first[0] == TLS_HANDSHAKE {
        if let Ok(mut tls) = acceptor.accept(stream).await {
            let _ = copy_bidirectional(&mut tls, &mut upstream).await;
        }
    } else {
        let _ = copy_bidirectional(&mut stream, &mut upstream).await;
    }
}
