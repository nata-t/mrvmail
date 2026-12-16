use std::fs::{self, File};
use std::io::{self, BufReader, Read, Write};
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

use zstd::stream::read::Decoder;

use super::{BlobHash, BlobWriter, path_for, tmp_dir};
use crate::StoreError;

/// The blob folder: raw messages by content hash. Cheap to clone.
#[derive(Debug, Clone)]
pub struct BlobStore {
    root: PathBuf,
}

impl BlobStore {
    // ANCHOR: open_dir
    /// Opens (creating if needed) the blob folder at `root`. A file left in
    /// `tmp/` for over an hour is a write that never finished (the app was
    /// killed), so it is deleted. Newer files may belong to another process
    /// writing right now, such as `mrv import` while the app is open, so they
    /// stay.
    ///
    /// # Errors
    ///
    /// [`StoreError::Io`] if the folders can't be created or swept.
    pub fn open_dir(root: &Path) -> Result<Self, StoreError> {
        let tmp = tmp_dir(root);
        fs::create_dir_all(&tmp)?;
        for entry in fs::read_dir(&tmp)? {
            let entry = entry?;
            if is_stale(&entry.metadata()?) {
                remove_unfinished(&entry.path())?;
            }
        }
        Ok(Self {
            root: root.to_path_buf(),
        })
    }
    // ANCHOR_END: open_dir

    /// The blob folder.
    #[must_use]
    pub fn root(&self) -> &Path {
        &self.root
    }

    /// Starts a streamed write; see [`BlobWriter`].
    ///
    /// # Errors
    ///
    /// [`StoreError::Io`] if the temporary file can't be created.
    pub fn writer(&self) -> Result<BlobWriter, StoreError> {
        BlobWriter::new(&self.root)
    }

    /// Stores `bytes` and returns their hash. Storing the same bytes again
    /// returns the same hash and writes nothing new.
    ///
    /// # Errors
    ///
    /// [`StoreError::Io`] if writing fails; nothing is left behind.
    pub fn put(&self, bytes: &[u8]) -> Result<BlobHash, StoreError> {
        let mut writer = self.writer()?;
        writer.write_all(bytes)?;
        writer.finish()
    }

    /// Writes `bytes` without syncing; [`Self::settle`] makes a batch of
    /// these durable together. Import uses this for its chunks.
    ///
    /// # Errors
    ///
    /// [`StoreError::Io`] if writing fails; nothing is left behind.
    pub fn put_unsynced(&self, bytes: &[u8]) -> Result<super::Finished, StoreError> {
        let mut writer = self.writer()?;
        writer.write_all(bytes)?;
        writer.finish_unsynced()
    }

    /// Makes blobs from [`Self::put_unsynced`] durable and visible.
    ///
    /// # Errors
    ///
    /// [`StoreError::Io`] if syncing or renaming fails.
    pub fn settle(&self, pending: Vec<super::PendingBlob>) -> Result<(), StoreError> {
        super::settle(&self.root, pending)
    }

    /// A reader that decompresses the blob as it is read.
    ///
    /// # Errors
    ///
    /// [`StoreError::BlobMissing`] if no blob has this hash, or
    /// [`StoreError::Io`] if it can't be opened.
    pub fn open(&self, hash: &BlobHash) -> Result<impl Read + use<>, StoreError> {
        let file = File::open(path_for(&self.root, hash)).map_err(|error| missing(error, hash))?;
        Ok(Decoder::with_buffer(BufReader::new(file))?)
    }

    /// The whole raw message.
    ///
    /// # Errors
    ///
    /// As [`BlobStore::open`], or [`StoreError::Io`] if the file is damaged.
    pub fn get(&self, hash: &BlobHash) -> Result<Vec<u8>, StoreError> {
        let mut bytes = Vec::new();
        self.open(hash)?.read_to_end(&mut bytes)?;
        Ok(bytes)
    }

    /// Whether a blob with this hash is stored.
    #[must_use]
    pub fn exists(&self, hash: &BlobHash) -> bool {
        path_for(&self.root, hash).is_file()
    }
}

fn missing(error: io::Error, hash: &BlobHash) -> StoreError {
    if error.kind() == io::ErrorKind::NotFound {
        StoreError::BlobMissing(hash.to_string())
    } else {
        StoreError::Io(error)
    }
}

/// How old an unfinished write must be before opening deletes it.
const STALE_AFTER: Duration = Duration::from_hours(1);

fn is_stale(metadata: &fs::Metadata) -> bool {
    metadata
        .modified()
        .ok()
        .and_then(|modified| SystemTime::now().duration_since(modified).ok())
        .is_some_and(|age| age > STALE_AFTER)
}

/// Deletes one leftover from `tmp/`. Another process removing it first is fine.
fn remove_unfinished(path: &Path) -> io::Result<()> {
    let result = if path.is_dir() {
        fs::remove_dir_all(path)
    } else {
        fs::remove_file(path)
    };
    match result {
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(()),
        other => other,
    }
}

#[cfg(test)]
#[path = "blob_store_tests.rs"]
mod tests;
