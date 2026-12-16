use std::sync::Arc;
use std::time::Duration;

use jiff::tz::TimeZone;
use mrv_store::Store;
use mrv_types::{FolderId, Grouping, ViewOptions, ViewRow, ViewSpec};

use super::*;
use crate::live_view::keys::KeyInputs;
use crate::live_view::{Expansion, ViewFilter};

const MESSAGES: i64 = 1_000;

/// 1,000 messages in folder 1, every third also in folder 2; dates repeat in
/// pairs so the id tie-break matters.
async fn seeded() -> (tempfile::TempDir, Store) {
    let dir = tempfile::tempdir().unwrap();
    let store = Store::open(&dir.path().join("db.sqlite"), "test").unwrap();
    store
        .writer()
        .write(|tx| {
            tx.execute_batch(
                "INSERT INTO accounts (kind, display_name, created_at) VALUES ('local', 'L', 0);
                 INSERT INTO folders (account_id, name) VALUES (1, 'Inbox'), (1, 'Other');",
            )?;
            for id in 1..=MESSAGES {
                tx.execute(
                    "INSERT INTO messages (id, account_id, date, received_at) VALUES (?1, 1, ?2, 0)",
                    (id, 1_700_000_000 + id / 2 * 60),
                )?;
                tx.execute("INSERT INTO message_locations (message_id, folder_id) VALUES (?1, 1)", [id])?;
                if id % 3 == 0 {
                    tx.execute("INSERT INTO message_locations (message_id, folder_id) VALUES (?1, 2)", [id])?;
                }
            }
            Ok(())
        })
        .await
        .unwrap();
    (dir, store)
}

fn by_date(descending: bool) -> ViewOptions {
    ViewOptions {
        sort: SortColumn::Date,
        descending,
        grouping: Grouping::Unthreaded,
    }
}

async fn full_keys(store: &Store, spec: ViewSpec, options: ViewOptions) -> Vec<RowKey> {
    let inputs = KeyInputs {
        filter: ViewFilter::from_spec(&spec).unwrap(),
        options,
        expansion: Expansion::default(),
        tz: TimeZone::UTC,
        now: 0,
    };
    store
        .readers()
        .read(move |c| compute_keys(c, &inputs))
        .await
        .unwrap()
}

#[tokio::test]
async fn the_prefix_and_count_match_the_full_order() {
    let (_dir, store) = seeded().await;
    for descending in [true, false] {
        for folders in [vec![FolderId(1)], vec![FolderId(1), FolderId(2)]] {
            let spec = ViewSpec::Folders(folders.clone());
            let full = full_keys(&store, spec, by_date(descending)).await;
            let (prefix, total) = store
                .readers()
                .read(move |c| prefix_and_count(c, &folders, descending))
                .await
                .unwrap();
            assert_eq!(prefix, full[..PREFIX_ROWS as usize]);
            assert_eq!(total as usize, full.len());
        }
    }
}

fn ids(rows: &[ViewRow]) -> Vec<i64> {
    rows.iter()
        .map(|r| match r {
            ViewRow::Message(m) => m.id.0,
            other => panic!("{other:?}"),
        })
        .collect()
}

// ANCHOR: fast_open_test
#[tokio::test(flavor = "multi_thread")]
async fn a_fast_opened_view_answers_at_once_and_pages_past_its_prefix() {
    let (_dir, store) = seeded().await;
    let views = Arc::new(LiveViews::new(store.readers().clone(), TimeZone::UTC));
    let spec = ViewSpec::Folder(FolderId(1));
    let full = full_keys(&store, spec.clone(), by_date(true)).await;
    let full_ids: Vec<i64> = full
        .iter()
        .map(|k| match k {
            RowKey::Message(m) => m.0,
            _ => 0,
        })
        .collect();
    let handle = views.open_view(spec, by_date(true)).await.unwrap();
    assert_eq!(views.view_count(handle).await.unwrap() as usize, full.len());
    let first = views.view_window(handle, 0, 100).await.unwrap();
    assert_eq!(ids(&first.rows), full_ids[..100]);
    let deep = views.view_window(handle, 700, 100).await.unwrap();
    assert_eq!(ids(&deep.rows), full_ids[700..800]);
    assert_eq!(deep.total as usize, full.len());
}
// ANCHOR_END: fast_open_test

#[tokio::test(flavor = "multi_thread")]
async fn the_full_order_arrives_in_the_background() {
    let (_dir, store) = seeded().await;
    let views = Arc::new(LiveViews::new(store.readers().clone(), TimeZone::UTC));
    let handle = views
        .open_view(ViewSpec::Folder(FolderId(1)), by_date(true))
        .await
        .unwrap();
    for _ in 0..200 {
        let partial = views.registry.lock().await.views[&handle]
            .view
            .pending_total
            .is_some();
        if !partial {
            let keys = views.registry.lock().await.views[&handle].view.keys.len();
            assert_eq!(i64::try_from(keys).unwrap(), MESSAGES);
            return;
        }
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
    panic!("the full order never arrived");
}

#[tokio::test(flavor = "multi_thread")]
async fn a_view_closed_at_once_never_builds_its_full_order() {
    let (_dir, store) = seeded().await;
    let views = Arc::new(LiveViews::new(store.readers().clone(), TimeZone::UTC));
    let handle = views
        .open_view(ViewSpec::Folder(FolderId(1)), by_date(true))
        .await
        .unwrap();
    assert!(views.close_view(handle).await);
    // The delayed task finds nothing to finish; reopening still works.
    tokio::time::sleep(FINISH_DELAY + Duration::from_millis(50)).await;
    let again = views
        .open_view(ViewSpec::Folder(FolderId(1)), by_date(true))
        .await
        .unwrap();
    assert_eq!(i64::from(views.view_count(again).await.unwrap()), MESSAGES);
}

#[test]
fn an_order_built_from_older_inputs_is_not_swapped_in() {
    let spec = ViewSpec::Folder(FolderId(1));
    let mut view = LiveView::new(spec, by_date(true), TimeZone::UTC).unwrap();
    view.pending_total = Some(3);
    let generation = view.generation;
    view.set_options(by_date(false));
    assert!(!view.complete(vec![RowKey::Message(MessageId(1))], generation));
    assert!(view.complete(vec![RowKey::Message(MessageId(1))], view.generation));
    assert_eq!(view.count(), 1);
}

#[test]
fn threaded_and_other_sorts_take_the_full_path() {
    let spec = ViewSpec::Folder(FolderId(1));
    let threaded = ViewOptions {
        grouping: Grouping::Threaded,
        ..by_date(true)
    };
    let subject = ViewOptions {
        sort: SortColumn::Subject,
        ..by_date(true)
    };
    assert!(fast_folders(&spec, threaded).is_none());
    assert!(fast_folders(&spec, subject).is_none());
    assert!(fast_folders(&ViewSpec::Unread, by_date(true)).is_none());
    assert_eq!(fast_folders(&spec, by_date(true)), Some(vec![FolderId(1)]));
}
