use std::collections::HashMap;

use mrv_types::{AccountId, FolderId, FolderNode};
use rusqlite::{Connection, Row};

use crate::StoreError;

// ANCHOR: folder_tree
/// Every folder of an account, nested under its parent. Siblings are ordered
/// by `sort_order` (unset last), then by name.
///
/// # Errors
///
/// [`StoreError::Sqlite`] if the query fails.
pub fn folder_tree(
    conn: &Connection,
    account_id: AccountId,
) -> Result<Vec<FolderNode>, StoreError> {
    let mut stmt = conn.prepare(
        "SELECT id, account_id, parent_id, name, flags, total_count, unread_count
         FROM folders WHERE account_id = ?1
         ORDER BY sort_order IS NULL, sort_order, name, id",
    )?;
    let rows = stmt
        .query_map([account_id.0], node_from_row)?
        .collect::<Result<Vec<_>, _>>()?;
    Ok(nest(rows))
}
// ANCHOR_END: folder_tree

fn node_from_row(row: &Row<'_>) -> rusqlite::Result<FolderNode> {
    Ok(FolderNode {
        id: FolderId(row.get(0)?),
        account_id: AccountId(row.get(1)?),
        parent_id: row.get::<_, Option<i64>>(2)?.map(FolderId),
        name: row.get(3)?,
        flags: row.get(4)?,
        total_count: row.get(5)?,
        unread_count: row.get(6)?,
        children: Vec::new(),
    })
}

/// Builds the tree from rows already in sibling order. A folder whose parent
/// is missing is shown at the top rather than lost.
fn nest(rows: Vec<FolderNode>) -> Vec<FolderNode> {
    let known: std::collections::HashSet<FolderId> = rows.iter().map(|n| n.id).collect();
    let mut children: HashMap<Option<FolderId>, Vec<FolderNode>> = HashMap::new();
    for node in rows {
        let parent = node.parent_id.filter(|id| known.contains(id));
        children.entry(parent).or_default().push(node);
    }
    attach(None, &mut children)
}

fn attach(
    parent: Option<FolderId>,
    children: &mut HashMap<Option<FolderId>, Vec<FolderNode>>,
) -> Vec<FolderNode> {
    let mut level = children.remove(&parent).unwrap_or_default();
    for node in &mut level {
        node.children = attach(Some(node.id), children);
    }
    level
}
