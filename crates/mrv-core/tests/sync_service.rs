//! The account supervisors through the core (8.6.5): nothing to start on a
//! fresh profile, and a real folder refresh against a fake server.
#![allow(clippy::unwrap_used)]

use std::time::Duration;

use mrv_accounts::{AccountConfig, ConfigSource, IdentityDraft, NewAccount, ServerConfig};
use mrv_core::{Core, CoreEvent};
use mrv_testkit::TempDataDir;
use mrv_testkit::fake_imap::FakeImap;
use mrv_types::{AccountStatus, AuthMethod, Protocol, Security};

/// An account whose IMAP server is the fake on `port`, greeting with
/// PREAUTH so no password is needed (nothing may touch the keychain here).
fn config(port: u16) -> AccountConfig {
    let server = |protocol, port| ServerConfig {
        protocol,
        host: "127.0.0.1".into(),
        port,
        security: Security::None,
        auth: AuthMethod::None,
        auth_alternatives: vec![],
        username: "alice".into(),
    };
    AccountConfig {
        incoming: server(Protocol::Imap, port),
        incoming_alternatives: vec![],
        outgoing: server(Protocol::Smtp, 2525),
        outgoing_alternatives: vec![],
        identity: IdentityDraft {
            real_name: "Alice".into(),
            email: "alice@mrv.test".into(),
        },
        source: ConfigSource::User,
        display_name: "mrv.test".into(),
        domains: vec!["mrv.test".into()],
    }
}

/// Waits for the first `Online` status.
async fn online(events: &mut tokio::sync::broadcast::Receiver<CoreEvent>) {
    loop {
        let event = events.recv().await.unwrap();
        if let CoreEvent::AccountStatusChanged { status, .. } = event
            && status == AccountStatus::Online
        {
            return;
        }
    }
}

#[tokio::test]
async fn a_fresh_profile_starts_nothing() {
    let dir = TempDataDir::new();
    let core = Core::open(dir.config()).unwrap();
    core.sync().start_all().await.unwrap();
    assert_eq!(core.sync().status(mrv_types::AccountId(1)), None);
    core.shutdown().unwrap();
}

#[tokio::test]
async fn a_new_account_gets_a_supervisor_and_its_folders() {
    let options = FakeImap {
        greeting: "* PREAUTH ready".to_owned(),
        ..FakeImap::default()
    };
    options
        .daemon
        .lock()
        .unwrap()
        .create_mailbox("Projects")
        .unwrap()
        .subscribed = true;
    let server = options.start().await.unwrap();
    let dir = TempDataDir::new();
    let core = Core::open(dir.config()).unwrap();
    let mut events = core.events().subscribe();
    core.sync().start_all().await.unwrap();
    let account = core
        .accounts()
        .create_account(NewAccount {
            config: config(server.addr().port()),
        })
        .await
        .unwrap();
    // The watcher sees AccountsChanged and starts the supervisor.
    tokio::time::timeout(Duration::from_secs(10), online(&mut events))
        .await
        .unwrap();
    let roots = core.mailbox().list_folders().await.unwrap();
    let root = roots.iter().find(|r| r.account_id == account).unwrap();
    let names: Vec<&str> = root.children.iter().map(|n| n.name.as_str()).collect();
    assert_eq!(names, ["INBOX", "Trash", "Projects"]);
    let report = core.sync().refresh_folders(account).await.unwrap();
    assert_eq!(report.listed, 3);
    core.shutdown().unwrap();
}
