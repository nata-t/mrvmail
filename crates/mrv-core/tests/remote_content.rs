//! Remote content end to end in the core: blocked by default, "Show once"
//! for one message in this run, "Always" for a sender or domain, removal,
//! and the events that make open bodies reload.
#![allow(clippy::unwrap_used)]

use mrv_core::{ContentRoute, Core, CoreEvent};
use mrv_mailbox::{
    FolderSpec, IngestBatch, LocationInput, NoEvents, PrepareContext, RawMessage, prepare_all,
};
use mrv_testkit::TempDataDir;
use mrv_types::{FolderFlags, MessageId, RemoteScope};

fn newsletter(from: &str, n: u32) -> RawMessage {
    RawMessage::from(
        format!(
            "From: {from}\r\nSubject: Issue {n}\r\nMessage-ID: <n{n}@x.example>\r\n\
             Content-Type: text/html\r\n\r\n<p>Hi</p><img src=\"https://cdn.example/p{n}.png\">\r\n"
        )
        .into_bytes(),
    )
}

async fn core_with(messages: Vec<RawMessage>) -> (TempDataDir, Core) {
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
    let mut batch = IngestBatch::new(account);
    for prepared in prepare_all(&messages, mailbox.blobs(), &PrepareContext::default()) {
        batch.push(prepared.unwrap(), LocationInput::local(inbox));
    }
    batch.commit(mailbox.writer(), &NoEvents).await.unwrap();
    (dir, core)
}

/// Whether message `id`'s body may load images from the web.
async fn loads_remote(core: &Core, id: i64) -> bool {
    let body = core
        .content()
        .serve(ContentRoute::parse(&format!("/message/{id}/body"), None))
        .await
        .unwrap();
    let csp = &body
        .headers
        .iter()
        .find(|(n, _)| *n == "Content-Security-Policy")
        .unwrap()
        .1;
    csp.contains("img-src mrv: data: https: http:")
}

async fn policy_of(core: &Core, id: i64) -> Option<i64> {
    let dir = core.info().await.unwrap().data_dir;
    let conn = rusqlite::Connection::open(format!("{dir}/mrvmail.sqlite")).unwrap();
    conn.query_row(
        "SELECT value FROM message_properties WHERE message_id = ?1 AND name = 'remote_content_policy'",
        [id],
        |r| r.get(0),
    )
    .ok()
}

#[tokio::test]
async fn blocked_by_default_and_recorded() {
    let (_dir, core) = core_with(vec![newsletter("News <news@news.example.com>", 1)]).await;
    assert!(!loads_remote(&core, 1).await);
    assert_eq!(policy_of(&core, 1).await, Some(1));
}

#[tokio::test]
async fn show_once_opens_one_message_for_this_run() {
    let (_dir, core) = core_with(vec![
        newsletter("News <news@news.example.com>", 1),
        newsletter("News <news@news.example.com>", 2),
    ])
    .await;
    let mut events = core.events().subscribe();
    core.allow_remote_content(MessageId(1), RemoteScope::Once)
        .await
        .unwrap();
    assert_eq!(
        events.recv().await.unwrap(),
        CoreEvent::RemoteContentChanged {
            message_ids: vec![MessageId(1)]
        }
    );
    assert!(loads_remote(&core, 1).await);
    assert!(
        !loads_remote(&core, 2).await,
        "another message from the same sender stays blocked"
    );
    assert!(
        core.list_remote_permissions().await.unwrap().is_empty(),
        "Show once is never saved"
    );
}

#[tokio::test]
async fn always_for_sender_then_removed() {
    let (_dir, core) = core_with(vec![
        newsletter("News <news@news.example.com>", 1),
        newsletter("News <news@news.example.com>", 2),
        newsletter("Other <other@news.example.com>", 3),
    ])
    .await;
    let mut events = core.events().subscribe();
    core.allow_remote_content(MessageId(1), RemoteScope::Sender)
        .await
        .unwrap();
    assert_eq!(
        events.recv().await.unwrap(),
        CoreEvent::RemoteContentChanged {
            message_ids: vec![]
        }
    );
    assert!(loads_remote(&core, 2).await);
    assert!(
        !loads_remote(&core, 3).await,
        "a different address at the same domain stays blocked"
    );
    let listed = core.list_remote_permissions().await.unwrap();
    assert_eq!(
        (listed[0].pattern.as_str(), listed[0].allowed),
        ("news@news.example.com", true)
    );

    assert!(
        core.remove_remote_permission("news@news.example.com".into())
            .await
            .unwrap()
    );
    assert!(!loads_remote(&core, 2).await);
    assert!(
        !core
            .remove_remote_permission("news@news.example.com".into())
            .await
            .unwrap()
    );
}

#[tokio::test]
async fn always_for_domain_covers_every_address() {
    let (_dir, core) = core_with(vec![
        newsletter("News <news@News.Example.com>", 1),
        newsletter("Other <other@news.example.com>", 2),
        newsletter("Elsewhere <a@other.example>", 3),
    ])
    .await;
    core.allow_remote_content(MessageId(1), RemoteScope::Domain)
        .await
        .unwrap();
    assert_eq!(
        core.list_remote_permissions().await.unwrap()[0].pattern,
        "@news.example.com"
    );
    assert!(loads_remote(&core, 2).await);
    assert!(!loads_remote(&core, 3).await);
}

#[tokio::test]
async fn a_message_without_a_sender_cannot_be_allowed_always() {
    let raw =
        RawMessage::from(b"Subject: anon\r\nContent-Type: text/html\r\n\r\n<p>x</p>\r\n".to_vec());
    let (_dir, core) = core_with(vec![raw]).await;
    assert!(
        core.allow_remote_content(MessageId(1), RemoteScope::Sender)
            .await
            .is_err()
    );
    core.allow_remote_content(MessageId(1), RemoteScope::Once)
        .await
        .unwrap();
}

/// What the banner shows: blocked, how many items, from which hosts, and
/// whom "Always for …" would name.
#[tokio::test]
async fn the_detail_summarizes_remote_content() {
    let (_dir, core) = core_with(vec![newsletter("News <news@News.Example.com>", 1)]).await;
    let remote = core.message_detail(MessageId(1)).await.unwrap().remote;
    assert!(remote.blocked);
    assert_eq!(
        (remote.count, remote.hosts.as_slice()),
        (1, ["cdn.example".to_owned()].as_slice())
    );
    assert_eq!(remote.sender.as_deref(), Some("news@news.example.com"));
    assert_eq!(remote.domain.as_deref(), Some("news.example.com"));
    core.allow_remote_content(MessageId(1), RemoteScope::Once)
        .await
        .unwrap();
    assert!(
        !core
            .message_detail(MessageId(1))
            .await
            .unwrap()
            .remote
            .blocked
    );
}
