//! The typed keys of an account's and an identity's settings, with
//! Thunderbird's defaults. Only changed values are stored; a key that was
//! never set reads as its default (`mail.server.default.*` and
//! `mail.identity.default.*` work the same way in `mailnews.js`).

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

/// What a key's value may be.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ValueKind {
    Bool,
    /// A whole number in this range.
    Int {
        min: i64,
        max: i64,
    },
    /// Any text, empty included.
    Text,
    /// One of these strings.
    OneOf(&'static [&'static str]),
    /// A folder path, or `null` for the account's own folder of that kind.
    Folder,
}

impl ValueKind {
    /// Whether `value` is a valid value of this kind.
    #[must_use]
    pub fn accepts(self, value: &Value) -> bool {
        match self {
            Self::Bool => value.is_boolean(),
            Self::Int { min, max } => value.as_i64().is_some_and(|n| (min..=max).contains(&n)),
            Self::Text => value.is_string(),
            Self::OneOf(choices) => value.as_str().is_some_and(|text| choices.contains(&text)),
            Self::Folder => value.is_null() || value.as_str().is_some_and(|path| !path.is_empty()),
        }
    }
}

/// How deleting a message on an IMAP server works (`nsMsgImapDeleteModels`).
pub const DELETE_MODELS: &[&str] = &["mark_deleted", "move_to_trash", "delete_immediately"];

// ANCHOR: account_setting_key
/// One account's settings (`am-server.xhtml`, `am-server-advanced.xhtml`,
/// `SmtpServerEdit.xhtml`), stored in scope `account:<id>`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, specta::Type)]
pub enum AccountSettingKey {
    #[serde(rename = "server.check_on_startup")]
    CheckOnStartup,
    #[serde(rename = "server.check_every_minutes")]
    CheckEveryMinutes,
    #[serde(rename = "imap.use_idle")]
    UseIdle,
    #[serde(rename = "imap.delete_model")]
    DeleteModel,
    #[serde(rename = "imap.trash_folder")]
    TrashFolder,
    #[serde(rename = "imap.use_subscription")]
    UseSubscription,
    #[serde(rename = "imap.max_connections")]
    MaxConnections,
    #[serde(rename = "imap.cleanup_inbox_on_exit")]
    CleanupInboxOnExit,
    #[serde(rename = "server.empty_trash_on_exit")]
    EmptyTrashOnExit,
    /// The outgoing server's name in lists (`smtp.description`).
    #[serde(rename = "smtp.description")]
    SmtpDescription,
}
// ANCHOR_END: account_setting_key

impl AccountSettingKey {
    pub const ALL: [Self; 10] = [
        Self::CheckOnStartup,
        Self::CheckEveryMinutes,
        Self::UseIdle,
        Self::DeleteModel,
        Self::TrashFolder,
        Self::UseSubscription,
        Self::MaxConnections,
        Self::CleanupInboxOnExit,
        Self::EmptyTrashOnExit,
        Self::SmtpDescription,
    ];

    /// The key in the `settings` table.
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::CheckOnStartup => "server.check_on_startup",
            Self::CheckEveryMinutes => "server.check_every_minutes",
            Self::UseIdle => "imap.use_idle",
            Self::DeleteModel => "imap.delete_model",
            Self::TrashFolder => "imap.trash_folder",
            Self::UseSubscription => "imap.use_subscription",
            Self::MaxConnections => "imap.max_connections",
            Self::CleanupInboxOnExit => "imap.cleanup_inbox_on_exit",
            Self::EmptyTrashOnExit => "server.empty_trash_on_exit",
            Self::SmtpDescription => "smtp.description",
        }
    }

    /// The key stored as `text`, if it is one of these.
    #[must_use]
    pub fn parse(text: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|key| key.as_str() == text)
    }

    /// What the value may be.
    #[must_use]
    pub fn kind(self) -> ValueKind {
        match self {
            Self::CheckEveryMinutes => ValueKind::Int { min: 1, max: 1440 },
            Self::DeleteModel => ValueKind::OneOf(DELETE_MODELS),
            Self::TrashFolder | Self::SmtpDescription => ValueKind::Text,
            Self::MaxConnections => ValueKind::Int { min: 1, max: 20 },
            Self::CheckOnStartup
            | Self::UseIdle
            | Self::UseSubscription
            | Self::CleanupInboxOnExit
            | Self::EmptyTrashOnExit => ValueKind::Bool,
        }
    }

    // ANCHOR: account_defaults
    /// The value when none was stored, from Thunderbird's defaults.
    #[must_use]
    pub fn default_value(self) -> Value {
        match self {
            // `AccountConfig` `loginAtStartup: true` (stored as
            // `login_at_startup` by `CreateInBackend` for every new account),
            // `mail.server.default.use_idle` and `.using_subscription`.
            Self::CheckOnStartup | Self::UseIdle | Self::UseSubscription => json!(true),
            // `mail.server.default.check_time`.
            Self::CheckEveryMinutes => json!(10),
            // `mail.server.default.delete_model` 1 (`MoveToTrash`).
            Self::DeleteModel => json!("move_to_trash"),
            // `DEFAULT_TRASH_FOLDER_PATH` in `nsImapIncomingServer.cpp`.
            Self::TrashFolder => json!("Trash"),
            // `GetMaximumConnectionsNumber`: 5 when `max_cached_connections` is unset.
            Self::MaxConnections => json!(5),
            // `cleanup_inbox_on_exit` has no default pref, so unset reads false;
            // `mail.server.default.empty_trash_on_exit`.
            Self::CleanupInboxOnExit | Self::EmptyTrashOnExit => json!(false),
            // `SmtpServerEdit.js` leaves a new server's description empty.
            Self::SmtpDescription => json!(""),
        }
    }
    // ANCHOR_END: account_defaults
}

#[cfg(test)]
#[path = "keys_tests.rs"]
mod tests;
