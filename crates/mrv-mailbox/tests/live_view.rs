//! Ported from Thunderbird's
//! `mailnews/db/panorama/test/xpcshell/test_liveView.js`, on its fixture
//! `db/messages.sql`: ten messages in folders A and C. An un-initialised
//! Panorama view shows every message; ours shows `Folders([A, B, C])`, which
//! here is the same set. Also: change events, and the open-view cap.
#![allow(clippy::unwrap_used)]

use std::sync::{Arc, Mutex};

use mrv_mailbox::{MAX_OPEN_VIEWS, MailboxError, MailboxEvents, MailboxService};
use mrv_types::{FolderId, MessageId, SortColumn, ViewHandle, ViewOptions, ViewRow, ViewSpec};

#[path = "support/live_view_fixture.rs"]
mod fixture;
use fixture::{A, B, C, seeded};

#[derive(Default)]
struct Recorder(Mutex<Vec<Vec<ViewHandle>>>);

impl MailboxEvents for Recorder {
    fn messages_ingested(&self, _: &[MessageId]) {}
    fn folder_counts_changed(&self, _: &[FolderId]) {}
    fn views_changed(&self, views: &[ViewHandle]) {
        self.0.lock().unwrap().push(views.to_vec());
    }
}

/// (message IDs in order, unread count) for a view with these options.
async fn select(
    mailbox: &MailboxService,
    spec: ViewSpec,
    options: ViewOptions,
) -> (Vec<i64>, usize) {
    let views = mailbox.views();
    let handle = views.open_view(spec, options).await.unwrap();
    let window = views.view_window(handle, 0, 100).await.unwrap();
    views.close_view(handle).await;
    let messages: Vec<_> = window
        .rows
        .iter()
        .filter_map(|r| {
            if let ViewRow::Message(m) = r {
                Some(m)
            } else {
                None
            }
        })
        .collect();
    let unread = messages.iter().filter(|m| m.flags & 1 == 0).count();
    (messages.iter().map(|m| m.id.0).collect(), unread)
}

async fn plain(mailbox: &MailboxService, spec: ViewSpec) -> (Vec<i64>, usize) {
    select(mailbox, spec, ViewOptions::default()).await
}

fn all() -> ViewSpec {
    ViewSpec::Folders(vec![A, B, C])
}

#[tokio::test]
async fn test_init_with_folder_and_folders() {
    let (_dir, mailbox, _) = seeded(Arc::new(Recorder::default())).await;
    assert_eq!(
        plain(&mailbox, ViewSpec::Folder(A)).await,
        (vec![4, 3, 2, 1], 3)
    );
    assert_eq!(plain(&mailbox, all()).await, ((1..=10).rev().collect(), 6));
    let empty = mailbox
        .views()
        .open_view(ViewSpec::Folders(vec![]), ViewOptions::default())
        .await;
    assert!(matches!(empty, Err(MailboxError::InvalidView(_))));
}

#[tokio::test]
async fn test_init_with_tag_unread_and_flagged() {
    let (_dir, mailbox, _) = seeded(Arc::new(Recorder::default())).await;
    assert_eq!(
        plain(&mailbox, ViewSpec::Tag("$label1".into())).await,
        (vec![8, 3, 2], 2)
    );
    assert_eq!(
        plain(&mailbox, ViewSpec::Unread).await,
        (vec![9, 8, 7, 4, 2, 1], 6)
    );
    assert_eq!(
        plain(&mailbox, ViewSpec::Flagged).await,
        (vec![10, 4, 3], 1)
    );
}

#[tokio::test]
async fn test_init_with_date_range() {
    let (_dir, mailbox, _) = seeded(Arc::new(Recorder::default())).await;
    let everything = ViewSpec::DateRange {
        start: 0,
        end: 4_000_000_000_000,
    };
    assert_eq!(
        plain(&mailbox, everything).await,
        ((1..=10).rev().collect(), 6)
    );
    // Thunderbird's 1600000000000000 µs, in milliseconds.
    let before_2021 = ViewSpec::DateRange {
        start: 0,
        end: 1_600_000_000_000,
    };
    assert_eq!(plain(&mailbox, before_2021).await.0, [4, 3, 2, 1]);
}

fn sorted(sort: SortColumn, descending: bool) -> ViewOptions {
    ViewOptions {
        sort,
        descending,
        ..ViewOptions::default()
    }
}

#[tokio::test]
async fn test_sort() {
    let (_dir, mailbox, store) = seeded(Arc::new(Recorder::default())).await;
    let ids = |options| select(&mailbox, all(), options);
    assert_eq!(
        ids(sorted(SortColumn::Date, false)).await.0,
        (1..=10).collect::<Vec<_>>()
    );
    assert_eq!(
        ids(sorted(SortColumn::Date, true)).await.0,
        (1..=10).rev().collect::<Vec<_>>()
    );
    // Subjects A–Z: "Balanced static project déjà vu" (8) first, "Virtual…" (9) last.
    let subjects_up = [8, 10, 7, 1, 2, 4, 6, 3, 5, 9];
    assert_eq!(ids(sorted(SortColumn::Subject, false)).await.0, subjects_up);
    let mut subjects_down = subjects_up;
    subjects_down.reverse();
    assert_eq!(
        ids(sorted(SortColumn::Subject, true)).await.0,
        subjects_down
    );
    let read = |order: Vec<i64>| fixture::flags_of(&store, order, 1);
    assert_eq!(
        read(ids(sorted(SortColumn::ReadFlag, true)).await.0).await,
        [1, 1, 1, 1, 0, 0, 0, 0, 0, 0]
    );
    assert_eq!(
        read(ids(sorted(SortColumn::ReadFlag, false)).await.0).await,
        [0, 0, 0, 0, 0, 0, 1, 1, 1, 1]
    );
    let marked = |order: Vec<i64>| fixture::flags_of(&store, order, 4);
    assert_eq!(
        marked(ids(sorted(SortColumn::MarkedFlag, false)).await.0).await,
        [4, 4, 4, 0, 0, 0, 0, 0, 0, 0]
    );
    assert_eq!(
        marked(ids(sorted(SortColumn::MarkedFlag, true)).await.0).await,
        [0, 0, 0, 0, 0, 0, 0, 4, 4, 4]
    );
}

#[tokio::test]
async fn test_emoji_characters() {
    let (_dir, mailbox, store) = seeded(Arc::new(Recorder::default())).await;
    let added = fixture::add_message(&store, "🤷‍♂️", "🤦‍♂️", A).await;
    let views = mailbox.views();
    let handle = views
        .open_view(ViewSpec::Folder(A), ViewOptions::default())
        .await
        .unwrap();
    let window = views.view_window(handle, 0, 1).await.unwrap();
    let ViewRow::Message(first) = &window.rows[0] else {
        panic!()
    };
    assert_eq!(first.id, added);
    assert_eq!(
        (first.sender.as_deref(), first.subject.as_deref()),
        (Some("🤷‍♂️"), Some("🤦‍♂️"))
    );
}

#[tokio::test]
async fn new_mail_rebuilds_only_the_views_it_matches() {
    let recorder = Arc::new(Recorder::default());
    let (_dir, mailbox, store) = seeded(Arc::clone(&recorder) as Arc<dyn MailboxEvents>).await;
    let views = mailbox.views();
    let folder_a = views
        .open_view(ViewSpec::Folder(A), ViewOptions::default())
        .await
        .unwrap();
    let folder_b = views
        .open_view(ViewSpec::Folder(B), ViewOptions::default())
        .await
        .unwrap();
    let id = fixture::add_message(&store, "Ann", "Fresh", A).await;
    // Two reports within the coalescing window make one round.
    mailbox.events().messages_ingested(&[id]);
    mailbox.events().messages_ingested(&[id]);
    tokio::time::sleep(mrv_mailbox::COALESCE * 3).await;
    assert_eq!(*recorder.0.lock().unwrap(), [vec![folder_a]]);
    assert_eq!(views.view_count(folder_a).await.unwrap(), 5);
    assert_eq!(views.view_count(folder_b).await.unwrap(), 0);
}

#[tokio::test]
async fn the_least_recently_used_view_closes_past_the_cap() {
    let (_dir, mailbox, _) = seeded(Arc::new(Recorder::default())).await;
    let views = mailbox.views();
    let first = views
        .open_view(ViewSpec::Folder(A), ViewOptions::default())
        .await
        .unwrap();
    let second = views
        .open_view(ViewSpec::Folder(A), ViewOptions::default())
        .await
        .unwrap();
    views.view_count(first).await.unwrap(); // `second` is now the least recently used
    for _ in 2..=MAX_OPEN_VIEWS {
        views
            .open_view(ViewSpec::Folder(C), ViewOptions::default())
            .await
            .unwrap();
    }
    assert!(views.view_count(first).await.is_ok());
    assert!(matches!(
        views.view_count(second).await,
        Err(MailboxError::UnknownView(_))
    ));
}
