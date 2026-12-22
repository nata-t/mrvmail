use mrv_types::{AccountId, AuthMethod, Protocol, Security, ServerId, ServerRole};
use rusqlite::{Connection, OptionalExtension, Row, params};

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
    pub id: ServerId,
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
pub fn insert_server(conn: &Connection, server: &NewServer<'_>) -> Result<ServerId, StoreError> {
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
    Ok(ServerId(conn.last_insert_rowid()))
}

const SERVER_COLUMNS: &str =
    "id, account_id, role, protocol, host, port, security, auth, username, credential_ref";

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
    let sql = format!(
        "SELECT {SERVER_COLUMNS} FROM servers WHERE account_id = ?1 ORDER BY role = 'outgoing', id"
    );
    let mut stmt = conn.prepare_cached(&sql)?;
    let rows = stmt.query_map([account_id.0], server_from_row)?;
    Ok(rows.collect::<Result<_, _>>()?)
}

/// Where a server listens, for finding servers an account already uses.
#[derive(Debug, Clone, Copy)]
pub struct ServerAddress<'a> {
    pub role: ServerRole,
    pub protocol: Protocol,
    pub host: &'a str,
    pub port: u16,
}

/// Every server at `address`, of any account; host names compare without
/// case. Duplicate checks then compare usernames.
///
/// # Errors
///
/// [`StoreError::Sqlite`] if the query fails or a row holds an unknown value.
pub fn find_servers_at(
    conn: &Connection,
    address: &ServerAddress<'_>,
) -> Result<Vec<ServerRow>, StoreError> {
    let sql = format!(
        "SELECT {SERVER_COLUMNS} FROM servers
         WHERE role = ?1 AND protocol = ?2 AND host = ?3 COLLATE NOCASE AND port = ?4 ORDER BY id"
    );
    let mut stmt = conn.prepare_cached(&sql)?;
    let params = params![
        address.role.as_db_str(),
        address.protocol.as_db_str(),
        address.host,
        address.port
    ];
    let rows = stmt.query_map(params, server_from_row)?;
    Ok(rows.collect::<Result<_, _>>()?)
}

/// One server, or `None` if no row has this ID.
///
/// # Errors
///
/// [`StoreError::Sqlite`] if the query fails or the row holds an unknown value.
pub fn get_server(conn: &Connection, id: ServerId) -> Result<Option<ServerRow>, StoreError> {
    let sql = format!("SELECT {SERVER_COLUMNS} FROM servers WHERE id = ?1");
    Ok(conn.query_row(&sql, [id.0], server_from_row).optional()?)
}

/// Points a server at its keychain entry, or clears it with `None`. Returns
/// whether the server exists.
///
/// # Errors
///
/// [`StoreError::Sqlite`] if the update fails.
pub fn set_credential_ref(
    conn: &Connection,
    id: ServerId,
    credential_ref: Option<&str>,
) -> Result<bool, StoreError> {
    let changed = conn.execute(
        "UPDATE servers SET credential_ref = ?2 WHERE id = ?1",
        params![id.0, credential_ref],
    )?;
    Ok(changed > 0)
}

fn server_from_row(r: &Row<'_>) -> rusqlite::Result<ServerRow> {
    Ok(ServerRow {
        id: ServerId(r.get(0)?),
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
}
