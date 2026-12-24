//! What the sync engine needs to open an account's IMAP connections: the
//! incoming server, its credential, the trusted certificate and the
//! account's settings.
use mrv_net::TlsPolicy;
use mrv_store::{ServerRow, SettingScope, list_servers, list_settings};
use mrv_types::{AccountId, Protocol, ServerRole};

use super::AccountService;
use crate::{AccountSettings, AccountsError, Credential};

/// How to sign in to an account's IMAP server.
#[derive(Debug, Clone)]
pub struct ImapLogin {
    pub server: ServerRow,
    pub credential: Credential,
    /// Verify, or the pin the user chose (decision 0025).
    pub tls: TlsPolicy,
    pub settings: AccountSettings,
}

impl AccountService {
    // ANCHOR: imap_login
    /// The account's IMAP login material, read fresh so a changed password
    /// or pin applies to the next connection.
    ///
    /// # Errors
    ///
    /// [`AccountsError::NoServer`] for an account without an IMAP incoming
    /// server (Local Folders), `NoPassword`, `OAuth` or `Store`.
    pub async fn imap_login(&self, account: AccountId) -> Result<ImapLogin, AccountsError> {
        let (servers, stored) = self
            .store
            .readers()
            .read(move |conn| {
                let servers = list_servers(conn, account)?;
                let stored = list_settings(conn, &SettingScope::Account(account))?;
                Ok((servers, stored))
            })
            .await?;
        let server = servers
            .into_iter()
            .find(|s| s.role == ServerRole::Incoming && s.protocol == Protocol::Imap)
            .ok_or(AccountsError::NoServer(account, ServerRole::Incoming))?;
        let credential = self.credential_for(&server).await?;
        let tls = self.saved_pins(&server).await?.policy(ServerRole::Incoming);
        Ok(ImapLogin {
            server,
            credential,
            tls,
            settings: AccountSettings::from_stored(&stored),
        })
    }
    // ANCHOR_END: imap_login
}
