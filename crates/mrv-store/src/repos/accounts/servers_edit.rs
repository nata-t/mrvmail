use mrv_types::{AuthMethod, Security, ServerId};
use rusqlite::{Connection, params};

use crate::StoreError;

/// A server's connection fields, as the settings page edits them.
#[derive(Debug, Clone)]
pub struct ServerUpdate<'a> {
    pub host: &'a str,
    pub port: u16,
    pub security: Security,
    pub auth: AuthMethod,
    pub username: Option<&'a str>,
    pub credential_ref: Option<&'a str>,
}

/// Changes a server's connection fields and keychain entry. Returns
/// whether the server exists.
///
/// # Errors
///
/// [`StoreError::Sqlite`] if the update fails.
pub fn update_server(
    conn: &Connection,
    id: ServerId,
    update: &ServerUpdate<'_>,
) -> Result<bool, StoreError> {
    let changed = conn.execute(
        "UPDATE servers SET host = ?2, port = ?3, security = ?4, auth = ?5, username = ?6,
           credential_ref = ?7 WHERE id = ?1",
        params![
            id.0,
            update.host,
            update.port,
            update.security.as_db_str(),
            update.auth.as_db_str(),
            update.username,
            update.credential_ref,
        ],
    )?;
    Ok(changed > 0)
}

/// How many servers, of any account, sign in with this keychain entry
/// (`MailUtils.findRelatedItems` gathers the same for logins).
///
/// # Errors
///
/// [`StoreError::Sqlite`] if the query fails.
pub fn count_credential_users(conn: &Connection, credential_ref: &str) -> Result<u32, StoreError> {
    Ok(conn.query_row(
        "SELECT count(*) FROM servers WHERE credential_ref = ?1",
        [credential_ref],
        |row| row.get(0),
    )?)
}
