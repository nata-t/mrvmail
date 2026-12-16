use std::io::Read;

use super::*;

const MESSAGE: &[u8] = b"From: ann@example.invalid\r\nSubject: Lunch\r\n\r\nNoon?\r\n";

fn temp_store() -> (tempfile::TempDir, BlobStore) {
    let dir = tempfile::tempdir().unwrap();
    let store = BlobStore::open_dir(&dir.path().join("blobs")).unwrap();
    (dir, store)
}

#[test]
fn put_then_get_round_trips() {
    let (_dir, store) = temp_store();
    let hash = store.put(MESSAGE).unwrap();
    assert!(store.exists(&hash));
    assert_eq!(store.get(&hash).unwrap(), MESSAGE);

    let mut streamed = Vec::new();
    store
        .open(&hash)
        .unwrap()
        .read_to_end(&mut streamed)
        .unwrap();
    assert_eq!(streamed, MESSAGE);
}

#[test]
fn the_same_bytes_dedupe_and_different_bytes_do_not() {
    let (_dir, store) = temp_store();
    let first = store.put(MESSAGE).unwrap();
    assert_eq!(store.put(MESSAGE).unwrap(), first);
    let other = store.put(b"Subject: other\r\n\r\n").unwrap();
    assert_ne!(other, first);
    assert_eq!(store.get(&other).unwrap(), b"Subject: other\r\n\r\n");
}

#[test]
fn a_missing_blob_is_reported_by_hash() {
    let (_dir, store) = temp_store();
    let hash = BlobHash([7; 32]);
    assert!(!store.exists(&hash));
    let error = store.get(&hash).unwrap_err();
    assert!(matches!(error, StoreError::BlobMissing(ref hex) if *hex == hash.to_string()));
}

/// Backdates a file or folder by two hours.
fn make_old(path: &Path) {
    let two_hours_ago = SystemTime::now() - Duration::from_hours(2);
    File::open(path)
        .unwrap()
        .set_modified(two_hours_ago)
        .unwrap();
}

#[test]
fn opening_sweeps_old_unfinished_writes() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().join("blobs");
    let store = BlobStore::open_dir(&root).unwrap();
    let kept = store.put(MESSAGE).unwrap();
    let crashed = tmp_dir(&root).join("blob-crashed");
    fs::write(&crashed, b"half").unwrap();
    make_old(&crashed);
    fs::create_dir(tmp_dir(&root).join("odd-folder")).unwrap();
    make_old(&tmp_dir(&root).join("odd-folder"));

    let reopened = BlobStore::open_dir(&root).unwrap();
    assert_eq!(fs::read_dir(tmp_dir(&root)).unwrap().count(), 0);
    assert_eq!(reopened.get(&kept).unwrap(), MESSAGE);
}

/// Another process may be writing this one right now.
#[test]
fn opening_keeps_recent_unfinished_writes() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().join("blobs");
    BlobStore::open_dir(&root).unwrap();
    let in_progress = tmp_dir(&root).join("blob-in-progress");
    fs::write(&in_progress, b"half").unwrap();
    BlobStore::open_dir(&root).unwrap();
    assert!(in_progress.exists());
}

#[test]
fn a_large_message_streams_through() {
    let (_dir, store) = temp_store();
    let big: Vec<u8> = (0..2_000_000u32).map(|n| (n % 251) as u8).collect();
    let hash = store.put(&big).unwrap();
    assert_eq!(store.get(&hash).unwrap(), big);
    let on_disk = fs::metadata(path_for(store.root(), &hash)).unwrap().len();
    assert!(
        on_disk < big.len() as u64 / 10,
        "compressed to {on_disk} bytes"
    );
}

fn pending(finished: crate::Finished) -> crate::PendingBlob {
    match finished {
        crate::Finished::Pending(blob) => blob,
        crate::Finished::Present(hash) => panic!("{hash} was already stored"),
    }
}

// ANCHOR: settle_test
#[test]
fn unsynced_blobs_appear_only_once_settled() {
    let (_dir, store) = temp_store();
    let first = pending(store.put_unsynced(MESSAGE).unwrap());
    let again = pending(store.put_unsynced(MESSAGE).unwrap());
    let hash = first.hash();
    assert!(!store.exists(&hash), "not visible before settle");
    store.settle(vec![first, again]).unwrap();
    assert_eq!(store.get(&hash).unwrap(), MESSAGE);
    let leftovers = std::fs::read_dir(super::tmp_dir(store.root()))
        .unwrap()
        .count();
    assert_eq!(leftovers, 0, "no temporary files remain");
}
// ANCHOR_END: settle_test

#[test]
fn bytes_already_stored_are_not_written_again() {
    let (_dir, store) = temp_store();
    let hash = store.put(MESSAGE).unwrap();
    match store.put_unsynced(MESSAGE).unwrap() {
        crate::Finished::Present(present) => assert_eq!(present, hash),
        crate::Finished::Pending(_) => panic!("stored twice"),
    }
    store.settle(Vec::new()).unwrap();
}
