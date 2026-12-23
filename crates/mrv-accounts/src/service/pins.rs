//! The certificate a user chose to trust for a server, saved as
//! `tls.<role>.pinned_sha256` in the account's settings (decision 0025).
use mrv_net::Fingerprint;
use mrv_store::{ServerRow, SettingScope, get_setting};
use mrv_types::ServerRole;

use super::AccountService;
use crate::{AccountsError, Pins};

impl AccountService {
    /// The pin saved for `server`, in its role's slot.
    pub(super) async fn saved_pins(&self, server: &ServerRow) -> Result<Pins, AccountsError> {
        let (scope, key) = pin_key(server);
        let stored = self
            .store
            .readers()
            .read(move |conn| get_setting(conn, &scope, &key))
            .await?;
        let pin = stored
            .and_then(|json| serde_json::from_str::<String>(&json).ok())
            .and_then(|text| text.parse::<Fingerprint>().ok());
        Ok(match server.role {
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
}

/// Where a server's pin is stored.
pub(super) fn pin_key(server: &ServerRow) -> (SettingScope, String) {
    let key = format!("tls.{}.pinned_sha256", server.role.as_db_str());
    (SettingScope::Account(server.account_id), key)
}
