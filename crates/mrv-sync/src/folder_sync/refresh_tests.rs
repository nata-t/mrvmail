//! A whole refresh against the fake server, and the lost-session rule of
//! `TB/mailnews/imap/test/unit/test_imapOutOfStepResponse.js`: a discovery
//! that fails removes nothing.
use std::io;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use imap_codec::imap_types::command::{Command, CommandBody};
use mrv_mailbox::MailboxEvents;
use mrv_testkit::fake_imap::extensions::ImapExtension;
use mrv_testkit::fake_imap::{FakeImap, Flow, SessionCtx};
use mrv_types::{AccountId, AccountStatus, FolderId, MessageId, SyncProgress};

use super::apply::tests::{store_with_account, tree};
use crate::imap_backend::tests::backend;
use crate::{SyncEvents, refresh_folders};

/// Records the accounts whose tree changed.
#[derive(Default)]
struct Recorded(std::sync::Mutex<Vec<AccountId>>);

impl MailboxEvents for Recorded {
    fn messages_ingested(&self, _ids: &[MessageId]) {}

    fn folder_counts_changed(&self, _folder_ids: &[FolderId]) {}
}

impl SyncEvents for Recorded {
    fn folder_tree_changed(&self, account: AccountId) {
        self.0.lock().unwrap().push(account);
    }

    fn account_status_changed(&self, _: AccountId, _: AccountStatus, _: Option<&str>) {}

    fn sync_progress(&self, _progress: SyncProgress) {}

    fn message_body_ready(&self, _id: mrv_types::MessageId) {}

    fn as_mailbox_events(&self) -> &dyn MailboxEvents {
        self
    }
}

/// The Thunderbird test patches `ID` to answer one command behind; here the
/// stray tagged reply lands in front of a LIST, the command a refresh on a
/// pooled connection sends first. The base handler then answers as usual.
struct StrayReply {
    broken: Arc<AtomicBool>,
}

#[async_trait::async_trait]
impl ImapExtension for StrayReply {
    fn capabilities(&self) -> Vec<String> {
        Vec::new()
    }

    async fn handle(
        &self,
        command: &Command<'static>,
        ctx: &mut SessionCtx,
    ) -> io::Result<Option<Flow>> {
        if matches!(command.body, CommandBody::List { .. }) && self.broken.load(Ordering::SeqCst) {
            ctx.send("X1 OK Not the response you're looking for")
                .await?;
        }
        Ok(None)
    }
}

#[tokio::test]
async fn a_refresh_writes_the_tree_and_announces_it_once() {
    let options = FakeImap::default();
    options
        .daemon
        .lock()
        .unwrap()
        .create_mailbox("Archives")
        .unwrap()
        .subscribed = true;
    let (_server, backend) = backend(options).await;
    let (_dir, store, account) = store_with_account().await;
    let events = Recorded::default();
    let report = refresh_folders(&backend, &store, account, &events)
        .await
        .unwrap();
    assert_eq!(report.listed, 3, "INBOX, Archives and the created Trash");
    assert!(report.applied.changed());
    let names: Vec<String> = tree(&store, account)
        .await
        .into_iter()
        .map(|n| n.name)
        .collect();
    assert_eq!(
        names,
        ["INBOX", "Archives", "Trash"],
        "Archives takes the Archive role"
    );
    let again = refresh_folders(&backend, &store, account, &events)
        .await
        .unwrap();
    assert!(!again.applied.changed());
    assert_eq!(*events.0.lock().unwrap(), [account]);
}

#[tokio::test]
async fn a_discovery_that_fails_removes_nothing() {
    let broken = Arc::new(AtomicBool::new(false));
    let options = FakeImap::default().extension(StrayReply {
        broken: Arc::clone(&broken),
    });
    options
        .daemon
        .lock()
        .unwrap()
        .create_mailbox("Archives")
        .unwrap()
        .subscribed = true;
    let (_server, backend) = backend(options).await;
    let (_dir, store, account) = store_with_account().await;
    let events = Recorded::default();
    refresh_folders(&backend, &store, account, &events)
        .await
        .unwrap();
    let before = tree(&store, account).await;
    assert!(before.iter().any(|n| n.name == "Archives"));

    // A lost session: the pool drops the connection, and the next open
    // meets the stray reply.
    broken.store(true, Ordering::SeqCst);
    let pool_dropped = refresh_folders(&backend, &store, account, &events).await;
    let failed = pool_dropped.is_err()
        || refresh_folders(&backend, &store, account, &events)
            .await
            .is_err();
    assert!(failed, "discovery should fail on the stray reply");
    assert_eq!(
        tree(&store, account).await,
        before,
        "Archives should not have been removed"
    );

    broken.store(false, Ordering::SeqCst);
    refresh_folders(&backend, &store, account, &events)
        .await
        .unwrap();
    assert_eq!(tree(&store, account).await, before);
    assert_eq!(events.0.lock().unwrap().len(), 1);
}
