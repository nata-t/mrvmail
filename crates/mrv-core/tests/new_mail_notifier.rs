//! The new-mail notifier (10.4.5): a message ingested with `New` becomes
//! one `NewMail` notice after the 2 s burst, and the same message never
//! notifies twice.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::time::Duration;

use mrv_core::{Core, CoreEvent};
use mrv_mailbox::{
    FolderSpec, IngestBatch, LocationInput, NoEvents, PrepareContext, RawMessage, prepare_all,
};
use mrv_testkit::TempDataDir;
use mrv_types::{FolderFlags, MessageFlags, MessageId};

/// A core whose Inbox holds one message with `New`, as a sync marks it
/// (ingest drops runtime-only flags from the source; `mark_new` sets it after).
async fn core_with_new_mail() -> (TempDataDir, Core) {
    let raw = "From: Ada Lovelace <ada@example.org>\r\nSubject: Notes on the engine\r\n\
               Date: Mon, 1 Jan 2024 10:00:00 +0000\r\nMessage-ID: <n1@example.org>\r\n\r\n\
               The analytical engine weaves algebraic patterns just as the loom weaves.\r\n";
    let dir = TempDataDir::new();
    let core = Core::open(dir.config()).unwrap();
    let mailbox = core.mailbox();
    let account = mailbox.ensure_local_account().await.unwrap();
    let spec = FolderSpec {
        parent: None,
        name: "Inbox".into(),
        flags: FolderFlags::INBOX,
        sort_order: Some(0),
    };
    let inbox = mailbox.ensure_folder(account, spec).await.unwrap();
    let messages = [RawMessage::from(raw.as_bytes().to_vec())];
    let mut batch = IngestBatch::new(account);
    for prepared in prepare_all(&messages, mailbox.blobs(), &PrepareContext::default()) {
        let mut prepared = prepared.unwrap();
        prepared.flags |= MessageFlags::NEW;
        batch.push(prepared, LocationInput::local(inbox));
    }
    batch.commit(mailbox.writer(), &NoEvents).await.unwrap();
    (dir, core)
}

/// The next `NewMail` within `wait`, if any.
async fn next_notice(
    heard: &mut tokio::sync::broadcast::Receiver<CoreEvent>,
    wait: Duration,
) -> Option<mrv_core::NewMailNotice> {
    let found = async {
        loop {
            if let Ok(CoreEvent::NewMail { notice }) = heard.recv().await {
                return notice;
            }
        }
    };
    tokio::time::timeout(wait, found).await.ok()
}

#[tokio::test]
async fn new_mail_is_announced_once() {
    let (_dir, core) = core_with_new_mail().await;
    let mut heard = core.events().subscribe();
    let _notifier = tokio::spawn(core.run_notifier());
    tokio::task::yield_now().await;
    let ids = vec![MessageId(1)];
    core.events()
        .emit(CoreEvent::MessagesIngested { ids: ids.clone() });

    let notice = next_notice(&mut heard, Duration::from_secs(4))
        .await
        .expect("one notice");
    assert!(
        notice.title.ends_with(": 1 new message"),
        "{}",
        notice.title
    );
    assert!(
        notice
            .body
            .starts_with("Notes on the engine from Ada Lovelace"),
        "{}",
        notice.body
    );
    assert_eq!(notice.message, Some(MessageId(1)));
    assert!(notice.play_sound, "the sound is on by default");

    core.events().emit(CoreEvent::MessagesIngested { ids });
    assert_eq!(
        next_notice(&mut heard, Duration::from_secs(3)).await,
        None,
        "never twice"
    );
}
