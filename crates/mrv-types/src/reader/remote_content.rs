use serde::{Deserialize, Serialize};

/// How far "allow remote content" reaches.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "snake_case")]
pub enum RemoteScope {
    /// This message, until the app quits.
    Once,
    /// Every message from this sender's address.
    Sender,
    /// Every message from this sender's domain.
    Domain,
}

/// One stored remote-content permission, for Settings → Privacy.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, specta::Type)]
pub struct RemotePermissionView {
    /// `user@example.com` or `@example.com`.
    pub pattern: String,
    /// Allowed, or denied.
    pub allowed: bool,
    /// Unix milliseconds.
    pub created_at: i64,
}
