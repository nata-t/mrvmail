//! Port of `TB/mailnews/imap/test/unit/test_imapTruncatedOfflineBody.js`
//! (bug 770888): a body cut off mid-literal is never marked as stored; a
//! whole one is.
#![allow(clippy::unwrap_used)]

mod support;

use std::sync::Arc;

use mrv_sync::{
    BackendSource, BodyPriority, BodyService, MailBackend, NoSyncEvents, PartCache, SyncEvents,
};
use mrv_testkit::fake_imap::{FakeImap, Fault, Profile};
use mrv_types::AccountId;
use support::{Rig, message};

struct One(Arc<dyn MailBackend>);

impl BackendSource for One {
    fn backend(&self, _account: AccountId) -> Option<Arc<dyn MailBackend>> {
        Some(Arc::clone(&self.0))
    }
}

async fn body_state(rig: &Rig, uid: u32) -> i64 {
    let folder = rig.folder.id;
    rig.store
        .readers()
        .read(move |c| {
            Ok(c.query_row(
                "SELECT m.body_state FROM messages m JOIN message_locations l ON l.message_id = m.id
                 WHERE l.folder_id = ?1 AND l.remote_uid = ?2",
                [folder.0, i64::from(uid)],
                |r| r.get(0),
            )?)
        })
        .await
        .unwrap()
}

#[tokio::test]
async fn a_truncated_body_is_not_stored_but_a_whole_one_is() {
    // Two 46 KB messages (800 lines of 58 bytes), as the original builds them.
    let mut rig = Rig::start(
        FakeImap::profile(Profile::Dovecot),
        vec![message(1, 800), message(2, 800)],
    )
    .await;
    rig.sync().await.unwrap();
    let events: Arc<dyn SyncEvents> = Arc::new(NoSyncEvents);
    let backend = Arc::clone(&rig.backend) as Arc<dyn MailBackend>;
    let bodies = BodyService::new(
        Arc::clone(&rig.store),
        Arc::new(One(backend)),
        events,
        PartCache::new(rig.data_dir.path()),
    );
    let (first, second) = ids(&rig).await;
    bodies
        .ensure_body(first, BodyPriority::Interactive)
        .await
        .unwrap();
    assert_eq!(body_state(&rig, 1).await, 3, "the whole message is offline");
    rig.faults.arm(Fault::DropAfterBytes(20_000));
    assert!(
        bodies
            .ensure_body(second, BodyPriority::Interactive)
            .await
            .is_err()
    );
    assert_eq!(
        body_state(&rig, 2).await,
        1,
        "the truncated one must not be marked offline"
    );
}

async fn ids(rig: &Rig) -> (mrv_types::MessageId, mrv_types::MessageId) {
    let folder = rig.folder.id;
    rig.store
        .readers()
        .read(move |c| {
            let mut stmt = c.prepare(
                "SELECT message_id FROM message_locations WHERE folder_id = ?1 ORDER BY remote_uid",
            )?;
            let ids: Vec<i64> = stmt
                .query_map([folder.0], |r| r.get(0))?
                .collect::<Result<_, _>>()?;
            Ok((mrv_types::MessageId(ids[0]), mrv_types::MessageId(ids[1])))
        })
        .await
        .unwrap()
}
