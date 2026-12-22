use std::sync::Arc;

use mrv_store::Store;
use mrv_types::{AuthMethod, Protocol, Security};

use super::*;
use crate::{ConfigSource, IdentityDraft, MemoryStore, NewAccount, NoEvents};

fn server(protocol: Protocol, host: &str, port: u16, username: &str) -> ServerConfig {
    ServerConfig {
        protocol,
        host: host.into(),
        port,
        security: Security::StartTls,
        auth: AuthMethod::Password,
        auth_alternatives: vec![],
        username: username.into(),
    }
}

fn config(username: &str, outgoing_host: &str) -> AccountConfig {
    AccountConfig {
        incoming: server(Protocol::Imap, "imap.example.com", 143, username),
        incoming_alternatives: vec![],
        outgoing: server(Protocol::Smtp, outgoing_host, 587, username),
        outgoing_alternatives: vec![],
        identity: IdentityDraft {
            real_name: "Test User".into(),
            email: "test@example.com".into(),
        },
        source: ConfigSource::User,
        display_name: "example.com".into(),
        domains: vec!["example.com".into()],
    }
}

async fn service_with(saved: &[AccountConfig]) -> (tempfile::TempDir, AccountService) {
    let dir = tempfile::tempdir().unwrap();
    let store = Arc::new(Store::open(&dir.path().join("db.sqlite"), "test").unwrap());
    let service = AccountService::new(store, Arc::new(MemoryStore::new()), Arc::new(NoEvents));
    for config in saved {
        let new = NewAccount {
            config: config.clone(),
        };
        service.create_account(new).await.unwrap();
    }
    (dir, service)
}

#[tokio::test]
async fn the_same_user_on_the_same_server_is_a_duplicate() {
    let existing = config("test@example.com", "smtp.example.com");
    let (_dir, service) = service_with(std::slice::from_ref(&existing)).await;
    let mut shouted = existing.clone();
    shouted.incoming.host = "IMAP.EXAMPLE.COM".into();
    assert!(
        service
            .find_existing_incoming(&shouted)
            .await
            .unwrap()
            .is_some()
    );
    let result = service.ensure_new_incoming(&existing).await;
    assert!(matches!(result, Err(AccountsError::AlreadyExists)));
    let mut other_port = existing;
    other_port.incoming.port = 993;
    assert_eq!(
        service.find_existing_incoming(&other_port).await.unwrap(),
        None
    );
    service.ensure_new_incoming(&other_port).await.unwrap();
}

// checkIncomingServerAlreadyExists: a username without "@" also matches a
// server saved under the address.
#[tokio::test]
async fn a_local_part_matches_the_address_form() {
    let (_dir, service) = service_with(&[config("test@example.com", "smtp.example.com")]).await;
    let local = config("test", "smtp.example.com");
    assert!(
        service
            .find_existing_incoming(&local)
            .await
            .unwrap()
            .is_some()
    );
    let mut other_user = config("other", "smtp.example.com");
    other_user.identity.email = "other@example.com".into();
    assert_eq!(
        service.find_existing_incoming(&other_user).await.unwrap(),
        None
    );
}

// Ported from test_createInBackend.js
// test_checkOutgoingServerAlreadyExistsSkipsUnconfigured. Our outgoing rows
// always have a host, so there is no unconfigured server to skip: the
// account that isn't the match uses another host, and the test checks that
// the matching row is found past it and a host that matches nothing finds
// nothing.
#[tokio::test]
async fn test_check_outgoing_server_already_exists_skips_unconfigured() {
    let elsewhere = config("test@example.com", "smtp.elsewhere.example");
    let mut existing = config("test@example.com", "smtp.example.com");
    existing.incoming.port = 993;
    let (_dir, service) = service_with(&[elsewhere, existing]).await;
    let mut wanted = config("test@example.com", "smtp.example.com");
    let found = service.find_existing_outgoing(&wanted).await.unwrap();
    let servers = service.list_accounts().await.unwrap();
    let second = service
        .server_id(servers[1].id, mrv_types::ServerRole::Outgoing)
        .await
        .unwrap();
    assert_eq!(found, Some(second));
    wanted.outgoing.host = "smtp.example.net".into();
    assert_eq!(service.find_existing_outgoing(&wanted).await.unwrap(), None);
}
