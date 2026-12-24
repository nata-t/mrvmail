//! Signing in: each mechanism the method allows and the server offers, in
//! `ChooseAuthMethod` order, until one works (`nsImapProtocol::TryToLogon`).
use mrv_net::{SaslMechanism, mechanisms_for};
use mrv_types::Protocol;

use super::{AccessTokens, Credential, Login};
use crate::connection::CapabilityFlags;
use crate::{ImapConnection, ImapError};

impl ImapConnection {
    // ANCHOR: authenticate
    /// Signs in with `login`. A refused `OAuth2` token is retried once with
    /// a fresh one (`_oAuthRecoveryStep` step 1); a new browser sign-in is
    /// the UI's job. The capabilities are asked for again unless the
    /// server sent them with its `OK`.
    ///
    /// # Errors
    ///
    /// [`ImapError::Auth`] when every mechanism was refused or none is
    /// offered; connection errors as they happen.
    pub async fn authenticate(&mut self, login: &Login<'_>) -> Result<(), ImapError> {
        if self.is_preauthenticated() {
            return Ok(());
        }
        let announced = self.capability_updates;
        match login.credential {
            Credential::Password(password) => self.try_mechanisms(login, password).await?,
            Credential::OAuth(tokens) => self.oauth_login(login, tokens).await?,
        }
        if self.capability_updates == announced {
            self.refresh_capabilities().await?;
        }
        Ok(())
    }
    // ANCHOR_END: authenticate

    async fn oauth_login(
        &mut self,
        login: &Login<'_>,
        tokens: &dyn AccessTokens,
    ) -> Result<(), ImapError> {
        let token = tokens.access_token().await?;
        let Err(ImapError::Auth) = self.try_mechanisms(login, &token).await else {
            return Ok(());
        };
        tracing::info!("access token refused; trying a fresh one");
        tokens.invalidate().await;
        let token = tokens.access_token().await?;
        self.try_mechanisms(login, &token).await
    }

    async fn try_mechanisms(&mut self, login: &Login<'_>, secret: &str) -> Result<(), ImapError> {
        for &mechanism in mechanisms_for(login.auth, Protocol::Imap) {
            if !self.offers(mechanism) {
                continue;
            }
            if self
                .try_mechanism(mechanism, login.username, secret)
                .await?
            {
                return Ok(());
            }
            tracing::debug!(
                mechanism = mechanism.name(),
                "IMAP login refused, trying the next mechanism"
            );
        }
        Err(ImapError::Auth)
    }

    /// `AUTH=<name>` for SASL; the `LOGIN` command unless `LOGINDISABLED`
    /// (RFC 9051 §6.2.3).
    fn offers(&self, mechanism: SaslMechanism) -> bool {
        match mechanism {
            SaslMechanism::ImapLogin => !self.capabilities.has(CapabilityFlags::LOGINDISABLED),
            sasl => self.capabilities.offers_auth(sasl.name()),
        }
    }
}

#[cfg(test)]
#[path = "login_tests.rs"]
mod tests;
