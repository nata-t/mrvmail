use std::sync::Arc;
use std::time::{SystemTime, UNIX_EPOCH};

use mrv_store::{Store, list_accounts};
use mrv_types::{AccountId, AccountSummary, Protocol};

use super::account_rows::insert_account_rows;
use crate::model::contains_placeholder;
use crate::{AccountConfig, AccountEvents, AccountsError, CredentialStore, ServerConfig};

/// What `create_account` needs: a config whose placeholders are filled in.
#[derive(Debug, Clone)]
pub struct NewAccount {
    pub config: AccountConfig,
}

/// Accounts in the local store: list, create, and from 6.2 credentials, from
/// 6.7 edit and remove. Clones share the store, keychain and events.
#[derive(Clone)]
pub struct AccountService {
    pub(super) store: Arc<Store>,
    pub(super) credentials: Arc<dyn CredentialStore>,
    pub(super) events: Arc<dyn AccountEvents>,
    pub(super) oauth: Option<Arc<super::OAuthContext>>,
}

impl AccountService {
    /// `credentials` is the system keychain in the app (`KeyringStore`) and a
    /// `MemoryStore` in tests.
    #[must_use]
    pub fn new(
        store: Arc<Store>,
        credentials: Arc<dyn CredentialStore>,
        events: Arc<dyn AccountEvents>,
    ) -> Self {
        Self {
            store,
            credentials,
            events,
            oauth: None,
        }
    }

    /// Every account, Local Folders included, in sidebar order.
    ///
    /// # Errors
    ///
    /// [`AccountsError::Store`] if the database can't be read.
    pub async fn list_accounts(&self) -> Result<Vec<AccountSummary>, AccountsError> {
        let rows = self.store.readers().read(list_accounts).await?;
        Ok(rows
            .into_iter()
            .map(|row| AccountSummary {
                id: row.id,
                kind: row.kind,
                display_name: row.display_name,
                email: row.email,
            })
            .collect())
    }

    // ANCHOR: create_account
    /// Saves an IMAP account in one transaction (the account, its default
    /// identity, its two servers), then emits `AccountsChanged`. Default
    /// settings aren't written: they come from the typed keys (6.7.1).
    ///
    /// # Errors
    ///
    /// [`AccountsError::IncompleteConfig`] if a server lacks a host, port or
    /// username, or a placeholder is left; [`AccountsError::Store`] if the
    /// write fails.
    pub async fn create_account(&self, new: NewAccount) -> Result<AccountId, AccountsError> {
        check_ready(&new.config)?;
        let created_at = unix_now();
        let id = self
            .store
            .writer()
            .write(move |tx| insert_account_rows(tx, &new.config, created_at))
            .await?;
        self.events.accounts_changed();
        Ok(id)
    }
    // ANCHOR_END: create_account
}

pub(super) fn check_ready(config: &AccountConfig) -> Result<(), AccountsError> {
    let servers_ok = config.is_complete()
        && config.incoming.protocol == Protocol::Imap
        && config.outgoing.protocol == Protocol::Smtp
        && !has_placeholder(&config.incoming)
        && !has_placeholder(&config.outgoing);
    let identity_ok =
        !config.identity.email.is_empty() && !contains_placeholder(&config.identity.email);
    if servers_ok && identity_ok {
        Ok(())
    } else {
        Err(AccountsError::IncompleteConfig)
    }
}

fn has_placeholder(server: &ServerConfig) -> bool {
    contains_placeholder(&server.host) || contains_placeholder(&server.username)
}

pub(super) fn unix_now() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |elapsed| {
            i64::try_from(elapsed.as_secs()).unwrap_or(i64::MAX)
        })
}

#[cfg(test)]
#[path = "account_service_tests.rs"]
mod tests;
