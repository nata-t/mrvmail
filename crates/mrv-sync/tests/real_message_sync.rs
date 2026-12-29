//! Message sync against the real servers of `just dovecot-up` /
//! `just integration-up` (9.10.3), in the `integration` profile only:
//! `tools/docker/load-corpus.sh` fills alice's INBOX with 2,000 messages,
//! the test syncs it, changes flags, expunges and appends with `doveadm`,
//! syncs again and compares with `doveadm fetch`. `GreenMail` has no QRESYNC,
//! so its run covers the plain path.
#![allow(clippy::unwrap_used)]

use std::collections::BTreeMap;
use std::process::Command;
use std::sync::Arc;

use mrv_imap::{
    AccountImapSettings, Connector, Credential, Endpoint, ImapConnection, ImapError, ImapPool,
    Login, PoolLimits,
};
use mrv_mailbox::PrepareContext;
use mrv_net::{TcpDialer, TlsError, TlsPolicy};
use mrv_store::{
    AccountKind, NewAccount, NewRemoteFolder, Store, insert_account, insert_remote_folder,
};
use mrv_sync::{
    AdaptiveSize, FolderRules, FolderSyncStats, ImapBackend, NoSyncEvents, SessionFacts,
    SyncContext, SyncFolder, SyncStrategy, sync_folder,
};
use mrv_testkit::TempDataDir;
use mrv_types::{AccountId, AuthMethod, FolderFlags, MessageFlags, Security};

const USER: &str = "alice@mrv.test";
const PASSWORD: &str = "alice-local-test-password";
const DOVECOT: (&str, u16) = ("127.0.0.1", 10993);
const MESSAGES: u32 = 2_000;

struct RealConnector {
    endpoint: Endpoint,
    tls: TlsPolicy,
    facts: SessionFacts,
}

#[async_trait::async_trait]
impl Connector for RealConnector {
    async fn open(&self) -> Result<ImapConnection, ImapError> {
        let mut conn = ImapConnection::connect(&TcpDialer, &self.endpoint, self.tls).await?;
        let login = Login {
            username: USER,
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

/// The Dovecot container's name, for `doveadm`.
fn container() -> String {
    let out = Command::new("docker")
        .args(["ps", "--format", "{{.Names}}"])
        .output()
        .unwrap();
    String::from_utf8_lossy(&out.stdout)
        .lines()
        .find(|name| name.contains("dovecot"))
        .unwrap()
        .to_owned()
}

fn doveadm(args: &[&str]) -> String {
    let container = container();
    let mut command = Command::new("docker");
    command.args(["exec", &container, "doveadm"]).args(args);
    let out = command.output().unwrap();
    assert!(
        out.status.success(),
        "doveadm {args:?}: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8_lossy(&out.stdout).into_owned()
}

/// `doveadm save`: one message appended to INBOX, read from stdin.
fn doveadm_save(raw: &str) {
    use std::io::Write;
    let container = container();
    let mut child = Command::new("docker")
        .args([
            "exec", "-i", &container, "doveadm", "save", "-u", USER, "-m", "INBOX",
        ])
        .stdin(std::process::Stdio::piped())
        .spawn()
        .unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(raw.as_bytes())
        .unwrap();
    assert!(child.wait().unwrap().success(), "doveadm save failed");
}

/// UID → flags as `doveadm fetch` reports them.
fn server_flags() -> BTreeMap<u32, MessageFlags> {
    let text = doveadm(&["fetch", "-u", USER, "uid flags", "mailbox", "INBOX", "all"]);
    let mut view = BTreeMap::new();
    let mut uid = None;
    for line in text.lines() {
        if let Some(value) = line.strip_prefix("uid: ") {
            uid = value.trim().parse().ok();
        } else if let Some(value) = line.strip_prefix("flags: ") {
            let mut bits = MessageFlags::empty();
            for flag in value.split_whitespace() {
                match flag.to_ascii_lowercase().as_str() {
                    "\\seen" => bits |= MessageFlags::READ,
                    "\\flagged" => bits |= MessageFlags::MARKED,
                    "\\answered" => bits |= MessageFlags::REPLIED,
                    "\\deleted" => bits |= MessageFlags::IMAP_DELETED,
                    _ => {}
                }
            }
            if let Some(uid) = uid.take() {
                view.insert(uid, bits);
            }
        }
    }
    view
}

async fn pinned_connector() -> RealConnector {
    let endpoint = Endpoint::new(DOVECOT.0, DOVECOT.1, Security::Tls);
    let refused = ImapConnection::connect(&TcpDialer, &endpoint, TlsPolicy::Verify)
        .await
        .err()
        .unwrap();
    let ImapError::Tls(TlsError::Cert(problem)) = refused else {
        panic!("Dovecot isn't reachable or accepted unpinned: {refused:?}")
    };
    RealConnector {
        endpoint,
        tls: TlsPolicy::Pinned {
            sha256: problem.sha256,
        },
        facts: SessionFacts::new(),
    }
}

async fn local_flags(store: &Store, folder: &SyncFolder) -> BTreeMap<u32, MessageFlags> {
    let id = folder.id;
    store
        .readers()
        .read(move |c| {
            let mut stmt = c.prepare(
                "SELECT l.remote_uid, m.flags FROM messages m JOIN message_locations l ON l.message_id = m.id
                 WHERE l.folder_id = ?1 ORDER BY l.remote_uid",
            )?;
            let rows = stmt.query_map([id.0], |r| Ok((r.get::<_, u32>(0)?, r.get::<_, u32>(1)?)))?;
            Ok(rows
                .map(|r| r.map(|(uid, bits)| (uid, MessageFlags::from_bits_retain(bits) & MessageFlags::IMAP_SYNCED)))
                .collect::<Result<BTreeMap<_, _>, _>>()?)
        })
        .await
        .unwrap()
}

const ALICE: NewAccount<'static> = NewAccount {
    kind: AccountKind::Imap,
    display_name: "alice",
    email: Some(USER),
    created_at: 0,
};

fn inbox_of(account: AccountId) -> NewRemoteFolder<'static> {
    NewRemoteFolder {
        account_id: account,
        parent_id: None,
        name: "INBOX",
        remote_path: "INBOX",
        delimiter: Some('/'),
        flags: FolderFlags::INBOX,
        subscribed: true,
    }
}

/// `(added, vanished, flags_changed)`.
fn counts(stats: &FolderSyncStats) -> (u64, u64, u64) {
    (stats.added, stats.vanished, stats.flags_changed)
}

/// Fills alice's INBOX with [`MESSAGES`] messages.
fn load_corpus() {
    let loaded = Command::new("tools/docker/load-corpus.sh")
        .args(["--messages", &MESSAGES.to_string()])
        .current_dir(concat!(env!("CARGO_MANIFEST_DIR"), "/../.."))
        .status()
        .unwrap();
    assert!(loaded.success(), "load-corpus.sh failed");
}

/// A backend on Dovecot and a fresh store with alice's INBOX row.
async fn open_synced_store() -> (ImapBackend, TempDataDir, Arc<Store>, SyncFolder) {
    let connector = pinned_connector().await;
    let facts = connector.facts.clone();
    let backend = ImapBackend::new(
        ImapPool::new(connector, PoolLimits::default()),
        facts,
        FolderRules::default(),
    );
    let dir = TempDataDir::new();
    let store = Arc::new(Store::open(&dir.path().join("mrvmail.sqlite"), "test").unwrap());
    let folder = store
        .writer()
        .write(|tx| {
            let account = insert_account(tx, &ALICE)?;
            let id = insert_remote_folder(tx, &inbox_of(account))?;
            Ok(SyncFolder {
                id,
                account,
                path: "INBOX".into(),
            })
        })
        .await
        .unwrap();
    (backend, dir, store, folder)
}

/// Another client: ten read, five deleted and expunged, one new message,
/// addressed from `first`, the lowest UID the store holds.
fn other_client_changes(first: u32) {
    let read = format!("{first}:{}", first + 9);
    let gone = format!("{}:{}", first + 10, first + 14);
    doveadm(&[
        "flags", "add", "-u", USER, "\\Seen", "mailbox", "INBOX", "uid", &read,
    ]);
    doveadm(&[
        "flags",
        "add",
        "-u",
        USER,
        "\\Deleted",
        "mailbox",
        "INBOX",
        "uid",
        &gone,
    ]);
    doveadm(&["expunge", "-u", USER, "mailbox", "INBOX", "uid", &gone]);
    doveadm_save(
        "From: new@mrv.test\r\nSubject: appended\r\nMessage-ID: <appended@mrv.test>\r\n\r\nhello\r\n",
    );
}

// ANCHOR: real_message_sync
#[tokio::test]
async fn dovecot_sync_converges_after_flags_expunges_and_appends() {
    load_corpus();
    let (backend, _dir, store, folder) = open_synced_store().await;
    let prepare = PrepareContext::default();
    let mut sizes = AdaptiveSize::headers();
    let mut cx = SyncContext {
        events: &NoSyncEvents,
        prepare: &prepare,
        sizes: &mut sizes,
    };

    let first = sync_folder(&backend, &store, &folder, &mut cx)
        .await
        .unwrap();
    assert_eq!(
        (first.strategy, first.added),
        (SyncStrategy::Initial, u64::from(MESSAGES))
    );
    assert_eq!(local_flags(&store, &folder).await, server_flags());

    // Dovecot keeps UIDNEXT growing across reloads, so address real UIDs.
    let lowest = local_flags(&store, &folder).await;
    other_client_changes(*lowest.keys().next().unwrap());

    let second = sync_folder(&backend, &store, &folder, &mut cx)
        .await
        .unwrap();
    assert_eq!(
        second.strategy,
        SyncStrategy::Qresync,
        "Dovecot 2.4 has QRESYNC"
    );
    assert_eq!(counts(&second), (1, 5, 10));
    assert_eq!(local_flags(&store, &folder).await, server_flags());
    let again = sync_folder(&backend, &store, &folder, &mut cx)
        .await
        .unwrap();
    assert_eq!(counts(&again), (0, 0, 0));
}
// ANCHOR_END: real_message_sync
