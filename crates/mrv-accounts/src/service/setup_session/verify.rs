use mrv_net::{Dialer, Fingerprint, MxResolver};
use mrv_types::{SetupId, SetupStage};

use super::AccountSetup;
use super::session::{PendingCert, failure_of, server_in};
use crate::{AccountConfig, AccountsError, ConfigVerifier, Secret, VerifyError, VerifyFailure};

impl<D, R> AccountSetup<D, R>
where
    D: Dialer + 'static,
    R: MxResolver + 'static,
{
    // ANCHOR: verify_setup
    /// Proves the setup's config, or `edited` when the user changed it,
    /// with real logins (`ConfigVerifier`): `Verifying`, then `Verified` or
    /// `Failed`. A refused certificate is kept for `trust_certificate`.
    ///
    /// # Errors
    ///
    /// [`AccountsError::Verify`] when a login failed,
    /// [`AccountsError::IncompleteConfig`] without a complete config,
    /// [`AccountsError::UnknownSetup`].
    pub async fn verify_setup(
        &self,
        id: SetupId,
        edited: Option<AccountConfig>,
        secret: Secret,
    ) -> Result<AccountConfig, AccountsError> {
        let (config, pins) = self.with_session(id, |session| {
            if let Some(edited) = edited {
                session.config = Some(edited);
            }
            session.verified = None;
            (session.config.clone(), session.pins)
        })?;
        let config = config
            .filter(AccountConfig::is_complete)
            .ok_or(AccountsError::IncompleteConfig)?;
        self.emit(id, SetupStage::Verifying);
        let verifier = ConfigVerifier::new(&self.env.dialer, pins);
        match verifier.verify(config, &secret).await {
            Ok(proven) => {
                self.with_session(id, |session| {
                    session.pending_cert = None;
                    session.config = Some(proven.clone());
                    session.verified = Some((proven.clone(), secret));
                })?;
                self.emit(id, SetupStage::Verified);
                Ok(proven)
            }
            Err(failure) => Err(self.failed(id, failure)),
        }
    }
    // ANCHOR_END: verify_setup

    /// Records a failed verification and announces it.
    pub(super) fn failed(&self, id: SetupId, failure: VerifyFailure) -> AccountsError {
        let role = failure.role;
        let reported = self.with_session(id, |session| {
            let server = server_in(session.config.as_ref()?, role);
            if let VerifyError::Cert(problem) = &failure.error {
                session.pending_cert = Some(PendingCert {
                    role,
                    host: server.host.clone(),
                    problem: *problem,
                });
            }
            Some(failure_of(&failure.error, server))
        });
        if let Ok(Some(failure)) = reported {
            self.emit(id, SetupStage::Failed { role, failure });
        }
        AccountsError::Verify(failure)
    }

    // ANCHOR: trust_certificate
    /// The user checked the fingerprint and trusts the certificate the
    /// last verification was refused for: later logins pin it
    /// (`TlsPolicy::Pinned`), and `finish_setup` saves it.
    ///
    /// # Errors
    ///
    /// [`AccountsError::UntrustableCertificate`] when `sha256` isn't that
    /// certificate's or it names another host; [`AccountsError::UnknownSetup`].
    pub fn trust_certificate(&self, id: SetupId, sha256: Fingerprint) -> Result<(), AccountsError> {
        self.with_session(id, |session| {
            let pending = session
                .pending_cert
                .take_if(|p| p.problem.sha256 == sha256 && p.problem.is_overridable())
                .ok_or(AccountsError::UntrustableCertificate)?;
            session.pin(&pending);
            Ok(())
        })?
    }
    // ANCHOR_END: trust_certificate
}
