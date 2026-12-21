use mrv_store::{
    NewAccount as AccountInsert, NewIdentity, NewServer, StoreError, insert_account,
    insert_identity, insert_server,
};
use mrv_types::{AccountId, AccountKind, ServerRole};
use rusqlite::Connection;

use crate::{AccountConfig, ServerConfig};

// ANCHOR: insert_account_rows
/// Writes a new account's rows: the account, its default identity, and its
/// incoming and outgoing servers. The caller runs it in one transaction.
pub(super) fn insert_account_rows(
    conn: &Connection,
    config: &AccountConfig,
    created_at: i64,
) -> Result<AccountId, StoreError> {
    let email = config.identity.email.as_str();
    let account = insert_account(
        conn,
        &AccountInsert {
            kind: AccountKind::Imap,
            display_name: email,
            email: Some(email),
            created_at,
        },
    )?;
    let identity = NewIdentity {
        account_id: account,
        name: Some(config.identity.real_name.as_str()),
        email,
        reply_to: None,
        organization: None,
        is_default: true,
    };
    insert_identity(conn, &identity)?;
    insert_server(
        conn,
        &server_row(account, ServerRole::Incoming, &config.incoming),
    )?;
    insert_server(
        conn,
        &server_row(account, ServerRole::Outgoing, &config.outgoing),
    )?;
    Ok(account)
}
// ANCHOR_END: insert_account_rows

fn server_row(account_id: AccountId, role: ServerRole, server: &ServerConfig) -> NewServer<'_> {
    NewServer {
        account_id,
        role,
        protocol: server.protocol,
        host: &server.host,
        port: server.port,
        security: server.security,
        auth: server.auth,
        username: Some(server.username.as_str()).filter(|name| !name.is_empty()),
        // Set by `set_password` once the secret is in the keychain (6.2.3).
        credential_ref: None,
    }
}
