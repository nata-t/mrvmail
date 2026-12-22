use mrv_types::{AccountId, AccountKind, AuthMethod, Protocol, Security, ServerRole};
use rusqlite::Connection;

use super::*;
use crate::StoreError;
use crate::repos::test_db;

fn imap_account(conn: &Connection) -> AccountId {
    let account = NewAccount {
        kind: AccountKind::Imap,
        display_name: "ann@example.com",
        email: Some("ann@example.com"),
        created_at: 1_700_000_000,
    };
    insert_account(conn, &account).unwrap()
}

fn identity(account_id: AccountId, email: &str) -> NewIdentity<'_> {
    NewIdentity {
        account_id,
        name: Some("Ann"),
        email,
        reply_to: None,
        organization: None,
        is_default: true,
    }
}

fn server(account_id: AccountId, role: ServerRole) -> NewServer<'static> {
    let (protocol, host, port, security) = match role {
        ServerRole::Incoming => (Protocol::Imap, "imap.example.com", 993, Security::Tls),
        ServerRole::Outgoing => (Protocol::Smtp, "smtp.example.com", 587, Security::StartTls),
    };
    NewServer {
        account_id,
        role,
        protocol,
        host,
        port,
        security,
        auth: AuthMethod::Password,
        username: Some("ann@example.com"),
        credential_ref: Some("imap://ann@example.com@imap.example.com:993"),
    }
}

fn count(conn: &Connection, table: &str) -> i64 {
    conn.query_row(&format!("SELECT count(*) FROM {table}"), [], |r| r.get(0))
        .unwrap()
}

#[test]
fn an_account_lists_with_its_typed_fields() {
    let (_dir, conn) = test_db();
    let id = imap_account(&conn);
    let rows = list_accounts(&conn).unwrap();
    assert_eq!(rows.len(), 1);
    assert_eq!((rows[0].id, rows[0].kind), (id, AccountKind::Imap));
    assert_eq!(rows[0].email.as_deref(), Some("ann@example.com"));
}

#[test]
fn identities_list_in_insertion_order() {
    let (_dir, conn) = test_db();
    let account = imap_account(&conn);
    insert_identity(&conn, &identity(account, "ann@example.com")).unwrap();
    let second = NewIdentity {
        is_default: false,
        ..identity(account, "ann@work.example")
    };
    insert_identity(&conn, &second).unwrap();
    let rows = list_identities(&conn, account).unwrap();
    let emails: Vec<_> = rows.iter().map(|r| r.email.as_str()).collect();
    assert_eq!(emails, ["ann@example.com", "ann@work.example"]);
    assert_eq!((rows[0].sort_order, rows[1].sort_order), (0, 1));
    assert!(rows[0].is_default && !rows[1].is_default);
}

#[test]
fn servers_round_trip_their_enums_incoming_first() {
    let (_dir, conn) = test_db();
    let account = imap_account(&conn);
    insert_server(&conn, &server(account, ServerRole::Outgoing)).unwrap();
    insert_server(&conn, &server(account, ServerRole::Incoming)).unwrap();
    let rows = list_servers(&conn, account).unwrap();
    assert_eq!(rows[0].role, ServerRole::Incoming);
    assert_eq!(
        (rows[0].protocol, rows[0].port, rows[0].security),
        (Protocol::Imap, 993, Security::Tls)
    );
    assert_eq!(
        (rows[1].protocol, rows[1].security),
        (Protocol::Smtp, Security::StartTls)
    );
    assert_eq!(rows[1].auth, AuthMethod::Password);
}

#[test]
fn an_unknown_stored_value_fails_the_read() {
    let (_dir, conn) = test_db();
    let account = imap_account(&conn);
    insert_server(&conn, &server(account, ServerRole::Incoming)).unwrap();
    conn.execute("UPDATE servers SET security = 'ssl'", [])
        .unwrap();
    assert!(matches!(
        list_servers(&conn, account),
        Err(StoreError::Sqlite(_))
    ));
}

#[test]
fn deleting_an_account_cascades_to_identities_and_servers() {
    let (_dir, conn) = test_db();
    let account = imap_account(&conn);
    insert_identity(&conn, &identity(account, "ann@example.com")).unwrap();
    insert_server(&conn, &server(account, ServerRole::Incoming)).unwrap();
    insert_server(&conn, &server(account, ServerRole::Outgoing)).unwrap();
    assert!(delete_account(&conn, account).unwrap());
    assert_eq!(
        (count(&conn, "identities"), count(&conn, "servers")),
        (0, 0)
    );
    assert!(!delete_account(&conn, account).unwrap());
}

#[test]
fn a_server_reads_by_id_and_takes_a_credential_ref() {
    let (_dir, conn) = test_db();
    let account = imap_account(&conn);
    let mut new = server(account, ServerRole::Incoming);
    new.credential_ref = None;
    let id = insert_server(&conn, &new).unwrap();
    assert_eq!(get_server(&conn, id).unwrap().unwrap().credential_ref, None);
    assert!(set_credential_ref(&conn, id, Some("imap://ann@imap.example.com:993")).unwrap());
    let row = get_server(&conn, id).unwrap().unwrap();
    assert_eq!(
        row.credential_ref.as_deref(),
        Some("imap://ann@imap.example.com:993")
    );
    assert_eq!(get_server(&conn, mrv_types::ServerId(99)).unwrap(), None);
    assert!(!set_credential_ref(&conn, mrv_types::ServerId(99), None).unwrap());
}

#[test]
fn a_server_needs_an_existing_account() {
    let (_dir, conn) = test_db();
    let result = insert_server(&conn, &server(AccountId(99), ServerRole::Incoming));
    assert!(result.is_err());
}

#[tokio::test]
async fn an_account_and_its_rows_are_written_in_one_writer_job() {
    let dir = tempfile::tempdir().unwrap();
    let store = crate::Store::open(&dir.path().join("db.sqlite"), "test").unwrap();
    let account = store
        .writer()
        .write(|tx| {
            let account = imap_account(tx);
            insert_identity(tx, &identity(account, "ann@example.com"))?;
            insert_server(tx, &server(account, ServerRole::Incoming))?;
            Ok(account)
        })
        .await
        .unwrap();
    let servers = store
        .readers()
        .read(move |conn| list_servers(conn, account))
        .await
        .unwrap();
    assert_eq!(servers.len(), 1);
}

#[test]
fn servers_are_found_by_address_without_case() {
    let (_dir, conn) = test_db();
    let id = imap_account(&conn);
    insert_server(&conn, &server(id, ServerRole::Incoming)).unwrap();
    insert_server(&conn, &server(id, ServerRole::Outgoing)).unwrap();
    let mut address = ServerAddress {
        role: ServerRole::Incoming,
        protocol: Protocol::Imap,
        host: "IMAP.Example.com",
        port: 993,
    };
    let found = find_servers_at(&conn, &address).unwrap();
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].role, ServerRole::Incoming);
    address.port = 143;
    assert_eq!(find_servers_at(&conn, &address).unwrap(), []);
}

#[test]
fn a_server_update_changes_its_connection_and_keychain_entry() {
    let (_dir, conn) = test_db();
    let account = imap_account(&conn);
    let id = insert_server(&conn, &server(account, ServerRole::Incoming)).unwrap();
    let new_ref = "imap://ann@mail.example.com:143";
    let update = ServerUpdate {
        host: "mail.example.com",
        port: 143,
        security: Security::StartTls,
        auth: AuthMethod::CramMd5,
        username: Some("ann"),
        credential_ref: Some(new_ref),
    };
    assert!(update_server(&conn, id, &update).unwrap());
    let row = get_server(&conn, id).unwrap().unwrap();
    assert_eq!((row.host.as_str(), row.port), ("mail.example.com", 143));
    assert_eq!(
        (row.security, row.auth),
        (Security::StartTls, AuthMethod::CramMd5)
    );
    assert_eq!(row.username.as_deref(), Some("ann"));
    assert_eq!(count_credential_users(&conn, new_ref).unwrap(), 1);
    assert!(!update_server(&conn, mrv_types::ServerId(99), &update).unwrap());
}

#[test]
fn servers_sharing_a_keychain_entry_are_counted() {
    let (_dir, conn) = test_db();
    let first = imap_account(&conn);
    let second = imap_account(&conn);
    insert_server(&conn, &server(first, ServerRole::Incoming)).unwrap();
    insert_server(&conn, &server(second, ServerRole::Incoming)).unwrap();
    let shared = "imap://ann@example.com@imap.example.com:993";
    assert_eq!(count_credential_users(&conn, shared).unwrap(), 2);
    delete_account(&conn, first).unwrap();
    assert_eq!(count_credential_users(&conn, shared).unwrap(), 1);
}

#[test]
fn an_identity_update_also_renames_its_account_when_default() {
    let (_dir, conn) = test_db();
    let account = imap_account(&conn);
    let id = insert_identity(&conn, &identity(account, "ann@example.com")).unwrap();
    let update = IdentityUpdate {
        name: Some("Ann Smith"),
        email: "ann@smith.example",
        reply_to: Some("replies@smith.example"),
        organization: Some("Smith & Co"),
    };
    assert!(update_identity(&conn, id, &update).unwrap());
    let row = get_identity(&conn, id).unwrap().unwrap();
    assert_eq!(row.name.as_deref(), Some("Ann Smith"));
    assert_eq!(row.reply_to.as_deref(), Some("replies@smith.example"));
    let accounts = list_accounts(&conn).unwrap();
    assert_eq!(accounts[0].email.as_deref(), Some("ann@smith.example"));
    assert_eq!(
        get_identity(&conn, mrv_types::IdentityId(99)).unwrap(),
        None
    );
}
