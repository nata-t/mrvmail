use mrv_types::{AccountId, AuthMethod, Protocol, Security, ServerRole};
use rusqlite::{Connection, params};

use super::text_column::text_column;
use crate::StoreError;

/// The fields needed to create a server row.
#[derive(Debug, Clone)]
pub struct NewServer<'a> {
    pub account_id: AccountId,
    pub role: ServerRole,
    pub protocol: Protocol,
    pub host: &'a str,
    pub port: u16,
    pub security: Security,
    pub auth: AuthMethod,
    pub username: Option<&'a str>,
    /// The keychain entry's name, never the secret itself.
    pub credential_ref: Option<&'a str>,
}

/// One `servers` row.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ServerRow {
    pub id: i64,
    pub account_id: AccountId,
    pub role: ServerRole,
    pub protocol: Protocol,
    pub host: String,
    pub port: u16,
    pub security: Security,
    pub auth: AuthMethod,
    pub username: Option<String>,
    pub credential_ref: Option<String>,
}

/// Creates a server row and returns its ID.
///
/// # Errors
///
/// [`StoreError::Sqlite`] if the insert fails, for example for an unknown
/// account.
pub fn insert_server(conn: &Connection, server: &NewServer<'_>) -> Result<i64, StoreError> {
    conn.execute(
        "INSERT INTO servers (account_id, role, protocol, host, port, security, auth, username, credential_ref)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
        params![
            server.account_id.0,
            server.role.as_db_str(),
            server.protocol.as_db_str(),
            server.host,
            server.port,
            server.security.as_db_str(),
            server.auth.as_db_str(),
            server.username,
            server.credential_ref,
        ],
    )?;
    Ok(conn.last_insert_rowid())
}

/// An account's servers, incoming first.
///
/// # Errors
///
/// [`StoreError::Sqlite`] if the query fails or a row holds an unknown role,
/// protocol, security or auth value.
pub fn list_servers(
    conn: &Connection,
    account_id: AccountId,
) -> Result<Vec<ServerRow>, StoreError> {
    let mut stmt = conn.prepare_cached(
        "SELECT id, account_id, role, protocol, host, port, security, auth, username, credential_ref
         FROM servers WHERE account_id = ?1 ORDER BY role = 'outgoing', id",
    )?;
    let rows = stmt.query_map([account_id.0], |r| {
        Ok(ServerRow {
            id: r.get(0)?,
            account_id: AccountId(r.get(1)?),
            role: text_column(r, 2, ServerRole::from_db_str)?,
            protocol: text_column(r, 3, Protocol::from_db_str)?,
            host: r.get(4)?,
            port: r.get(5)?,
            security: text_column(r, 6, Security::from_db_str)?,
            auth: text_column(r, 7, AuthMethod::from_db_str)?,
            username: r.get(8)?,
            credential_ref: r.get(9)?,
        })
    })?;
    Ok(rows.collect::<Result<_, _>>()?)
}
