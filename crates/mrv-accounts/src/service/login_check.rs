//! Signing in to an existing account's servers with what is stored: the
//! startup check and the settings page's "Test connection".
use mrv_net::Dialer;
use mrv_store::{ServerRow, list_servers};
use mrv_types::{AccountId, AuthMethod, ServerRole};

use super::AccountService;
use crate::{AccountsError, Credential, Secret, ServerConfig, VerifyFailure, verify_login};

impl AccountService {
    // ANCHOR: check_login
    /// Signs in to the account's incoming, then outgoing server with the
    /// saved password or the `OAuth2` token, honoring trusted certificates.
    /// A refused grant also marks the account "needs sign-in" (7.3.4).
    ///
    /// # Errors
    ///
    /// [`AccountsError::Verify`] naming the server that failed,
    /// `NoPassword`, `OAuth` (no grant, or no client for the provider), or
    /// `Store`.
    pub async fn check_login(
        &self,
        account: AccountId,
        dialer: &impl Dialer,
    ) -> Result<(), AccountsError> {
        let servers = self
            .store
            .readers()
            .read(move |conn| list_servers(conn, account))
            .await?;
        for role in [ServerRole::Incoming, ServerRole::Outgoing] {
            let Some(server) = servers.iter().find(|server| server.role == role) else {
                continue;
            };
            let credential = self.credential_for(server).await?;
            let tls = self.saved_pins(server).await?.policy(role);
            verify_login(dialer, (role, &config_of(server)), &credential, tls)
                .await
                .map_err(|error| VerifyFailure { role, error })?;
        }
        Ok(())
    }
    // ANCHOR_END: check_login

    pub(super) async fn credential_for(
        &self,
        server: &ServerRow,
    ) -> Result<Credential, AccountsError> {
        match server.auth {
            AuthMethod::None => Ok(Credential::Password(Secret::new(String::new()))),
            AuthMethod::OAuth2 => Ok(Credential::OAuth(self.token_manager(server)?)),
            AuthMethod::Password | AuthMethod::CramMd5 => self
                .password_for(server.id)
                .await?
                .map(Credential::Password)
                .ok_or(AccountsError::NoPassword(server.id)),
        }
    }
}

/// A stored server as the verifier takes it.
fn config_of(server: &ServerRow) -> ServerConfig {
    ServerConfig {
        protocol: server.protocol,
        host: server.host.clone(),
        port: server.port,
        security: server.security,
        auth: server.auth,
        auth_alternatives: Vec::new(),
        username: server.username.clone().unwrap_or_default(),
    }
}

#[cfg(test)]
#[path = "login_check_tests.rs"]
mod tests;
