//! What follows a login, in `nsImapProtocol::ProcessAfterAuthenticated`
//! order: NAMESPACE, COMPRESS, ENABLE, ID.
use imap_next::imap_types::command::CommandBody;
use imap_next::imap_types::core::{IString, NString, Vec1};
use imap_next::imap_types::extensions::compress::CompressionAlgorithm;
use imap_next::imap_types::extensions::enable::CapabilityEnable;
use imap_next::imap_types::response::Data;

use super::capabilities::CapabilityFlags;
use super::connect::ImapConnection;
use crate::{ImapError, NamespaceList};

/// The per-account IMAP settings the setup reads (`settings` scope
/// `account:<id>`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AccountImapSettings {
    /// `imap.use_compress`.
    pub use_compress: bool,
    /// `imap.use_condstore`: off leaves CONDSTORE and QRESYNC disabled.
    pub use_condstore: bool,
}

impl Default for AccountImapSettings {
    fn default() -> Self {
        Self {
            use_compress: true,
            use_condstore: true,
        }
    }
}

/// What the setup learned.
#[derive(Debug, Default)]
pub struct SessionInfo {
    /// The server's namespaces; `None` without NAMESPACE (see
    /// `NamespaceList::single_personal`).
    pub namespaces: Option<NamespaceList>,
    /// The server's ID list as sent, such as `("name" "Dovecot")`, for
    /// quirks (`imap.server_id`). `None` for `* ID NIL` or no ID.
    pub server_id: Option<String>,
    /// What ENABLE turned on.
    pub enabled: Vec<String>,
    /// COMPRESS=DEFLATE is on.
    pub compressed: bool,
}

impl ImapConnection {
    // ANCHOR: after_authenticated
    /// Runs the post-login commands the server supports. None of them is
    /// required: a refusal is logged and the session goes on.
    ///
    /// # Errors
    ///
    /// Only when the connection breaks.
    pub async fn after_authenticated(
        &mut self,
        settings: &AccountImapSettings,
    ) -> Result<SessionInfo, ImapError> {
        let mut info = SessionInfo::default();
        if self.capabilities.has(CapabilityFlags::NAMESPACE) {
            info.namespaces = self
                .optional(CommandBody::Namespace)
                .await?
                .as_ref()
                .and_then(namespace_data);
        }
        if settings.use_compress && self.capabilities.has(CapabilityFlags::COMPRESS_DEFLATE) {
            info.compressed = self.compress().await?;
        }
        let wanted = self.enable_list(*settings);
        if let Some(list) = Vec1::try_from(wanted)
            .ok()
            .filter(|_| self.capabilities.has(CapabilityFlags::ENABLE))
        {
            let completed = self
                .optional(CommandBody::Enable { capabilities: list })
                .await?;
            info.enabled = completed.map_or_else(Vec::new, enabled_names);
            self.utf8_accept = info
                .enabled
                .iter()
                .any(|name| name.eq_ignore_ascii_case("UTF8=ACCEPT"));
        }
        if self.capabilities.has(CapabilityFlags::ID) {
            let completed = self
                .optional(CommandBody::Id {
                    parameters: Some(client_id()),
                })
                .await?;
            info.server_id = completed.and_then(server_id);
        }
        Ok(info)
    }
    // ANCHOR_END: after_authenticated

    /// `QRESYNC CONDSTORE UTF8=ACCEPT`, each only if announced. QRESYNC
    /// implies CONDSTORE (RFC 7162 §3.2.3); both names are sent anyway, as
    /// servers that know only CONDSTORE ignore QRESYNC.
    fn enable_list(&self, settings: AccountImapSettings) -> Vec<CapabilityEnable<'static>> {
        let mut list = Vec::new();
        let mut add = |flag: CapabilityFlags, name: &'static str| {
            if self.capabilities.has(flag) {
                list.extend(CapabilityEnable::try_from(name).ok());
            }
        };
        if settings.use_condstore {
            add(CapabilityFlags::QRESYNC, "QRESYNC");
            add(CapabilityFlags::CONDSTORE, "CONDSTORE");
        }
        add(CapabilityFlags::UTF8_ACCEPT, "UTF8=ACCEPT");
        list
    }

    /// COMPRESS DEFLATE after the login, as Thunderbird does so proxies
    /// that log in for the client don't see compressed bytes.
    async fn compress(&mut self) -> Result<bool, ImapError> {
        let algorithm = CompressionAlgorithm::Deflate;
        if self
            .optional(CommandBody::Compress { algorithm })
            .await?
            .is_none()
        {
            return Ok(false);
        }
        self.wire.start_compression()?;
        Ok(true)
    }

    /// Runs `body`; a `NO` or `BAD` is only logged.
    async fn optional(
        &mut self,
        body: CommandBody<'static>,
    ) -> Result<Option<super::Completed>, ImapError> {
        let name = body.name();
        match self.execute_ok(body).await {
            Ok(completed) => Ok(Some(completed)),
            Err(ImapError::No { text } | ImapError::Bad { text }) => {
                tracing::info!(command = name, %text, "optional IMAP command refused");
                Ok(None)
            }
            Err(error) => Err(error),
        }
    }
}

/// `("name" "mrvmail" "version" "<crate version>")` (RFC 2971 §3.3).
fn client_id() -> Vec<(IString<'static>, NString<'static>)> {
    let pair = |key: &'static str, value: &'static str| {
        let value = IString::try_from(value).ok();
        IString::try_from(key).ok().map(|key| (key, NString(value)))
    };
    [
        pair("name", "mrvmail"),
        pair("version", env!("CARGO_PKG_VERSION")),
    ]
    .into_iter()
    .flatten()
    .collect()
}

fn namespace_data(completed: &super::Completed) -> Option<NamespaceList> {
    completed.data.iter().find_map(NamespaceList::from_data)
}

fn enabled_names(completed: super::Completed) -> Vec<String> {
    let mut names = Vec::new();
    for data in completed.data {
        if let Data::Enabled { capabilities } = data {
            names.extend(capabilities.iter().map(ToString::to_string));
        }
    }
    names
}

/// The ID list as written, values `NIL` or quoted.
fn server_id(completed: super::Completed) -> Option<String> {
    let parameters = completed.data.into_iter().find_map(|data| match data {
        Data::Id { parameters } => parameters,
        _ => None,
    })?;
    let pairs: Vec<String> = parameters
        .iter()
        .map(|(key, value)| {
            let key = String::from_utf8_lossy(key.as_ref());
            match &value.0 {
                Some(value) => format!("\"{key}\" \"{}\"", String::from_utf8_lossy(value.as_ref())),
                None => format!("\"{key}\" NIL"),
            }
        })
        .collect();
    Some(format!("({})", pairs.join(" ")))
}

#[cfg(test)]
#[path = "session_setup_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "compress_tests.rs"]
mod compress_tests;
