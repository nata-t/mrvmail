use mrv_store::{
    SettingScope, StoreError, count_credential_users, delete_account, delete_scope, list_accounts,
    list_identities, list_servers,
};
use mrv_types::{AccountId, AccountKind};
use rusqlite::Connection;
use serde::{Deserialize, Serialize};

use super::AccountService;
use crate::AccountsError;

/// What `remove_account` removes besides the account itself
/// (`removeAccount.xhtml`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, specta::Type)]
pub struct RemoveOptions {
    /// Also delete the account's saved passwords from the keychain, each
    /// only if no other server signs in with it ("removeLogins").
    pub remove_credentials: bool,
}

/// What a removal left to do outside the database.
enum Removed {
    Gone { unused_credentials: Vec<String> },
    LocalFolders,
    Missing,
}

impl AccountService {
    // ANCHOR: remove_account
    /// Removes an account (`removeAccount`): in one transaction its rows
    /// (identities, servers, folders and messages go by `ON DELETE CASCADE`)
    /// and the settings of the account and its identities; then, when asked,
    /// the keychain entries no remaining server uses
    /// (`MailUtils.findRelatedItems`: a login goes only when every item tied
    /// to it goes). Emits `AccountsChanged`.
    ///
    /// # Errors
    ///
    /// [`AccountsError::UnknownAccount`], [`AccountsError::LocalFoldersStay`],
    /// [`AccountsError::Store`], or [`AccountsError::Credentials`] when the
    /// keychain fails after the account was removed.
    pub async fn remove_account(
        &self,
        id: AccountId,
        options: RemoveOptions,
    ) -> Result<(), AccountsError> {
        // TODO(phase-18.5.2): blob garbage collection for the removed messages.
        let removed = self
            .store
            .writer()
            .write(move |tx| delete_account_rows(tx, id))
            .await?;
        let unused = match removed {
            Removed::Gone { unused_credentials } => unused_credentials,
            Removed::LocalFolders => return Err(AccountsError::LocalFoldersStay),
            Removed::Missing => return Err(AccountsError::UnknownAccount(id)),
        };
        self.events.accounts_changed();
        tracing::info!(account = id.0, "removed an account");
        if options.remove_credentials {
            for credential_ref in &unused {
                self.forget_password(credential_ref).await?;
            }
        }
        Ok(())
    }
    // ANCHOR_END: remove_account
}

/// Deletes the account and its settings scopes; returns the keychain
/// entries its servers used that no other server uses.
fn delete_account_rows(tx: &Connection, id: AccountId) -> Result<Removed, StoreError> {
    let Some(account) = list_accounts(tx)?.into_iter().find(|row| row.id == id) else {
        return Ok(Removed::Missing);
    };
    if account.kind == AccountKind::Local {
        return Ok(Removed::LocalFolders);
    }
    let mut refs: Vec<String> = list_servers(tx, id)?
        .into_iter()
        .filter_map(|server| server.credential_ref)
        .collect();
    refs.sort();
    refs.dedup();
    for identity in list_identities(tx, id)? {
        delete_scope(tx, &SettingScope::Identity(identity.id))?;
    }
    delete_scope(tx, &SettingScope::Account(id))?;
    delete_account(tx, id)?;
    let mut unused_credentials = Vec::with_capacity(refs.len());
    for credential_ref in refs {
        if count_credential_users(tx, &credential_ref)? == 0 {
            unused_credentials.push(credential_ref);
        }
    }
    Ok(Removed::Gone { unused_credentials })
}

#[cfg(test)]
#[path = "remove_tests.rs"]
mod tests;
