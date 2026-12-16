//! Snippets and attachments: computed from the body, written at ingest, and
//! filled in later for messages imported before they existed.
#![allow(clippy::unwrap_used)]

use std::sync::Arc;

use mrv_mailbox::{
    IngestBatch, LocationInput, MailboxService, NoEvents, PrepareContext, RawMessage,
    SNIPPET_CHARS, body_summary, prepare_all,
};
use mrv_store::{
    AccountKind, NewAccount, NewFolder, Store, attachments_of, insert_account, insert_folder,
};
use mrv_testkit::TempDataDir;
use mrv_types::{FolderFlags, MessageId};

const TB_DATA: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../mrv-testkit/fixtures/tb-data"
);

fn tb(name: &str) -> Vec<u8> {
    std::fs::read(format!("{TB_DATA}/{name}")).unwrap()
}

fn plain(body: &str) -> Vec<u8> {
    format!("Subject: s\r\nContent-Type: text/plain; charset=utf-8\r\n\r\n{body}").into_bytes()
}

#[test]
fn snippet_drops_quotes_and_signature_and_collapses_space() {
    let raw =
        plain("Hi   Ana,\r\n\r\n> what you wrote\r\n>> older\r\nSounds\tgood.\r\n-- \r\nBob\r\n");
    assert_eq!(body_summary(&raw).snippet, "Hi Ana, Sounds good.");
}

#[test]
fn snippet_is_cut_to_length() {
    let long = "word ".repeat(100);
    let snippet = body_summary(&plain(&long)).snippet;
    assert_eq!(snippet.chars().count(), SNIPPET_CHARS);
    assert!(snippet.starts_with("word word"));
}

#[test]
fn html_only_bodies_give_text_snippets() {
    let summary = body_summary(&tb("03-HTML.eml"));
    assert_ne!(summary.snippet, "");
    assert!(!summary.snippet.contains('<'), "{}", summary.snippet);
}

#[test]
fn attachments_and_inline_images() {
    let with_file = body_summary(&tb("02-plaintext+attachment.eml"));
    assert!(with_file.has_attachments);
    let names: Vec<_> = with_file
        .attachments
        .iter()
        .map(|a| a.filename.clone().unwrap())
        .collect();
    assert_eq!(names, ["attach.png"]);
    assert_eq!(with_file.attachments[0].part_id, "2");

    // An image the HTML shows through cid: is stored, inline, and doesn't
    // count as an attachment.
    let embedded = body_summary(&tb("05-HTML+embedded-image.eml"));
    assert!(!embedded.has_attachments);
    assert_eq!(embedded.attachments.len(), 1);
    assert!(embedded.attachments[0].is_inline);
}

async fn service() -> (TempDataDir, MailboxService, Arc<Store>, IngestBatch) {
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
    let ctx = PrepareContext {
        localized_re: Vec::new(),
        received_at: 1_000,
    };
    let messages: Vec<RawMessage> = [plain("First body.\r\n"), tb("02-plaintext+attachment.eml")]
        .into_iter()
        .map(RawMessage::from)
        .collect();
    let mut batch = IngestBatch::new(account);
    for prepared in prepare_all(&messages, store.blobs(), &ctx) {
        batch.push(prepared.unwrap(), LocationInput::local(inbox));
    }
    let mailbox = MailboxService::new(Arc::clone(&store), Arc::new(NoEvents));
    (dir, mailbox, store, batch)
}

async fn snippets(store: &Store) -> Vec<(Option<String>, bool)> {
    store
        .readers()
        .read(|c| {
            let mut stmt =
                c.prepare("SELECT snippet, has_attachments FROM messages ORDER BY id")?;
            let rows = stmt.query_map([], |r| Ok((r.get(0)?, r.get(1)?)))?;
            Ok(rows.collect::<Result<Vec<_>, _>>()?)
        })
        .await
        .unwrap()
}

#[tokio::test]
async fn ingest_writes_snippets_and_attachment_rows() {
    let (_dir, _mailbox, store, batch) = service().await;
    let report = batch.commit(store.writer(), &NoEvents).await.unwrap();
    let got = snippets(&store).await;
    assert_eq!(got[0], (Some("First body.".to_owned()), false));
    assert!(got[1].1, "the second message has an attachment");
    let second: MessageId = report.ingested[1];
    let rows = store
        .readers()
        .read(move |c| attachments_of(c, second))
        .await
        .unwrap();
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].fields.mime_type, "image/png");
}

#[tokio::test]
async fn backfill_fills_messages_imported_without_snippets() {
    let (_dir, mailbox, store, batch) = service().await;
    batch.commit(store.writer(), &NoEvents).await.unwrap();
    let before = snippets(&store).await;
    store
        .writer()
        .write(|tx| {
            Ok(tx.execute_batch(
                "UPDATE messages SET snippet = NULL, has_attachments = 0; DELETE FROM attachments",
            )?)
        })
        .await
        .unwrap();
    assert_eq!(mailbox.missing_summaries().await.unwrap(), 2);
    assert_eq!(mailbox.summarize_missing(1).await.unwrap(), 1);
    assert_eq!(mailbox.summarize_missing(10).await.unwrap(), 1);
    assert_eq!(mailbox.summarize_missing(10).await.unwrap(), 0);
    assert_eq!(snippets(&store).await, before);
}
