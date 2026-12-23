//! What the edit and remove tests share: a temporary database, the
//! in-memory keychain, an event counter, and plain-text fake servers.

use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use mrv_net::testing::MapDialer;
use mrv_store::Store;
use mrv_testkit::fake_imap::FakeImap;
use mrv_testkit::fake_smtp::FakeSmtp;
use mrv_testkit::{Credentials, FakeServer};
use mrv_types::{
    AccountId, AuthMethod, Protocol, Security, ServerId, ServerRole, SetupId, SetupStage,
};

use super::{AccountService, NewAccount};
use crate::{
    AccountConfig, AccountEvents, ConfigSource, IdentityDraft, MemoryStore, Secret, ServerConfig,
};

pub(crate) const PASSWORD: &str = "hunter2";

#[derive(Default)]
pub(crate) struct CountingEvents(AtomicUsize);

impl CountingEvents {
    pub(crate) fn count(&self) -> usize {
        self.0.load(Ordering::SeqCst)
    }
}

impl AccountEvents for CountingEvents {
    fn accounts_changed(&self) {
        self.0.fetch_add(1, Ordering::SeqCst);
    }

    fn setup_progress(&self, _setup_id: SetupId, _stage: SetupStage) {}

    fn account_needs_auth(&self, _account: mrv_types::AccountId) {}
}

pub(crate) struct Harness {
    pub _dir: tempfile::TempDir,
    pub store: Arc<Store>,
    pub keychain: Arc<MemoryStore>,
    pub events: Arc<CountingEvents>,
    pub service: AccountService,
}

pub(crate) fn harness() -> Harness {
    let dir = tempfile::tempdir().unwrap();
    let store = Arc::new(Store::open(&dir.path().join("db.sqlite"), "test").unwrap());
    let keychain = Arc::new(MemoryStore::new());
    let events = Arc::new(CountingEvents::default());
    let service = AccountService::new(Arc::clone(&store), keychain.clone(), events.clone());
    Harness {
        _dir: dir,
        store,
        keychain,
        events,
        service,
    }
}

fn server(protocol: Protocol, host: &str, port: u16, username: &str) -> ServerConfig {
    ServerConfig {
        protocol,
        host: host.into(),
        port,
        security: Security::None,
        auth: AuthMethod::Password,
        auth_alternatives: vec![],
        username: username.into(),
    }
}

/// An account `user@example.test` on `imap.example.test:143` and
/// `smtp.example.test:587`, both with the password saved.
pub(crate) async fn account(h: &Harness, user: &str) -> AccountId {
    let email = format!("{user}@example.test");
    let config = AccountConfig {
        incoming: server(Protocol::Imap, "imap.example.test", 143, &email),
        incoming_alternatives: vec![],
        outgoing: server(Protocol::Smtp, "smtp.example.test", 587, &email),
        outgoing_alternatives: vec![],
        identity: IdentityDraft {
            real_name: "Test".into(),
            email,
        },
        source: ConfigSource::User,
        display_name: "example.test".into(),
        domains: vec!["example.test".into()],
    };
    let id = h
        .service
        .create_account(NewAccount { config })
        .await
        .unwrap();
    for role in [ServerRole::Incoming, ServerRole::Outgoing] {
        let server = h.service.server_id(id, role).await.unwrap();
        let secret = Secret::new(PASSWORD.to_owned());
        h.service.set_password(server, secret).await.unwrap();
    }
    id
}

pub(crate) async fn server_of(h: &Harness, account: AccountId, role: ServerRole) -> ServerId {
    h.service.server_id(account, role).await.unwrap()
}

/// A fake IMAP and SMTP server that accept `username` with [`PASSWORD`]
/// and a dialer that reaches both under `host`.
pub(crate) async fn fakes(host: &str, username: &str) -> (FakeServer, FakeServer, MapDialer) {
    let accepted = || Credentials {
        username: username.into(),
        password: PASSWORD.into(),
    };
    let imap = FakeImap {
        accepted: accepted(),
        ..FakeImap::default()
    };
    let smtp = FakeSmtp {
        accepted: accepted(),
        ..FakeSmtp::default()
    };
    let (imap, smtp) = (imap.start().await.unwrap(), smtp.start().await.unwrap());
    let dialer = MapDialer::new()
        .route(host, 143, imap.addr())
        .route(host, 1143, imap.addr())
        .route(host, 587, smtp.addr());
    (imap, smtp, dialer)
}
