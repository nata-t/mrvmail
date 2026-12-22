use mrv_net::{Dialer, Fingerprint, TlsPolicy};
use mrv_types::ServerRole;

use super::logon_order::LogonOrder;
use super::{VerifyError, verify_imap, verify_smtp};
use crate::{AccountConfig, Secret, ServerConfig};

/// Certificates the user chose to trust, per server (decision 0025).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Pins {
    pub incoming: Option<Fingerprint>,
    pub outgoing: Option<Fingerprint>,
}

impl Pins {
    /// The TLS policy for the server in `role`.
    #[must_use]
    pub fn policy(&self, role: ServerRole) -> TlsPolicy {
        let pin = match role {
            ServerRole::Incoming => self.incoming,
            ServerRole::Outgoing => self.outgoing,
        };
        pin.map_or(TlsPolicy::Verify, |sha256| TlsPolicy::Pinned { sha256 })
    }
}

/// A failed verification and the server it failed on, so a certificate
/// can be trusted for the right one.
#[derive(Debug, thiserror::Error)]
#[error("{role:?} server: {error}")]
pub struct VerifyFailure {
    pub role: ServerRole,
    #[source]
    pub error: VerifyError,
}

/// Proves a whole config with real logins (`ConfigVerifier.sys.mjs`).
pub struct ConfigVerifier<D> {
    dialer: D,
    pins: Pins,
}

impl<D: Dialer> ConfigVerifier<D> {
    #[must_use]
    pub fn new(dialer: D, pins: Pins) -> Self {
        Self { dialer, pins }
    }

    // ANCHOR: verify
    /// Signs in to the incoming server, trying other usernames and methods
    /// after a refused login (`tryNextLogon`), then to the outgoing server
    /// with the username that worked. Returns the config as it worked.
    ///
    /// # Errors
    ///
    /// [`VerifyFailure`] with the server it failed on: `AuthFailed` once
    /// every variation was refused; any other error stops at once, since
    /// another username can't fix a certificate or a network problem.
    pub async fn verify(
        &self,
        mut config: AccountConfig,
        secret: &Secret,
    ) -> Result<AccountConfig, VerifyFailure> {
        let failed = |role| move |error| VerifyFailure { role, error };
        self.verify_incoming(&mut config, secret)
            .await
            .map_err(failed(ServerRole::Incoming))?;
        self.verify_outgoing(&mut config, secret)
            .await
            .map_err(failed(ServerRole::Outgoing))?;
        Ok(config)
    }
    // ANCHOR_END: verify

    // ANCHOR: verify_server
    /// Signs in to one server exactly as given, with no other usernames or
    /// methods: the user typed them on the settings page (`am-server.js`
    /// saves without a check; we check first, as the setup does).
    ///
    /// # Errors
    ///
    /// [`VerifyFailure`] for `role` with what went wrong.
    pub async fn verify_server(
        &self,
        role: ServerRole,
        server: &ServerConfig,
        secret: &Secret,
    ) -> Result<(), VerifyFailure> {
        let tls = self.pins.policy(role);
        let result = match role {
            ServerRole::Incoming => verify_imap(&self.dialer, server, secret, tls).await,
            ServerRole::Outgoing => verify_smtp(&self.dialer, server, secret, tls).await,
        };
        result.map_err(|error| VerifyFailure { role, error })
    }
    // ANCHOR_END: verify_server

    async fn verify_incoming(
        &self,
        config: &mut AccountConfig,
        secret: &Secret,
    ) -> Result<(), VerifyError> {
        let tls = self.pins.policy(ServerRole::Incoming);
        let mut order = LogonOrder::new(config);
        loop {
            match verify_imap(&self.dialer, &config.incoming, secret, tls).await {
                Err(VerifyError::AuthFailed) if order.next(config) => {}
                result => return result,
            }
        }
    }

    /// Thunderbird assumes SMTP takes what IMAP took; we check, and try the
    /// outgoing server's other methods when its first one is refused.
    async fn verify_outgoing(
        &self,
        config: &mut AccountConfig,
        secret: &Secret,
    ) -> Result<(), VerifyError> {
        let tls = self.pins.policy(ServerRole::Outgoing);
        loop {
            let outgoing = &mut config.outgoing;
            match verify_smtp(&self.dialer, outgoing, secret, tls).await {
                Err(VerifyError::AuthFailed) if !outgoing.auth_alternatives.is_empty() => {
                    outgoing.auth = outgoing.auth_alternatives.remove(0);
                }
                result => return result,
            }
        }
    }
}

#[cfg(test)]
#[path = "config_verifier_tests.rs"]
pub(super) mod tests;
