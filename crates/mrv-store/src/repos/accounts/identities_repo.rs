use mrv_types::{AccountId, IdentityId};
use rusqlite::{Connection, OptionalExtension, Row, params};

use crate::StoreError;

/// The fields needed to create an identity.
#[derive(Debug, Clone)]
pub struct NewIdentity<'a> {
    pub account_id: AccountId,
    pub name: Option<&'a str>,
    pub email: &'a str,
    pub reply_to: Option<&'a str>,
    pub organization: Option<&'a str>,
    pub is_default: bool,
}

/// One `identities` row: a From name and address an account sends as.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IdentityRow {
    pub id: IdentityId,
    pub account_id: AccountId,
    pub name: Option<String>,
    pub email: String,
    pub reply_to: Option<String>,
    pub organization: Option<String>,
    pub signature_html: Option<String>,
    pub is_default: bool,
    pub sort_order: i64,
}

/// Creates an identity at the end of its account's list and returns its ID.
///
/// # Errors
///
/// [`StoreError::Sqlite`] if the insert fails, for example for an unknown
/// account.
pub fn insert_identity(
    conn: &Connection,
    identity: &NewIdentity<'_>,
) -> Result<IdentityId, StoreError> {
    conn.execute(
        "INSERT INTO identities (account_id, name, email, reply_to, organization, is_default, sort_order)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6,
           (SELECT count(*) FROM identities WHERE account_id = ?1))",
        params![
            identity.account_id.0,
            identity.name,
            identity.email,
            identity.reply_to,
            identity.organization,
            identity.is_default,
        ],
    )?;
    Ok(IdentityId(conn.last_insert_rowid()))
}

/// An account's identities, in their order.
///
/// # Errors
///
/// [`StoreError::Sqlite`] if the query fails.
pub fn list_identities(
    conn: &Connection,
    account_id: AccountId,
) -> Result<Vec<IdentityRow>, StoreError> {
    let sql = format!(
        "SELECT {IDENTITY_COLUMNS} FROM identities WHERE account_id = ?1 ORDER BY sort_order, id"
    );
    let mut stmt = conn.prepare_cached(&sql)?;
    let rows = stmt.query_map([account_id.0], identity_from_row)?;
    Ok(rows.collect::<Result<_, _>>()?)
}

/// One identity, or `None` if no row has this ID.
///
/// # Errors
///
/// [`StoreError::Sqlite`] if the query fails.
pub fn get_identity(conn: &Connection, id: IdentityId) -> Result<Option<IdentityRow>, StoreError> {
    let sql = format!("SELECT {IDENTITY_COLUMNS} FROM identities WHERE id = ?1");
    Ok(conn.query_row(&sql, [id.0], identity_from_row).optional()?)
}

/// The fields of an identity the settings page edits.
#[derive(Debug, Clone)]
pub struct IdentityUpdate<'a> {
    pub name: Option<&'a str>,
    pub email: &'a str,
    pub reply_to: Option<&'a str>,
    pub organization: Option<&'a str>,
}

/// Changes an identity's name and addresses. The default identity's
/// address is also the account's (`accounts.email`). Returns whether the
/// identity exists.
///
/// # Errors
///
/// [`StoreError::Sqlite`] if the update fails.
pub fn update_identity(
    conn: &Connection,
    id: IdentityId,
    update: &IdentityUpdate<'_>,
) -> Result<bool, StoreError> {
    let changed = conn.execute(
        "UPDATE identities SET name = ?2, email = ?3, reply_to = ?4, organization = ?5
         WHERE id = ?1",
        params![
            id.0,
            update.name,
            update.email,
            update.reply_to,
            update.organization
        ],
    )?;
    conn.execute(
        "UPDATE accounts SET email = ?2
         WHERE id = (SELECT account_id FROM identities WHERE id = ?1 AND is_default)",
        params![id.0, update.email],
    )?;
    Ok(changed > 0)
}

const IDENTITY_COLUMNS: &str = "id, account_id, name, email, reply_to, organization, \
    signature_html, is_default, sort_order";

fn identity_from_row(r: &Row<'_>) -> rusqlite::Result<IdentityRow> {
    Ok(IdentityRow {
        id: IdentityId(r.get(0)?),
        account_id: AccountId(r.get(1)?),
        name: r.get(2)?,
        email: r.get(3)?,
        reply_to: r.get(4)?,
        organization: r.get(5)?,
        signature_html: r.get(6)?,
        is_default: r.get(7)?,
        sort_order: r.get(8)?,
    })
}
