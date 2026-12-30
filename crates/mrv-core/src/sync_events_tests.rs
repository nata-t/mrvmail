//! Synced mail refreshes open views: the sink routes ingests through the
//! mailbox service, which rebuilds the view and announces `MessagesChanged`.
use std::time::Duration;

use mrv_mailbox::{
    FolderSpec, IngestBatch, LocationInput, PrepareContext, RawMessage, prepare_all,
};
use mrv_testkit::TempDataDir;
use mrv_types::{FolderFlags, ViewOptions, ViewSpec};

use super::*;
use crate::{Core, CoreEvent};

/// Local Folders and its Inbox.
async fn local_inbox(mailbox: &MailboxService) -> (mrv_types::AccountId, mrv_types::FolderId) {
    let account = mailbox.ensure_local_account().await.unwrap();
    let spec = FolderSpec {
        parent: None,
        name: "Inbox".into(),
        flags: FolderFlags::INBOX,
        sort_order: Some(0),
    };
    (account, mailbox.ensure_folder(account, spec).await.unwrap())
}

#[tokio::test]
async fn synced_mail_refreshes_an_open_view() {
    let dir = TempDataDir::new();
    let core = Core::open(crate::CoreConfig::new(dir.path().to_path_buf())).unwrap();
    let mailbox = core.mailbox().clone();
    let (account, inbox) = local_inbox(&mailbox).await;
    let view = mailbox
        .views()
        .open_view(ViewSpec::Folder(inbox), ViewOptions::default())
        .await
        .unwrap();
    let mut heard = core.events().subscribe();
    let sink = SyncEventSink {
        bus: core.events().clone(),
        mailbox: mailbox.clone(),
    };

    let raw = RawMessage::from(b"Subject: hi\r\nMessage-ID: <s1@x>\r\n\r\nbody\r\n".to_vec());
    let mut batch = IngestBatch::new(account);
    for prepared in prepare_all(&[raw], mailbox.blobs(), &PrepareContext::default()) {
        batch.push(prepared.unwrap(), LocationInput::local(inbox));
    }
    batch
        .commit(mailbox.writer(), sink.as_mailbox_events())
        .await
        .unwrap();

    let changed = async {
        loop {
            if let Ok(CoreEvent::MessagesChanged { view_ids }) = heard.recv().await
                && view_ids.contains(&view)
            {
                return;
            }
        }
    };
    tokio::time::timeout(Duration::from_secs(3), changed)
        .await
        .expect("the open view hears it");
}
