use std::sync::{Arc, Barrier, mpsc};
use std::time::Duration;

use tokio::time::timeout;

use super::*;
use crate::{StoreError, open_database, spawn_writer};

const SOON: Duration = Duration::from_secs(5);

fn temp_db() -> (tempfile::TempDir, std::path::PathBuf) {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("db.sqlite");
    open_database(&path)
        .unwrap()
        .execute_batch("CREATE TABLE t (n INTEGER);")
        .unwrap();
    (dir, path)
}

fn count(conn: &rusqlite::Connection) -> Result<i64, StoreError> {
    Ok(conn.query_row("SELECT count(*) FROM t", [], |r| r.get(0))?)
}

#[tokio::test(flavor = "multi_thread")]
async fn reads_proceed_during_a_long_write() {
    let (_dir, path) = temp_db();
    let pool = ReadPool::open(&path, READERS).unwrap();
    let (writer, _thread) = spawn_writer(open_database(&path).unwrap()).unwrap();
    let (inserted_tx, inserted_rx) = mpsc::channel();
    let (release_tx, release_rx) = mpsc::channel::<()>();

    let write = tokio::spawn(async move {
        writer
            .write(move |tx| {
                tx.execute("INSERT INTO t VALUES (1)", [])?;
                inserted_tx.send(()).unwrap();
                release_rx.recv().unwrap(); // hold the write transaction open
                Ok(())
            })
            .await
    });
    tokio::task::spawn_blocking(move || inserted_rx.recv().unwrap())
        .await
        .unwrap();

    // The write is still open: readers see the last committed state at once.
    let during = timeout(SOON, pool.read(count)).await.unwrap().unwrap();
    assert_eq!(during, 0);

    release_tx.send(()).unwrap();
    write.await.unwrap().unwrap();
    assert_eq!(pool.read(count).await.unwrap(), 1);
}

#[tokio::test]
async fn readers_cannot_write() {
    let (_dir, path) = temp_db();
    let pool = ReadPool::open(&path, 1).unwrap();
    let result = pool
        .read(|conn| Ok(conn.execute("INSERT INTO t VALUES (1)", [])?))
        .await;
    assert!(matches!(result, Err(StoreError::Sqlite(_))));
}

#[tokio::test(flavor = "multi_thread")]
async fn a_fifth_reader_waits_for_a_free_connection() {
    let (_dir, path) = temp_db();
    let pool = ReadPool::open(&path, READERS).unwrap();
    // Each busy reader holds its connection until `release` drops, and says
    // when it is inside its read, so the fifth starts only once all four are.
    let release = Arc::new(Barrier::new(READERS + 1));
    let (entered_tx, entered_rx) = mpsc::channel::<()>();
    let busy: Vec<_> = (0..READERS)
        .map(|_| {
            let (pool, release, entered) = (pool.clone(), Arc::clone(&release), entered_tx.clone());
            tokio::spawn(async move {
                pool.read(move |_| {
                    entered.send(()).unwrap();
                    release.wait();
                    Ok(())
                })
                .await
            })
        })
        .collect();
    tokio::task::spawn_blocking(move || (0..READERS).for_each(|_| entered_rx.recv().unwrap()))
        .await
        .unwrap();

    let fifth = tokio::spawn({
        let pool = pool.clone();
        async move { pool.read(count).await }
    });
    tokio::time::sleep(Duration::from_millis(200)).await;
    assert!(!fifth.is_finished());

    tokio::task::spawn_blocking(move || release.wait())
        .await
        .unwrap();
    for task in busy {
        task.await.unwrap().unwrap();
    }
    assert_eq!(timeout(SOON, fifth).await.unwrap().unwrap().unwrap(), 0);
}

#[tokio::test(flavor = "multi_thread")]
async fn a_panicking_read_gives_its_connection_back() {
    let (_dir, path) = temp_db();
    let pool = ReadPool::open(&path, READERS).unwrap();
    let result: Result<(), StoreError> = pool.read(|_| panic!("boom")).await;
    assert!(matches!(result, Err(StoreError::ReaderGone)));

    // All four connections must be free again for these to meet.
    let barrier = Arc::new(Barrier::new(READERS));
    let reads: Vec<_> = (0..READERS)
        .map(|_| {
            let (pool, barrier) = (pool.clone(), Arc::clone(&barrier));
            tokio::spawn(async move {
                pool.read(move |conn| {
                    barrier.wait();
                    count(conn)
                })
                .await
            })
        })
        .collect();
    for read in reads {
        timeout(SOON, read).await.unwrap().unwrap().unwrap();
    }
}

#[tokio::test]
async fn every_connection_has_the_locale_collation() {
    let (_dir, path) = temp_db();
    let pool = ReadPool::open(&path, 1).unwrap();
    let less: bool = pool
        .read(|conn| Ok(conn.query_row("SELECT 'a' < 'B' COLLATE locale", [], |r| r.get(0))?))
        .await
        .unwrap();
    assert!(less);
}
