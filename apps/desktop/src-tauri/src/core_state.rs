use std::sync::Arc;

use mrv_core::{Core, CoreConfig, LogGuard};
use tauri::{App, Manager};

use crate::platform::browser::SystemBrowser;

/// The one core instance, shared by every command.
pub struct CoreState(pub Arc<Core>);

/// Keeps the log writer alive for the life of the app.
pub struct LogState(#[allow(dead_code)] pub LogGuard);

/// Opens the core in Tauri's app data folder (`MRV_DATA_DIR` overrides it)
/// and hands it to Tauri's state manager.
pub fn open_core(app: &App) -> Result<(), Box<dyn std::error::Error>> {
    let config = CoreConfig::from_env_or(app.path().app_data_dir()?);
    let logs = mrv_core::init_logging(&config.data_dir)?;
    let browser = Arc::new(SystemBrowser(app.handle().clone()));
    let core = Core::open(config.with_browser(browser))?;
    app.manage(LogState(logs));
    app.manage(CoreState(Arc::new(core)));
    Ok(())
}

/// Starts the job runner in the background, so an import cut off by the last
/// quit resumes without waiting for the user to start another.
pub fn start_jobs(core: &Arc<Core>) {
    let core = Arc::clone(core);
    tauri::async_runtime::spawn(async move {
        if let Err(error) = core.start_jobs().await {
            tracing::error!(%error, "could not start background jobs");
        }
    });
}

/// Checks every account's logins once in the background (7.4.3a), so a
/// revoked sign-in shows at startup.
pub fn check_logins(core: &Arc<Core>) {
    let core = Arc::clone(core);
    tauri::async_runtime::spawn(async move {
        if let Err(error) = core.check_logins().await {
            tracing::warn!(%error, "could not run the startup login check");
        }
    });
}
