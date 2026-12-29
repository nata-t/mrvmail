//! The `New` flag (10.4.2): a folder's first sync marks nothing, mail an
//! incremental sync brings in is new, and opening the folder clears it.
#![allow(clippy::unwrap_used)]

mod support;

use std::sync::Arc;

use mrv_mailbox::MailboxService;
use mrv_sync::NoSyncEvents;
use mrv_testkit::fake_imap::{FakeImap, Profile};
use mrv_types::MessageFlags;
use support::{Rig, message};

/// `(uid, New?)` for every message in the rig's folder, by UID.
async fn new_by_uid(rig: &Rig) -> Vec<(u32, bool)> {
    let folder = rig.folder.id;
    rig.store
        .readers()
        .read(move |conn| {
            let mut stmt = conn.prepare(
                "SELECT l.remote_uid, m.flags FROM message_locations l \
                 JOIN messages m ON m.id = l.message_id WHERE l.folder_id = ?1 ORDER BY 1",
            )?;
            let rows = stmt.query_map([folder.0], |row| {
                let flags = MessageFlags::from_bits_retain(row.get(1)?);
                Ok((row.get(0)?, flags.contains(MessageFlags::NEW)))
            })?;
            Ok(rows.collect::<Result<Vec<_>, _>>()?)
        })
        .await
        .unwrap()
}

async fn rig() -> Rig {
    Rig::start(
        FakeImap::profile(Profile::ModernDovecot),
        vec![message(1, 1), message(2, 1)],
    )
    .await
}

#[tokio::test]
async fn mark_new_skips_the_first_sync() {
    let mut rig = rig().await;
    rig.sync().await.unwrap();
    assert_eq!(new_by_uid(&rig).await, [(1, false), (2, false)]);
}

#[tokio::test]
async fn mark_new_on_mail_an_incremental_sync_brings_and_clear_new_on_open() {
    let mut rig = rig().await;
    rig.sync().await.unwrap();
    rig.on_server(|inbox| {
        inbox.add_message(message(3, 1));
    });
    rig.sync().await.unwrap();
    assert_eq!(new_by_uid(&rig).await, [(1, false), (2, false), (3, true)]);

    let mailbox = MailboxService::new(Arc::clone(&rig.store), Arc::new(NoSyncEvents));
    let cleared = mailbox.clear_new(rig.folder.id).await.unwrap();
    assert_eq!(cleared.len(), 1);
    assert_eq!(new_by_uid(&rig).await, [(1, false), (2, false), (3, false)]);
}
