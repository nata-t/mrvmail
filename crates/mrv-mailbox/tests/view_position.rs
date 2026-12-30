//! Where a row is after the view changes (10.6.1): the UI's scroll anchor.
#![allow(clippy::unwrap_used)]

use std::sync::Arc;

use mrv_mailbox::{MailboxError, NoEvents};
use mrv_types::{Grouping, MessageId, ViewOptions, ViewSpec};

#[path = "support/live_view_fixture.rs"]
// Shared with live_view.rs, which uses the rest of it.
#[allow(dead_code)]
mod fixture;
use fixture::{A, C, add_message, seeded};

fn newest_first() -> ViewOptions {
    ViewOptions {
        descending: true,
        ..ViewOptions::default()
    }
}

#[tokio::test]
async fn view_position_moves_down_when_new_mail_lands_above() {
    let (_dir, mailbox, store) = seeded(Arc::new(NoEvents)).await;
    let spec = ViewSpec::Folders(vec![A, C]);
    let handle = mailbox
        .views()
        .open_view(spec, newest_first())
        .await
        .unwrap();
    let anchor = MessageId(4);
    let before = mailbox
        .view_position(handle, anchor)
        .await
        .unwrap()
        .unwrap();

    add_message(&store, "New Sender", "Fresh", A).await;
    mailbox
        .views()
        .update_view(handle, newest_first())
        .await
        .unwrap();

    let after = mailbox.view_position(handle, anchor).await.unwrap();
    assert_eq!(after, Some(before + 1));
}

#[tokio::test]
async fn view_position_is_none_for_a_message_the_view_lacks() {
    let (_dir, mailbox, _store) = seeded(Arc::new(NoEvents)).await;
    let handle = mailbox
        .views()
        .open_view(ViewSpec::Folders(vec![C]), newest_first())
        .await
        .unwrap();
    // Message 1 lives in folder A.
    assert_eq!(
        mailbox.view_position(handle, MessageId(1)).await.unwrap(),
        None
    );
}

#[tokio::test]
async fn view_position_finds_a_thread_row_by_its_newest_message() {
    let (_dir, mailbox, _store) = seeded(Arc::new(NoEvents)).await;
    let threaded = ViewOptions {
        grouping: Grouping::Threaded,
        ..newest_first()
    };
    let handle = mailbox
        .views()
        .open_view(ViewSpec::Folders(vec![A, C]), threaded)
        .await
        .unwrap();
    // Every fixture message is its own thread: row order is date order.
    assert_eq!(
        mailbox.view_position(handle, MessageId(10)).await.unwrap(),
        Some(0)
    );
}

#[tokio::test]
async fn view_position_of_a_closed_view_is_an_error() {
    let (_dir, mailbox, _store) = seeded(Arc::new(NoEvents)).await;
    let handle = mailbox
        .views()
        .open_view(ViewSpec::Folders(vec![A]), newest_first())
        .await
        .unwrap();
    mailbox.views().close_view(handle).await;
    let error = mailbox
        .view_position(handle, MessageId(1))
        .await
        .unwrap_err();
    assert!(matches!(error, MailboxError::UnknownView(_)));
}
