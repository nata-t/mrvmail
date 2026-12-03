use std::path::Path;

use mrv_core::CoreConfig;
use tempfile::TempDir;

/// A data folder that is deleted when dropped, for tests that open a core.
pub struct TempDataDir {
    dir: TempDir,
}

impl TempDataDir {
    /// Creates an empty temporary folder.
    ///
    /// # Panics
    ///
    /// If the system temp folder isn't writable, since no test can run then.
    #[must_use]
    #[allow(clippy::expect_used)] // test support: failing loudly is the point
    pub fn new() -> Self {
        Self {
            dir: tempfile::tempdir().expect("create a temporary data folder"),
        }
    }

    #[must_use]
    pub fn path(&self) -> &Path {
        self.dir.path()
    }

    /// A core configuration that uses this folder.
    #[must_use]
    pub fn config(&self) -> CoreConfig {
        CoreConfig {
            data_dir: self.path().to_path_buf(),
        }
    }
}

impl Default for TempDataDir {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn config_points_at_the_folder_and_cleanup_removes_it() {
        let dir = TempDataDir::new();
        let path = dir.path().to_path_buf();
        assert_eq!(dir.config().data_dir, path);
        assert!(path.is_dir());
        drop(dir);
        assert!(!path.exists());
    }
}
