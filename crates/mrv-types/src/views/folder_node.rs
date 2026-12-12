use serde::Serialize;

use crate::{AccountId, FolderId};

/// One folder and its subfolders, as the sidebar draws them.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, specta::Type)]
pub struct FolderNode {
    pub id: FolderId,
    pub account_id: AccountId,
    pub parent_id: Option<FolderId>,
    pub name: String,
    /// `nsMsgFolderFlags` bits, such as Inbox `0x1000` and Trash `0x100`.
    pub flags: u32,
    pub total_count: u32,
    pub unread_count: u32,
    pub children: Vec<FolderNode>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn folder_nodes_nest_their_children() {
        let leaf = |id, name: &str| FolderNode {
            id: FolderId(id),
            account_id: AccountId(1),
            parent_id: Some(FolderId(1)),
            name: name.into(),
            flags: 0,
            total_count: 4,
            unread_count: 1,
            children: vec![],
        };
        let inbox = FolderNode {
            id: FolderId(1),
            parent_id: None,
            name: "Inbox".into(),
            flags: 0x1000,
            children: vec![leaf(2, "Receipts")],
            ..leaf(1, "Inbox")
        };
        insta::assert_json_snapshot!(inbox);
    }
}
