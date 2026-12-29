//! Port of `TB/mailnews/imap/test/unit/test_imapAutoSync.js`: after the app
//! goes idle, every message of a synced folder has its body, and a message
//! that arrives later is downloaded on the next idle run.
#![allow(clippy::unwrap_used)]

mod support;

use mrv_jobs::JobHandler;
use mrv_testkit::fake_imap::{FakeImap, Profile};
use support::{Rig, message, prefetch};

async fn offline_count(rig: &Rig) -> i64 {
    rig.store
        .readers()
        .read(|c| {
            Ok(c.query_row(
                "SELECT count(*) FROM messages WHERE body_state = 3",
                [],
                |r| r.get(0),
            )?)
        })
        .await
        .unwrap()
}

#[tokio::test]
async fn idle_downloads_the_folder_and_then_what_arrives_later() {
    let mut rig = Rig::start(
        FakeImap::profile(Profile::ModernDovecot),
        vec![message(1, 2), message(2, 2)],
    )
    .await;
    rig.sync().await.unwrap();
    let (job, row, ctx) = prefetch(&rig);
    job.run(row, ctx).await.unwrap();
    assert_eq!(offline_count(&rig).await, 2, "numMsgs == 2, all Offline");
    // A message moved into the folder by another client, then another idle run.
    rig.on_server(|inbox| {
        inbox.add_message(message(3, 2));
    });
    rig.sync().await.unwrap();
    let (job, row, ctx) = prefetch(&rig);
    job.run(row, ctx).await.unwrap();
    assert_eq!(offline_count(&rig).await, 3);
}
