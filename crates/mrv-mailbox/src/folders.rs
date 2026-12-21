use mrv_store::{StoreError, folder_tree, list_accounts};
use mrv_types::{FolderId, FolderNode};
use rusqlite::Connection;

// ANCHOR: account_roots
/// The sidebar's tree: one root node per account, named after it, with the
/// account's folders below. A root isn't a folder, so its ID is the account
/// ID negated, which no folder row can have.
///
/// # Errors
///
/// [`StoreError::Sqlite`] if a query fails.
pub fn account_trees(conn: &Connection) -> Result<Vec<FolderNode>, StoreError> {
    let mut roots = Vec::new();
    for row in list_accounts(conn)? {
        let (account, name) = (row.id, row.display_name);
        let root = FolderId(-account.0);
        let mut children = folder_tree(conn, account)?;
        for top in &mut children {
            top.parent_id = Some(root);
        }
        roots.push(FolderNode {
            id: root,
            account_id: account,
            parent_id: None,
            name,
            flags: 0,
            total_count: 0,
            unread_count: 0,
            children,
        });
    }
    Ok(roots)
}
// ANCHOR_END: account_roots
