//! QRESYNC sync against the fake server: no change, flags, expunge, new
//! mail, all at once, and a UIDVALIDITY change.
use std::sync::Arc;

use mrv_mailbox::PrepareContext;
use mrv_store::{Store, get_sync_state, known_uids};
use mrv_testkit::fake_imap::model::FakeMessage;
use mrv_testkit::fake_imap::{FakeImap, Profile, SharedDaemon};
use mrv_types::MessageFlags;

use super::initial_sync_tests::{Recorded, store_with_inbox};
use super::*;
use crate::imap_backend::tests::backend;
use crate::{AdaptiveSize, ImapBackend, SyncContext, initial_sync, qresync_sync};

fn message(n: u32) -> FakeMessage {
    FakeMessage::new(format!(
        "From: a{n}@example.org\r\nSubject: M{n}\r\nMessage-ID: <m{n}@example.org>\r\n\r\nbody {n}\r\n"
    ))
}

pub(crate) struct Rig {
    pub(crate) _dir: mrv_testkit::TempDataDir,
    pub(crate) _server: mrv_testkit::FakeServer,
    pub(crate) store: Arc<Store>,
    pub(crate) folder: SyncFolder,
    pub(crate) backend: ImapBackend,
    pub(crate) daemon: SharedDaemon,
    pub(crate) events: Recorded,
}

impl Rig {
    /// A folder of `count` messages, fully synced once.
    pub(crate) async fn synced(profile: Profile, count: u32) -> Self {
        let options = FakeImap::profile(profile);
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
            _dir: dir,
            _server: server,
            store,
            folder,
            backend,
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
        initial_sync(&rig.backend, &rig.store, &rig.folder, &mut cx)
            .await
            .unwrap();
        rig
    }

    pub(crate) async fn qresync(&self) -> IncrementalReport {
        let prepare = PrepareContext::default();
        let mut sizes = AdaptiveSize::headers();
        let mut cx = SyncContext {
            events: &self.events,
            prepare: &prepare,
            sizes: &mut sizes,
        };
        qresync_sync(&self.backend, &self.store, &self.folder, &mut cx)
            .await
            .unwrap()
    }

    /// Server-side edits, as another client would make them.
    pub(crate) fn on_server(
        &self,
        edit: impl FnOnce(&mut mrv_testkit::fake_imap::model::FakeMailbox),
    ) {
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
}

#[tokio::test]
async fn nothing_changed_writes_nothing_but_the_sync_time() {
    let rig = Rig::synced(Profile::ModernDovecot, 6).await;
    let before = rig.message_count().await;
    let report = rig.qresync().await;
    assert_eq!(
        (report.vanished, report.flags_changed, report.added),
        (0, 0, 0)
    );
    assert_eq!(report.uid_validity_changed, None);
    assert_eq!(rig.message_count().await, before);
    let folder = rig.folder.id;
    let state = rig
        .store
        .readers()
        .read(move |c| get_sync_state(c, folder))
        .await
        .unwrap()
        .unwrap();
    assert!(state.last_sync_at.is_some());
}

// test_imapFlagChange.js on the QRESYNC path: a flag set elsewhere, a
// keyword added and removed, each visible after one sync.
#[tokio::test]
async fn flag_and_keyword_changes_come_through() {
    let rig = Rig::synced(Profile::ModernDovecot, 6).await;
    rig.on_server(|inbox| {
        let modseq = inbox.bump_modseq();
        let third = inbox.messages.iter_mut().find(|m| m.uid == 3).unwrap();
        third.set_flag("\\Seen");
        third.set_flag("$Forwarded");
        third.set_flag("randomtag");
        third.modseq = modseq;
    });
    let report = rig.qresync().await;
    assert_eq!(report.flags_changed, 1);
    let (flags, tags) = rig.flags_of(3).await;
    assert_eq!(flags, MessageFlags::READ | MessageFlags::FORWARDED);
    assert_eq!(tags, vec!["randomtag"]);
    rig.on_server(|inbox| {
        let modseq = inbox.bump_modseq();
        let third = inbox.messages.iter_mut().find(|m| m.uid == 3).unwrap();
        third.clear_flag("randomtag");
        third.clear_flag("\\Seen");
        third.modseq = modseq;
    });
    rig.qresync().await;
    let (flags, tags) = rig.flags_of(3).await;
    assert_eq!(flags, MessageFlags::FORWARDED);
    assert_eq!(tags, Vec::<String>::new());
}

// test_syncChanges.js: messages expunged elsewhere disappear here.
#[tokio::test]
async fn expunged_messages_are_removed() {
    let rig = Rig::synced(Profile::ModernDovecot, 6).await;
    rig.on_server(|inbox| {
        inbox.remove_uids(&[2, 5]);
    });
    let report = rig.qresync().await;
    assert_eq!(report.vanished, 2);
    assert_eq!(rig.uids().await, "1,3:4,6");
    assert_eq!(rig.message_count().await, 4);
}

#[tokio::test]
async fn new_mail_and_every_change_at_once() {
    let rig = Rig::synced(Profile::ModernDovecot, 6).await;
    rig.on_server(|inbox| {
        inbox.remove_uids(&[1]);
        let modseq = inbox.bump_modseq();
        let sixth = inbox.messages.iter_mut().find(|m| m.uid == 6).unwrap();
        sixth.set_flag("\\Flagged");
        sixth.modseq = modseq;
        inbox.add_message(message(7));
        inbox.add_message(message(8));
    });
    let report = rig.qresync().await;
    assert_eq!(
        (report.vanished, report.flags_changed, report.added),
        (1, 1, 2)
    );
    assert_eq!(rig.uids().await, "2:8");
    assert_eq!(rig.flags_of(6).await.0, MessageFlags::MARKED);
    assert_eq!(rig.message_count().await, 7);
    let again = rig.qresync().await;
    assert_eq!(
        (again.vanished, again.flags_changed, again.added),
        (0, 0, 0)
    );
}

#[tokio::test]
async fn a_new_uidvalidity_is_reported_and_nothing_is_touched() {
    let rig = Rig::synced(Profile::ModernDovecot, 3).await;
    rig.on_server(|inbox| {
        inbox.uid_validity += 1;
        inbox.remove_uids(&[1]);
    });
    let report = rig.qresync().await;
    assert!(report.uid_validity_changed.is_some());
    assert_eq!(rig.uids().await, "1:3", "the reset (9.6) does the rest");
}
