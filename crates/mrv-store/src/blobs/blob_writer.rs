use std::fs::{self, File};
use std::io::{self, Write};
use std::path::{Path, PathBuf};

use tempfile::NamedTempFile;
use zstd::stream::write::Encoder;

use super::batch::{Finished, PendingBlob};
use super::{BlobHash, path_for, tmp_dir};
use crate::StoreError;

/// zstd level 3: zstd's default, a good speed and size balance for text.
const ZSTD_LEVEL: i32 = 3;

// ANCHOR: blob_writer
/// Streams one raw message into the blob store. Bytes are hashed and
/// compressed as they arrive, into a temporary file in `blobs/tmp/`.
/// Nothing is visible until [`BlobWriter::finish`]; dropping the writer
/// without finishing deletes the temporary file, the same rollback as
/// Thunderbird's `MboxMsgOutputStream::Close()` without `Finish()`.
pub struct BlobWriter {
    root: PathBuf,
    hasher: blake3::Hasher,
    encoder: Encoder<'static, NamedTempFile>,
}
// ANCHOR_END: blob_writer

impl BlobWriter {
    /// Starts a blob under `root` (the data folder's `blobs/`).
    ///
    /// # Errors
    ///
    /// [`StoreError::Io`] if the temporary file can't be created.
    pub fn new(root: &Path) -> Result<Self, StoreError> {
        let tmp = tmp_dir(root);
        fs::create_dir_all(&tmp)?;
        let file = tempfile::Builder::new().prefix("blob-").tempfile_in(&tmp)?;
        Ok(Self {
            root: root.to_path_buf(),
            hasher: blake3::Hasher::new(),
            encoder: Encoder::new(file, ZSTD_LEVEL)?,
        })
    }

    // ANCHOR: finish
    /// Flushes and syncs the compressed file, then renames it to its hash
    /// path. If that file already exists, the same bytes are already stored,
    /// so the temporary file is simply deleted.
    ///
    /// # Errors
    ///
    /// [`StoreError::Io`] if compressing, syncing or renaming fails. The
    /// temporary file is deleted in every error case.
    pub fn finish(self) -> Result<BlobHash, StoreError> {
        let hash = BlobHash(*self.hasher.finalize().as_bytes());
        let file = self.encoder.finish()?;
        file.as_file().sync_all()?;
        let dest = path_for(&self.root, &hash);
        let dir = dest.parent().unwrap_or(&self.root);
        fs::create_dir_all(dir)?;
        match file.persist_noclobber(&dest) {
            Ok(_) => sync_dir(dir)?,
            // Dropping `error.file` deletes the duplicate temporary file.
            Err(error) if error.error.kind() == io::ErrorKind::AlreadyExists => {}
            Err(error) => return Err(error.error.into()),
        }
        Ok(hash)
    }
    // ANCHOR_END: finish

    /// Like [`Self::finish`], but leaves the blob unsynced and unnamed, for
    /// [`super::settle`] to make many blobs durable at once. A blob whose hash
    /// path already exists is done: its temporary file is deleted.
    ///
    /// # Errors
    ///
    /// [`StoreError::Io`] if compressing fails.
    pub fn finish_unsynced(self) -> Result<Finished, StoreError> {
        let hash = BlobHash(*self.hasher.finalize().as_bytes());
        let file = self.encoder.finish()?;
        let dest = path_for(&self.root, &hash);
        if dest.exists() {
            return Ok(Finished::Present(hash));
        }
        Ok(Finished::Pending(PendingBlob { hash, file, dest }))
    }
}

impl Write for BlobWriter {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        let written = self.encoder.write(buf)?;
        self.hasher.update(&buf[..written]);
        Ok(written)
    }

    fn flush(&mut self) -> io::Result<()> {
        self.encoder.flush()
    }
}

/// Makes a rename durable: the new directory entry is synced, not just the
/// file's contents.
fn sync_dir(dir: &Path) -> io::Result<()> {
    File::open(dir)?.sync_all()
}

#[cfg(test)]
#[path = "blob_writer_tests.rs"]
mod tests;
