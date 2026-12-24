use std::sync::Arc;

use mrv_net::{Dialer, MxResolver};
use mrv_store::{SettingScope, list_servers, set_credential_ref, set_setting};
use mrv_types::{AccountId, ServerRole, SetupId};
use rusqlite::Connection;

use super::AccountSetup;
use super::session::server_in;
use crate::credentials::keychain;
use crate::service::AccountService;
use crate::service::account_rows::insert_account_rows;
use crate::service::account_service::{check_ready, unix_now};
use crate::{AccountConfig, AccountsError, CredentialKey, Pins, Secret};

impl<D, R> AccountSetup<D, R>
where
    D: Dialer + 'static,
    R: MxResolver + 'static,
{
    // ANCHOR: finish_setup
    /// Saves the verified account and ends the setup: the duplicate check,
    /// the password in the keychain, then in one transaction the rows,
    /// their `credential_ref`s and the trusted certificates.
    ///
    /// # Errors
    ///
    /// [`AccountsError::NotVerified`], [`AccountsError::AlreadyExists`],
    /// [`AccountsError::Credentials`], [`AccountsError::Store`] or
    /// [`AccountsError::UnknownSetup`].
    pub async fn finish_setup(&self, id: SetupId) -> Result<AccountId, AccountsError> {
        let (verified, pins, tokens) =
            self.with_session(id, |s| (s.verified.clone(), s.pins, s.oauth_tokens.clone()))?;
        let (config, secret) = verified.ok_or(AccountsError::NotVerified)?;
        let account = self.accounts.save_verified(config, secret, pins).await?;
        if let Some(tokens) = tokens {
            self.accounts.save_setup_grant(account, tokens).await?;
        }
        self.lock().remove(&id);
        Ok(account)
    }
    // ANCHOR_END: finish_setup
}

/// The keychain entry of each server that signs in with the password.
fn credential_keys(config: &AccountConfig) -> Vec<(ServerRole, CredentialKey)> {
    [ServerRole::Incoming, ServerRole::Outgoing]
        .into_iter()
        .map(|role| (role, server_in(config, role)))
        .filter(|(_, server)| !server.needs_no_password())
        .map(|(role, s)| {
            let key = CredentialKey::for_server(s.protocol, &s.username, &s.host, s.port);
            (role, key)
        })
        .collect()
}

impl AccountService {
    async fn save_verified(
        &self,
        config: AccountConfig,
        secret: Secret,
        pins: Pins,
    ) -> Result<AccountId, AccountsError> {
        check_ready(&config)?;
        self.ensure_new_incoming(&config).await?;
        let keys = credential_keys(&config);
        for (_, key) in &keys {
            let (credentials, key, secret) =
                (Arc::clone(&self.credentials), key.clone(), secret.clone());
            keychain(move || credentials.set(&key, &secret)).await?;
        }
        let created_at = unix_now();
        let id = self
            .store
            .writer()
            .write(move |tx| {
                let id = insert_account_rows(tx, &config, created_at)?;
                link_credentials(tx, id, &keys)?;
                save_pins(tx, id, pins)?;
                Ok(id)
            })
            .await?;
        self.events.accounts_changed();
        Ok(id)
    }
}

fn link_credentials(
    tx: &Connection,
    account: AccountId,
    keys: &[(ServerRole, CredentialKey)],
) -> Result<(), mrv_store::StoreError> {
    for server in list_servers(tx, account)? {
        if let Some((_, key)) = keys.iter().find(|(role, _)| *role == server.role) {
            set_credential_ref(tx, server.id, Some(key.as_ref_str()))?;
        }
    }
    Ok(())
}

// ANCHOR: save_pins
/// `tls.<role>.pinned_sha256` in the account's settings, as a JSON string
/// of the colon-hex fingerprint (decision 0025).
fn save_pins(tx: &Connection, account: AccountId, pins: Pins) -> Result<(), mrv_store::StoreError> {
    let scope = SettingScope::Account(account);
    for (role, pin) in [
        (ServerRole::Incoming, pins.incoming),
        (ServerRole::Outgoing, pins.outgoing),
    ] {
        if let Some(sha256) = pin {
            let key = format!("tls.{}.pinned_sha256", role.as_db_str());
            set_setting(tx, &scope, &key, &format!("\"{sha256}\""))?;
        }
    }
    Ok(())
}
// ANCHOR_END: save_pins

impl AccountService {
    // ANCHOR: save_setup_grant
    /// Keeps the sign-in's refresh token for the new account and names its
    /// keychain entry on the `OAuth2` servers (`oauth://<issuer>/<user>`).
    async fn save_setup_grant(
        &self,
        account: AccountId,
        saved: super::oauth::SetupTokens,
    ) -> Result<(), AccountsError> {
        let key = crate::GrantKey {
            account,
            issuer: saved.issuer,
            username: saved.username,
        };
        let refresh_token = saved.tokens.refresh_token.as_ref();
        self.token_store()
            .save(&key, refresh_token, &saved.tokens.scope)
            .await?;
        let credential_ref = key.credential_key().as_ref_str().to_owned();
        self.store
            .writer()
            .write(move |tx| link_oauth(tx, account, &credential_ref))
            .await?;
        Ok(())
    }
    // ANCHOR_END: save_setup_grant
}

fn link_oauth(
    tx: &Connection,
    account: AccountId,
    credential_ref: &str,
) -> Result<(), mrv_store::StoreError> {
    for server in list_servers(tx, account)? {
        if server.auth == mrv_types::AuthMethod::OAuth2 {
            set_credential_ref(tx, server.id, Some(credential_ref))?;
        }
    }
    Ok(())
}
