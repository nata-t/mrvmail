//! A folder refresh against the real servers of `compose.integration.yml`
//! (`just integration-up`): Dovecot, Stalwart and `GreenMail`, each seeded by
//! `tools/docker/seed-folders.sh`. Runs only in the `integration` profile.
#![allow(clippy::unwrap_used)]

use std::sync::Arc;

use mrv_imap::{
    AccountImapSettings, Connector, Credential, Endpoint, ImapConnection, ImapError, ImapPool,
    Login, PoolLimits,
};
use mrv_net::{TcpDialer, TlsError, TlsPolicy};
use mrv_store::{AccountKind, NewAccount, Store, folder_tree, insert_account};
use mrv_sync::{FolderRules, ImapBackend, NoSyncEvents, SessionFacts, refresh_folders};
use mrv_types::{AccountId, AuthMethod, FolderFlags, FolderNode, Security};

const PASSWORD: &str = "alice-local-test-password";

/// One real server and how to sign in to it.
struct Target {
    name: &'static str,
    endpoint: Endpoint,
    username: &'static str,
}

/// Signs in to a real server, pinning its certificate the way a user who
/// trusted it would.
struct RealConnector {
    target: Target,
    tls: TlsPolicy,
    facts: SessionFacts,
}

impl RealConnector {
    /// The pin from the refusal an unpinned connection gets; `Verify` for a
    /// plain server.
    async fn pinned(target: Target) -> Self {
        let tls = if target.endpoint.security == Security::None {
            TlsPolicy::Verify
        } else {
            let refused = ImapConnection::connect(&TcpDialer, &target.endpoint, TlsPolicy::Verify)
                .await
                .err()
                .unwrap();
            let ImapError::Tls(TlsError::Cert(problem)) = refused else {
                panic!(
                    "{}: expected a refused certificate: {refused:?}",
                    target.name
                )
            };
            TlsPolicy::Pinned {
                sha256: problem.sha256,
            }
        };
        Self {
            target,
            tls,
            facts: SessionFacts::new(),
        }
    }
}

#[async_trait::async_trait]
impl Connector for RealConnector {
    async fn open(&self) -> Result<ImapConnection, ImapError> {
        let mut conn = ImapConnection::connect(&TcpDialer, &self.target.endpoint, self.tls).await?;
        let login = Login {
            username: self.target.username,
            auth: AuthMethod::Password,
            credential: Credential::Password(PASSWORD),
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

fn targets() -> Vec<Target> {
    vec![
        Target {
            name: "dovecot",
            endpoint: Endpoint::new("127.0.0.1", 10993, Security::Tls),
            username: "alice@mrv.test",
        },
        // Stalwart's self-signed certificate names `localhost` only, and a
        // host mismatch can't be pinned (decision 0025).
        Target {
            name: "stalwart",
            endpoint: Endpoint::new("localhost", 11993, Security::Tls),
            username: "alice@mrv.test",
        },
        Target {
            name: "greenmail",
            endpoint: Endpoint::new("127.0.0.1", 13143, Security::None),
            username: "alice",
        },
    ]
}

async fn store_with_account() -> (tempfile::TempDir, Arc<Store>, AccountId) {
    let dir = tempfile::tempdir().unwrap();
    let store = Arc::new(Store::open(&dir.path().join("db.sqlite"), "test").unwrap());
    let account = NewAccount {
        kind: AccountKind::Imap,
        display_name: "alice@mrv.test",
        email: Some("alice@mrv.test"),
        created_at: 0,
    };
    let id = store
        .writer()
        .write(move |tx| insert_account(tx, &account))
        .await
        .unwrap();
    (dir, store, id)
}

fn find<'a>(nodes: &'a [FolderNode], name: &str) -> Option<&'a FolderNode> {
    nodes.iter().find_map(|node| {
        if node.name == name {
            Some(node)
        } else {
            find(&node.children, name)
        }
    })
}

#[tokio::test]
async fn real_servers_folder_refresh_matches_the_seeded_tree() {
    for target in targets() {
        let name = target.name;
        let connector = RealConnector::pinned(target).await;
        let facts = connector.facts.clone();
        let pool = ImapPool::new(connector, PoolLimits::default());
        let backend = ImapBackend::new(pool, facts, FolderRules::default());
        let (_dir, store, account) = store_with_account().await;
        let report = refresh_folders(&backend, &store, account, &NoSyncEvents)
            .await
            .unwrap();
        assert!(report.listed >= 5, "{name}: {report:?}");
        let tree = store
            .readers()
            .read(move |conn| folder_tree(conn, account))
            .await
            .unwrap();
        let inbox = tree.first().unwrap();
        assert!(
            FolderFlags::from_bits_retain(inbox.flags).contains(FolderFlags::INBOX),
            "{name}: Inbox first"
        );
        let projects = find(&tree, "Projects").unwrap_or_else(|| panic!("{name}: no Projects"));
        assert_eq!(projects.children.len(), 1, "{name}: Projects/2027 nested");
        assert_eq!(projects.children[0].name, "2027", "{name}");
        let names: Vec<&str> = tree.iter().map(|n| n.name.as_str()).collect();
        assert!(
            find(&tree, "Caf\u{e9}").is_some(),
            "{name}: the non-ASCII name is decoded: {names:?}"
        );
        assert!(find(&tree, "Unsubscribed").is_some(), "{name}");
        assert!(
            report.counted >= 4,
            "{name}: counts for the selectable folders: {report:?}"
        );
        // A second refresh changes nothing.
        let again = refresh_folders(&backend, &store, account, &NoSyncEvents)
            .await
            .unwrap();
        assert!(!again.applied.changed(), "{name}: {again:?}");
    }
}
