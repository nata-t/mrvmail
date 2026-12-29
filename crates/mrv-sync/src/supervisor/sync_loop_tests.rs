//! `sync_folder` picks and runs the right strategy over a folder's life,
//! `sync_account` walks the folders in order, and progress is throttled.
use std::sync::Arc;
use std::sync::Mutex;
use std::time::Duration;

use mrv_mailbox::{MailboxEvents, PrepareContext};
use mrv_testkit::fake_imap::{FakeImap, Profile};
use mrv_types::{
    AccountId, AccountStatus, AdaptiveSize, FolderId, MessageId, SyncProgress, SyncStage,
};

use super::*;
use crate::folder_sync::sync_rig::{Rig, message};
use crate::{SyncContext, SyncEvents, SyncStrategy, sync_folder};

async fn run_folder(rig: &Rig) -> crate::FolderSyncStats {
    let prepare = PrepareContext::default();
    let mut sizes = AdaptiveSize::headers();
    let mut cx = SyncContext {
        events: &rig.events,
        prepare: &prepare,
        sizes: &mut sizes,
    };
    sync_folder(rig.backend.as_ref(), &rig.store, &rig.folder, &mut cx)
        .await
        .unwrap()
}

// A folder's life: initial, then QRESYNC, then a reset after the server
// recreates it.
#[tokio::test]
async fn sync_folder_follows_the_strategy_table_over_time() {
    let rig = Rig::synced(FakeImap::profile(Profile::ModernDovecot), 0).await;
    let folder = rig.folder.id;
    rig.store
        .writer()
        .write(move |tx| mrv_store::clear_sync_state(tx, folder))
        .await
        .unwrap();
    rig.on_server(|inbox| {
        for n in 1..=4 {
            inbox.add_message(message(n));
        }
    });
    let first = run_folder(&rig).await;
    assert_eq!((first.strategy, first.added), (SyncStrategy::Initial, 4));
    rig.on_server(|inbox| {
        inbox.remove_uids(&[2]);
        inbox.add_message(message(5));
    });
    let second = run_folder(&rig).await;
    assert_eq!(
        (second.strategy, second.added, second.vanished),
        (SyncStrategy::Qresync, 1, 1)
    );
    rig.on_server(|inbox| {
        inbox.uid_validity += 1;
    });
    let third = run_folder(&rig).await;
    assert!(third.reset);
    assert_eq!(third.strategy, SyncStrategy::Initial);
    assert_eq!(rig.message_count().await, 4);
}

#[tokio::test]
async fn sync_account_refreshes_folders_then_syncs_each_and_reports() {
    let rig = Rig::synced(FakeImap::profile(Profile::ModernDovecot), 3).await;
    rig.on_server(|inbox| {
        inbox.add_message(message(4));
    });
    let current = Mutex::new(Vec::new());
    let note = |path: Option<&str>| current.lock().unwrap().push(path.map(str::to_owned));
    let mut sizes = AdaptiveSize::headers();
    let mut pass = SyncPass {
        store: &rig.store,
        account: rig.folder.account,
        events: &rig.events,
        sizes: &mut sizes,
        current: &note,
    };
    let report = sync_account(rig.backend.as_ref(), &mut pass).await.unwrap();
    assert!(report.failed.is_empty(), "{report:?}");
    let inbox = report
        .folders
        .iter()
        .find(|(id, _)| *id == rig.folder.id)
        .unwrap();
    assert_eq!(
        (inbox.1.strategy, inbox.1.added),
        (SyncStrategy::Qresync, 1)
    );
    let seen = current.lock().unwrap().clone();
    assert_eq!(seen.first().unwrap().as_deref(), Some("INBOX"));
    assert_eq!(seen.last().unwrap(), &None);
}

/// Counts the progress events it is handed.
#[derive(Default)]
struct Counting(Mutex<Vec<SyncProgress>>);

impl MailboxEvents for Counting {
    fn messages_ingested(&self, _ids: &[MessageId]) {}

    fn folder_counts_changed(&self, _folder_ids: &[FolderId]) {}
}

impl SyncEvents for Counting {
    fn folder_tree_changed(&self, _account: AccountId) {}

    fn account_status_changed(&self, _: AccountId, _: AccountStatus, _: Option<&str>) {}

    fn sync_progress(&self, progress: SyncProgress) {
        self.0.lock().unwrap().push(progress);
    }

    fn message_body_ready(&self, _id: MessageId) {}

    fn as_mailbox_events(&self) -> &dyn MailboxEvents {
        self
    }
}

#[test]
fn progress_is_thinned_to_ten_a_second_but_the_last_one_passes() {
    let counting = Arc::new(Counting::default());
    let throttled = ThrottledEvents::new(Arc::clone(&counting) as Arc<dyn SyncEvents>);
    let report = |done| SyncProgress {
        account: AccountId(1),
        folder: FolderId(1),
        stage: SyncStage::Headers,
        done,
        total: 100,
    };
    for done in 1..=50 {
        throttled.sync_progress(report(done));
    }
    throttled.sync_progress(report(100));
    let seen = counting.0.lock().unwrap().clone();
    assert_eq!(
        seen.first().map(|p| p.done),
        Some(1),
        "the first goes through"
    );
    assert_eq!(
        seen.last().map(|p| p.done),
        Some(100),
        "the finish goes through"
    );
    assert!(
        seen.len() <= 3,
        "{} events in well under 100 ms",
        seen.len()
    );
    std::thread::sleep(PROGRESS_EVERY + Duration::from_millis(5));
    throttled.sync_progress(report(60));
    assert_eq!(counting.0.lock().unwrap().last().map(|p| p.done), Some(60));
}
