//! An account's `auth.state` setting: `"needs_auth"` after its grant stopped
//! working, absent otherwise. The sidebar badge and the "Sign in again" row
//! read it (7.5.3).
use mrv_store::{SettingScope, delete_setting, get_setting, set_setting};
use mrv_types::AccountId;

use super::{OAuthError, TokenStore};

/// The settings key, in scope `account:<id>`.
pub const AUTH_STATE_KEY: &str = "auth.state";
/// Its one value.
pub const NEEDS_AUTH: &str = "needs_auth";

impl TokenStore {
    /// Marks the account as needing a new sign-in.
    ///
    /// # Errors
    /// `Store` when the setting can't be written.
    pub async fn mark_needs_auth(&self, account: AccountId) -> Result<(), OAuthError> {
        let json = format!("\"{NEEDS_AUTH}\"");
        self.db()
            .writer()
            .write(move |tx| {
                set_setting(tx, &SettingScope::Account(account), AUTH_STATE_KEY, &json)
            })
            .await?;
        Ok(())
    }

    /// Clears the mark after a successful sign-in.
    ///
    /// # Errors
    /// `Store` when the setting can't be written.
    pub async fn clear_needs_auth(&self, account: AccountId) -> Result<(), OAuthError> {
        self.db()
            .writer()
            .write(move |tx| delete_setting(tx, &SettingScope::Account(account), AUTH_STATE_KEY))
            .await?;
        Ok(())
    }

    /// Whether the account is marked as needing a new sign-in.
    ///
    /// # Errors
    /// `Store` when the setting can't be read.
    pub async fn needs_auth(&self, account: AccountId) -> Result<bool, OAuthError> {
        let json = self
            .db()
            .readers()
            .read(move |conn| get_setting(conn, &SettingScope::Account(account), AUTH_STATE_KEY))
            .await?;
        Ok(json.as_deref() == Some(&format!("\"{NEEDS_AUTH}\"")))
    }
}
