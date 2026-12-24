//! "Sign in again" for an `OAuth2` account whose grant stopped working: the
//! browser sign-in with the address as `login_hint`, then the new tokens go
//! to the account's token manager (which clears `auth.state`).
use mrv_store::{list_accounts, list_servers};
use mrv_types::{AccountId, AuthMethod, CancelToken, ServerRole};

use super::AccountService;
use crate::AccountsError;
use crate::oauth::OAuthError;

impl AccountService {
    // ANCHOR: reauth
    /// Signs the account in again through the browser and keeps the new grant.
    ///
    /// # Errors
    /// `NoServer` for an account without an `OAuth2` incoming server,
    /// `OAuth(NotConfigured)` without a browser or client, and the flow's
    /// errors (`Denied`, `TimedOut`, `CoolingDown`…).
    pub async fn reauth(
        &self,
        account: AccountId,
        cancel: &CancelToken,
    ) -> Result<(), AccountsError> {
        let servers = self
            .store
            .readers()
            .read(move |conn| list_servers(conn, account))
            .await?;
        let server = servers
            .into_iter()
            .find(|s| s.role == ServerRole::Incoming && s.auth == AuthMethod::OAuth2)
            .ok_or(AccountsError::NoServer(account, ServerRole::Incoming))?;
        let context = self
            .oauth
            .clone()
            .ok_or(OAuthError::NotConfigured { issuer: "oauth" })?;
        let browser = context
            .browser
            .clone()
            .ok_or(OAuthError::Browser("no browser".into()))?;
        let username = server.username.clone().unwrap_or_default();
        let (request, _) = context.request_for(&server.host, &username)?;
        let tokens = context.flow.run(&request, browser.as_ref(), cancel).await?;
        self.token_manager(&server)?.adopt(tokens).await?;
        tracing::info!(account = account.0, "signed in again");
        self.events.accounts_changed();
        Ok(())
    }
    // ANCHOR_END: reauth

    /// The accounts marked "needs sign-in" (7.3.4), for the sidebar's badge.
    ///
    /// # Errors
    /// [`AccountsError::Store`].
    pub async fn accounts_needing_auth(&self) -> Result<Vec<AccountId>, AccountsError> {
        let accounts = self.store.readers().read(list_accounts).await?;
        let store = self.token_store();
        let mut needing = Vec::new();
        for account in accounts {
            if store.needs_auth(account.id).await? {
                needing.push(account.id);
            }
        }
        Ok(needing)
    }
}

#[cfg(test)]
#[path = "reauth_tests.rs"]
mod tests;
