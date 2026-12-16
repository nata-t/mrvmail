use std::fs::{self, File};
use std::io;
use std::path::{Path, PathBuf};

use tempfile::NamedTempFile;

use super::BlobHash;
use crate::StoreError;

/// A blob written but not yet durable or visible: its bytes sit in a
/// temporary file until [`settle`] runs.
#[derive(Debug)]
pub struct PendingBlob {
    pub(super) hash: BlobHash,
    pub(super) file: NamedTempFile,
    pub(super) dest: PathBuf,
}

impl PendingBlob {
    #[must_use]
    pub fn hash(&self) -> BlobHash {
        self.hash
    }
}

/// What [`super::BlobWriter::finish_unsynced`] left: a blob already stored,
/// or one waiting for [`settle`].
#[derive(Debug)]
pub enum Finished {
    Present(BlobHash),
    Pending(PendingBlob),
}

impl Finished {
    #[must_use]
    pub fn hash(&self) -> BlobHash {
        match self {
            Self::Present(hash) => *hash,
            Self::Pending(pending) => pending.hash,
        }
    }
}

/// Flushes every file on the filesystem holding `root` (`syncfs(2)`).
fn sync_filesystem(root: &Path) -> io::Result<()> {
    let dir = File::open(root)?;
    rustix::fs::syncfs(&dir).map_err(io::Error::from)
}

// ANCHOR: settle
/// Makes many blobs durable with two filesystem syncs instead of two per
/// blob: one so every temporary file's bytes are on disk, then the renames to
/// their hash paths, then one so the new names are on disk too. A blob only
/// gets its name once its bytes are safe, so a crash can never leave a
/// truncated blob under a real hash for a later import to reuse.
///
/// # Errors
///
/// [`StoreError::Io`] if syncing or renaming fails. Blobs not yet renamed are
/// deleted with their temporary files.
pub fn settle(root: &Path, pending: Vec<PendingBlob>) -> Result<(), StoreError> {
    if pending.is_empty() {
        return Ok(());
    }
    sync_filesystem(root)?;
    for blob in pending {
        if let Some(dir) = blob.dest.parent() {
            fs::create_dir_all(dir)?;
        }
        match blob.file.persist_noclobber(&blob.dest) {
            // Two identical messages in one batch: the first one's file stays.
            Err(error) if error.error.kind() != io::ErrorKind::AlreadyExists => {
                return Err(error.error.into());
            }
            _ => {}
        }
    }
    Ok(sync_filesystem(root)?)
}
// ANCHOR_END: settle
