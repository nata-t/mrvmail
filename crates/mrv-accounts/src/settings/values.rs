use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::{AccountSettingKey, IdentitySettingKey, ValueKind};

/// How deleting a message on an IMAP server works (`nsMsgImapDeleteModels`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "snake_case")]
pub enum DeleteModel {
    /// Flag it `\Deleted` and leave it (`IMAPDelete`).
    MarkDeleted,
    /// Move it to the trash folder (`MoveToTrash`).
    MoveToTrash,
    /// Remove it at once (`DeleteNoTrash`).
    DeleteImmediately,
}

// ANCHOR: account_settings
/// An account's settings with every default filled in. Fields are named by
/// their keys, so the UI reads and writes the same names.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
#[allow(clippy::struct_excessive_bools)] // one field per Thunderbird checkbox
pub struct AccountSettings {
    #[serde(rename = "server.check_on_startup")]
    pub check_on_startup: bool,
    #[serde(rename = "server.check_every_minutes")]
    pub check_every_minutes: u32,
    #[serde(rename = "imap.use_idle")]
    pub use_idle: bool,
    #[serde(rename = "imap.delete_model")]
    pub delete_model: DeleteModel,
    #[serde(rename = "imap.trash_folder")]
    pub trash_folder: String,
    #[serde(rename = "imap.use_subscription")]
    pub use_subscription: bool,
    #[serde(rename = "imap.max_connections")]
    pub max_connections: u32,
    #[serde(rename = "imap.cleanup_inbox_on_exit")]
    pub cleanup_inbox_on_exit: bool,
    #[serde(rename = "server.empty_trash_on_exit")]
    pub empty_trash_on_exit: bool,
    #[serde(rename = "smtp.description")]
    pub smtp_description: String,
    #[serde(rename = "sync.prefetch_enabled")]
    pub prefetch_enabled: bool,
    #[serde(rename = "sync.prefetch_max_age_days")]
    pub prefetch_max_age_days: u32,
    #[serde(rename = "sync.prefetch_max_message_kb")]
    pub prefetch_max_message_kb: u32,
    #[serde(rename = "sync.full_fetch_max_kb")]
    pub full_fetch_max_kb: u32,
}
// ANCHOR_END: account_settings

/// An identity's copies and folders with every default filled in. A
/// `None` folder is the account's own folder of that kind.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
#[allow(clippy::struct_excessive_bools)] // one field per Thunderbird checkbox
pub struct IdentitySettings {
    #[serde(rename = "copies.fcc_enabled")]
    pub fcc_enabled: bool,
    #[serde(rename = "copies.fcc_folder")]
    pub fcc_folder: Option<String>,
    #[serde(rename = "copies.fcc_reply_follows_parent")]
    pub fcc_reply_follows_parent: bool,
    #[serde(rename = "copies.drafts_folder")]
    pub drafts_folder: Option<String>,
    #[serde(rename = "copies.templates_folder")]
    pub templates_folder: Option<String>,
    #[serde(rename = "copies.archive_enabled")]
    pub archive_enabled: bool,
    #[serde(rename = "copies.archives_folder")]
    pub archives_folder: Option<String>,
    #[serde(rename = "copies.bcc_self")]
    pub bcc_self: bool,
    #[serde(rename = "copies.bcc_list")]
    pub bcc_list: String,
    #[serde(rename = "copies.cc_list")]
    pub cc_list: String,
}

/// The stored value of `key` if it is valid JSON of the right kind, else
/// `default`. A bad stored value is ignored with a warning, never an error.
fn pick(stored: &[(String, String)], key: &str, kind: ValueKind, default: Value) -> Value {
    let Some((_, text)) = stored.iter().find(|(k, _)| k == key) else {
        return default;
    };
    match serde_json::from_str::<Value>(text) {
        Ok(value) if kind.accepts(&value) => value,
        _ => {
            tracing::warn!(key, "ignoring a stored setting with a bad value");
            default
        }
    }
}

fn flag(value: &Value) -> bool {
    value.as_bool().unwrap_or_default()
}

fn count(value: &Value) -> u32 {
    value
        .as_u64()
        .and_then(|n| u32::try_from(n).ok())
        .unwrap_or_default()
}

fn text(value: &Value) -> String {
    value.as_str().unwrap_or_default().to_owned()
}

fn folder(value: &Value) -> Option<String> {
    value.as_str().map(str::to_owned)
}

fn delete_model(value: &Value) -> DeleteModel {
    match value.as_str() {
        Some("mark_deleted") => DeleteModel::MarkDeleted,
        Some("delete_immediately") => DeleteModel::DeleteImmediately,
        _ => DeleteModel::MoveToTrash,
    }
}

impl AccountSettings {
    /// The settings from an account's stored `(key, JSON)` pairs.
    #[must_use]
    pub fn from_stored(stored: &[(String, String)]) -> Self {
        use AccountSettingKey as K;
        let get = |key: K| pick(stored, key.as_str(), key.kind(), key.default_value());
        Self {
            check_on_startup: flag(&get(K::CheckOnStartup)),
            check_every_minutes: count(&get(K::CheckEveryMinutes)),
            use_idle: flag(&get(K::UseIdle)),
            delete_model: delete_model(&get(K::DeleteModel)),
            trash_folder: text(&get(K::TrashFolder)),
            use_subscription: flag(&get(K::UseSubscription)),
            max_connections: count(&get(K::MaxConnections)),
            cleanup_inbox_on_exit: flag(&get(K::CleanupInboxOnExit)),
            empty_trash_on_exit: flag(&get(K::EmptyTrashOnExit)),
            smtp_description: text(&get(K::SmtpDescription)),
            prefetch_enabled: flag(&get(K::PrefetchEnabled)),
            prefetch_max_age_days: count(&get(K::PrefetchMaxAgeDays)),
            prefetch_max_message_kb: count(&get(K::PrefetchMaxMessageKb)),
            full_fetch_max_kb: count(&get(K::FullFetchMaxKb)),
        }
    }
}

impl IdentitySettings {
    /// The settings from an identity's stored `(key, JSON)` pairs.
    #[must_use]
    pub fn from_stored(stored: &[(String, String)]) -> Self {
        use IdentitySettingKey as K;
        let get = |key: K| pick(stored, key.as_str(), key.kind(), key.default_value());
        Self {
            fcc_enabled: flag(&get(K::FccEnabled)),
            fcc_folder: folder(&get(K::FccFolder)),
            fcc_reply_follows_parent: flag(&get(K::FccReplyFollowsParent)),
            drafts_folder: folder(&get(K::DraftsFolder)),
            templates_folder: folder(&get(K::TemplatesFolder)),
            archive_enabled: flag(&get(K::ArchiveEnabled)),
            archives_folder: folder(&get(K::ArchivesFolder)),
            bcc_self: flag(&get(K::BccSelf)),
            bcc_list: text(&get(K::BccList)),
            cc_list: text(&get(K::CcList)),
        }
    }
}
