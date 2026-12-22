use mrv_types::{AccountId, AccountKind};
use rusqlite::{Connection, OptionalExtension, params};

use super::text_column::text_column;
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

/// One `accounts` row.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AccountRow {
    pub id: AccountId,
    pub kind: AccountKind,
    pub display_name: String,
    pub email: Option<String>,
    pub color: Option<String>,
    pub sort_order: i64,
    /// Unix seconds.
    pub created_at: i64,
}

/// Every account, in sidebar order.
///
/// # Errors
///
/// [`StoreError::Sqlite`] if the query fails or a row holds an unknown kind.
pub fn list_accounts(conn: &Connection) -> Result<Vec<AccountRow>, StoreError> {
    let mut stmt = conn.prepare_cached(
        "SELECT id, kind, display_name, email, color, sort_order, created_at
         FROM accounts ORDER BY sort_order, id",
    )?;
    let rows = stmt.query_map([], |r| {
        Ok(AccountRow {
            id: AccountId(r.get(0)?),
            kind: text_column(r, 1, AccountKind::from_db_str)?,
            display_name: r.get(2)?,
            email: r.get(3)?,
            color: r.get(4)?,
            sort_order: r.get(5)?,
            created_at: r.get(6)?,
        })
    })?;
    Ok(rows.collect::<Result<_, _>>()?)
}

/// Deletes an account; its identities, servers, folders and messages go with
/// it (`ON DELETE CASCADE`). Returns whether a row was deleted.
///
/// # Errors
///
/// [`StoreError::Sqlite`] if the delete fails.
pub fn delete_account(conn: &Connection, id: AccountId) -> Result<bool, StoreError> {
    Ok(conn.execute("DELETE FROM accounts WHERE id = ?1", [id.0])? > 0)
}

/// Sets the name the sidebar shows for an account (`SetPrettyName`).
/// Returns whether the account exists.
///
/// # Errors
///
/// [`StoreError::Sqlite`] if the update fails.
pub fn rename_account(conn: &Connection, id: AccountId, name: &str) -> Result<bool, StoreError> {
    let changed = conn.execute(
        "UPDATE accounts SET display_name = ?2 WHERE id = ?1",
        params![id.0, name],
    )?;
    Ok(changed > 0)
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
        let names: Vec<String> = list_accounts(&conn)
            .unwrap()
            .into_iter()
            .map(|row| row.display_name)
            .collect();
        assert_eq!(names, ["Work", "Local Folders"]);
    }

    #[test]
    fn renames_one_account() {
        let (_dir, conn) = test_db();
        let work = insert_account(&conn, &account(AccountKind::Imap, "ann@example.com")).unwrap();
        insert_account(&conn, &account(AccountKind::Local, "Local Folders")).unwrap();
        assert!(rename_account(&conn, work, "Work").unwrap());
        assert!(!rename_account(&conn, AccountId(99), "Gone").unwrap());
        let names: Vec<String> = list_accounts(&conn)
            .unwrap()
            .into_iter()
            .map(|row| row.display_name)
            .collect();
        assert_eq!(names, ["Work", "Local Folders"]);
    }
}
