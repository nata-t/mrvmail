use mrv_store::{RemoteFolderRow, StoreError, list_remote_folders};
use mrv_types::{AccountId, FolderFlags, FolderId};
use rusqlite::Connection;

/// One row of `folders` as the reconcile compares it with the server.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LocalFolder {
    pub id: FolderId,
    /// The server's name for it; `None` for a folder that exists only here
    /// (Local Folders, a saved search), which the server never deletes.
    pub remote_path: Option<String>,
    pub name: String,
    pub parent_id: Option<FolderId>,
    pub flags: FolderFlags,
    /// `folder_properties` `imap.subscribed`.
    pub subscribed: bool,
    pub delimiter: Option<char>,
    pub total_count: u32,
    pub unread_count: u32,
}

impl LocalFolder {
    /// Every folder of `account` as stored.
    ///
    /// # Errors
    ///
    /// [`StoreError::Sqlite`] if the query fails.
    pub fn load_all(conn: &Connection, account: AccountId) -> Result<Vec<Self>, StoreError> {
        Ok(list_remote_folders(conn, account)?
            .into_iter()
            .map(Self::from)
            .collect())
    }
}

impl From<RemoteFolderRow> for LocalFolder {
    fn from(row: RemoteFolderRow) -> Self {
        Self {
            id: row.id,
            remote_path: row.remote_path,
            name: row.name,
            parent_id: row.parent_id,
            flags: row.flags,
            subscribed: row.subscribed,
            delimiter: row.delimiter,
            total_count: row.total_count,
            unread_count: row.unread_count,
        }
    }
}
