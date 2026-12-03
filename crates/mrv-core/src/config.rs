use std::path::{Path, PathBuf};

use crate::CoreError;

/// Overrides the data folder, for example `MRV_DATA_DIR=./.devdata just dev`.
pub const DATA_DIR_ENV: &str = "MRV_DATA_DIR";

/// Where and how the core runs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CoreConfig {
    /// Holds `mrvmail.sqlite`, the blob store and `logs/`.
    pub data_dir: PathBuf,
}

impl CoreConfig {
    /// Uses `MRV_DATA_DIR` when it is set and not empty, otherwise `default`
    /// (the app passes Tauri's `app_data_dir`, the CLI its `--data-dir`).
    #[must_use]
    pub fn from_env_or(default: PathBuf) -> Self {
        let from_env = std::env::var_os(DATA_DIR_ENV).filter(|dir| !dir.is_empty());
        Self {
            data_dir: from_env.map_or(default, PathBuf::from),
        }
    }
}

/// Creates `path` and any missing parents. Mail is private, so a folder we
/// create is readable only by its owner (mode 0700), as Thunderbird does in
/// `TB/mailnews/base/src/nsMailDirProvider.cpp`.
pub(crate) fn create_private_dir(path: &Path) -> Result<(), CoreError> {
    let mut builder = std::fs::DirBuilder::new();
    builder.recursive(true);
    #[cfg(unix)]
    std::os::unix::fs::DirBuilderExt::mode(&mut builder, 0o700);
    builder.create(path).map_err(|source| CoreError::DataDir {
        path: path.to_path_buf(),
        source,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    // One test touches the environment, so the cases can't race each other.
    #[test]
    fn env_override_wins_when_set() {
        let default = PathBuf::from("/default");
        // SAFETY: this is the only test in the crate that reads or writes the variable.
        unsafe { std::env::remove_var(DATA_DIR_ENV) };
        assert_eq!(CoreConfig::from_env_or(default.clone()).data_dir, default);

        unsafe { std::env::set_var(DATA_DIR_ENV, "") };
        assert_eq!(CoreConfig::from_env_or(default.clone()).data_dir, default);

        unsafe { std::env::set_var(DATA_DIR_ENV, "/override") };
        assert_eq!(
            CoreConfig::from_env_or(default).data_dir,
            PathBuf::from("/override")
        );
        unsafe { std::env::remove_var(DATA_DIR_ENV) };
    }
}
