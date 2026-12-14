//! Windows of a 10,000-message view equal the same slice of a full select.
#![allow(clippy::unwrap_used)]

use jiff::tz::TimeZone;
use mrv_mailbox::LiveView;
use mrv_store::{Store, update_thread_stats};
use mrv_types::{FolderId, Grouping, SortColumn, ThreadId, ViewOptions, ViewRow, ViewSpec};

const MESSAGES: i64 = 10_000;
/// Five messages per thread.
const PER_THREAD: i64 = 5;

/// Dates repeat every 7 messages within an hour, so ordering needs care, but
/// no two messages share a date.
fn date_of(id: i64) -> i64 {
    1_700_000_000 + (id % 7) * 60 + id / 7 * 3_600
}

async fn seeded() -> (tempfile::TempDir, Store) {
    let dir = tempfile::tempdir().unwrap();
    let store = Store::open(&dir.path().join("db.sqlite"), "test").unwrap();
    store
        .writer()
        .write(|tx| {
            tx.execute_batch(
                "INSERT INTO accounts (kind, display_name, created_at) VALUES ('local', 'L', 0);
                 INSERT INTO folders (account_id, name) VALUES (1, 'Inbox');",
            )?;
            for thread in 1..=MESSAGES / PER_THREAD {
                tx.execute("INSERT INTO threads (id, account_id, last_date) VALUES (?1, 1, 0)", [thread])?;
            }
            for id in 1..=MESSAGES {
                let (thread, date, flags) = ((id - 1) / PER_THREAD + 1, date_of(id), id % 3 == 0);
                tx.execute(
                    "INSERT INTO messages (id, account_id, thread_id, date, received_at, subject, flags) VALUES (?1, 1, ?2, ?3, 0, ?4, ?5)",
                    (id, thread, date, format!("Message {id}"), i64::from(flags)),
                )?;
                tx.execute("INSERT INTO message_locations (message_id, folder_id) VALUES (?1, 1)", [id])?;
            }
            for thread in 1..=MESSAGES / PER_THREAD {
                update_thread_stats(tx, ThreadId(thread))?;
            }
            Ok(())
        })
        .await
        .unwrap();
    (dir, store)
}

async fn view(store: &Store, grouping: Grouping) -> LiveView {
    let options = ViewOptions {
        sort: SortColumn::Date,
        descending: true,
        grouping,
    };
    let mut view = LiveView::new(ViewSpec::Folder(FolderId(1)), options, TimeZone::UTC).unwrap();
    view.rebuild(store.readers(), 1_800_000_000).await.unwrap();
    view
}

/// (id, subject) for `limit` rows at `offset` of the folder, newest first.
async fn full_select(store: &Store, offset: i64, limit: i64) -> Vec<(i64, String)> {
    store
        .readers()
        .read(move |c| {
            let sql =
                "SELECT id, subject FROM messages ORDER BY date DESC, id DESC LIMIT ?1 OFFSET ?2";
            let mut stmt = c.prepare(sql)?;
            let rows = stmt.query_map([limit, offset], |r| Ok((r.get(0)?, r.get(1)?)))?;
            Ok(rows.collect::<Result<_, _>>()?)
        })
        .await
        .unwrap()
}

fn messages(rows: &[ViewRow]) -> Vec<(i64, String)> {
    rows.iter()
        .map(|row| match row {
            ViewRow::Message(m) => (m.id.0, m.subject.clone().unwrap()),
            other => panic!("not a message row: {other:?}"),
        })
        .collect()
}

#[tokio::test]
async fn a_window_in_the_middle_matches_a_full_select() {
    let (_dir, store) = seeded().await;
    let view = view(&store, Grouping::Unthreaded).await;
    assert_eq!(view.count(), 10_000);
    let window = view.window(store.readers(), 5_000, 100).await.unwrap();
    assert_eq!(
        (window.offset, window.total, window.rows.len()),
        (5_000, 10_000, 100)
    );
    assert_eq!(
        messages(&window.rows),
        full_select(&store, 5_000, 100).await
    );
}

#[tokio::test]
async fn the_last_window_is_clamped() {
    let (_dir, store) = seeded().await;
    let view = view(&store, Grouping::Unthreaded).await;
    let window = view.window(store.readers(), 9_990, 100).await.unwrap();
    assert_eq!((window.offset, window.rows.len()), (9_990, 10));
    assert_eq!(
        view.window(store.readers(), 20_000, 5)
            .await
            .unwrap()
            .rows
            .len(),
        0
    );
}

#[tokio::test]
async fn thread_rows_show_their_newest_message_and_whole_thread_counts() {
    let (_dir, store) = seeded().await;
    let view = view(&store, Grouping::Threaded).await;
    assert_eq!(view.count(), 2_000);
    let window = view.window(store.readers(), 1_000, 3).await.unwrap();
    for row in &window.rows {
        let ViewRow::Thread(thread) = row else {
            panic!("{row:?}")
        };
        let members = (thread.thread_id.0 - 1) * PER_THREAD + 1..=thread.thread_id.0 * PER_THREAD;
        let newest = members.clone().max_by_key(|&id| date_of(id)).unwrap();
        assert_eq!(thread.newest.id.0, newest);
        let unread = u32::try_from(members.filter(|id| id % 3 != 0).count()).unwrap();
        assert_eq!((thread.message_count, thread.unread_count), (5, unread));
        assert!(!thread.expanded);
    }
}

#[tokio::test]
async fn a_sender_without_a_name_shows_its_bare_address() {
    let (_dir, store) = seeded().await;
    store
        .writer()
        .write(|tx| {
            tx.execute_batch(
                "UPDATE messages SET sender = '<ann@example.test>' WHERE id = 10000;
                 UPDATE messages SET sender = 'Bo <bo@example.test>', sender_name = 'Bo' WHERE id = 9999;",
            )?;
            Ok(())
        })
        .await
        .unwrap();
    let view = view(&store, Grouping::Unthreaded).await;
    let window = view.window(store.readers(), 0, 2).await.unwrap();
    let shown: Vec<_> = window
        .rows
        .iter()
        .map(|row| match row {
            ViewRow::Message(m) => (m.sender.clone(), m.sender_name.clone()),
            other => panic!("{other:?}"),
        })
        .collect();
    let some = |s: &str| Some(s.to_owned());
    assert_eq!(
        shown,
        [
            (some("<ann@example.test>"), some("ann@example.test")),
            (some("Bo <bo@example.test>"), some("Bo")),
        ]
    );
}
