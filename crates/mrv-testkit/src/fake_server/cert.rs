use std::io;
use std::sync::Arc;

use rcgen::{CertificateParams, KeyPair, date_time_ymd};
use sha2::{Digest, Sha256};
use tokio_rustls::TlsAcceptor;
use tokio_rustls::rustls::ServerConfig;
use tokio_rustls::rustls::crypto::aws_lc_rs;
use tokio_rustls::rustls::pki_types::{CertificateDer, PrivateKeyDer, PrivatePkcs8KeyDer};

/// The names a [`FakeCert`] covers unless a test asks for others.
pub const DEFAULT_CERT_NAMES: [&str; 2] = ["localhost", "127.0.0.1"];

// ANCHOR: fake_cert
/// A throwaway self-signed certificate for a fake server. No system trusts
/// it, so a client sees it as untrusted unless it pins [`FakeCert::sha256`].
#[derive(Clone)]
pub struct FakeCert {
    der: Vec<u8>,
    key_der: Vec<u8>,
}

impl FakeCert {
    /// A certificate valid from now for `names` (host names or IP addresses).
    ///
    /// # Errors
    ///
    /// When `rcgen` can't make the key or certificate.
    pub fn self_signed(names: &[&str]) -> io::Result<Self> {
        Self::build(names, None)
    }

    /// A certificate for `names` that ran out in 2001 (Thunderbird's
    /// `expired.test.test`).
    ///
    /// # Errors
    ///
    /// When `rcgen` can't make the key or certificate.
    pub fn expired(names: &[&str]) -> io::Result<Self> {
        Self::build(names, Some((2000, 2001)))
    }
    // ANCHOR_END: fake_cert

    fn build(names: &[&str], years: Option<(i32, i32)>) -> io::Result<Self> {
        let names: Vec<String> = names.iter().map(|&name| name.to_owned()).collect();
        let mut params = CertificateParams::new(names).map_err(io::Error::other)?;
        if let Some((from, to)) = years {
            params.not_before = date_time_ymd(from, 1, 1);
            params.not_after = date_time_ymd(to, 1, 1);
        }
        let key = KeyPair::generate().map_err(io::Error::other)?;
        let cert = params.self_signed(&key).map_err(io::Error::other)?;
        Ok(Self {
            der: cert.der().to_vec(),
            key_der: key.serialize_der(),
        })
    }

    /// The certificate in DER, for a client to trust it as a root.
    #[must_use]
    pub fn der(&self) -> &[u8] {
        &self.der
    }

    /// The SHA-256 of [`FakeCert::der`], what a client pins.
    #[must_use]
    pub fn sha256(&self) -> [u8; 32] {
        Sha256::digest(&self.der).into()
    }

    /// A TLS acceptor that presents this certificate.
    pub(crate) fn acceptor(&self) -> io::Result<TlsAcceptor> {
        let key = PrivateKeyDer::Pkcs8(PrivatePkcs8KeyDer::from(self.key_der.clone()));
        let provider = Arc::new(aws_lc_rs::default_provider());
        let config = ServerConfig::builder_with_provider(provider)
            .with_safe_default_protocol_versions()
            .map_err(io::Error::other)?
            .with_no_client_auth()
            .with_single_cert(vec![CertificateDer::from(self.der.clone())], key)
            .map_err(io::Error::other)?;
        Ok(TlsAcceptor::from(Arc::new(config)))
    }
}
