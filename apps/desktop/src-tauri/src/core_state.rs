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

/// Starts every account's supervisor in the background (8.6.5): folders
/// refresh, and a revoked sign-in shows as "needs sign-in" at startup.
pub fn start_sync(core: &Arc<Core>) {
    // The body prefetch (9.8) follows each account's sync pass.
    drop(tauri::async_runtime::spawn(core.follow_sync_for_prefetch()));
    let core = Arc::clone(core);
    tauri::async_runtime::spawn(async move {
        // NetworkManager, or "always online" without it (10.3.3, decision
        // 0030); set first, so every supervisor follows it (10.3.5).
        core.sync()
            .watch_connectivity(mrv_net::system_connectivity().await);
        // logind's PrepareForSleep: reconnect after a wake (10.3.4).
        core.sync()
            .watch_sleep(mrv_net::system_sleep_signals().await);
        if let Err(error) = core.sync().start_all().await {
            tracing::warn!(%error, "could not start the account supervisors");
        }
    });
}
