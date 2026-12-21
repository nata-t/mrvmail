use std::net::SocketAddr;

use reqwest::redirect::Policy;

use super::{HttpClient, HttpError};

/// Settings for an [`HttpClient`] beyond the defaults: extra trusted roots
/// and fixed addresses for host names.
#[derive(Default)]
pub struct HttpClientBuilder {
    resolve: Vec<(String, SocketAddr)>,
    roots: Vec<reqwest::Certificate>,
}

impl HttpClientBuilder {
    /// Connects to `addr` whenever a URL names `host`, without asking DNS.
    /// A URL without a port uses `addr`'s port.
    #[must_use]
    pub fn resolve(mut self, host: &str, addr: SocketAddr) -> Self {
        self.resolve.push((host.to_owned(), addr));
        self
    }

    /// Trusts a PEM certificate as a root, besides the system's.
    ///
    /// # Errors
    ///
    /// [`HttpError::Setup`] when the PEM can't be read.
    pub fn add_root_pem(mut self, pem: &[u8]) -> Result<Self, HttpError> {
        let root = reqwest::Certificate::from_pem(pem).map_err(HttpError::Setup)?;
        self.roots.push(root);
        Ok(self)
    }

    /// Builds the client: rustls with the platform verifier, no cookies, and
    /// redirects followed by [`HttpClient::fetch`] itself.
    ///
    /// # Errors
    ///
    /// [`HttpError::Setup`] when the TLS settings can't be built.
    pub fn build(self) -> Result<HttpClient, HttpError> {
        let mut builder = reqwest::Client::builder()
            .user_agent(concat!("mrvmail/", env!("CARGO_PKG_VERSION")))
            .redirect(Policy::none());
        for (host, addr) in &self.resolve {
            builder = builder.resolve(host, *addr);
        }
        for root in self.roots {
            builder = builder.add_root_certificate(root);
        }
        let inner = builder.build().map_err(HttpError::Setup)?;
        Ok(HttpClient { inner })
    }
}
