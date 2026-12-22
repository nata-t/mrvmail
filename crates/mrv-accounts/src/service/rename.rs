use mrv_store::{StoreError, list_accounts, rename_account};
use mrv_types::{AccountId, AccountKind};
use rusqlite::Connection;

use super::AccountService;
use crate::AccountsError;

/// The longest account name, in characters.
pub const MAX_ACCOUNT_NAME: usize = 100;

/// What Local Folders are called when their name is cleared
/// (`nsLocalMailServer`'s constructed pretty name).
const LOCAL_FOLDERS: &str = "Local Folders";

impl AccountService {
    // ANCHOR: rename_account
    /// Renames an account: the "Account Name" field of `am-main.xhtml`
    /// (`server.prettyName`, saved by `SetPrettyName`). The name is trimmed;
    /// an empty one goes back to the account's address, as
    /// `GetPrettyName` falls back to the constructed name. Local Folders can
    /// be renamed too. Emits `AccountsChanged`.
    ///
    /// # Errors
    ///
    /// [`AccountsError::NameTooLong`] past [`MAX_ACCOUNT_NAME`] characters,
    /// [`AccountsError::UnknownAccount`] or [`AccountsError::Store`].
    pub async fn rename_account(&self, id: AccountId, name: &str) -> Result<(), AccountsError> {
        let name = name.trim().to_owned();
        if name.chars().count() > MAX_ACCOUNT_NAME {
            return Err(AccountsError::NameTooLong(MAX_ACCOUNT_NAME));
        }
        let found = self
            .store
            .writer()
            .write(move |tx| rename_row(tx, id, &name))
            .await?;
        if !found {
            return Err(AccountsError::UnknownAccount(id));
        }
        self.events.accounts_changed();
        Ok(())
    }
    // ANCHOR_END: rename_account
}

/// Saves the name, or the default name when it is empty; returns whether
/// the account exists.
fn rename_row(tx: &Connection, id: AccountId, name: &str) -> Result<bool, StoreError> {
    if !name.is_empty() {
        return rename_account(tx, id, name);
    }
    let Some(row) = list_accounts(tx)?.into_iter().find(|row| row.id == id) else {
        return Ok(false);
    };
    let default = match (row.kind, row.email) {
        (_, Some(email)) => email,
        (AccountKind::Local, None) => LOCAL_FOLDERS.to_owned(),
        (_, None) => row.display_name,
    };
    rename_account(tx, id, &default)
}

#[cfg(test)]
#[path = "rename_tests.rs"]
mod tests;
