//! Port of `TB/mailnews/imap/test/unit/test_imapBiff.js` for the poll loop
//! (10.2.3): a periodic check finds new mail in a folder that isn't
//! selected; a message read elsewhere plus new mail end with the right
//! counts after one check; a folder with no change isn't synced; and with
//! `sync.use_status` off every folder is.
#![allow(clippy::unwrap_used)]

mod support;

use mrv_sync::{
    AccountSyncReport, AdaptiveSize, LocalFolder, NoSyncEvents, PollSettings, PollTargetInput,
    PollTick, SyncPass, poll_account,
};
use mrv_testkit::fake_imap::FakeImap;
use mrv_types::FolderId;
use support::{Rig, message};

async fn poll(rig: &Rig, settings: &PollSettings) -> AccountSyncReport {
    let mut sizes = AdaptiveSize::headers();
    let mut pass = SyncPass {
        store: &rig.store,
        account: rig.folder.account,
        events: &NoSyncEvents,
        sizes: &mut sizes,
        current: &|_| {},
    };
    let input = PollTargetInput {
        tick: PollTick::All,
        idle_folder: None,
        visible_folder: None,
    };
    poll_account(rig.backend.as_ref(), &mut pass, input, settings)
        .await
        .unwrap()
}

/// INBOX with `inbox` messages, and an empty `Work`.
async fn rig_with_work(inbox: Vec<mrv_testkit::fake_imap::model::FakeMessage>) -> Rig {
    let options = FakeImap::default();
    options
        .daemon
        .lock()
        .unwrap()
        .create_mailbox("Work")
        .unwrap()
        .subscribed = true;
    Rig::start(options, inbox).await
}

async fn folder(rig: &Rig, path: &str) -> LocalFolder {
    let account = rig.folder.account;
    let folders = rig
        .store
        .readers()
        .read(move |conn| LocalFolder::load_all(conn, account))
        .await
        .unwrap();
    let path = path.to_owned();
    folders
        .into_iter()
        .find(|f| f.remote_path.as_deref() == Some(&path))
        .unwrap()
}

fn synced(report: &AccountSyncReport) -> Vec<FolderId> {
    report.folders.iter().map(|(id, _)| *id).collect()
}

#[tokio::test]
async fn test_imap_biff_finds_new_mail_in_a_folder_not_selected() {
    let rig = rig_with_work(vec![message(1, 1)]).await;
    let settings = PollSettings::default();
    assert_eq!(
        poll(&rig, &settings).await.folders.len(),
        2,
        "both synced first"
    );
    {
        let mut daemon = rig.daemon.lock().unwrap();
        daemon
            .mailbox_mut("Work")
            .unwrap()
            .add_message(message(2, 1));
    }
    let report = poll(&rig, &settings).await;
    let work = folder(&rig, "Work").await;
    assert_eq!(synced(&report), vec![work.id], "only Work changed");
    assert_eq!((work.total_count, work.unread_count), (1, 1));
}

// testStatusDefersBiffUntilFlagSync: three cached messages, one unread; it
// is read on another device and four arrive; one check gets it all right.
#[tokio::test]
async fn test_imap_biff_read_elsewhere_and_new_mail_in_one_check() {
    let mut cached: Vec<_> = (1..=3).map(|n| message(n, 1)).collect();
    for old in &mut cached[1..] {
        old.set_flag("\\Seen");
    }
    let rig = rig_with_work(cached).await;
    let settings = PollSettings::default();
    poll(&rig, &settings).await;
    assert_eq!(folder(&rig, "INBOX").await.unread_count, 1);
    rig.on_server(|inbox| {
        inbox.messages[0].set_flag("\\Seen");
        for n in 4..=7 {
            inbox.add_message(message(n, 1));
        }
    });
    poll(&rig, &settings).await;
    let inbox = folder(&rig, "INBOX").await;
    assert_eq!((inbox.total_count, inbox.unread_count), (7, 4));
}

// testNoFreshUnseenDoesNotBiff, for syncing: nothing changed, nothing synced.
#[tokio::test]
async fn test_imap_biff_quiet_folders_are_not_synced() {
    let rig = rig_with_work(vec![message(1, 1)]).await;
    let settings = PollSettings::default();
    poll(&rig, &settings).await;
    assert_eq!(poll(&rig, &settings).await.folders, vec![]);
}

#[tokio::test]
async fn test_imap_biff_without_status_syncs_every_folder() {
    let rig = rig_with_work(vec![message(1, 1)]).await;
    let settings = PollSettings {
        use_status: false,
        ..PollSettings::default()
    };
    poll(&rig, &settings).await;
    assert_eq!(poll(&rig, &settings).await.folders.len(), 2);
}
