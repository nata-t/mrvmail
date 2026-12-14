use jiff::civil::date;
use mrv_store::Store;
use mrv_types::{FolderId, Grouping, MessageId, SortColumn};

use super::*;

/// Noon UTC, 20 June 2026.
fn now() -> i64 {
    date(2026, 6, 20)
        .at(12, 0, 0, 0)
        .to_zoned_datetime(TimeZone::UTC)
        .unwrap()
        .timestamp()
        .as_second()
}

/// (id, thread, seconds before now, folder, subject). Message 5 is from 2020.
const MESSAGES: [(i64, i64, i64, i64, &str); 6] = [
    (1, 1, 3_600, 1, "Budget"),
    (2, 1, 3 * 86_400, 1, "Budget"),
    (3, 2, 1_800, 1, "Lunch"),
    (4, 2, 2 * 86_400, 2, "Lunch"),
    (5, 3, -1, 1, "Archive"),
    (6, 1, 26 * 3_600, 1, "Budget"),
];

async fn store() -> (tempfile::TempDir, Store) {
    let dir = tempfile::tempdir().unwrap();
    let store = Store::open(&dir.path().join("db.sqlite"), "test").unwrap();
    let now = now();
    store
        .writer()
        .write(move |tx| {
            tx.execute_batch(
                "INSERT INTO accounts (kind, display_name, created_at) VALUES ('local', 'L', 0);
                 INSERT INTO folders (account_id, name) VALUES (1, 'Inbox'), (1, 'Other');
                 INSERT INTO threads (account_id, last_date) VALUES (1, 0), (1, 0), (1, 0);",
            )?;
            for (id, thread, ago, folder, subject) in MESSAGES {
                let date = if ago < 0 { 1_578_225_600 } else { now - ago };
                tx.execute(
                    "INSERT INTO messages (id, account_id, thread_id, date, received_at, subject_key) VALUES (?1, 1, ?2, ?3, 0, ?4)",
                    (id, thread, date, subject),
                )?;
                tx.execute("INSERT INTO message_locations (message_id, folder_id) VALUES (?1, ?2)", (id, folder))?;
            }
            Ok(())
        })
        .await
        .unwrap();
    (dir, store)
}

fn options(sort: SortColumn, descending: bool, grouping: Grouping) -> ViewOptions {
    ViewOptions {
        sort,
        descending,
        grouping,
    }
}

async fn keys_of(store: &Store, view: &mut LiveView) -> Vec<RowKey> {
    view.rebuild(store.readers(), now()).await.unwrap();
    view.keys().to_vec()
}

fn m(id: i64) -> RowKey {
    RowKey::Message(MessageId(id))
}

/// A thread row and its newest message in the Inbox view.
fn t(id: i64) -> RowKey {
    let newest = match id {
        1 => 1,
        2 => 3,
        _ => 5,
    };
    RowKey::Thread {
        thread: ThreadId(id),
        newest: MessageId(newest),
    }
}

fn g(key: &str, count: u32) -> RowKey {
    RowKey::Group {
        key: key.into(),
        count,
    }
}

fn inbox(options: ViewOptions) -> LiveView {
    LiveView::new(ViewSpec::Folder(FolderId(1)), options, TimeZone::UTC).unwrap()
}

#[tokio::test]
async fn unthreaded_lists_the_folders_messages_newest_first() {
    let (_dir, store) = store().await;
    let mut view = inbox(ViewOptions::default());
    assert_eq!(
        keys_of(&store, &mut view).await,
        [m(3), m(1), m(6), m(2), m(5)]
    );
}

#[tokio::test]
async fn threads_sort_by_their_newest_message_and_open_oldest_first() {
    let (_dir, store) = store().await;
    let mut view = inbox(options(SortColumn::Date, true, Grouping::Threaded));
    assert_eq!(keys_of(&store, &mut view).await, [t(2), t(1), t(3)]);

    view.set_expanded(ThreadId(1), true);
    assert_eq!(
        keys_of(&store, &mut view).await,
        [t(2), t(1), m(2), m(6), m(1), t(3)]
    );
}

#[tokio::test]
async fn expand_all_with_exceptions_and_only_the_views_messages() {
    let (_dir, store) = store().await;
    let mut view = inbox(options(SortColumn::Date, true, Grouping::Threaded));
    view.set_all_expanded(true);
    view.set_expanded(ThreadId(1), false);
    // Message 4 is in thread 2 but in another folder, so it isn't listed.
    assert_eq!(
        keys_of(&store, &mut view).await,
        [t(2), m(3), t(1), t(3), m(5)]
    );
    assert!(view.is_expanded(ThreadId(2)) && !view.is_expanded(ThreadId(1)));
    view.set_all_expanded(false);
    assert_eq!(keys_of(&store, &mut view).await, [t(2), t(1), t(3)]);
}

#[tokio::test]
async fn date_groups_put_a_heading_before_each_bucket() {
    let (_dir, store) = store().await;
    let mut view = inbox(options(SortColumn::Date, true, Grouping::GroupedBySort));
    assert_eq!(
        keys_of(&store, &mut view).await,
        [
            g("today", 2),
            m(3),
            m(1),
            g("yesterday", 1),
            m(6),
            g("last-7-days", 1),
            m(2),
            g("2020", 1),
            m(5)
        ]
    );
}

#[tokio::test]
async fn subject_groups_list_the_newest_message_first() {
    let (_dir, store) = store().await;
    let mut view = inbox(options(SortColumn::Subject, false, Grouping::GroupedBySort));
    assert_eq!(
        keys_of(&store, &mut view).await,
        [
            g("Archive", 1),
            m(5),
            g("Budget", 3),
            m(1),
            m(6),
            m(2),
            g("Lunch", 1),
            m(3)
        ]
    );
}

#[tokio::test]
async fn changing_options_takes_effect_on_rebuild() {
    let (_dir, store) = store().await;
    let mut view = inbox(ViewOptions::default());
    keys_of(&store, &mut view).await;
    view.set_options(options(SortColumn::Date, false, Grouping::Unthreaded));
    assert_eq!(
        keys_of(&store, &mut view).await,
        [m(5), m(2), m(6), m(1), m(3)]
    );
}
