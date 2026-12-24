use std::path::{Path, PathBuf};
use std::sync::Arc;

use mrv_accounts::BrowserOpener;

use crate::CoreError;

/// Overrides the data folder, for example `MRV_DATA_DIR=./.devdata just dev`.
pub const DATA_DIR_ENV: &str = "MRV_DATA_DIR";

/// Where and how the core runs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CoreConfig {
    /// Holds `mrvmail.sqlite`, the blob store and `logs/`.
    pub data_dir: PathBuf,
    /// Opens the system browser for `OAuth2` sign-ins; without it, sign-in
    /// with Google or Microsoft fails with a clear error.
    pub browser: Option<Browser>,
}

/// The app's browser opener. Compared by identity, so `CoreConfig` stays
/// comparable.
#[derive(Clone)]
pub struct Browser(pub Arc<dyn BrowserOpener>);

impl std::fmt::Debug for Browser {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Browser")
    }
}

impl PartialEq for Browser {
    fn eq(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.0, &other.0)
    }
}

impl Eq for Browser {}

impl CoreConfig {
    /// Data in `data_dir`, no browser.
    #[must_use]
    pub fn new(data_dir: PathBuf) -> Self {
        Self {
            data_dir,
            browser: None,
        }
    }

    /// Lets the core open the system browser for sign-ins.
    #[must_use]
    pub fn with_browser(mut self, opener: Arc<dyn BrowserOpener>) -> Self {
        self.browser = Some(Browser(opener));
        self
    }

    /// Uses `MRV_DATA_DIR` when it is set and not empty, otherwise `default`
    /// (the app passes Tauri's `app_data_dir`, the CLI its `--data-dir`).
    #[must_use]
    pub fn from_env_or(default: PathBuf) -> Self {
        let from_env = std::env::var_os(DATA_DIR_ENV).filter(|dir| !dir.is_empty());
        Self::new(from_env.map_or(default, PathBuf::from))
    }
}

/// Creates `path` and any missing parents, readable only by its owner (mode
/// 0700), as Thunderbird does for mail folders in
/// `TB/mailnews/base/src/nsMailDirProvider.cpp`. A folder that already exists
/// is tightened too: the webview engine creates Tauri's app data folder (mode
/// 0775) before the core opens it, and the database inside must not be readable by others.
pub(crate) fn create_private_dir(path: &Path) -> Result<(), CoreError> {
    let to_error = |source| CoreError::DataDir {
        path: path.to_path_buf(),
        source,
    };
    let mut builder = std::fs::DirBuilder::new();
    builder.recursive(true);
    #[cfg(unix)]
    std::os::unix::fs::DirBuilderExt::mode(&mut builder, 0o700);
    builder.create(path).map_err(to_error)?;
    #[cfg(unix)]
    restrict_to_owner(path).map_err(to_error)?;
    Ok(())
}

/// Permission bits for the group and for other users.
#[cfg(unix)]
const GROUP_AND_OTHERS: u32 = 0o077;

#[cfg(unix)]
fn restrict_to_owner(path: &Path) -> std::io::Result<()> {
    use std::os::unix::fs::PermissionsExt;

    let mode = std::fs::metadata(path)?.permissions().mode();
    if mode & GROUP_AND_OTHERS == 0 {
        return Ok(());
    }
    tracing::info!(path = %path.display(), mode = format!("{:o}", mode & 0o777), "making the data folder private");
    std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o700))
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
