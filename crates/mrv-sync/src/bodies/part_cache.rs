//! Parts fetched for a message whose body is stored only in part, kept
//! under `attachments-cache/<message>/.parts/<part>` so the next open or
//! save needs no server. The cache folder is the one the attachment
//! opener uses (`mrv_mailbox::AttachmentCache`), pruned with it.
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use mrv_types::MessageId;

/// The folder of fetched parts.
#[derive(Debug, Clone)]
pub struct PartCache {
    root: PathBuf,
}

impl PartCache {
    #[must_use]
    pub fn new(data_dir: &Path) -> Self {
        Self {
            root: data_dir.join(mrv_mailbox::CACHE_DIR),
        }
    }

    fn path(&self, message: MessageId, part: &str) -> PathBuf {
        let safe: String = part
            .chars()
            .map(|c| {
                if c.is_ascii_alphanumeric() || c == '.' {
                    c
                } else {
                    '_'
                }
            })
            .collect();
        self.root
            .join(message.0.to_string())
            .join(".parts")
            .join(safe)
    }

    /// The cached bytes, if the part was fetched before.
    #[must_use]
    pub fn cached(&self, message: MessageId, part: &str) -> Option<Vec<u8>> {
        fs::read(self.path(message, part)).ok()
    }

    /// Keeps `bytes` for later opens; written whole, then renamed into place.
    ///
    /// # Errors
    ///
    /// Any I/O error creating the folders or writing the file.
    pub fn store(&self, message: MessageId, part: &str, bytes: &[u8]) -> io::Result<PathBuf> {
        let path = self.path(message, part);
        let dir = path
            .parent()
            .ok_or_else(|| io::Error::other("part cache path has no parent"))?;
        private_dir(dir)?;
        let partial = path.with_extension("partial");
        fs::write(&partial, bytes)?;
        fs::rename(&partial, &path)?;
        Ok(path)
    }
}

fn private_dir(dir: &Path) -> io::Result<()> {
    let mut builder = fs::DirBuilder::new();
    builder.recursive(true);
    #[cfg(unix)]
    std::os::unix::fs::DirBuilderExt::mode(&mut builder, 0o700);
    builder.create(dir)
}
