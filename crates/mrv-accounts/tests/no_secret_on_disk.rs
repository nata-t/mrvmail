//! The password reaches the keychain only: never `mrvmail.sqlite`, its WAL
//! file or the log (6.2.3, and a Phase 6 done criterion).
#![allow(clippy::unwrap_used)]

use std::fs::File;
use std::path::Path;
use std::sync::{Arc, Mutex};

use mrv_accounts::{
    AccountConfig, AccountService, ConfigSource, IdentityDraft, MemoryStore, NewAccount, NoEvents,
    Secret, ServerConfig,
};
use mrv_store::{Store, list_servers};
use mrv_types::{AuthMethod, Protocol, Security, ServerRole};

const PASSWORD: &str = "s3cret-that-must-never-touch-disk";

fn server(protocol: Protocol, host: &str, port: u16) -> ServerConfig {
    ServerConfig {
        protocol,
        host: host.into(),
        port,
        security: Security::Tls,
        auth: AuthMethod::Password,
        auth_alternatives: vec![],
        username: "ann@example.com".into(),
    }
}

fn config() -> AccountConfig {
    AccountConfig {
        incoming: server(Protocol::Imap, "imap.example.com", 993),
        incoming_alternatives: vec![],
        outgoing: server(Protocol::Smtp, "smtp.example.com", 465),
        outgoing_alternatives: vec![],
        identity: IdentityDraft {
            real_name: "Ann".into(),
            email: "ann@example.com".into(),
        },
        source: ConfigSource::User,
        display_name: "example.com".into(),
        domains: vec!["example.com".into()],
    }
}

/// Logs everything, at every level, from every thread, into `path`.
fn log_to(path: &Path) {
    let file = Mutex::new(File::create(path).unwrap());
    let subscriber = tracing_subscriber::fmt()
        .with_max_level(tracing::Level::TRACE)
        .with_ansi(false)
        .with_writer(file)
        .finish();
    tracing::subscriber::set_global_default(subscriber).unwrap();
}

/// Checks every file under `dir`, folders included; returns how many.
fn assert_no_password_in(dir: &Path) -> usize {
    let mut checked = 0;
    for entry in std::fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            checked += assert_no_password_in(&path);
            continue;
        }
        let bytes = std::fs::read(&path).unwrap();
        let found = bytes
            .windows(PASSWORD.len())
            .any(|w| w == PASSWORD.as_bytes());
        assert!(!found, "the password is in {}", path.display());
        checked += 1;
    }
    checked
}

#[tokio::test(flavor = "multi_thread")]
async fn no_secret_on_disk() {
    let dir = tempfile::tempdir().unwrap();
    let log = dir.path().join("mrvmail.log");
    log_to(&log);
    let store = Arc::new(Store::open(&dir.path().join("mrvmail.sqlite"), "test").unwrap());
    let keychain = Arc::new(MemoryStore::new());
    let service = AccountService::new(Arc::clone(&store), keychain.clone(), Arc::new(NoEvents));
    let account = service
        .create_account(NewAccount { config: config() })
        .await
        .unwrap();
    let servers = store
        .readers()
        .read(move |c| list_servers(c, account))
        .await
        .unwrap();
    for server in &servers {
        service
            .set_password(server.id, Secret::new(PASSWORD.into()))
            .await
            .unwrap();
        let read = service.password_for(server.id).await.unwrap().unwrap();
        assert_eq!(read.expose(), PASSWORD);
    }
    assert_eq!(keychain.len(), 2);

    // While open: the main file, the WAL and the shared-memory index.
    assert!(assert_no_password_in(dir.path()) >= 3);
    drop(service);
    Arc::try_unwrap(store).ok().unwrap().close().unwrap();
    assert_no_password_in(dir.path());
    let logged = std::fs::read_to_string(&log).unwrap();
    assert!(
        logged.contains("saved a password in the keychain"),
        "{logged}"
    );
}

#[tokio::test]
async fn a_server_without_a_saved_password_has_none() {
    let dir = tempfile::tempdir().unwrap();
    let store = Arc::new(Store::open(&dir.path().join("mrvmail.sqlite"), "test").unwrap());
    let service = AccountService::new(
        Arc::clone(&store),
        Arc::new(MemoryStore::new()),
        Arc::new(NoEvents),
    );
    let account = service
        .create_account(NewAccount { config: config() })
        .await
        .unwrap();
    let servers = store
        .readers()
        .read(move |c| list_servers(c, account))
        .await
        .unwrap();
    assert!(service.password_for(servers[0].id).await.unwrap().is_none());
    let outgoing = service
        .server_id(account, ServerRole::Outgoing)
        .await
        .unwrap();
    assert_eq!(outgoing, servers[1].id);
    let missing = service
        .server_id(mrv_types::AccountId(99), ServerRole::Incoming)
        .await;
    assert!(matches!(
        missing,
        Err(mrv_accounts::AccountsError::NoServer(..))
    ));
}
