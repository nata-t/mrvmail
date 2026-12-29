//! What the sync status footer and popover show per account.
use serde::{Deserialize, Serialize};

use crate::{AccountId, AccountStatus};

// ANCHOR: account_sync_status
/// One account's sync state: "Up to date · 2 min ago", "Syncing Inbox",
/// "Offline", or an error with Retry.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
pub struct AccountSyncStatus {
    pub account: AccountId,
    pub state: AccountStatus,
    /// The folder being synced right now, by its server path.
    pub current: Option<String>,
    /// Unix seconds of the last completed pass.
    pub last_sync_at: Option<i64>,
    /// Why the account is offline or needs a sign-in, or the last folder
    /// error.
    pub last_error: Option<String>,
}
// ANCHOR_END: account_sync_status
