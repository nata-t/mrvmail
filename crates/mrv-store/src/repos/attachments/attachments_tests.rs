use mrv_types::{MessageFlags, MessageId};

use super::*;
use crate::repos::test_db;
use crate::{AccountKind, BodyState, NewAccount, NewMessage, insert_account, insert_message};

fn message(conn: &Connection, blob: Option<&str>) -> MessageId {
    let account = insert_account(
        conn,
        &NewAccount {
            kind: AccountKind::Local,
            display_name: "Local",
            email: None,
            created_at: 0,
        },
    )
    .unwrap();
    insert_message(
        conn,
        &NewMessage {
            account_id: account,
            rfc_message_id: None,
            thread_id: None,
            date: 0,
            received_at: 0,
            sender: None,
            sender_name: None,
            recipients: None,
            cc_list: None,
            bcc_list: None,
            reply_to: None,
            subject: None,
            subject_key: None,
            size: 0,
            flags: MessageFlags::empty(),
            priority: None,
            has_attachments: false,
            body_state: if blob.is_some() {
                BodyState::Full
            } else {
                BodyState::Headers
            },
            blob_hash: blob.map(str::to_owned),
        },
    )
    .unwrap()
}

fn pdf(part_id: &str) -> NewAttachment {
    NewAttachment {
        part_id: part_id.to_owned(),
        filename: Some("a.pdf".to_owned()),
        mime_type: "application/pdf".to_owned(),
        size: Some(10),
        content_id: None,
        is_inline: false,
    }
}

#[test]
fn saving_twice_replaces_the_rows() {
    let (_dir, conn) = test_db();
    let id = message(&conn, Some("aa"));
    let first = BodySummaryRow {
        snippet: "hi".into(),
        has_attachments: true,
        attachments: vec![pdf("2"), pdf("3")],
    };
    save_body_summary(&conn, id, &first).unwrap();
    let second = BodySummaryRow {
        attachments: vec![pdf("4")],
        ..first
    };
    save_body_summary(&conn, id, &second).unwrap();
    let stored = attachments_of(&conn, id).unwrap();
    assert_eq!(
        stored
            .iter()
            .map(|a| a.fields.part_id.as_str())
            .collect::<Vec<_>>(),
        ["4"]
    );
    let (snippet, has): (String, bool) = conn
        .query_row(
            "SELECT snippet, has_attachments FROM messages WHERE id = ?1",
            [id.0],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )
        .unwrap();
    assert_eq!((snippet.as_str(), has), ("hi", true));
}

#[test]
fn missing_snippets_skip_headers_only_and_done_messages() {
    let (_dir, conn) = test_db();
    let done = message(&conn, Some("aa"));
    let todo = message(&conn, Some("bb"));
    let _headers_only = message(&conn, None);
    save_body_summary(&conn, done, &BodySummaryRow::default()).unwrap();
    assert_eq!(
        messages_missing_snippet(&conn, 10).unwrap(),
        [(todo, "bb".to_owned())]
    );
}

#[test]
fn one_attachment_by_id() {
    let (_dir, conn) = test_db();
    let id = message(&conn, Some("aa"));
    let row = BodySummaryRow {
        snippet: String::new(),
        has_attachments: true,
        attachments: vec![pdf("2")],
    };
    save_body_summary(&conn, id, &row).unwrap();
    let stored = attachments_of(&conn, id).unwrap().remove(0);
    assert_eq!(attachment_by_id(&conn, stored.id).unwrap(), Some(stored));
    assert_eq!(attachment_by_id(&conn, 9999).unwrap(), None);
}
