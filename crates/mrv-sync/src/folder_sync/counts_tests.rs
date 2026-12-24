//! Ported from `TB/mailnews/imap/test/unit/test_dontStatNoSelect.js`: a
//! `\Noselect` folder never gets a STATUS, and a folder whose STATUS fails
//! doesn't stop the others.
use mrv_testkit::fake_imap::FakeImap;
use mrv_testkit::fake_imap::extensions::ListExtended;
use mrv_testkit::fake_imap::model::FakeMessage;
use mrv_types::FolderFlags;

use crate::RefreshReport;
use crate::folder_sync::apply::tests::{store_with_account, tree};
use crate::imap_backend::tests::backend;
use crate::{NoSyncEvents, refresh_folders};

const MESSAGE: &str = "From: a@b\r\nSubject: hi\r\n\r\nbody\r\n";

fn seeded(list_status: bool) -> FakeImap {
    let mut options = FakeImap::default();
    if list_status {
        options = options.extension(ListExtended::with_status());
    }
    {
        let mut daemon = options.daemon.lock().unwrap();
        let noselect = daemon.create_mailbox("folder 1").unwrap();
        noselect.add_attribute("\\Noselect");
        noselect.subscribed = true;
        let folder2 = daemon.create_mailbox("folder 2").unwrap();
        folder2.subscribed = true;
        folder2.add_message(FakeMessage::new(MESSAGE.as_bytes()));
        let mut seen = FakeMessage::new(MESSAGE.as_bytes());
        seen.flags.push("\\Seen".to_owned());
        folder2.add_message(seen);
    }
    options
}

async fn refreshed(
    options: FakeImap,
) -> (
    mrv_testkit::FakeServer,
    RefreshReport,
    Vec<(String, u32, u32)>,
) {
    let (server, backend) = backend(options).await;
    let (_dir, store, account) = store_with_account().await;
    let report = refresh_folders(&backend, &store, account, &NoSyncEvents)
        .await
        .unwrap();
    let counts = tree(&store, account)
        .await
        .into_iter()
        .map(|n| (n.name, n.total_count, n.unread_count))
        .collect();
    (server, report, counts)
}

#[tokio::test]
async fn counts_skip_noselect_folders_and_reach_the_store() {
    let (server, report, counts) = refreshed(seeded(false)).await;
    assert_eq!(report.counted, 3, "INBOX, Trash and folder 2");
    assert!(counts.contains(&("folder 2".to_owned(), 2, 1)));
    assert!(counts.contains(&("folder 1".to_owned(), 0, 0)));
    let stats = server
        .commands()
        .iter()
        .filter(|c| c.as_str() == "STATUS")
        .count();
    assert_eq!(stats, 3, "folder 1 is \\Noselect and never STATed");
}

#[tokio::test]
async fn list_status_fetches_every_count_in_one_round_trip() {
    let (server, report, counts) = refreshed(seeded(true)).await;
    assert_eq!(report.counted, 3);
    assert!(counts.contains(&("folder 2".to_owned(), 2, 1)));
    assert!(!server.commands().iter().any(|c| c == "STATUS"));
}

#[tokio::test]
async fn a_folder_the_server_wont_report_doesnt_stop_the_others() {
    // The server has the folder flagged selectable in our table but refuses
    // STATUS on it: the Thunderbird test clears ImapNoselect and expects
    // folder 2 to be STATed anyway.
    let options = FakeImap::default();
    let daemon = options.daemon.clone();
    {
        let mut daemon = daemon.lock().unwrap();
        daemon.create_mailbox("folder 1").unwrap().subscribed = true;
        let folder2 = daemon.create_mailbox("folder 2").unwrap();
        folder2.add_message(FakeMessage::new(MESSAGE.as_bytes()));
    }
    let (_server, backend) = backend(options).await;
    let (_dir, store, account) = store_with_account().await;
    refresh_folders(&backend, &store, account, &NoSyncEvents)
        .await
        .unwrap();
    // Between two refreshes the server makes folder 1 unselectable while
    // our row still says selectable: its STATUS is refused.
    daemon
        .lock()
        .unwrap()
        .mailbox_mut("folder 1")
        .unwrap()
        .add_attribute("\\Noselect");
    let folders = store
        .readers()
        .read(move |conn| crate::LocalFolder::load_all(conn, account))
        .await
        .unwrap();
    let stale: Vec<_> = folders
        .into_iter()
        .map(|mut folder| {
            folder.flags.remove(FolderFlags::IMAP_NOSELECT);
            folder
        })
        .collect();
    let counts = crate::fetch_counts(&backend, &stale).await.unwrap();
    let counted: Vec<_> = stale
        .iter()
        .filter(|f| counts.iter().any(|(id, _)| *id == f.id))
        .map(|f| f.name.clone())
        .collect();
    assert_eq!(counted, ["INBOX", "Trash", "folder 2"]);
}
