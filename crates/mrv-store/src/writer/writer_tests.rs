use rusqlite::{Connection, OptionalExtension};

use super::*;
use crate::{StoreError, open_database};

fn writer_on_temp_db() -> (tempfile::TempDir, WriterHandle, std::thread::JoinHandle<()>) {
    let dir = tempfile::tempdir().unwrap();
    let conn = open_database(&dir.path().join("db.sqlite")).unwrap();
    conn.execute_batch("CREATE TABLE log (seq INTEGER PRIMARY KEY, writer INTEGER NOT NULL);")
        .unwrap();
    let (handle, thread) = spawn_writer(conn).unwrap();
    (dir, handle, thread)
}

/// Reads the last sequence number and appends the next one. Two jobs running
/// at once would read the same value and one insert would fail.
fn append(tx: &rusqlite::Transaction<'_>, writer: i64) -> Result<i64, StoreError> {
    let last: Option<i64> = tx
        .query_row("SELECT max(seq) FROM log", [], |r| r.get(0))
        .optional()?
        .flatten();
    let next = last.unwrap_or(0) + 1;
    tx.execute(
        "INSERT INTO log (seq, writer) VALUES (?1, ?2)",
        (next, writer),
    )?;
    Ok(next)
}

#[tokio::test(flavor = "multi_thread", worker_threads = 8)]
async fn a_thousand_concurrent_writes_all_land_in_order() {
    let (dir, writer, _thread) = writer_on_temp_db();
    let tasks: Vec<_> = (0..1000)
        .map(|n| {
            let writer = writer.clone();
            tokio::spawn(async move { writer.write(move |tx| append(tx, n)).await })
        })
        .collect();
    let mut seqs = Vec::new();
    for task in tasks {
        seqs.push(task.await.unwrap().unwrap());
    }
    seqs.sort_unstable();
    assert_eq!(seqs, (1..=1000).collect::<Vec<_>>());

    let conn = Connection::open(dir.path().join("db.sqlite")).unwrap();
    let rows: i64 = conn
        .query_row("SELECT count(*) FROM log", [], |r| r.get(0))
        .unwrap();
    assert_eq!(rows, 1000);
}

/// On a current-thread runtime, spawned tasks first run in spawn order, and the
/// channel hands out room first come, first served. 300 jobs overfill the
/// 256-slot queue, so the last ones also wait in order.
#[tokio::test(flavor = "current_thread")]
async fn jobs_run_in_the_order_they_were_queued() {
    let (_dir, writer, _thread) = writer_on_temp_db();
    let tasks: Vec<_> = (0..300)
        .map(|n| {
            let writer = writer.clone();
            tokio::spawn(async move { writer.write(move |tx| append(tx, n)).await })
        })
        .collect();
    let mut seqs = Vec::new();
    for task in tasks {
        seqs.push(task.await.unwrap().unwrap());
    }
    assert_eq!(seqs, (1..=300).collect::<Vec<_>>());
}

#[tokio::test]
async fn an_error_rolls_the_transaction_back() {
    let (dir, writer, _thread) = writer_on_temp_db();
    let result: Result<(), StoreError> = writer
        .write(|tx| {
            append(tx, 1)?;
            Err(StoreError::WalUnavailable("forced".into()))
        })
        .await;
    assert!(matches!(result, Err(StoreError::WalUnavailable(_))));
    let conn = Connection::open(dir.path().join("db.sqlite")).unwrap();
    let rows: i64 = conn
        .query_row("SELECT count(*) FROM log", [], |r| r.get(0))
        .unwrap();
    assert_eq!(rows, 0);
}

#[tokio::test]
async fn the_thread_ends_when_every_handle_is_dropped() {
    let (_dir, writer, thread) = writer_on_temp_db();
    writer.write(|tx| append(tx, 0)).await.unwrap();
    drop(writer);
    tokio::task::spawn_blocking(move || thread.join().unwrap())
        .await
        .unwrap();
}
