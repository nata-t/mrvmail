//! The startup login check: each account signs in once with what it has
//! stored, so a revoked `OAuth2` grant or a changed password shows before
//! the first sync needs it.
use mrv_net::TcpDialer;
use mrv_types::AccountKind;

use crate::{Core, CoreError};

impl Core {
    // ANCHOR: check_logins
    /// Checks every mail account's logins, one after another, and logs the
    /// outcome. A refused `OAuth2` grant marks the account and emits
    /// `AccountNeedsAuth` on its own (7.3.4).
    ///
    /// # Errors
    ///
    /// [`CoreError::Accounts`] when the account list can't be read; a failed
    /// login is logged, not returned.
    pub async fn check_logins(&self) -> Result<(), CoreError> {
        // TODO(phase-8.6.5): the account supervisor replaces the startup check.
        let accounts = self.accounts().list_accounts().await?;
        for account in accounts.iter().filter(|a| a.kind != AccountKind::Local) {
            match self.accounts().check_login(account.id, &TcpDialer).await {
                Ok(()) => tracing::info!(account = account.id.0, "startup login check passed"),
                Err(error) => {
                    tracing::info!(account = account.id.0, %error, "startup login check failed");
                }
            }
        }
        Ok(())
    }
    // ANCHOR_END: check_logins
}
