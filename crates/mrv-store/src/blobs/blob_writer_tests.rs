use std::io::{Read, Write};

use super::*;

const MESSAGE: &[u8] = b"From: ann@example.invalid\r\nSubject: Lunch\r\n\r\nNoon?\r\n";

fn files_in(dir: &Path) -> Vec<PathBuf> {
    let Ok(entries) = fs::read_dir(dir) else {
        return Vec::new();
    };
    entries.map(|e| e.unwrap().path()).collect()
}

fn write_blob(root: &Path, bytes: &[u8]) -> BlobHash {
    let mut writer = BlobWriter::new(root).unwrap();
    writer.write_all(bytes).unwrap();
    writer.finish().unwrap()
}

#[test]
fn finish_stores_compressed_bytes_under_their_hash() {
    let root = tempfile::tempdir().unwrap();
    let hash = write_blob(root.path(), MESSAGE);
    assert_eq!(hash.0, *blake3::hash(MESSAGE).as_bytes());

    let path = path_for(root.path(), &hash);
    let mut decoded = Vec::new();
    zstd::Decoder::new(File::open(&path).unwrap())
        .unwrap()
        .read_to_end(&mut decoded)
        .unwrap();
    assert_eq!(decoded, MESSAGE);
    assert_eq!(files_in(&tmp_dir(root.path())), Vec::<PathBuf>::new());
}

/// Thunderbird has no test for rollback (`TestMsgMboxWrite.cpp` `BadMessages`
/// only round-trips headerless messages), so this one is ours.
#[test]
fn dropping_a_half_written_writer_leaves_no_file() {
    let root = tempfile::tempdir().unwrap();
    let mut writer = BlobWriter::new(root.path()).unwrap();
    writer.write_all(&MESSAGE[..10]).unwrap();
    writer.flush().unwrap();
    assert_eq!(files_in(&tmp_dir(root.path())).len(), 1);

    drop(writer);
    assert_eq!(files_in(&tmp_dir(root.path())), Vec::<PathBuf>::new());
    let hash_dirs: Vec<_> = files_in(root.path())
        .into_iter()
        .filter(|p| !p.ends_with("tmp"))
        .collect();
    assert!(hash_dirs.is_empty(), "{hash_dirs:?}");
}

#[test]
fn the_same_bytes_twice_keep_one_file() {
    let root = tempfile::tempdir().unwrap();
    let first = write_blob(root.path(), MESSAGE);
    let second = write_blob(root.path(), MESSAGE);
    assert_eq!(first, second);
    let dir = path_for(root.path(), &first);
    assert_eq!(files_in(dir.parent().unwrap()).len(), 1);
    assert_eq!(files_in(&tmp_dir(root.path())), Vec::<PathBuf>::new());
}

#[test]
fn many_small_writes_hash_like_one_write() {
    let root = tempfile::tempdir().unwrap();
    let mut writer = BlobWriter::new(root.path()).unwrap();
    for byte in MESSAGE {
        writer.write_all(&[*byte]).unwrap();
    }
    assert_eq!(writer.finish().unwrap(), write_blob(root.path(), MESSAGE));
}
