//! Header-only ingest with server locations, the entry point later sync
//! backends (IMAP, POP3, Exchange, NNTP) use before bodies arrive.
#![allow(clippy::unwrap_used)]

use mrv_mailbox::{
    HeaderOnlyMessage, IngestBatch, LocationInput, NoEvents, PrepareContext, PreparedMessage,
};
use mrv_mime::parse_headers;
use mrv_store::{AccountKind, NewAccount, NewFolder, Store, insert_account, insert_folder};
use mrv_testkit::TempDataDir;
use mrv_types::{AccountId, FolderFlags, FolderId, MessageFlags};

const HEADERS: &[u8] = b"From: Ann <ann@example.invalid>\r\nSubject: Re: Budget\r\n\
    Message-ID: <hdr-1@example.invalid>\r\nDate: Sat, 1 Jan 2000 00:00:00 +0000\r\n\r\n";

type Row = (i64, Option<String>, i64, u32, String, i64, i64);

async fn imap_inbox(store: &Store) -> (AccountId, FolderId) {
    store
        .writer()
        .write(|tx| {
            let imap = NewAccount {
                kind: AccountKind::Imap,
                display_name: "Work",
                email: None,
                created_at: 0,
            };
            let account = insert_account(tx, &imap)?;
            let folder = NewFolder {
                account_id: account,
                parent_id: None,
                name: "INBOX",
                flags: FolderFlags::INBOX,
                sort_order: Some(0),
            };
            Ok((account, insert_folder(tx, &folder)?))
        })
        .await
        .unwrap()
}

fn server_message() -> HeaderOnlyMessage {
    HeaderOnlyMessage {
        headers: parse_headers(HEADERS),
        // The server's \Seen and \Flagged, plus a runtime-only bit that must not be stored.
        flags: MessageFlags::READ | MessageFlags::MARKED | MessageFlags::NEW,
        keywords: vec!["$label2".into()],
        size: 48_213,
        fallback_date: None,
    }
}

async fn stored(store: &Store) -> (Row, String) {
    store
        .readers()
        .read(|c| {
            let row = c.query_row(
                "SELECT m.body_state, m.blob_hash, m.size, m.flags, m.subject_key, l.remote_uid, l.modseq
                 FROM messages m JOIN message_locations l ON l.message_id = m.id",
                [],
                |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?, r.get(5)?, r.get(6)?)),
            )?;
            let tag = c.query_row("SELECT t.label FROM tags t JOIN message_tags mt ON mt.tag_id = t.id", [], |r| r.get(0))?;
            Ok((row, tag))
        })
        .await
        .unwrap()
}

#[tokio::test]
async fn ingest_headers_only_stores_no_blob_and_keeps_the_uid() {
    let dir = TempDataDir::new();
    let store = Store::open(&dir.path().join("mrvmail.sqlite"), "test").unwrap();
    let (account, inbox) = imap_inbox(&store).await;
    let ctx = PrepareContext {
        localized_re: Vec::new(),
        received_at: 5,
    };

    let mut batch = IngestBatch::new(account);
    let location = LocationInput {
        folder: inbox,
        remote_uid: Some(4_242),
        modseq: Some(9_000_001),
    };
    batch.push(
        PreparedMessage::from_headers(server_message(), &ctx),
        location,
    );
    let report = batch.commit(store.writer(), &NoEvents).await.unwrap();
    assert_eq!(report.ingested.len(), 1);

    let (row, tag) = stored(&store).await;
    let flags = (MessageFlags::READ | MessageFlags::MARKED | MessageFlags::HAS_RE).bits();
    assert_eq!(
        row,
        (1, None, 48_213, flags, "Budget".into(), 4_242, 9_000_001)
    );
    assert_eq!(tag, "Work");
}

// Before the body is downloaded, the reader shows the stored envelope:
// a notification click opens such a message (10.4.5).
#[tokio::test]
async fn a_header_only_message_shows_its_stored_subject_sender_and_date() {
    let dir = TempDataDir::new();
    let store =
        std::sync::Arc::new(Store::open(&dir.path().join("mrvmail.sqlite"), "test").unwrap());
    let (account, inbox) = imap_inbox(&store).await;
    let mut batch = IngestBatch::new(account);
    batch.push(
        PreparedMessage::from_headers(server_message(), &PrepareContext::default()),
        LocationInput::local(inbox),
    );
    let report = batch.commit(store.writer(), &NoEvents).await.unwrap();
    let mailbox = mrv_mailbox::MailboxService::new(
        std::sync::Arc::clone(&store),
        std::sync::Arc::new(NoEvents),
    );
    let detail = mailbox
        .message_detail(report.ingested[0], false)
        .await
        .unwrap();
    assert_eq!(detail.header.subject.as_deref(), Some("Re: Budget"));
    assert_eq!(detail.header.from[0].address, "ann@example.invalid");
    assert_eq!(detail.header.from[0].name.as_deref(), Some("Ann"));
    assert_eq!(detail.header.date, 946_684_800_000, "Sat, 1 Jan 2000 in ms");
}
