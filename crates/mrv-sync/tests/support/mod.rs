//! A folder on the fake IMAP server and a store to sync it into, through
//! the crate's public API, for the integration tests in this folder.
#![allow(dead_code, unused_imports, clippy::unwrap_used)]

mod jobs;
mod recorder;
pub use jobs::prefetch;
pub use recorder::{Ingested, Recorder, supervise, supervise_with, until, until_idling};

use std::collections::BTreeMap;
use std::net::SocketAddr;
use std::sync::Arc;

use mrv_imap::{
    AccountImapSettings, Connector, Credential, Endpoint, ImapConnection, ImapError, ImapPool,
    Login, PoolLimits,
};
use mrv_mailbox::PrepareContext;
use mrv_net::TlsPolicy;
use mrv_net::testing::MapDialer;
use mrv_store::{
    AccountKind, NewAccount, NewRemoteFolder, Store, insert_account, insert_remote_folder,
};
use mrv_sync::{
    AdaptiveSize, FolderRules, FolderSyncStats, ImapBackend, NoSyncEvents, SessionFacts,
    SyncContext, SyncError, SyncFolder, sync_folder,
};
use mrv_testkit::fake_imap::model::{FakeMailbox, FakeMessage};
use mrv_testkit::fake_imap::{FakeImap, Faults, SharedDaemon};
use mrv_testkit::{DEFAULT_CERT_NAMES, FakeCert, FakeServer, TempDataDir};
use mrv_types::{AuthMethod, FolderFlags, MessageFlags, Security};

/// Signs in to the fake server as the account connector does.
pub struct TestConnector {
    pub addr: SocketAddr,
    pub facts: SessionFacts,
}

#[async_trait::async_trait]
impl Connector for TestConnector {
    async fn open(&self) -> Result<ImapConnection, ImapError> {
        let mut conn = connect(self.addr).await?;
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

/// A signed-in connection to the fake server at `addr`.
pub async fn connect(addr: SocketAddr) -> Result<ImapConnection, ImapError> {
    let dialer = MapDialer::new().route("localhost", 143, addr);
    let endpoint = Endpoint::new("localhost", 143, Security::None);
    let mut conn = ImapConnection::connect(&dialer, &endpoint, TlsPolicy::Verify).await?;
    let login = Login {
        username: "user",
        auth: AuthMethod::Password,
        credential: Credential::Password("password"),
    };
    conn.authenticate(&login).await?;
    Ok(conn)
}

/// A plain message numbered `n`, with `lines` body lines.
pub fn message(n: u32, lines: usize) -> FakeMessage {
    let mut raw = format!(
        "From: a{n}@example.org\r\nTo: bob@example.org\r\nSubject: Message {n}\r\n\
         Date: Mon, 0{} Jan 2024 10:00:00 +0000\r\nMessage-ID: <m{n}@example.org>\r\n\r\n",
        (n % 9) + 1
    );
    for _ in 0..lines {
        raw.push_str("The quick brown fox jumps over the lazy dog, again and again.\r\n");
    }
    FakeMessage::new(raw)
}

pub struct Rig {
    pub server: FakeServer,
    pub data_dir: TempDataDir,
    pub store: Arc<Store>,
    pub folder: SyncFolder,
    pub backend: Arc<ImapBackend>,
    pub daemon: SharedDaemon,
    pub faults: Faults,
    pub sizes: AdaptiveSize,
}

impl Rig {
    /// Starts `options` with `messages` in INBOX and a store holding the
    /// account and the folder, not yet synced.
    pub async fn start(mut options: FakeImap, messages: Vec<FakeMessage>) -> Self {
        // One certificate for every server: making one is the slow part of a start.
        static CERT: std::sync::OnceLock<FakeCert> = std::sync::OnceLock::new();
        let cert = CERT.get_or_init(|| FakeCert::self_signed(&DEFAULT_CERT_NAMES).unwrap());
        options.cert = Some(cert.clone());
        let daemon = options.daemon.clone();
        let faults = options.faults.clone();
        fill_inbox(&daemon, messages);
        let server = options.start().await.unwrap();
        let connector = TestConnector {
            addr: server.addr(),
            facts: SessionFacts::new(),
        };
        let facts = connector.facts.clone();
        let pool = ImapPool::new(connector, PoolLimits::default());
        let backend = Arc::new(ImapBackend::new(pool, facts, FolderRules::default()));
        let (data_dir, store, folder) = fresh_store().await;
        Self {
            server,
            data_dir,
            store,
            folder,
            backend,
            daemon,
            faults,
            sizes: AdaptiveSize::headers(),
        }
    }

    /// One `sync_folder`: initial the first time, the planner's choice after.
    pub async fn sync(&mut self) -> Result<FolderSyncStats, SyncError> {
        let prepare = PrepareContext::default();
        let mut cx = SyncContext {
            events: &NoSyncEvents,
            prepare: &prepare,
            sizes: &mut self.sizes,
        };
        sync_folder(self.backend.as_ref(), &self.store, &self.folder, &mut cx).await
    }

    pub fn on_server(&self, edit: impl FnOnce(&mut FakeMailbox)) {
        let mut daemon = self.daemon.lock().unwrap();
        edit(daemon.mailbox_mut("INBOX").unwrap());
    }

    /// UID → (server-owned flag bits, keywords) as stored.
    pub async fn local_view(&self) -> BTreeMap<u32, (MessageFlags, Vec<String>)> {
        let folder = self.folder.id;
        self.store
            .readers()
            .read(move |c| {
                let mut stmt = c.prepare(
                    "SELECT l.remote_uid, m.flags, m.id FROM messages m
                     JOIN message_locations l ON l.message_id = m.id
                     WHERE l.folder_id = ?1 ORDER BY l.remote_uid",
                )?;
                let rows = stmt
                    .query_map([folder.0], |r| Ok((r.get::<_, u32>(0)?, r.get::<_, u32>(1)?, r.get::<_, i64>(2)?)))?
                    .collect::<Result<Vec<_>, _>>()?;
                let mut tags = c.prepare(
                    "SELECT t.key FROM tags t JOIN message_tags mt ON mt.tag_id = t.id WHERE mt.message_id = ?1 ORDER BY t.key",
                )?;
                let mut view = BTreeMap::new();
                for (uid, flags, id) in rows {
                    let keywords = tags
                        .query_map([id], |r| r.get::<_, String>(0))?
                        .collect::<Result<Vec<_>, _>>()?;
                    let bits = MessageFlags::from_bits_retain(flags) & MessageFlags::IMAP_SYNCED;
                    view.insert(uid, (bits, keywords));
                }
                Ok(view)
            })
            .await
            .unwrap()
    }

    /// UID → (flag bits, keywords) as the server has them.
    pub fn server_view(&self) -> BTreeMap<u32, (MessageFlags, Vec<String>)> {
        let daemon = self.daemon.lock().unwrap();
        let inbox = daemon.mailbox("INBOX").unwrap();
        inbox
            .messages
            .iter()
            .map(|m| {
                let mut bits = MessageFlags::empty();
                let mut keywords = Vec::new();
                for flag in &m.flags {
                    match flag.to_ascii_lowercase().as_str() {
                        "\\seen" => bits |= MessageFlags::READ,
                        "\\answered" => bits |= MessageFlags::REPLIED,
                        "\\flagged" => bits |= MessageFlags::MARKED,
                        "\\deleted" => bits |= MessageFlags::IMAP_DELETED,
                        "$forwarded" => bits |= MessageFlags::FORWARDED,
                        "$mdnsent" => bits |= MessageFlags::MDN_REPORT_SENT,
                        "\\draft" | "\\recent" => {}
                        _ => keywords.push(flag.clone()),
                    }
                }
                keywords.sort();
                (m.uid, (bits, keywords))
            })
            .collect()
    }

    /// `(messages, locations)` in the store.
    pub async fn counts(&self) -> (i64, i64) {
        self.store
            .readers()
            .read(|c| {
                let messages = c.query_row("SELECT count(*) FROM messages", [], |r| r.get(0))?;
                let locations =
                    c.query_row("SELECT count(*) FROM message_locations", [], |r| r.get(0))?;
                Ok((messages, locations))
            })
            .await
            .unwrap()
    }
}

/// Puts `messages` in the fake server's INBOX before it starts.
fn fill_inbox(daemon: &SharedDaemon, messages: Vec<FakeMessage>) {
    let mut daemon = daemon.lock().unwrap();
    let inbox = daemon.mailbox_mut("INBOX").unwrap();
    for message in messages {
        inbox.add_message(message);
    }
}

/// A data dir and store holding one IMAP account and its INBOX row.
async fn fresh_store() -> (TempDataDir, Arc<Store>, SyncFolder) {
    let data_dir = TempDataDir::new();
    let store = Arc::new(Store::open(&data_dir.path().join("mrvmail.sqlite"), "test").unwrap());
    let folder = store
        .writer()
        .write(|tx| {
            let account = NewAccount {
                kind: AccountKind::Imap,
                display_name: "alice",
                email: Some("alice@example.org"),
                created_at: 0,
            };
            let account = insert_account(tx, &account)?;
            let inbox = NewRemoteFolder {
                account_id: account,
                parent_id: None,
                name: "INBOX",
                remote_path: "INBOX",
                delimiter: Some('/'),
                flags: FolderFlags::INBOX,
                subscribed: true,
            };
            let id = insert_remote_folder(tx, &inbox)?;
            Ok(SyncFolder {
                id,
                account,
                path: "INBOX".into(),
            })
        })
        .await
        .unwrap();
    (data_dir, store, folder)
}
