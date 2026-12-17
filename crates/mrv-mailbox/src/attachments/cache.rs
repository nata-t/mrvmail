use std::fs::{self, DirBuilder, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

use mrv_types::MessageId;

/// The cache folder inside the data folder.
pub const CACHE_DIR: &str = "attachments-cache";

/// Files older than this are removed at startup.
pub const MAX_AGE: Duration = Duration::from_hours(7 * 24);

// ANCHOR: attachment_cache
/// Where opened attachments are written for the system app to read:
/// `attachments-cache/<message_id>/<name>`, folders 0700 and files 0600, as
/// Thunderbird's `setupTempFile` makes them. Unlike Thunderbird's temp files
/// they outlive the run (the app that opened one may still be reading it)
/// and are pruned after [`MAX_AGE`] instead.
#[derive(Debug, Clone)]
pub struct AttachmentCache {
    root: PathBuf,
}

impl AttachmentCache {
    #[must_use]
    pub fn new(data_dir: &Path) -> Self {
        Self {
            root: data_dir.join(CACHE_DIR),
        }
    }

    /// Writes `bytes` as `name` (already a safe file name) for `message`,
    /// replacing an earlier copy whole, and returns its path.
    ///
    /// # Errors
    ///
    /// Any I/O error creating the folders or writing the file.
    pub fn write(&self, message: MessageId, name: &str, bytes: &[u8]) -> std::io::Result<PathBuf> {
        let dir = self.root.join(message.0.to_string());
        private_dir(&self.root)?;
        private_dir(&dir)?;
        let path = dir.join(name);
        let partial = dir.join(format!(".{name}.partial"));
        let mut options = OpenOptions::new();
        options.write(true).create(true).truncate(true);
        #[cfg(unix)]
        std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
        let mut file = options.open(&partial)?;
        file.write_all(bytes)?;
        file.sync_all()?;
        fs::rename(&partial, &path)?;
        Ok(path)
    }
    // ANCHOR_END: attachment_cache

    /// Removes files last written before `now - MAX_AGE`, and folders left
    /// empty; returns how many files went. A missing cache is empty.
    ///
    /// # Errors
    ///
    /// Any I/O error listing or removing entries.
    pub fn prune(&self, now: SystemTime) -> std::io::Result<usize> {
        let Some(cutoff) = now.checked_sub(MAX_AGE) else {
            return Ok(0);
        };
        let Ok(folders) = fs::read_dir(&self.root) else {
            return Ok(0);
        };
        let mut removed = 0;
        for folder in folders {
            let folder = folder?.path();
            if folder.is_dir() {
                removed += prune_folder(&folder, cutoff)?;
            }
        }
        Ok(removed)
    }
}

fn prune_folder(folder: &Path, cutoff: SystemTime) -> std::io::Result<usize> {
    let mut removed = 0;
    for entry in fs::read_dir(folder)? {
        let entry = entry?;
        let modified = entry.metadata()?.modified()?;
        if entry.file_type()?.is_file() && modified < cutoff {
            fs::remove_file(entry.path())?;
            removed += 1;
        }
    }
    if fs::read_dir(folder)?.next().is_none() {
        fs::remove_dir(folder)?;
    }
    Ok(removed)
}

/// Creates `dir` with mode 0700, or tightens it to 0700 if it exists.
fn private_dir(dir: &Path) -> std::io::Result<()> {
    let mut builder = DirBuilder::new();
    builder.recursive(true);
    #[cfg(unix)]
    std::os::unix::fs::DirBuilderExt::mode(&mut builder, 0o700);
    builder.create(dir)?;
    #[cfg(unix)]
    fs::set_permissions(dir, std::os::unix::fs::PermissionsExt::from_mode(0o700))?;
    Ok(())
}

#[cfg(test)]
#[path = "cache_tests.rs"]
mod tests;
