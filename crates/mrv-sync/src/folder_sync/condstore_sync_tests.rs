//! CONDSTORE-only sync (`Profile::Dovecot` plus ENABLE and CONDSTORE):
//! `test_syncChanges.js`, `test_imapFlagChange.js`, new mail, the
//! expunge test and a BAD to CHANGEDSINCE.
use mrv_imap::ImapError;
use mrv_testkit::fake_imap::extensions::{CondStore, Enable};
use mrv_testkit::fake_imap::{FakeImap, Profile};
use mrv_types::{FlagUpdate, MessageFlags, RemoteFolder, SelectInfo, SelectMode, UidSet};

use super::sync_rig::{Rig, message};
use crate::{BackendError, FolderStatus, ImapBackend, MailBackend, condstore_sync};

fn condstore<'a>(
    backend: &'a dyn crate::MailBackend,
    store: &'a std::sync::Arc<mrv_store::Store>,
    folder: &'a crate::SyncFolder,
    cx: &'a mut crate::SyncContext<'_>,
) -> futures_util::future::BoxFuture<'a, Result<crate::IncrementalReport, crate::SyncError>> {
    Box::pin(condstore_sync(backend, store, folder, cx))
}

fn options() -> FakeImap {
    FakeImap::profile(Profile::Dovecot)
        .extension(Enable)
        .extension(CondStore)
}

#[tokio::test]
async fn an_unchanged_folder_stops_after_the_select() {
    let rig = Rig::synced(options(), 4).await;
    let report = rig.run(condstore).await.unwrap();
    assert_eq!(
        (report.vanished, report.flags_changed, report.added),
        (0, 0, 0)
    );
    assert!(!report.condstore_broken && report.uid_validity_changed.is_none());
}

// test_imapFlagChange.js: $Forwarded, \Seen, \Answered and a keyword, set
// and cleared on the server, each visible after a sync.
#[tokio::test]
async fn changed_flags_arrive_by_changedsince() {
    let rig = Rig::synced(options(), 4).await;
    rig.on_server(|inbox| {
        let modseq = inbox.bump_modseq();
        let second = inbox.messages.iter_mut().find(|m| m.uid == 2).unwrap();
        for flag in ["$Forwarded", "\\Seen", "\\Answered", "randomtag"] {
            second.set_flag(flag);
        }
        second.modseq = modseq;
    });
    let report = rig.run(condstore).await.unwrap();
    assert_eq!(report.flags_changed, 1);
    let (flags, tags) = rig.flags_of(2).await;
    assert_eq!(
        flags,
        MessageFlags::FORWARDED | MessageFlags::READ | MessageFlags::REPLIED
    );
    assert_eq!(tags, vec!["randomtag"]);
    rig.on_server(|inbox| {
        let modseq = inbox.bump_modseq();
        let second = inbox.messages.iter_mut().find(|m| m.uid == 2).unwrap();
        second.clear_flag("$Forwarded");
        second.clear_flag("randomtag");
        second.modseq = modseq;
    });
    rig.run(condstore).await.unwrap();
    let (flags, tags) = rig.flags_of(2).await;
    assert_eq!(flags, MessageFlags::READ | MessageFlags::REPLIED);
    assert_eq!(tags, Vec::<String>::new());
}

// test_syncChanges.js: the only message is deleted and expunged elsewhere;
// after the sync the folder is empty.
#[tokio::test]
async fn an_expunge_is_found_by_the_count_and_the_uid_search() {
    let rig = Rig::synced(options(), 1).await;
    rig.on_server(|inbox| {
        inbox.messages[0].set_flag("\\Deleted");
        inbox.expunge();
    });
    let report = rig.run(condstore).await.unwrap();
    assert_eq!(report.vanished, 1);
    assert_eq!(rig.uids().await, "");
    assert_eq!(rig.message_count().await, 0);
}

#[tokio::test]
async fn new_mail_comes_from_above_the_highest_uid_and_expunges_alongside() {
    let rig = Rig::synced(options(), 5).await;
    rig.on_server(|inbox| {
        inbox.remove_uids(&[2, 4]);
        inbox.add_message(message(6));
        inbox.add_message(message(7));
    });
    let report = rig.run(condstore).await.unwrap();
    assert_eq!((report.added, report.vanished), (2, 2));
    assert_eq!(rig.uids().await, "1,3,5:7");
    let again = rig.run(condstore).await.unwrap();
    assert_eq!(
        (again.added, again.vanished, again.flags_changed),
        (0, 0, 0)
    );
}

/// A server that answers `BAD` to every `CHANGEDSINCE` fetch, as one with
/// a broken CONDSTORE would.
struct RefusesChangedSince<'a>(&'a ImapBackend);

#[async_trait::async_trait]
impl MailBackend for RefusesChangedSince<'_> {
    async fn list_folders(&self) -> Result<Vec<RemoteFolder>, BackendError> {
        self.0.list_folders().await
    }

    async fn folder_status(&self, path: &str) -> Result<FolderStatus, BackendError> {
        self.0.folder_status(path).await
    }

    async fn select(&self, path: &str, mode: SelectMode) -> Result<SelectInfo, BackendError> {
        self.0.select(path, mode).await
    }

    async fn fetch_flags(
        &self,
        _path: &str,
        _uids: &UidSet,
        _changed_since: Option<u64>,
    ) -> Result<Vec<FlagUpdate>, BackendError> {
        Err(BackendError::Imap(ImapError::Bad {
            text: "CHANGEDSINCE not supported".into(),
        }))
    }
}

#[tokio::test]
async fn a_bad_to_changedsince_marks_the_folder_broken() {
    let rig = Rig::synced(options(), 3).await;
    rig.on_server(|inbox| {
        inbox.add_message(message(4));
    });
    let refusing = RefusesChangedSince(rig.backend.as_ref());
    let report = rig.run_with(&refusing, condstore).await.unwrap();
    assert!(report.condstore_broken);
    assert!(rig.condstore_broken().await);
    assert_eq!(rig.uids().await, "1:3", "the plain path fetches the rest");
}
