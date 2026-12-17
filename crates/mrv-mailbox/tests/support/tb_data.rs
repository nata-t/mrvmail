//! Thunderbird's `mailnews/test/data/` messages, imported into a fresh store.

use std::sync::Arc;

use mrv_mailbox::{
    IngestBatch, LocationInput, MailboxService, NoEvents, PrepareContext, RawMessage, prepare_all,
};
use mrv_store::{AccountKind, NewAccount, NewFolder, Store, insert_account, insert_folder};
use mrv_testkit::TempDataDir;
use mrv_types::{FolderFlags, MessageId};

const TB_DATA: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../mrv-testkit/fixtures/tb-data"
);

/// Imports the named `tb-data` messages and returns the service and IDs.
pub async fn imported(names: &[&str]) -> (TempDataDir, MailboxService, Vec<MessageId>) {
    let dir = TempDataDir::new();
    let store = Arc::new(Store::open(&dir.path().join("mrvmail.sqlite"), "test").unwrap());
    let (account, inbox) = store
        .writer()
        .write(|tx| {
            let local = NewAccount {
                kind: AccountKind::Local,
                display_name: "Local",
                email: None,
                created_at: 0,
            };
            let account = insert_account(tx, &local)?;
            let folder = NewFolder {
                account_id: account,
                parent_id: None,
                name: "Inbox",
                flags: FolderFlags::INBOX,
                sort_order: Some(0),
            };
            Ok((account, insert_folder(tx, &folder)?))
        })
        .await
        .unwrap();
    let messages: Vec<RawMessage> = names
        .iter()
        .map(|n| RawMessage::from(std::fs::read(format!("{TB_DATA}/{n}")).unwrap()))
        .collect();
    let ctx = PrepareContext {
        localized_re: Vec::new(),
        received_at: 1_000,
    };
    let mut batch = IngestBatch::new(account);
    for prepared in prepare_all(&messages, store.blobs(), &ctx) {
        batch.push(prepared.unwrap(), LocationInput::local(inbox));
    }
    let report = batch.commit(store.writer(), &NoEvents).await.unwrap();
    let mailbox = MailboxService::new(store, Arc::new(NoEvents));
    (dir, mailbox, report.ingested)
}
