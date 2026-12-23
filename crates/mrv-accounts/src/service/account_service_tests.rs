use std::sync::atomic::{AtomicUsize, Ordering};

use mrv_store::{list_identities, list_servers};
use mrv_types::{AccountKind, AuthMethod, Security, ServerRole};

use super::*;
use crate::{ConfigSource, IdentityDraft};

#[derive(Default)]
struct CountingEvents(AtomicUsize);

impl AccountEvents for CountingEvents {
    fn accounts_changed(&self) {
        self.0.fetch_add(1, Ordering::SeqCst);
    }

    fn setup_progress(&self, _setup_id: mrv_types::SetupId, _stage: mrv_types::SetupStage) {}

    fn account_needs_auth(&self, _account: mrv_types::AccountId) {}
}

fn server(protocol: Protocol, host: &str, port: u16) -> ServerConfig {
    ServerConfig {
        protocol,
        host: host.into(),
        port,
        security: Security::Tls,
        auth: AuthMethod::Password,
        auth_alternatives: vec![AuthMethod::CramMd5],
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
        source: ConfigSource::Ispdb,
        display_name: "Example".into(),
        domains: vec!["example.com".into()],
    }
}

fn service() -> (
    tempfile::TempDir,
    Arc<Store>,
    Arc<CountingEvents>,
    AccountService,
) {
    let dir = tempfile::tempdir().unwrap();
    let store = Arc::new(Store::open(&dir.path().join("db.sqlite"), "test").unwrap());
    let events = Arc::new(CountingEvents::default());
    let service = AccountService::new(
        Arc::clone(&store),
        Arc::new(crate::MemoryStore::new()),
        events.clone(),
    );
    (dir, store, events, service)
}

#[tokio::test]
async fn a_new_database_lists_no_accounts() {
    let (_dir, _store, _events, service) = service();
    assert_eq!(service.list_accounts().await.unwrap(), []);
}

#[tokio::test]
async fn creating_an_account_writes_every_row_and_announces_it() {
    let (_dir, store, events, service) = service();
    let id = service
        .create_account(NewAccount { config: config() })
        .await
        .unwrap();
    let listed = service.list_accounts().await.unwrap();
    assert_eq!(listed.len(), 1);
    assert_eq!((listed[0].id, listed[0].kind), (id, AccountKind::Imap));
    assert_eq!(listed[0].email.as_deref(), Some("ann@example.com"));
    let (identities, servers) = store
        .readers()
        .read(move |c| Ok((list_identities(c, id)?, list_servers(c, id)?)))
        .await
        .unwrap();
    assert_eq!(identities[0].name.as_deref(), Some("Ann"));
    assert!(identities[0].is_default);
    let roles: Vec<_> = servers
        .iter()
        .map(|s| (s.role, s.host.as_str(), s.port))
        .collect();
    assert_eq!(
        roles,
        [
            (ServerRole::Incoming, "imap.example.com", 993),
            (ServerRole::Outgoing, "smtp.example.com", 465)
        ]
    );
    assert!(servers.iter().all(|s| s.credential_ref.is_none()));
    assert_eq!(events.0.load(Ordering::SeqCst), 1);
}

#[tokio::test]
async fn a_config_with_a_placeholder_left_is_refused() {
    let (_dir, _store, events, service) = service();
    let mut config = config();
    config.incoming.username = "%EMAILLOCALPART%".into();
    let result = service.create_account(NewAccount { config }).await;
    assert!(matches!(result, Err(AccountsError::IncompleteConfig)));
    assert_eq!(service.list_accounts().await.unwrap(), []);
    assert_eq!(events.0.load(Ordering::SeqCst), 0);
}

#[tokio::test]
async fn an_incomplete_or_swapped_config_is_refused() {
    let (_dir, _store, _events, service) = service();
    let mut no_host = config();
    no_host.outgoing.host.clear();
    let mut swapped = config();
    std::mem::swap(&mut swapped.incoming, &mut swapped.outgoing);
    for config in [no_host, swapped] {
        let result = service.create_account(NewAccount { config }).await;
        assert!(matches!(result, Err(AccountsError::IncompleteConfig)));
    }
}
