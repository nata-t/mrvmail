//! A folder synced once against the fake server, with server-side edits
//! and store lookups, for the incremental strategy tests.
use std::sync::Arc;

use mrv_mailbox::PrepareContext;
use mrv_store::{Store, known_uids};
use mrv_testkit::fake_imap::model::{FakeMailbox, FakeMessage};
use mrv_testkit::fake_imap::{FakeImap, SharedDaemon};
use mrv_types::MessageFlags;

use super::initial_sync_tests::{Recorded, store_with_inbox};
use super::{IncrementalReport, SyncFolder};
use crate::imap_backend::tests::backend;
use crate::{AdaptiveSize, ImapBackend, SyncContext, SyncError, initial_sync};

pub(crate) fn message(n: u32) -> FakeMessage {
    FakeMessage::new(format!(
        "From: a{n}@example.org\r\nSubject: M{n}\r\nMessage-ID: <m{n}@example.org>\r\n\r\nbody {n}\r\n"
    ))
}

pub(crate) struct Rig {
    pub(crate) data_dir: mrv_testkit::TempDataDir,
    pub(crate) _server: mrv_testkit::FakeServer,
    pub(crate) store: Arc<Store>,
    pub(crate) folder: SyncFolder,
    pub(crate) backend: Arc<ImapBackend>,
    pub(crate) daemon: SharedDaemon,
    pub(crate) events: Recorded,
}

/// One incremental strategy, as the rig runs it.
pub(crate) type Strategy =
    for<'a, 'b> fn(
        &'a dyn crate::MailBackend,
        &'a Arc<Store>,
        &'a SyncFolder,
        &'a mut SyncContext<'b>,
    )
        -> futures_util::future::BoxFuture<'a, Result<IncrementalReport, SyncError>>;

impl Rig {
    /// A server built from `options` with `count` messages in INBOX, fully
    /// synced once.
    pub(crate) async fn synced(options: FakeImap, count: u32) -> Self {
        let daemon = options.daemon.clone();
        {
            let mut daemon = daemon.lock().unwrap();
            let inbox = daemon.mailbox_mut("INBOX").unwrap();
            for n in 1..=count {
                inbox.add_message(message(n));
            }
        }
        let (dir, store, folder) = store_with_inbox().await;
        let (server, backend) = backend(options).await;
        let rig = Self {
            data_dir: dir,
            _server: server,
            store,
            folder,
            backend: Arc::new(backend),
            daemon,
            events: Recorded::default(),
        };
        let prepare = PrepareContext::default();
        let mut sizes = AdaptiveSize::headers();
        let mut cx = SyncContext {
            events: &rig.events,
            prepare: &prepare,
            sizes: &mut sizes,
        };
        initial_sync(rig.backend.as_ref(), &rig.store, &rig.folder, &mut cx)
            .await
            .unwrap();
        rig
    }

    pub(crate) async fn run(&self, strategy: Strategy) -> Result<IncrementalReport, SyncError> {
        self.run_with(self.backend.as_ref(), strategy).await
    }

    /// The strategy over another backend, such as a misbehaving wrapper.
    pub(crate) async fn run_with(
        &self,
        backend: &dyn crate::MailBackend,
        strategy: Strategy,
    ) -> Result<IncrementalReport, SyncError> {
        let prepare = PrepareContext::default();
        let mut sizes = AdaptiveSize::headers();
        let mut cx = SyncContext {
            events: &self.events,
            prepare: &prepare,
            sizes: &mut sizes,
        };
        strategy(backend, &self.store, &self.folder, &mut cx).await
    }

    /// Server-side edits, as another client would make them.
    pub(crate) fn on_server(&self, edit: impl FnOnce(&mut FakeMailbox)) {
        let mut daemon = self.daemon.lock().unwrap();
        edit(daemon.mailbox_mut("INBOX").unwrap());
    }

    pub(crate) async fn uids(&self) -> String {
        let folder = self.folder.id;
        self.store
            .readers()
            .read(move |c| known_uids(c, folder))
            .await
            .unwrap()
            .to_sequence_set()
    }

    pub(crate) async fn flags_of(&self, uid: u32) -> (MessageFlags, Vec<String>) {
        let folder = self.folder.id;
        self.store
            .readers()
            .read(move |c| {
                let flags: u32 = c.query_row(
                    "SELECT m.flags FROM messages m JOIN message_locations l ON l.message_id = m.id
                     WHERE l.folder_id = ?1 AND l.remote_uid = ?2",
                    [folder.0, i64::from(uid)],
                    |r| r.get(0),
                )?;
                let mut stmt = c.prepare(
                    "SELECT t.key FROM tags t JOIN message_tags mt ON mt.tag_id = t.id
                     JOIN message_locations l ON l.message_id = mt.message_id
                     WHERE l.folder_id = ?1 AND l.remote_uid = ?2 ORDER BY t.key",
                )?;
                let tags = stmt
                    .query_map([folder.0, i64::from(uid)], |r| r.get(0))?
                    .collect::<Result<Vec<String>, _>>()?;
                Ok((MessageFlags::from_bits_retain(flags), tags))
            })
            .await
            .unwrap()
    }

    pub(crate) async fn message_count(&self) -> i64 {
        self.store
            .readers()
            .read(|c| Ok(c.query_row("SELECT count(*) FROM messages", [], |r| r.get(0))?))
            .await
            .unwrap()
    }

    pub(crate) async fn condstore_broken(&self) -> bool {
        let folder = self.folder.id;
        self.store
            .readers()
            .read(move |c| mrv_store::get_folder_property(c, folder, super::CONDSTORE_BROKEN))
            .await
            .unwrap()
            .is_some()
    }
}
