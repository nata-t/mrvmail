use mrv_types::{FolderFlags, FolderId};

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
}
