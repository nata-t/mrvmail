use mrv_types::AccountId;
use rusqlite::{Connection, OptionalExtension, params};

use super::AccountKind;
use crate::StoreError;

/// The fields needed to create an account.
#[derive(Debug, Clone)]
pub struct NewAccount<'a> {
    pub kind: AccountKind,
    pub display_name: &'a str,
    pub email: Option<&'a str>,
    /// Unix seconds.
    pub created_at: i64,
}

/// Creates an account and returns its ID.
///
/// # Errors
///
/// [`StoreError::Sqlite`] if the insert fails.
pub fn insert_account(
    conn: &Connection,
    account: &NewAccount<'_>,
) -> Result<AccountId, StoreError> {
    conn.execute(
        "INSERT INTO accounts (kind, display_name, email, created_at) VALUES (?1, ?2, ?3, ?4)",
        params![
            account.kind.as_db_str(),
            account.display_name,
            account.email,
            account.created_at
        ],
    )?;
    Ok(AccountId(conn.last_insert_rowid()))
}

/// The "Local Folders" account, if one exists. There is at most one; the
/// oldest wins if a bug ever made two.
///
/// # Errors
///
/// [`StoreError::Sqlite`] if the query fails.
pub fn find_local_account(conn: &Connection) -> Result<Option<AccountId>, StoreError> {
    let id = conn
        .query_row(
            "SELECT id FROM accounts WHERE kind = ?1 ORDER BY id LIMIT 1",
            [AccountKind::Local.as_db_str()],
            |row| row.get(0),
        )
        .optional()?;
    Ok(id.map(AccountId))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::repos::test_db;

    fn account(kind: AccountKind, name: &str) -> NewAccount<'_> {
        NewAccount {
            kind,
            display_name: name,
            email: None,
            created_at: 1_700_000_000,
        }
    }

    #[test]
    fn finds_no_local_account_in_a_new_database() {
        let (_dir, conn) = test_db();
        assert_eq!(find_local_account(&conn).unwrap(), None);
    }

    #[test]
    fn finds_the_local_account_among_others() {
        let (_dir, conn) = test_db();
        insert_account(&conn, &account(AccountKind::Imap, "Work")).unwrap();
        let local = insert_account(&conn, &account(AccountKind::Local, "Local Folders")).unwrap();
        assert_eq!(find_local_account(&conn).unwrap(), Some(local));
    }
}
