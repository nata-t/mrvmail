use rusqlite::{Connection, OptionalExtension, params};

use crate::StoreError;

/// What a sender or domain may do with remote content. The values are
/// `nsIPermissionManager`'s, as Thunderbird stores them.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RemoteAction {
    Allow = 1,
    Deny = 2,
}

impl RemoteAction {
    fn from_i64(value: i64) -> Option<Self> {
        match value {
            1 => Some(Self::Allow),
            2 => Some(Self::Deny),
            _ => None,
        }
    }
}

/// One stored permission: a sender address or `@domain`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RemotePermission {
    pub pattern: String,
    pub action: RemoteAction,
    /// Unix seconds.
    pub created_at: i64,
}

// ANCHOR: remote_content_repo
/// Records `action` for a sender address or `@domain`, replacing any
/// earlier one.
///
/// # Errors
///
/// [`StoreError::Sqlite`] if the write fails.
pub fn set_permission(
    conn: &Connection,
    pattern: &str,
    action: RemoteAction,
    now: i64,
) -> Result<(), StoreError> {
    conn.prepare_cached(
        "INSERT INTO remote_content_senders (pattern, action, created_at) VALUES (?1, ?2, ?3)
         ON CONFLICT (pattern) DO UPDATE SET action = excluded.action, created_at = excluded.created_at",
    )?
    .execute(params![pattern, action as i64, now])?;
    Ok(())
}

/// The action stored for exactly this pattern, if any.
///
/// # Errors
///
/// [`StoreError::Sqlite`] if the query fails.
pub fn permission(conn: &Connection, pattern: &str) -> Result<Option<RemoteAction>, StoreError> {
    let value: Option<i64> = conn
        .prepare_cached("SELECT action FROM remote_content_senders WHERE pattern = ?1")?
        .query_row([pattern], |row| row.get(0))
        .optional()?;
    Ok(value.and_then(RemoteAction::from_i64))
}
// ANCHOR_END: remote_content_repo

/// Forgets a pattern. Returns whether there was one.
///
/// # Errors
///
/// [`StoreError::Sqlite`] if the write fails.
pub fn remove_permission(conn: &Connection, pattern: &str) -> Result<bool, StoreError> {
    let removed = conn
        .prepare_cached("DELETE FROM remote_content_senders WHERE pattern = ?1")?
        .execute([pattern])?;
    Ok(removed > 0)
}

/// Every stored permission, by pattern.
///
/// # Errors
///
/// [`StoreError::Sqlite`] if the query fails.
pub fn list_permissions(conn: &Connection) -> Result<Vec<RemotePermission>, StoreError> {
    let mut stmt = conn.prepare_cached(
        "SELECT pattern, action, created_at FROM remote_content_senders ORDER BY pattern",
    )?;
    let rows = stmt.query_map([], |row| {
        Ok((row.get::<_, String>(0)?, row.get::<_, i64>(1)?, row.get(2)?))
    })?;
    let mut out = Vec::new();
    for row in rows {
        let (pattern, action, created_at) = row?;
        if let Some(action) = RemoteAction::from_i64(action) {
            out.push(RemotePermission {
                pattern,
                action,
                created_at,
            });
        }
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::repos::test_db;

    #[test]
    fn set_read_replace_list_and_remove() {
        let (_dir, conn) = test_db();
        assert_eq!(permission(&conn, "ana@x.example").unwrap(), None);
        set_permission(&conn, "ana@x.example", RemoteAction::Allow, 10).unwrap();
        set_permission(&conn, "@news.example", RemoteAction::Deny, 11).unwrap();
        assert_eq!(
            permission(&conn, "ana@x.example").unwrap(),
            Some(RemoteAction::Allow)
        );
        set_permission(&conn, "ana@x.example", RemoteAction::Deny, 12).unwrap();
        assert_eq!(
            permission(&conn, "ana@x.example").unwrap(),
            Some(RemoteAction::Deny)
        );
        let all = list_permissions(&conn).unwrap();
        let patterns: Vec<_> = all
            .iter()
            .map(|p| (p.pattern.as_str(), p.action, p.created_at))
            .collect();
        assert_eq!(
            patterns,
            [
                ("@news.example", RemoteAction::Deny, 11),
                ("ana@x.example", RemoteAction::Deny, 12)
            ]
        );
        assert!(remove_permission(&conn, "@news.example").unwrap());
        assert!(!remove_permission(&conn, "@news.example").unwrap());
        assert_eq!(list_permissions(&conn).unwrap().len(), 1);
    }
}
