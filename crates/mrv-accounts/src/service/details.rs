use mrv_store::{
    IdentityRow, ServerRow, SettingScope, StoreError, list_accounts, list_identities, list_servers,
    list_settings,
};
use mrv_types::{
    AccountId, AccountKind, AuthMethod, IdentityId, Protocol, Security, ServerId, ServerRole,
};
use rusqlite::Connection;
use serde::{Deserialize, Serialize};

use super::AccountService;
use crate::{AccountSettings, AccountsError, IdentitySettings};

/// One server as the settings pages show it. The password itself never
/// leaves the keychain; `has_password` says whether one is saved.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
pub struct ServerView {
    pub id: ServerId,
    pub role: ServerRole,
    pub protocol: Protocol,
    pub host: String,
    pub port: u16,
    pub security: Security,
    pub auth: AuthMethod,
    pub username: String,
    pub has_password: bool,
}

/// One identity and its copies and folders settings.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
pub struct IdentityView {
    pub id: IdentityId,
    pub name: String,
    pub email: String,
    pub reply_to: String,
    pub organization: String,
    pub is_default: bool,
    pub settings: IdentitySettings,
}

// ANCHOR: account_details
/// Everything the account settings pages edit (`am-server.xhtml`,
/// `am-identity-edit.xhtml`, `SmtpServerEdit.xhtml`, `am-copies.inc.xhtml`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
pub struct AccountDetails {
    pub id: AccountId,
    pub kind: AccountKind,
    pub display_name: String,
    pub email: Option<String>,
    pub incoming: ServerView,
    pub outgoing: ServerView,
    pub identities: Vec<IdentityView>,
    pub settings: AccountSettings,
}
// ANCHOR_END: account_details

impl AccountService {
    /// One account with its servers, identities and settings, defaults
    /// filled in.
    ///
    /// # Errors
    ///
    /// [`AccountsError::UnknownAccount`] if it doesn't exist,
    /// [`AccountsError::NoServer`] for an account without both servers
    /// (Local Folders), or [`AccountsError::Store`].
    pub async fn account_details(&self, id: AccountId) -> Result<AccountDetails, AccountsError> {
        self.store
            .readers()
            .read(move |conn| Ok(read_details(conn, id)))
            .await?
    }
}

fn read_details(conn: &Connection, id: AccountId) -> Result<AccountDetails, AccountsError> {
    let account = list_accounts(conn)?
        .into_iter()
        .find(|row| row.id == id)
        .ok_or(AccountsError::UnknownAccount(id))?;
    let servers = list_servers(conn, id)?;
    let server = |role: ServerRole| {
        servers
            .iter()
            .find(|row| row.role == role)
            .map(server_view)
            .ok_or(AccountsError::NoServer(id, role))
    };
    let identities = list_identities(conn, id)?
        .into_iter()
        .map(|row| identity_view(conn, row))
        .collect::<Result<_, StoreError>>()?;
    let stored = list_settings(conn, &SettingScope::Account(id))?;
    Ok(AccountDetails {
        id,
        kind: account.kind,
        display_name: account.display_name,
        email: account.email,
        incoming: server(ServerRole::Incoming)?,
        outgoing: server(ServerRole::Outgoing)?,
        identities,
        settings: AccountSettings::from_stored(&stored),
    })
}

fn server_view(row: &ServerRow) -> ServerView {
    ServerView {
        id: row.id,
        role: row.role,
        protocol: row.protocol,
        host: row.host.clone(),
        port: row.port,
        security: row.security,
        auth: row.auth,
        username: row.username.clone().unwrap_or_default(),
        has_password: row.credential_ref.is_some(),
    }
}

fn identity_view(conn: &Connection, row: IdentityRow) -> Result<IdentityView, StoreError> {
    let stored = list_settings(conn, &SettingScope::Identity(row.id))?;
    Ok(IdentityView {
        id: row.id,
        name: row.name.unwrap_or_default(),
        email: row.email,
        reply_to: row.reply_to.unwrap_or_default(),
        organization: row.organization.unwrap_or_default(),
        is_default: row.is_default,
        settings: IdentitySettings::from_stored(&stored),
    })
}
