use mrv_types::{MessageId, TagId};
use rusqlite::{Connection, params};

use crate::StoreError;

// ANCHOR: default_tags
/// Thunderbird's five built-in tags (`$label1`…`$label5`), with their
/// English names from `messenger.ftl`. Colors come from the design tokens,
/// so none are stored.
const DEFAULT_TAGS: [(&str, &str); 5] = [
    ("$label1", "Important"),
    ("$label2", "Work"),
    ("$label3", "Personal"),
    ("$label4", "To Do"),
    ("$label5", "Later"),
];
// ANCHOR_END: default_tags

/// The label a new tag gets: the built-in name for `$label1`…`$label5`,
/// otherwise the key itself (an `X-Mozilla-Keys` keyword has no other name).
#[must_use]
pub fn default_tag_label(key: &str) -> &str {
    DEFAULT_TAGS
        .iter()
        .find(|(known, _)| *known == key)
        .map_or(key, |(_, label)| label)
}

/// The tag with this key, creating it with its default label if needed.
///
/// # Errors
///
/// [`StoreError::Sqlite`] if a query fails.
pub fn ensure_tag(conn: &Connection, key: &str) -> Result<TagId, StoreError> {
    conn.prepare_cached(
        "INSERT INTO tags (key, label) VALUES (?1, ?2) ON CONFLICT (key) DO NOTHING",
    )?
    .execute(params![key, default_tag_label(key)])?;
    let id = conn
        .prepare_cached("SELECT id FROM tags WHERE key = ?1")?
        .query_row([key], |row| row.get(0))?;
    Ok(TagId(id))
}

/// Puts a tag on a message. Tagging twice is a no-op.
///
/// # Errors
///
/// [`StoreError::Sqlite`] if the insert fails.
pub fn tag_message(
    conn: &Connection,
    message_id: MessageId,
    tag_id: TagId,
) -> Result<(), StoreError> {
    conn.prepare_cached("INSERT OR IGNORE INTO message_tags (message_id, tag_id) VALUES (?1, ?2)")?
        .execute(params![message_id.0, tag_id.0])?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::repos::test_db;

    #[test]
    fn built_in_keys_get_thunderbirds_names() {
        assert_eq!(default_tag_label("$label4"), "To Do");
        assert_eq!(default_tag_label("project-x"), "project-x");
    }

    #[test]
    fn ensure_tag_is_idempotent() {
        let (_dir, conn) = test_db();
        let first = ensure_tag(&conn, "$label1").unwrap();
        assert_eq!(ensure_tag(&conn, "$label1").unwrap(), first);
        assert_ne!(ensure_tag(&conn, "work").unwrap(), first);
        let label: String = conn
            .query_row("SELECT label FROM tags WHERE id = ?1", [first.0], |r| {
                r.get(0)
            })
            .unwrap();
        assert_eq!(label, "Important");
    }
}
