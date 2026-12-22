use mrv_store::{ServerAddress, ServerRow, find_servers_at};
use mrv_types::{ServerId, ServerRole};

use super::AccountService;
use crate::{AccountConfig, AccountsError, ServerConfig};

impl AccountService {
    // ANCHOR: find_existing_incoming
    /// The incoming server some account already has for this config: same
    /// protocol, host and port, and the same username, or the address when
    /// the username has no `@` (`checkIncomingServerAlreadyExists`).
    ///
    /// # Errors
    ///
    /// [`AccountsError::Store`] if the database can't be read.
    pub async fn find_existing_incoming(
        &self,
        config: &AccountConfig,
    ) -> Result<Option<ServerId>, AccountsError> {
        let mut usernames = vec![config.incoming.username.clone()];
        if !config.incoming.username.contains('@') {
            usernames.push(config.identity.email.clone());
        }
        self.find_existing(ServerRole::Incoming, &config.incoming, usernames)
            .await
    }
    // ANCHOR_END: find_existing_incoming

    /// The outgoing server some account already has for this config: same
    /// host, port and username (`checkOutgoingServerAlreadyExists`). Only the
    /// ported test uses it: accounts don't share outgoing servers yet, so
    /// setup checks the incoming server alone.
    ///
    /// # Errors
    ///
    /// [`AccountsError::Store`] if the database can't be read.
    #[cfg(test)]
    pub(crate) async fn find_existing_outgoing(
        &self,
        config: &AccountConfig,
    ) -> Result<Option<ServerId>, AccountsError> {
        let usernames = vec![config.outgoing.username.clone()];
        self.find_existing(ServerRole::Outgoing, &config.outgoing, usernames)
            .await
    }

    /// Refuses a config whose incoming server an account already has.
    ///
    /// # Errors
    ///
    /// [`AccountsError::AlreadyExists`], or [`AccountsError::Store`].
    pub async fn ensure_new_incoming(&self, config: &AccountConfig) -> Result<(), AccountsError> {
        match self.find_existing_incoming(config).await? {
            Some(_) => Err(AccountsError::AlreadyExists),
            None => Ok(()),
        }
    }

    /// The first server in `role` at `server`'s address whose username is
    /// one of `usernames`, in that order of preference.
    async fn find_existing(
        &self,
        role: ServerRole,
        server: &ServerConfig,
        usernames: Vec<String>,
    ) -> Result<Option<ServerId>, AccountsError> {
        let (protocol, host, port) = (server.protocol, server.host.clone(), server.port);
        let rows = self
            .store
            .readers()
            .read(move |conn| {
                let address = ServerAddress {
                    role,
                    protocol,
                    host: &host,
                    port,
                };
                find_servers_at(conn, &address)
            })
            .await?;
        Ok(usernames
            .iter()
            .find_map(|username| rows.iter().find(|row| signs_in_as(row, username)))
            .map(|row| row.id))
    }
}

fn signs_in_as(row: &ServerRow, username: &str) -> bool {
    row.username.as_deref() == Some(username)
}

#[cfg(test)]
#[path = "duplicates_tests.rs"]
mod tests;
