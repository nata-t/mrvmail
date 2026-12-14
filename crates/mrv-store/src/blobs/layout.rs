use std::path::{Path, PathBuf};

use super::BlobHash;

/// The file extension: raw RFC 5322 bytes, zstd-compressed.
const EXTENSION: &str = "eml.zst";

// ANCHOR: path_for
/// The file for `hash` under `root` (the data folder's `blobs/`):
/// `ab/cd/<hex>.eml.zst`. Two levels of 256 folders keep each folder small,
/// even with millions of messages.
#[must_use]
pub fn path_for(root: &Path, hash: &BlobHash) -> PathBuf {
    let hex = hash.to_string();
    root.join(&hex[0..2])
        .join(&hex[2..4])
        .join(format!("{hex}.{EXTENSION}"))
}
// ANCHOR_END: path_for

/// Where unfinished writes live until they are renamed into place.
#[must_use]
pub fn tmp_dir(root: &Path) -> PathBuf {
    root.join("tmp")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nests_by_the_first_two_bytes() {
        let mut bytes = [0x11u8; 32];
        bytes[0] = 0xab;
        bytes[1] = 0xcd;
        let hash = BlobHash(bytes);
        let path = path_for(Path::new("/data/blobs"), &hash);
        let expected = format!("/data/blobs/ab/cd/{hash}.eml.zst");
        assert_eq!(path, PathBuf::from(expected));
    }
}
