//! Desktop notifications for new mail (10.4.5): each `CoreEvent::NewMail`
//! is shown, and a click brings the app forward and opens the message.
mod show;

use std::sync::Arc;

use futures_util::StreamExt;
use mrv_core::{Core, CoreEvent};
use tauri::{AppHandle, Manager};
use tokio::sync::broadcast::error::RecvError;

use crate::core_state::CoreState;
pub use show::{Notifier, Shown};

/// Starts showing new mail; without a notification server, nothing shows.
pub fn start(app: AppHandle, core: &Arc<Core>) {
    let mut heard = core.events().subscribe();
    tauri::async_runtime::spawn(async move {
        let notifier = match Notifier::connect().await {
            Ok(notifier) => Arc::new(notifier),
            Err(error) => {
                tracing::info!(%error, "no notification server; new mail shows only in the app");
                return;
            }
        };
        tauri::async_runtime::spawn(follow_clicks(app, Arc::clone(&notifier)));
        loop {
            match heard.recv().await {
                Ok(CoreEvent::NewMail { notice }) => {
                    if let Err(error) = notifier.show(&notice).await {
                        tracing::warn!(%error, "couldn't show a new-mail notification");
                    }
                }
                Ok(_) | Err(RecvError::Lagged(_)) => {}
                Err(RecvError::Closed) => return,
            }
        }
    });
}

// ANCHOR: follow_clicks
/// A click on a notice (`default` or `Open`) focuses the main window and
/// opens its message in a reader window (the Phase 5.8 path).
async fn follow_clicks(app: AppHandle, notifier: Arc<Notifier>) {
    let Ok(mut clicks) = notifier.proxy.receive_signal("ActionInvoked").await else {
        return;
    };
    while let Some(signal) = clicks.next().await {
        let Ok((id, _action)) = signal.body().deserialize::<(u32, String)>() else {
            continue;
        };
        if let Some(message) = notifier.take(id) {
            open(&app, message).await;
        }
    }
}
// ANCHOR_END: follow_clicks

async fn open(app: &AppHandle, shown: Shown) {
    if let Some(window) = app.get_webview_window("main") {
        let _ = window.unminimize();
        let _ = window.show();
        let _ = window.set_focus();
    }
    let Shown::One(message) = shown else {
        return;
    };
    let core = app.state::<CoreState>();
    let opened = crate::features::windows::commands::open_reader_window(app.clone(), core, message);
    if let Err(error) = opened.await {
        tracing::warn!(?error, "couldn't open the message from its notification");
    }
}
