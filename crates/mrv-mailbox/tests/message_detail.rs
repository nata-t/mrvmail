//! `MailboxService::message_detail` on imported Thunderbird test messages.
#![allow(clippy::unwrap_used)]

use mrv_mailbox::MailboxError;
use mrv_store::{SettingScope, set_setting};
use mrv_types::{BodyKind, MessageId};

#[path = "support/tb_data.rs"]
mod tb_data;

use tb_data::imported;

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
async fn detail_carries_the_folders_size_and_message_id() {
    let (_dir, mailbox, ids) =
        imported(&["10-plaintext+(HTML+embedded-image)+attachment.eml"]).await;
    let detail = mailbox.message_detail(ids[0], false).await.unwrap();
    assert_eq!(detail.info.folders, ["Inbox"]);
    assert!(detail.info.size > 1000, "{}", detail.info.size);
    assert!(
        detail
            .info
            .message_id
            .as_deref()
            .is_some_and(|id| id.contains('@'))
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
