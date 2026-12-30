//! The desktop shell: opens mrv-core and exposes its commands to the webview.
//! No mail logic lives here (02-architecture).
#![cfg_attr(test, allow(clippy::unwrap_used, clippy::expect_used))]

#[cfg(test)]
mod app_commands;
#[cfg(test)]
mod app_commands_tests;
mod bindings;
mod core_state;
mod error;
mod events;
mod features;
mod navigation;
mod platform;
mod protocol;

pub use bindings::export_bindings;

use tauri::{Manager, RunEvent};

use crate::core_state::CoreState;

/// Runs the app until the last window closes.
///
/// # Errors
///
/// If Tauri can't start or the core can't be opened.
pub fn run() -> Result<(), Box<dyn std::error::Error>> {
    let specta = bindings::builder();
    #[cfg(debug_assertions)]
    if let Err(error) = export_bindings() {
        eprintln!("could not refresh bindings.ts: {error}");
    }
    let app = tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .plugin(navigation::plugin())
        .invoke_handler(specta.invoke_handler())
        .register_asynchronous_uri_scheme_protocol(protocol::SCHEME, protocol::handle)
        .setup(move |app| {
            navigation::create_main_window(app)?;
            specta.mount_events(app);
            core_state::open_core(app)?;
            let core = app.state::<CoreState>();
            events::forward_core_events(app.handle().clone(), core.0.events().subscribe());
            core_state::start_jobs(&core.0);
            core_state::start_sync(&core.0);
            // New mail becomes desktop notifications (10.4.5).
            drop(tauri::async_runtime::spawn(core.0.run_notifier()));
            features::notifications::start(app.handle().clone(), &core.0);
            // The tray icon and its unread badge (10.5).
            features::tray::start(app.handle(), &core.0);
            drop(tauri::async_runtime::spawn(core.0.follow_unread_total()));
            Ok(())
        })
        .build(tauri::generate_context!())?;
    app.run(|handle, event| {
        if let RunEvent::Exit = event {
            optimize_on_exit(handle);
        }
    });
    Ok(())
}

fn optimize_on_exit(handle: &tauri::AppHandle) {
    let Some(core) = handle.try_state::<CoreState>() else {
        return;
    };
    if let Err(error) = tauri::async_runtime::block_on(core.0.optimize()) {
        tracing::warn!(%error, "PRAGMA optimize failed on exit");
    }
}
