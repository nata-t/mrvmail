//! The IMAP backend against the fake server: discovery through the pool,
//! roles by name, STATUS, and the lost-session rule of
//! `test_imapOutOfStepResponse.js`.
use std::net::SocketAddr;

use mrv_imap::{
    AccountImapSettings, Connector, Credential, Endpoint, ImapConnection, ImapError, ImapPool,
    Login, PoolLimits,
};
use mrv_net::TlsPolicy;
use mrv_net::testing::MapDialer;
use mrv_testkit::FakeServer;
use mrv_testkit::fake_imap::FakeImap;
use mrv_testkit::fake_imap::extensions::{ListExtended, Namespace, SpecialUse};
use mrv_types::{AuthMethod, FolderFlags, Security};

use super::SessionFacts;
use crate::{BackendError, FolderRules, ImapBackend, MailBackend};

/// Signs in to the fake server and records the session facts, as the
/// account connector (8.6.5) does.
pub(crate) struct TestConnector {
    pub addr: SocketAddr,
    pub facts: SessionFacts,
}

#[async_trait::async_trait]
impl Connector for TestConnector {
    async fn open(&self) -> Result<ImapConnection, ImapError> {
        let dialer = MapDialer::new().route("localhost", 143, self.addr);
        let endpoint = Endpoint::new("localhost", 143, Security::None);
        let mut conn = ImapConnection::connect(&dialer, &endpoint, TlsPolicy::Verify).await?;
        let login = Login {
            username: "user",
            auth: AuthMethod::Password,
            credential: Credential::Password("password"),
        };
        conn.authenticate(&login).await?;
        let info = conn
            .after_authenticated(&AccountImapSettings::default())
            .await?;
        let delimiter = match info.namespaces {
            Some(_) => None,
            None => conn.hierarchy_delimiter().await?,
        };
        self.facts.record(&info, delimiter);
        Ok(conn)
    }
}

/// A backend over a started fake server. Keep the server alive.
pub(crate) async fn backend(options: FakeImap) -> (FakeServer, ImapBackend) {
    let server = options.start().await.unwrap();
    let connector = TestConnector {
        addr: server.addr(),
        facts: SessionFacts::new(),
    };
    let facts = connector.facts.clone();
    let pool = ImapPool::new(connector, PoolLimits::default());
    let rules = FolderRules {
        moves_to_trash: true,
        ..FolderRules::default()
    };
    (server, ImapBackend::new(pool, facts, rules))
}

fn with_mailboxes(options: &FakeImap, names: &[(&str, bool)]) {
    let mut daemon = options.daemon.lock().unwrap();
    for (name, subscribed) in names {
        daemon.create_mailbox(name).unwrap().subscribed = *subscribed;
    }
}

// test_mailboxes.js: subscriptions from LSUB, a non-ASCII name, an
// upper-case TRASH recognized as the one Trash.
#[tokio::test]
async fn backend_lists_folders_with_roles_and_subscriptions() {
    let options = FakeImap::default();
    with_mailboxes(
        &options,
        &[
            ("I18N box\u{e1}", true),
            ("Unsubscribed box", false),
            ("TRASH", true),
        ],
    );
    let (_server, backend) = backend(options).await;
    let folders = backend.list_folders().await.unwrap();
    let names: Vec<&str> = folders.iter().map(|f| f.name.as_str()).collect();
    assert_eq!(
        names,
        ["I18N box\u{e1}", "INBOX", "TRASH", "Unsubscribed box"]
    );
    let trashes: Vec<_> = folders
        .iter()
        .filter(|f| f.flags.contains(FolderFlags::TRASH))
        .collect();
    assert_eq!(trashes.len(), 1, "no second Trash is created");
    assert_eq!(trashes[0].remote_path, "TRASH");
    let by_name = |name: &str| folders.iter().find(|f| f.name == name).unwrap();
    assert!(by_name("I18N box\u{e1}").subscribed);
    assert!(!by_name("Unsubscribed box").subscribed);
    assert!(by_name("INBOX").flags.contains(FolderFlags::INBOX));
}

#[tokio::test]
async fn backend_uses_the_recorded_namespaces_and_special_use() {
    let options = FakeImap::default()
        .extension(Namespace)
        .extension(ListExtended::default())
        .extension(SpecialUse);
    {
        let mut daemon = options.daemon.lock().unwrap();
        let sent = daemon.create_mailbox("Outgoing").unwrap();
        sent.add_attribute("\\Sent");
        sent.subscribed = true;
    }
    let (_server, backend) = backend(options).await;
    let folders = backend.list_folders().await.unwrap();
    let sent = folders.iter().find(|f| f.name == "Outgoing").unwrap();
    assert!(sent.flags.contains(FolderFlags::SENT_MAIL));
    assert!(folders.iter().any(|f| f.flags.contains(FolderFlags::TRASH)));
}

#[tokio::test]
async fn backend_reports_folder_status_and_missing_folders() {
    let options = FakeImap::default();
    with_mailboxes(&options, &[("Work", true)]);
    let (_server, backend) = backend(options).await;
    let status = backend.folder_status("INBOX").await.unwrap();
    assert_eq!((status.messages, status.unseen), (0, 0));
    assert_eq!(status.uid_next, Some(1));
    assert!(status.uid_validity.is_some());
    let missing = backend.folder_status("Nope").await.unwrap_err();
    assert!(matches!(missing, BackendError::NoSuchFolder(path) if path == "Nope"));
}

#[tokio::test]
async fn backend_pools_its_connections() {
    let options = FakeImap::default();
    let (server, backend) = backend(options).await;
    backend.list_folders().await.unwrap();
    backend.folder_status("INBOX").await.unwrap();
    let logins = server
        .commands()
        .iter()
        .filter(|c| c.as_str() == "LOGIN" || c.starts_with("AUTHENTICATE"))
        .count();
    assert_eq!(logins, 1, "the second call reuses the first connection");
}
