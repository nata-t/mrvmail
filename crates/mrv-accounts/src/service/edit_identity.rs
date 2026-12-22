use mrv_store::{
    IdentityUpdate, SettingScope, StoreError, delete_setting, get_identity, list_accounts,
    set_setting, update_identity,
};
use mrv_types::{AccountId, IdentityId};
use rusqlite::Connection;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::AccountService;
use crate::{AccountSettingKey, AccountsError, IdentitySettingKey, ValueKind};

/// What the identity page changes (`am-identity-edit.xhtml`): the From
/// name and address, Reply-To and organization. Empty text clears a field.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
pub struct IdentityPatch {
    pub identity_id: IdentityId,
    pub name: String,
    pub email: String,
    pub reply_to: String,
    pub organization: String,
}

impl AccountService {
    /// Saves an identity's fields, then emits `AccountsChanged` (the
    /// default identity's address names the account in the sidebar).
    ///
    /// # Errors
    ///
    /// [`AccountsError::InvalidAddress`] for an address without one `@`
    /// (`am-identity-edit.js` `validEmail`), [`AccountsError::UnknownIdentity`]
    /// or [`AccountsError::Store`].
    pub async fn update_identity(&self, patch: IdentityPatch) -> Result<(), AccountsError> {
        let email = patch.email.trim().to_owned();
        if !is_address(&email) {
            return Err(AccountsError::InvalidAddress(email));
        }
        let reply_to = patch.reply_to.trim().to_owned();
        if !reply_to.is_empty() && !is_address(&reply_to) {
            return Err(AccountsError::InvalidAddress(reply_to));
        }
        let id = patch.identity_id;
        let found = self
            .store
            .writer()
            .write(move |tx| {
                let update = IdentityUpdate {
                    name: Some(patch.name.trim()).filter(|text| !text.is_empty()),
                    email: &email,
                    reply_to: Some(reply_to.as_str()).filter(|text| !text.is_empty()),
                    organization: Some(patch.organization.trim()).filter(|text| !text.is_empty()),
                };
                update_identity(tx, id, &update)
            })
            .await?;
        if !found {
            return Err(AccountsError::UnknownIdentity(id));
        }
        self.events.accounts_changed();
        Ok(())
    }

    // ANCHOR: set_setting
    /// Saves one account setting; a default value removes the stored one,
    /// so `settings` keeps only changed values. Emits `AccountsChanged`.
    ///
    /// # Errors
    ///
    /// [`AccountsError::InvalidSetting`], [`AccountsError::UnknownAccount`]
    /// or [`AccountsError::Store`].
    pub async fn set_account_setting(
        &self,
        account: AccountId,
        key: AccountSettingKey,
        value: Value,
    ) -> Result<(), AccountsError> {
        let change = Change::new(key.as_str(), key.kind(), &key.default_value(), &value)?;
        let scope = SettingScope::Account(account);
        let found = self
            .store
            .writer()
            .write(move |tx| {
                let exists = list_accounts(tx)?.iter().any(|row| row.id == account);
                if exists {
                    change.apply(tx, &scope)?;
                }
                Ok(exists)
            })
            .await?;
        self.changed(found, AccountsError::UnknownAccount(account))
    }
    // ANCHOR_END: set_setting

    /// Saves one identity setting, as [`Self::set_account_setting`] does.
    ///
    /// # Errors
    ///
    /// [`AccountsError::InvalidSetting`], [`AccountsError::UnknownIdentity`]
    /// or [`AccountsError::Store`].
    pub async fn set_identity_setting(
        &self,
        identity: IdentityId,
        key: IdentitySettingKey,
        value: Value,
    ) -> Result<(), AccountsError> {
        let change = Change::new(key.as_str(), key.kind(), &key.default_value(), &value)?;
        let scope = SettingScope::Identity(identity);
        let found = self
            .store
            .writer()
            .write(move |tx| {
                let exists = get_identity(tx, identity)?.is_some();
                if exists {
                    change.apply(tx, &scope)?;
                }
                Ok(exists)
            })
            .await?;
        self.changed(found, AccountsError::UnknownIdentity(identity))
    }

    fn changed(&self, found: bool, missing: AccountsError) -> Result<(), AccountsError> {
        if !found {
            return Err(missing);
        }
        self.events.accounts_changed();
        Ok(())
    }
}

/// A checked setting write: store the value, or forget it when it is the
/// default.
struct Change {
    key: &'static str,
    json: Option<String>,
}

impl Change {
    fn new(
        key: &'static str,
        kind: ValueKind,
        default: &Value,
        value: &Value,
    ) -> Result<Self, AccountsError> {
        if !kind.accepts(value) {
            return Err(AccountsError::InvalidSetting(key));
        }
        let json = (value != default).then(|| value.to_string());
        Ok(Self { key, json })
    }

    fn apply(&self, tx: &Connection, scope: &SettingScope) -> Result<(), StoreError> {
        match &self.json {
            Some(json) => set_setting(tx, scope, self.key, json),
            None => delete_setting(tx, scope, self.key).map(|_| ()),
        }
    }
}

/// One `@` with text on both sides.
fn is_address(text: &str) -> bool {
    let mut parts = text.split('@');
    matches!(
        (parts.next(), parts.next(), parts.next()),
        (Some(local), Some(domain), None) if !local.is_empty() && !domain.is_empty()
    )
}
