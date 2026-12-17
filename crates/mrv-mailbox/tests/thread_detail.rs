//! `MailboxService::thread_detail` on the threads fixture: one conversation
//! from every folder, oldest first, named after its root.
#![allow(clippy::unwrap_used)]

use std::path::Path;
use std::sync::Arc;

use mrv_mailbox::{
    IngestBatch, LocationInput, MailboxError, MailboxService, NoEvents, PrepareContext, RawMessage,
    prepare_all,
};
use mrv_store::{AccountKind, NewAccount, NewFolder, Store, insert_account, insert_folder};
use mrv_testkit::TempDataDir;
use mrv_types::{AccountId, FolderFlags, FolderId, ThreadId};

fn fixture(name: &str) -> RawMessage {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../mrv-testkit/fixtures/threads");
    RawMessage::from(std::fs::read(dir.join(name)).unwrap())
}

/// A local account with an Inbox and a Sent folder.
async fn folders(store: &Store) -> (AccountId, FolderId, FolderId) {
    store
        .writer()
        .write(|tx| {
            let local = NewAccount {
                kind: AccountKind::Local,
                display_name: "Local",
                email: None,
                created_at: 0,
            };
            let account = insert_account(tx, &local)?;
            let folder = |name, flags| NewFolder {
                account_id: account,
                parent_id: None,
                name,
                flags,
                sort_order: None,
            };
            let inbox = insert_folder(tx, &folder("Inbox", FolderFlags::INBOX))?;
            let sent = insert_folder(tx, &folder("Sent", FolderFlags::SENT_MAIL))?;
            Ok((account, inbox, sent))
        })
        .await
        .unwrap()
}

/// The "Budget" thread (a1, a3, a4, a5) and one unrelated message, with the
/// root a1 filed in Sent and the rest in the Inbox.
async fn mailbox() -> (TempDataDir, MailboxService) {
    let dir = TempDataDir::new();
    let store = Arc::new(Store::open(&dir.path().join("mrvmail.sqlite"), "test").unwrap());
    let (account, inbox, sent) = folders(&store).await;
    let names = [
        "01-a5.eml",
        "05-a1.eml",
        "09-a3.eml",
        "13-a4.eml",
        "08-d1.eml",
    ];
    let raws: Vec<RawMessage> = names.iter().map(|n| fixture(n)).collect();
    let mut batch = IngestBatch::new(account);
    for (name, prepared) in names.iter().zip(prepare_all(
        &raws,
        store.blobs(),
        &PrepareContext::default(),
    )) {
        let folder = if name.contains("a1") { sent } else { inbox };
        batch.push(prepared.unwrap(), LocationInput::local(folder));
    }
    batch.commit(store.writer(), &NoEvents).await.unwrap();
    (dir, MailboxService::new(store, Arc::new(NoEvents)))
}

async fn thread_of(mailbox: &MailboxService, short_id: &str) -> ThreadId {
    let rfc = format!("{short_id}@threads.invalid");
    mailbox
        .readers()
        .read(move |c| {
            Ok(c.query_row(
                "SELECT thread_id FROM messages WHERE rfc_message_id = ?1",
                [rfc],
                |r| r.get(0),
            )?)
        })
        .await
        .map(ThreadId)
        .unwrap()
}

#[tokio::test]
async fn a_conversation_from_every_folder_oldest_first() {
    let (_dir, mailbox) = mailbox().await;
    let thread = thread_of(&mailbox, "a3").await;
    let detail = mailbox.thread_detail(thread).await.unwrap();
    assert_eq!(detail.thread_id, thread);
    assert_eq!(detail.subject.as_deref(), Some("Budget"));
    let subjects: Vec<_> = detail
        .messages
        .iter()
        .map(|m| m.subject.as_deref().unwrap())
        .collect();
    assert_eq!(
        subjects,
        ["Re: Budget", "Budget", "Re: Budget", "Re: Budget"]
    );
    let dates: Vec<_> = detail.messages.iter().map(|m| m.date).collect();
    assert!(dates.is_sorted(), "{dates:?}");
    assert!(detail.messages.iter().all(|m| m.thread_id == Some(thread)));
}

#[tokio::test]
async fn a_single_message_is_a_conversation_of_one() {
    let (_dir, mailbox) = mailbox().await;
    let detail = mailbox
        .thread_detail(thread_of(&mailbox, "d1").await)
        .await
        .unwrap();
    assert_eq!(detail.messages.len(), 1);
}

#[tokio::test]
async fn unknown_threads_are_an_error() {
    let (_dir, mailbox) = mailbox().await;
    let error = mailbox.thread_detail(ThreadId(999)).await.unwrap_err();
    assert!(
        matches!(error, MailboxError::UnknownThread(ThreadId(999))),
        "{error}"
    );
}
