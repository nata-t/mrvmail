use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use super::keys::ValueKind;

// ANCHOR: identity_setting_key
/// One identity's copies and folders (`am-copies.inc.xhtml`), stored in
/// scope `identity:<id>`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, specta::Type)]
pub enum IdentitySettingKey {
    #[serde(rename = "copies.fcc_enabled")]
    FccEnabled,
    #[serde(rename = "copies.fcc_folder")]
    FccFolder,
    #[serde(rename = "copies.fcc_reply_follows_parent")]
    FccReplyFollowsParent,
    #[serde(rename = "copies.drafts_folder")]
    DraftsFolder,
    #[serde(rename = "copies.templates_folder")]
    TemplatesFolder,
    #[serde(rename = "copies.archive_enabled")]
    ArchiveEnabled,
    #[serde(rename = "copies.archives_folder")]
    ArchivesFolder,
    #[serde(rename = "copies.bcc_self")]
    BccSelf,
    #[serde(rename = "copies.bcc_list")]
    BccList,
    #[serde(rename = "copies.cc_list")]
    CcList,
}
// ANCHOR_END: identity_setting_key

impl IdentitySettingKey {
    pub const ALL: [Self; 10] = [
        Self::FccEnabled,
        Self::FccFolder,
        Self::FccReplyFollowsParent,
        Self::DraftsFolder,
        Self::TemplatesFolder,
        Self::ArchiveEnabled,
        Self::ArchivesFolder,
        Self::BccSelf,
        Self::BccList,
        Self::CcList,
    ];

    /// The key in the `settings` table.
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::FccEnabled => "copies.fcc_enabled",
            Self::FccFolder => "copies.fcc_folder",
            Self::FccReplyFollowsParent => "copies.fcc_reply_follows_parent",
            Self::DraftsFolder => "copies.drafts_folder",
            Self::TemplatesFolder => "copies.templates_folder",
            Self::ArchiveEnabled => "copies.archive_enabled",
            Self::ArchivesFolder => "copies.archives_folder",
            Self::BccSelf => "copies.bcc_self",
            Self::BccList => "copies.bcc_list",
            Self::CcList => "copies.cc_list",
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
            Self::FccFolder | Self::DraftsFolder | Self::TemplatesFolder | Self::ArchivesFolder => {
                ValueKind::Folder
            }
            Self::BccList | Self::CcList => ValueKind::Text,
            Self::FccEnabled
            | Self::FccReplyFollowsParent
            | Self::ArchiveEnabled
            | Self::BccSelf => ValueKind::Bool,
        }
    }

    // ANCHOR: identity_defaults
    /// The value when none was stored, from Thunderbird's defaults.
    #[must_use]
    pub fn default_value(self) -> Value {
        match self {
            // `mail.identity.default.fcc` and `.archive_enabled`.
            Self::FccEnabled | Self::ArchiveEnabled => json!(true),
            // `mail.identity.default.fcc_reply_follows_parent` and `.bcc_self`.
            Self::FccReplyFollowsParent | Self::BccSelf => json!(false),
            // `mail.identity.default.bcc_list`; `doCcList` has no default: empty.
            Self::BccList | Self::CcList => json!(""),
            // The `*_folder_picker_mode` prefs default to "0": the account's
            // own Sent, Drafts, Templates or Archives folder.
            Self::FccFolder | Self::DraftsFolder | Self::TemplatesFolder | Self::ArchivesFolder => {
                Value::Null
            }
        }
    }
    // ANCHOR_END: identity_defaults
}
