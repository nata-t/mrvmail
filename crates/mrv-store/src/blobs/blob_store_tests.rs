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

#[test]
fn opening_sweeps_unfinished_writes() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().join("blobs");
    let store = BlobStore::open_dir(&root).unwrap();
    let kept = store.put(MESSAGE).unwrap();
    fs::write(tmp_dir(&root).join("blob-crashed"), b"half").unwrap();
    fs::create_dir(tmp_dir(&root).join("odd-folder")).unwrap();

    let reopened = BlobStore::open_dir(&root).unwrap();
    assert_eq!(fs::read_dir(tmp_dir(&root)).unwrap().count(), 0);
    assert_eq!(reopened.get(&kept).unwrap(), MESSAGE);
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
