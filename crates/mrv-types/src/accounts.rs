use serde::{Deserialize, Serialize};

use crate::{AccountId, AccountKind};

/// One account as the sidebar and the welcome screen list it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
pub struct AccountSummary {
    pub id: AccountId,
    pub kind: AccountKind,
    pub display_name: String,
    /// The default identity's address; `None` for Local Folders.
    pub email: Option<String>,
}
