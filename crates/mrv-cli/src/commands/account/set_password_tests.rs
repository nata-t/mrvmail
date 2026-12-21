use std::sync::Arc;

use mrv_accounts::{
    AccountConfig, ConfigSource, IdentityDraft, MemoryStore, NewAccount, NoEvents, ServerConfig,
};
use mrv_store::Store;
use mrv_types::{AuthMethod, Protocol, Security};

use super::*;

fn server(protocol: Protocol, host: &str) -> ServerConfig {
    ServerConfig {
        protocol,
        host: host.into(),
        port: 993,
        security: Security::Tls,
        auth: AuthMethod::Password,
        auth_alternatives: vec![],
        username: "ann".into(),
    }
}

async fn service_with_account() -> (
    tempfile::TempDir,
    Arc<MemoryStore>,
    AccountService,
    AccountId,
) {
    let dir = tempfile::tempdir().unwrap();
    let store = Arc::new(Store::open(&dir.path().join("db.sqlite"), "test").unwrap());
    let keychain = Arc::new(MemoryStore::new());
    let service = AccountService::new(store, keychain.clone(), Arc::new(NoEvents));
    let config = AccountConfig {
        incoming: server(Protocol::Imap, "imap.example.com"),
        incoming_alternatives: vec![],
        outgoing: server(Protocol::Smtp, "smtp.example.com"),
        outgoing_alternatives: vec![],
        identity: IdentityDraft {
            real_name: "Ann".into(),
            email: "ann@example.com".into(),
        },
        source: ConfigSource::User,
        display_name: "example.com".into(),
        domains: vec![],
    };
    let account = service.create_account(NewAccount { config }).await.unwrap();
    (dir, keychain, service, account)
}

#[test]
fn set_password_reads_one_piped_line() {
    assert_eq!(read_line(&b"hunter2\n"[..]).unwrap().expose(), "hunter2");
    assert_eq!(
        read_line(&b"with spaces \r\n"[..]).unwrap().expose(),
        "with spaces "
    );
    assert_eq!(
        read_line(&b"no newline"[..]).unwrap().expose(),
        "no newline"
    );
}

#[test]
fn set_password_refuses_an_empty_line() {
    assert!(read_line(&b"\n"[..]).is_err());
    assert!(read_line(&b""[..]).is_err());
}

#[tokio::test]
async fn set_password_saves_the_piped_password_for_the_role() {
    let (_dir, keychain, service, account) = service_with_account().await;
    let piped = || read_line(&b"outgoing-secret\n"[..]);
    save(&service, account, ServerRole::Outgoing, piped)
        .await
        .unwrap();
    let outgoing = service
        .server_id(account, ServerRole::Outgoing)
        .await
        .unwrap();
    let incoming = service
        .server_id(account, ServerRole::Incoming)
        .await
        .unwrap();
    assert_eq!(
        service
            .password_for(outgoing)
            .await
            .unwrap()
            .unwrap()
            .expose(),
        "outgoing-secret"
    );
    assert!(service.password_for(incoming).await.unwrap().is_none());
    assert_eq!(keychain.len(), 1);
}

#[tokio::test]
async fn set_password_checks_the_account_before_reading() {
    let (_dir, keychain, service, _account) = service_with_account().await;
    let never = || -> anyhow::Result<Secret> { panic!("read before the account was found") };
    let result = save(&service, AccountId(99), ServerRole::Incoming, never).await;
    assert!(result.unwrap_err().to_string().contains("has no"));
    assert!(keychain.is_empty());
}
