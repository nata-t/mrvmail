//! `MailboxService::message_detail` on imported Thunderbird test messages.
#![allow(clippy::unwrap_used)]

use std::sync::Arc;

use mrv_mailbox::{
    IngestBatch, LocationInput, MailboxError, MailboxService, NoEvents, PrepareContext, RawMessage,
    prepare_all,
};
use mrv_store::{
    AccountKind, NewAccount, NewFolder, SettingScope, Store, insert_account, insert_folder,
    set_setting,
};
use mrv_testkit::TempDataDir;
use mrv_types::{BodyKind, FolderFlags, MessageId};

const TB_DATA: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../mrv-testkit/fixtures/tb-data"
);

/// Imports the named `tb-data` messages and returns the service and IDs.
async fn imported(names: &[&str]) -> (TempDataDir, MailboxService, Vec<MessageId>) {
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

#[tokio::test]
async fn detail_of_a_message_with_an_embedded_image_and_an_attachment() {
    let (_dir, mailbox, ids) =
        imported(&["10-plaintext+(HTML+embedded-image)+attachment.eml"]).await;
    let detail = mailbox.message_detail(ids[0], false).await.unwrap();
    assert_eq!(
        detail.header.subject.as_deref(),
        Some("10 plaintext + (HTML + embedded image) + attachment")
    );
    assert_eq!(detail.header.from[0].address, "test@example.com");
    assert_eq!(detail.body.kind, BodyKind::Html);
    assert_eq!(detail.body.part_id.as_deref(), Some("1.2.1"));
    let listed: Vec<_> = detail
        .attachments
        .iter()
        .filter(|a| !a.is_inline)
        .map(|a| a.file_name.as_str())
        .collect();
    assert_eq!(listed, ["attach2.png"]);
    let outline: Vec<_> = detail
        .part_outline
        .iter()
        .map(|p| (p.part_id.as_str(), p.depth))
        .collect();
    assert_eq!(
        outline,
        [
            ("", 0),
            ("1", 1),
            ("1.1", 2),
            ("1.2", 2),
            ("1.2.1", 3),
            ("1.2.2", 3),
            ("2", 1)
        ]
    );
}

#[tokio::test]
async fn prefer_plaintext_picks_the_plain_alternative() {
    let (_dir, mailbox, ids) = imported(&["06-plaintext+HMTL.eml"]).await;
    assert_eq!(
        mailbox
            .message_detail(ids[0], false)
            .await
            .unwrap()
            .body
            .kind,
        BodyKind::Html
    );
    mailbox
        .writer()
        .write(|tx| set_setting(tx, &SettingScope::App, "reading.prefer_plaintext", "true"))
        .await
        .unwrap();
    let detail = mailbox.message_detail(ids[0], false).await.unwrap();
    assert_eq!(
        (detail.body.kind, detail.body.part_id.as_deref()),
        (BodyKind::Plain, Some("1"))
    );
}

#[tokio::test]
async fn unknown_messages_are_an_error() {
    let (_dir, mailbox, _) = imported(&[]).await;
    let error = mailbox
        .message_detail(MessageId(999), false)
        .await
        .unwrap_err();
    assert!(matches!(
        error,
        MailboxError::UnknownMessage(MessageId(999))
    ));
}
