//! The sidebar's folder tree on real data (8.8.1): one account's folders as
//! flat rows, and a folder refresh through the account's supervisor. The
//! tree changes arrive as `FolderTreeChanged`, `FolderCountsChanged` and
//! `AccountStatusChanged` events.
use mrv_store::RemoteFolderRow;
use mrv_types::{AccountId, FolderFlags, FolderId};
use serde::Serialize;
use tauri::State;

use crate::core_state::CoreState;
use crate::error::CommandError;

// ANCHOR: folder_node_dto
/// One folder row as the webview nests it. `flags` are `nsMsgFolderFlags`
/// bits; `selectable` is false for `\Noselect` levels, which open nothing.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, specta::Type)]
pub struct FolderNodeDto {
    pub id: FolderId,
    pub parent_id: Option<FolderId>,
    pub name: String,
    /// The server's name for the folder; what the copies settings store
    /// (`copies.fcc_folder`). `None` for a local-only folder.
    pub remote_path: Option<String>,
    pub flags: u32,
    pub total: u32,
    pub unread: u32,
    pub subscribed: bool,
    pub selectable: bool,
    /// The position among siblings the server order gave it; `None` for a
    /// folder never placed (local accounts).
    pub sort_order: Option<i64>,
}
// ANCHOR_END: folder_node_dto

impl From<RemoteFolderRow> for FolderNodeDto {
    fn from(row: RemoteFolderRow) -> Self {
        Self {
            id: row.id,
            parent_id: row.parent_id,
            name: row.name,
            remote_path: row.remote_path,
            flags: row.flags.bits(),
            total: row.total_count,
            unread: row.unread_count,
            subscribed: row.subscribed,
            selectable: !row.flags.contains(FolderFlags::IMAP_NOSELECT),
            sort_order: row.sort_order,
        }
    }
}

/// Every folder of one account, as rows; the webview builds the tree.
#[tauri::command]
#[specta::specta]
pub async fn folders_tree(
    core: State<'_, CoreState>,
    account_id: AccountId,
) -> Result<Vec<FolderNodeDto>, CommandError> {
    let rows = core.0.folder_rows(account_id).await?;
    Ok(rows.into_iter().map(FolderNodeDto::from).collect())
}

/// "Refresh folders": lists the server again and reconciles; the tree
/// arrives through `FolderTreeChanged`.
#[tauri::command]
#[specta::specta]
pub async fn sync_refresh_folders(
    core: State<'_, CoreState>,
    account_id: AccountId,
) -> Result<(), CommandError> {
    core.0.sync().refresh_folders(account_id).await?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn noselect_rows_are_not_selectable() {
        let row = RemoteFolderRow {
            id: FolderId(3),
            parent_id: Some(FolderId(1)),
            name: "[Gmail]".into(),
            remote_path: Some("[Gmail]".into()),
            delimiter: Some('/'),
            flags: FolderFlags::MAIL | FolderFlags::IMAP_NOSELECT,
            sort_order: Some(2),
            subscribed: false,
            total_count: 0,
            unread_count: 0,
        };
        let dto = FolderNodeDto::from(row);
        assert!(!dto.selectable && !dto.subscribed);
        assert_eq!(dto.sort_order, Some(2));
        assert_eq!(dto.remote_path.as_deref(), Some("[Gmail]"));
        let json = serde_json::to_value(&dto).unwrap();
        assert_eq!(json["parent_id"], 1);
    }
}
