//! The message sync scenarios (9.10.4): B8, the first header sync of a
//! 50k-message Inbox on the local Dovecot, and B9, the sync that follows
//! when nothing changed (QRESYNC). `mrv-bench imap-sync` times both once
//! for the report; the Criterion bench runs them in small on the fake server.
use std::sync::Arc;
use std::time::Instant;

use mrv_imap::{Connector, ImapPool, PoolLimits};
use mrv_mailbox::PrepareContext;
use mrv_store::{
    AccountKind, NewAccount, NewRemoteFolder, Store, insert_account, insert_remote_folder,
};
use mrv_sync::{
    AdaptiveSize, FolderRules, FolderSyncStats, ImapBackend, NoSyncEvents, SessionFacts,
    SyncContext, SyncFolder, sync_folder,
};
use mrv_testkit::fake_imap::model::FakeMessage;
use mrv_testkit::fake_imap::{FakeImap, Profile};
use mrv_types::{AccountId, FolderFlags};
use serde::{Deserialize, Serialize};

use crate::folder_refresh::{dovecot_connector, plain_connector};

/// How many unchanged syncs `timed_dovecot_sync` runs for B9's median.
pub const NOOP_RUNS: usize = 20;

/// One timed header sync and the unchanged syncs after it.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct SyncTiming {
    /// Messages the first sync fetched.
    pub messages: u64,
    /// B8: the first header sync, in seconds.
    pub first_s: f64,
    /// B9: the median of [`NOOP_RUNS`] syncs with nothing changed, in milliseconds.
    pub noop_ms: f64,
}

/// A store with one account and its INBOX, and the backend to sync it from.
pub struct SyncRig {
    _dir: tempfile::TempDir,
    pub store: Arc<Store>,
    pub folder: SyncFolder,
    /// Shared, so a supervisor can hold it too (B10).
    pub backend: Arc<ImapBackend>,
    sizes: AdaptiveSize,
}

impl SyncRig {
    /// A fresh store for `connector`'s INBOX, not yet synced.
    ///
    /// # Errors
    ///
    /// If the store can't be made.
    pub async fn new(
        connector: impl Connector + 'static,
        facts: SessionFacts,
    ) -> anyhow::Result<Self> {
        let pool = ImapPool::new(connector, PoolLimits::default());
        let backend = Arc::new(ImapBackend::new(pool, facts, FolderRules::default()));
        let dir = tempfile::tempdir()?;
        let store = Arc::new(Store::open(&dir.path().join("db.sqlite"), "bench")?);
        let folder = store
            .writer()
            .write(|tx| {
                let account = insert_account(tx, &NEW_ACCOUNT)?;
                let id = insert_remote_folder(tx, &inbox_of(account))?;
                Ok(SyncFolder {
                    id,
                    account,
                    path: "INBOX".into(),
                })
            })
            .await?;
        Ok(Self {
            _dir: dir,
            store,
            folder,
            backend,
            sizes: AdaptiveSize::headers(),
        })
    }

    // ANCHOR: rig_sync
    /// One `sync_folder`: initial the first time, the planner's choice after.
    ///
    /// # Errors
    ///
    /// Server and store errors as they happen.
    pub async fn sync(&mut self) -> anyhow::Result<FolderSyncStats> {
        let prepare = PrepareContext::default();
        let mut cx = SyncContext {
            events: &NoSyncEvents,
            prepare: &prepare,
            sizes: &mut self.sizes,
        };
        Ok(sync_folder(&*self.backend, &self.store, &self.folder, &mut cx).await?)
    }
    // ANCHOR_END: rig_sync
}

const NEW_ACCOUNT: NewAccount<'static> = NewAccount {
    kind: AccountKind::Imap,
    display_name: "bench",
    email: None,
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

/// A rig on the local Dovecot (`just dovecot-up`, filled by
/// `tools/docker/load-corpus.sh`).
///
/// # Errors
///
/// If Dovecot isn't reachable.
pub async fn dovecot_rig() -> anyhow::Result<SyncRig> {
    let connector = dovecot_connector().await?;
    let facts = connector.facts.clone();
    SyncRig::new(connector, facts).await
}

/// A rig on a fake `ModernDovecot` (QRESYNC) holding `messages` plain
/// messages in INBOX, for the Criterion bench.
///
/// # Errors
///
/// If the server can't start.
pub async fn fake_rig(messages: u32) -> anyhow::Result<(mrv_testkit::FakeServer, SyncRig)> {
    let options = FakeImap::profile(Profile::ModernDovecot);
    {
        let mut daemon = options
            .daemon
            .lock()
            .map_err(|_| anyhow::anyhow!("the fake server's model is poisoned"))?;
        let inbox = daemon
            .mailbox_mut("INBOX")
            .ok_or_else(|| anyhow::anyhow!("the fake server has no INBOX"))?;
        for n in 0..messages {
            inbox.add_message(FakeMessage::new(format!(
                "From: a{n}@example.org\r\nTo: bob@example.org\r\nSubject: Message {n}\r\n\
                 Date: Mon, 01 Jan 2024 10:00:00 +0000\r\nMessage-ID: <m{n}@example.org>\r\n\r\nHello.\r\n"
            )));
        }
    }
    let server = options.start().await?;
    let connector = plain_connector(server.addr());
    let facts = connector.facts.clone();
    Ok((server, SyncRig::new(connector, facts).await?))
}

// ANCHOR: timed_dovecot_sync
/// B8 and B9 on the local Dovecot: the first header sync of INBOX timed
/// once, then [`NOOP_RUNS`] syncs with nothing changed and their median.
///
/// # Errors
///
/// If Dovecot isn't reachable or a sync fails.
pub async fn timed_dovecot_sync() -> anyhow::Result<SyncTiming> {
    let mut rig = dovecot_rig().await?;
    let start = Instant::now();
    let first = rig.sync().await?;
    let first_s = start.elapsed().as_secs_f64();
    let mut noops = Vec::with_capacity(NOOP_RUNS);
    for _ in 0..NOOP_RUNS {
        let start = Instant::now();
        let stats = rig.sync().await?;
        anyhow::ensure!(
            (stats.added, stats.vanished, stats.flags_changed) == (0, 0, 0),
            "the unchanged sync changed something: {stats:?}"
        );
        noops.push(start.elapsed().as_secs_f64() * 1000.0);
    }
    noops.sort_by(f64::total_cmp);
    Ok(SyncTiming {
        messages: first.added,
        first_s,
        noop_ms: noops[NOOP_RUNS / 2],
    })
}
// ANCHOR_END: timed_dovecot_sync
