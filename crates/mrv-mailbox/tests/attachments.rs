//! `MailboxService::attachment_content(s)` on Thunderbird's test messages.
#![allow(clippy::unwrap_used)]

#[path = "support/tb_data.rs"]
mod tb_data;

use tb_data::imported;

const PNG_MAGIC: &[u8] = b"\x89PNG\r\n\x1a\n";

#[tokio::test]
async fn decodes_listed_and_inline_attachments() {
    let (_dir, mailbox, ids) =
        imported(&["10-plaintext+(HTML+embedded-image)+attachment.eml"]).await;
    let all = mailbox.attachment_contents(ids[0], false).await.unwrap();
    let names: Vec<_> = all.iter().map(|a| a.file_name.as_str()).collect();
    assert_eq!(names, ["kigaaldcbanejcbi.png", "attach2.png"]);
    for attachment in &all {
        assert!(
            attachment.bytes.starts_with(PNG_MAGIC),
            "{}",
            attachment.file_name
        );
        assert_eq!(attachment.content_type, "image/png");
    }
    // Save all leaves out the image the body shows.
    let listed = mailbox.attachment_contents(ids[0], true).await.unwrap();
    assert_eq!(listed.len(), 1);
    assert_eq!(listed[0].file_name, "attach2.png");
    // One by ID is the same as in the list.
    let one = mailbox.attachment_content(listed[0].id).await.unwrap();
    assert_eq!(one.as_ref(), Some(&listed[0]));
}

#[tokio::test]
async fn unknown_attachments_are_none() {
    let (_dir, mailbox, _) = imported(&[]).await;
    assert_eq!(mailbox.attachment_content(999).await.unwrap(), None);
}
