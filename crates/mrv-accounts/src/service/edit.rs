use std::sync::Arc;

use mrv_net::{Dialer, Fingerprint};
use mrv_store::{
    ServerRow, ServerUpdate, SettingScope, StoreError, count_credential_users, delete_setting,
    get_setting, update_server,
};
use mrv_types::{AuthMethod, Security, ServerId, ServerRole};
use rusqlite::Connection;
use serde::{Deserialize, Serialize};

use super::AccountService;
use crate::autoconfig::sanitize_hostname;
use crate::credentials::keychain;
use crate::model::contains_placeholder;
use crate::{AccountsError, ConfigVerifier, CredentialKey, Pins, Secret, ServerConfig};

/// What the settings page changes on one server (`am-server.xhtml`,
/// `SmtpServerEdit.xhtml`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
pub struct ServerPatch {
    pub server_id: ServerId,
    pub host: String,
    pub port: u16,
    pub security: Security,
    pub auth: AuthMethod,
    pub username: String,
}

impl AccountService {
    // ANCHOR: update_server
    /// Saves a server's connection fields. When the host, port, security,
    /// sign-in method or username changes, signs in with the saved password
    /// and the trusted certificate first (a certificate is trusted for its
    /// host only); a failed sign-in keeps the old values. A changed login
    /// moves the password to its new keychain entry, and the old entry goes
    /// when no server uses it any more. Emits `AccountsChanged`.
    ///
    /// # Errors
    ///
    /// [`AccountsError::IncompleteConfig`] for an empty or invalid host, port
    /// or username; [`AccountsError::NoPassword`]; [`AccountsError::Verify`]
    /// when the sign-in fails; [`AccountsError::UnknownServer`],
    /// [`AccountsError::Credentials`] or [`AccountsError::Store`].
    pub async fn update_server<D: Dialer>(
        &self,
        dialer: D,
        patch: ServerPatch,
    ) -> Result<(), AccountsError> {
        let old = self.server(patch.server_id).await?;
        let config = checked_config(&old, &patch)?;
        if !changes_login(&old, &config) {
            return Ok(());
        }
        let secret = self.secret_for(&old, &config).await?;
        let pins = self.pins_for(&old, &config).await?;
        ConfigVerifier::new(dialer, pins)
            .verify_server(old.role, &config, &secret)
            .await?;
        self.save_server(old, config, secret).await?;
        self.events.accounts_changed();
        Ok(())
    }
    // ANCHOR_END: update_server

    async fn secret_for(
        &self,
        old: &ServerRow,
        new: &ServerConfig,
    ) -> Result<Secret, AccountsError> {
        if new.needs_no_password() {
            return Ok(Secret::new(String::new()));
        }
        self.password_for(old.id)
            .await?
            .ok_or(AccountsError::NoPassword(old.id))
    }

    /// The pin saved for this server, unless it moves to another host.
    async fn pins_for(&self, old: &ServerRow, new: &ServerConfig) -> Result<Pins, AccountsError> {
        if !old.host.eq_ignore_ascii_case(&new.host) {
            return Ok(Pins::default());
        }
        let (scope, key) = pin_key(old);
        let stored = self
            .store
            .readers()
            .read(move |conn| get_setting(conn, &scope, &key))
            .await?;
        let pin = stored
            .and_then(|json| serde_json::from_str::<String>(&json).ok())
            .and_then(|text| text.parse::<Fingerprint>().ok());
        Ok(match old.role {
            ServerRole::Incoming => Pins {
                incoming: pin,
                outgoing: None,
            },
            ServerRole::Outgoing => Pins {
                incoming: None,
                outgoing: pin,
            },
        })
    }

    /// Moves the password to the new login's keychain entry if it changed,
    /// saves the row (dropping a pin the new host can't use), then forgets
    /// the old entry if no server uses it any more.
    async fn save_server(
        &self,
        old: ServerRow,
        new: ServerConfig,
        secret: Secret,
    ) -> Result<(), AccountsError> {
        let key = (!new.needs_no_password())
            .then(|| CredentialKey::for_server(new.protocol, &new.username, &new.host, new.port));
        let new_ref = key.as_ref().map(|key| key.as_ref_str().to_owned());
        if let Some(key) = key.filter(|_| new_ref != old.credential_ref) {
            let credentials = Arc::clone(&self.credentials);
            keychain(move || credentials.set(&key, &secret)).await?;
        }
        let saved_ref = new_ref.clone();
        let old_row = old.clone();
        let still_used = self
            .store
            .writer()
            .write(move |tx| write_server(tx, &old_row, &new, saved_ref.as_deref()))
            .await?;
        match old.credential_ref {
            Some(old_ref) if still_used == 0 && Some(&old_ref) != new_ref.as_ref() => {
                self.forget_password(&old_ref).await
            }
            _ => Ok(()),
        }
    }

    /// Deletes a keychain entry nothing uses any more.
    pub(super) async fn forget_password(&self, credential_ref: &str) -> Result<(), AccountsError> {
        let credentials = Arc::clone(&self.credentials);
        let key = CredentialKey::from_ref(credential_ref);
        keychain(move || credentials.delete(&key)).await?;
        tracing::info!(
            credential_ref,
            "removed a password nothing uses from the keychain"
        );
        Ok(())
    }
}

/// Saves the new fields; returns how many servers still use the old
/// keychain entry (1 when there was none, so nothing is deleted).
fn write_server(
    tx: &Connection,
    old: &ServerRow,
    new: &ServerConfig,
    credential_ref: Option<&str>,
) -> Result<u32, StoreError> {
    let update = ServerUpdate {
        host: &new.host,
        port: new.port,
        security: new.security,
        auth: new.auth,
        username: Some(new.username.as_str()).filter(|name| !name.is_empty()),
        credential_ref,
    };
    update_server(tx, old.id, &update)?;
    if !old.host.eq_ignore_ascii_case(&new.host) {
        let (scope, pin) = pin_key(old);
        delete_setting(tx, &scope, &pin)?;
    }
    old.credential_ref
        .as_deref()
        .map_or(Ok(1), |old_ref| count_credential_users(tx, old_ref))
}

/// `tls.<role>.pinned_sha256` in the server's account (decision 0025).
fn pin_key(server: &ServerRow) -> (SettingScope, String) {
    let key = format!("tls.{}.pinned_sha256", server.role.as_db_str());
    (SettingScope::Account(server.account_id), key)
}

/// The patch as a server config, checked as the manual form checks it
/// (`InputSanitizer`): a real host name, a port, and a username unless the
/// server takes no sign-in.
fn checked_config(old: &ServerRow, patch: &ServerPatch) -> Result<ServerConfig, AccountsError> {
    let host = sanitize_hostname(&patch.host).map_err(|_| AccountsError::IncompleteConfig)?;
    let username = patch.username.trim().to_owned();
    let needs_user = patch.auth != AuthMethod::None;
    if host.is_empty()
        || contains_placeholder(&host)
        || patch.port == 0
        || (needs_user && username.is_empty())
    {
        return Err(AccountsError::IncompleteConfig);
    }
    Ok(ServerConfig {
        protocol: old.protocol,
        host,
        port: patch.port,
        security: patch.security,
        auth: patch.auth,
        auth_alternatives: Vec::new(),
        username,
    })
}

/// Whether anything a sign-in depends on changed.
fn changes_login(old: &ServerRow, new: &ServerConfig) -> bool {
    !old.host.eq_ignore_ascii_case(&new.host)
        || old.port != new.port
        || old.security != new.security
        || old.auth != new.auth
        || old.username.as_deref().unwrap_or_default() != new.username
}

#[cfg(test)]
#[path = "edit_tests.rs"]
mod tests;
