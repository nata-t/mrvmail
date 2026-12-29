//! Port of `TB/mailnews/imap/test/unit/test_syncChanges.js`: the only
//! message is deleted and expunged by another client; after the next
//! sync the local folder is empty, on every strategy.
#![allow(clippy::unwrap_used)]

mod support;

use mrv_testkit::fake_imap::extensions::{CondStore, Enable};
use mrv_testkit::fake_imap::{FakeImap, Profile};
use support::{Rig, message};

async fn emptied(options: FakeImap) {
    let mut rig = Rig::start(options, vec![message(1, 1)]).await;
    rig.sync().await.unwrap();
    assert_eq!(rig.counts().await, (1, 1));
    rig.on_server(|inbox| {
        inbox.messages[0].set_flag("\\Deleted");
        inbox.expunge();
    });
    let stats = rig.sync().await.unwrap();
    assert_eq!(stats.vanished, 1, "{stats:?}");
    assert_eq!(rig.counts().await, (0, 0), "getTotalMessages(false) == 0");
}

#[tokio::test]
async fn an_emptied_mailbox_empties_the_local_folder() {
    emptied(FakeImap::profile(Profile::ModernDovecot)).await;
    emptied(
        FakeImap::profile(Profile::Dovecot)
            .extension(Enable)
            .extension(CondStore),
    )
    .await;
    emptied(FakeImap::profile(Profile::Dovecot)).await;
}
