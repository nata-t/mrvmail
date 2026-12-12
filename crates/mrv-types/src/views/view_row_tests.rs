use super::*;

fn message(id: i64) -> MessageRow {
    MessageRow {
        id: MessageId(id),
        thread_id: Some(ThreadId(1)),
        date: 1_765_000_000_000,
        sender: Some("ada@example.com".into()),
        sender_name: Some("Ada Lovelace".into()),
        recipients: Some("me@example.com".into()),
        subject: Some("Notes on the engine".into()),
        snippet: Some("Here are my notes".into()),
        flags: 0x1,
        has_attachments: true,
    }
}

#[test]
fn view_windows_tag_each_row_with_its_kind() {
    let window = ViewWindow {
        offset: 200,
        rows: vec![
            ViewRow::GroupHeader(GroupHeaderRow {
                key: "today".into(),
                message_count: 2,
            }),
            ViewRow::Message(message(7)),
            ViewRow::Thread(ThreadRow {
                thread_id: ThreadId(1),
                newest: message(8),
                message_count: 3,
                unread_count: 1,
                expanded: false,
            }),
        ],
        total: 2_000,
    };
    insta::assert_json_snapshot!(window);
}

#[test]
fn view_handles_serialize_as_plain_numbers() {
    assert_eq!(serde_json::to_string(&ViewHandle(4)).unwrap(), "4");
}
