//! Refresh tokens in the keychain, their scope in the account's settings
//! (`OAuth2Module.getRefreshToken`, `setRefreshToken`, `clearTokens`).
//! IMAP and SMTP of one user share one grant.
use std::sync::Arc;

use mrv_store::{SettingScope, Store, delete_setting, get_setting, set_setting};
use mrv_types::AccountId;

use super::{OAuthError, ScopeSet};
use crate::credentials::keychain;
use crate::{CredentialKey, CredentialStore, Secret};

/// The settings key holding the granted scope (not a secret).
pub const GRANTED_SCOPE_KEY: &str = "oauth.granted_scope";

/// Whose grant: the account it belongs to, and the keychain name.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GrantKey {
    pub account: AccountId,
    pub issuer: String,
    pub username: String,
}

impl GrantKey {
    /// `oauth://<issuer>/<username>`, Thunderbird's login origin plus user;
    /// also the servers' `credential_ref`.
    #[must_use]
    pub fn credential_key(&self) -> CredentialKey {
        CredentialKey::from_ref(&format!("oauth://{}/{}", self.issuer, self.username))
    }
}

/// A refresh token and what it may be used for.
#[derive(Clone, Debug)]
pub struct StoredGrant {
    pub refresh_token: Secret,
    pub scope: ScopeSet,
}

/// Reads and writes grants. Clones share the store and keychain.
#[derive(Clone)]
pub struct TokenStore {
    store: Arc<Store>,
    credentials: Arc<dyn CredentialStore>,
}

impl TokenStore {
    #[must_use]
    pub fn new(store: Arc<Store>, credentials: Arc<dyn CredentialStore>) -> Self {
        Self { store, credentials }
    }

    // ANCHOR: load
    /// The grant, only when its scope covers `required` (a superset match).
    ///
    /// # Errors
    /// `Keychain` or `Store` when either can't be read.
    pub async fn load(
        &self,
        key: &GrantKey,
        required: &ScopeSet,
    ) -> Result<Option<StoredGrant>, OAuthError> {
        let scope = self.stored_scope(key.account).await?;
        if scope.is_empty() || !scope.covers(required) {
            return Ok(None);
        }
        let (credentials, entry) = (Arc::clone(&self.credentials), key.credential_key());
        let token = keychain(move || credentials.get(&entry)).await?;
        Ok(token.map(|refresh_token| StoredGrant {
            refresh_token,
            scope,
        }))
    }
    // ANCHOR_END: load

    // ANCHOR: save
    /// Saves a new or rotated refresh token with the scope it was granted.
    /// With no new token (a refresh that didn't rotate), the stored scope only
    /// widens: the old token keeps what it had.
    ///
    /// # Errors
    /// `Keychain` or `Store` when either can't be written.
    pub async fn save(
        &self,
        key: &GrantKey,
        refresh_token: Option<&Secret>,
        granted: &ScopeSet,
    ) -> Result<(), OAuthError> {
        let scope = match refresh_token {
            Some(token) => {
                let (credentials, entry, token) = (
                    Arc::clone(&self.credentials),
                    key.credential_key(),
                    token.clone(),
                );
                keychain(move || credentials.set(&entry, &token)).await?;
                granted.clone()
            }
            None => self.stored_scope(key.account).await?.union(granted),
        };
        let json = serde_json::Value::String(scope.to_string()).to_string();
        let account = key.account;
        self.store
            .writer()
            .write(move |tx| {
                set_setting(
                    tx,
                    &SettingScope::Account(account),
                    GRANTED_SCOPE_KEY,
                    &json,
                )
            })
            .await?;
        Ok(())
    }
    // ANCHOR_END: save

    /// Forgets the grant: the keychain entry and the stored scope.
    ///
    /// # Errors
    /// `Keychain` or `Store` when either can't be written.
    pub async fn clear(&self, key: &GrantKey) -> Result<(), OAuthError> {
        let (credentials, entry) = (Arc::clone(&self.credentials), key.credential_key());
        keychain(move || credentials.delete(&entry)).await?;
        let account = key.account;
        self.store
            .writer()
            .write(move |tx| delete_setting(tx, &SettingScope::Account(account), GRANTED_SCOPE_KEY))
            .await?;
        Ok(())
    }

    pub(super) fn db(&self) -> &Store {
        &self.store
    }

    async fn stored_scope(&self, account: AccountId) -> Result<ScopeSet, OAuthError> {
        let json = self
            .store
            .readers()
            .read(move |conn| get_setting(conn, &SettingScope::Account(account), GRANTED_SCOPE_KEY))
            .await?;
        let text = json.and_then(|json| serde_json::from_str::<String>(&json).ok());
        Ok(text.map_or_else(ScopeSet::default, |text| ScopeSet::parse(&text)))
    }
}

#[cfg(test)]
#[path = "token_store_tests.rs"]
mod tests;
