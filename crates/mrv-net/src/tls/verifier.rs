use std::sync::{Arc, Mutex, OnceLock};

use rustls_platform_verifier::Verifier;
use tokio_rustls::rustls::client::danger::{
    HandshakeSignatureValid, ServerCertVerified, ServerCertVerifier,
};
use tokio_rustls::rustls::client::verify_server_name;
use tokio_rustls::rustls::crypto::{CryptoProvider, aws_lc_rs};
use tokio_rustls::rustls::pki_types::{CertificateDer, ServerName, UnixTime};
use tokio_rustls::rustls::server::ParsedCertificate;
use tokio_rustls::rustls::{self, DigitallySignedStruct, SignatureScheme};

use super::{CertProblem, CertProblemKind, Fingerprint};

/// The provider every mail connection uses (decision 0021).
pub(crate) fn provider() -> Arc<CryptoProvider> {
    Arc::new(aws_lc_rs::default_provider())
}

/// The operating system's verifier. It reads the system roots once.
fn platform() -> Result<Arc<Verifier>, rustls::Error> {
    static PLATFORM: OnceLock<Arc<Verifier>> = OnceLock::new();
    if let Some(verifier) = PLATFORM.get() {
        return Ok(Arc::clone(verifier));
    }
    let verifier = Arc::new(Verifier::new(provider())?);
    Ok(Arc::clone(PLATFORM.get_or_init(|| verifier)))
}

// ANCHOR: pinning_verifier
/// The platform verifier, plus one pinned fingerprint that may stand in for
/// a trusted authority. It records why it refused a certificate, so the
/// caller can return a [`CertProblem`].
#[derive(Debug)]
pub(crate) struct PinningVerifier {
    platform: Arc<Verifier>,
    pinned: Option<Fingerprint>,
    problem: Mutex<Option<CertProblem>>,
}

impl PinningVerifier {
    pub(crate) fn new(pinned: Option<Fingerprint>) -> Result<Self, rustls::Error> {
        Ok(Self {
            platform: platform()?,
            pinned,
            problem: Mutex::new(None),
        })
    }

    /// Why the last handshake's certificate was refused, if it was.
    pub(crate) fn problem(&self) -> Option<CertProblem> {
        self.problem.lock().ok().and_then(|problem| *problem)
    }

    fn refuse(
        &self,
        kind: CertProblemKind,
        sha256: Fingerprint,
        error: rustls::Error,
    ) -> rustls::Error {
        if let Ok(mut problem) = self.problem.lock() {
            *problem = Some(CertProblem { kind, sha256 });
        }
        error
    }
}

/// The certificate was made for `name`. Checked on its own so a pinned
/// certificate still can't stand in for another host.
fn names_host(end_entity: &CertificateDer<'_>, name: &ServerName<'_>) -> bool {
    ParsedCertificate::try_from(end_entity)
        .and_then(|cert| verify_server_name(&cert, name))
        .is_ok()
}

impl ServerCertVerifier for PinningVerifier {
    fn verify_server_cert(
        &self,
        end_entity: &CertificateDer<'_>,
        intermediates: &[CertificateDer<'_>],
        server_name: &ServerName<'_>,
        ocsp_response: &[u8],
        now: UnixTime,
    ) -> Result<ServerCertVerified, rustls::Error> {
        let sha256 = Fingerprint::of(end_entity);
        let for_this_host = names_host(end_entity, server_name);
        if for_this_host && self.pinned == Some(sha256) {
            return Ok(ServerCertVerified::assertion());
        }
        let verdict = self.platform.verify_server_cert(
            end_entity,
            intermediates,
            server_name,
            ocsp_response,
            now,
        );
        verdict.map_err(|error| {
            let kind = if for_this_host {
                CertProblemKind::of(&error)
            } else {
                CertProblemKind::HostMismatch
            };
            self.refuse(kind, sha256, error)
        })
    }
    // ANCHOR_END: pinning_verifier

    fn verify_tls12_signature(
        &self,
        message: &[u8],
        cert: &CertificateDer<'_>,
        dss: &DigitallySignedStruct,
    ) -> Result<HandshakeSignatureValid, rustls::Error> {
        self.platform.verify_tls12_signature(message, cert, dss)
    }

    fn verify_tls13_signature(
        &self,
        message: &[u8],
        cert: &CertificateDer<'_>,
        dss: &DigitallySignedStruct,
    ) -> Result<HandshakeSignatureValid, rustls::Error> {
        self.platform.verify_tls13_signature(message, cert, dss)
    }

    fn supported_verify_schemes(&self) -> Vec<SignatureScheme> {
        self.platform.supported_verify_schemes()
    }
}
