//! Where webviews may go. The app's page stays on its own origin; links from
//! messages open in the system's handler; everything else is refused
//! (5.3.7). Phishing checks come in 27.4.

use tauri::plugin::{Builder as PluginBuilder, TauriPlugin};
use tauri::webview::{NewWindowFeatures, NewWindowResponse};
use tauri::{Manager, Runtime, Url, WebviewWindowBuilder};
use tauri_plugin_opener::OpenerExt;

/// What to do with a URL a webview wants to load.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Navigation {
    /// The app's own page, or message content from the `mrv` scheme.
    InApp,
    /// A web or mail link: hand it to the system.
    External,
    Refused,
}

// ANCHOR: decide
/// Classifies `url` for a webview whose page lives at `app_origin`.
#[must_use]
pub fn decide(url: &Url, app_origin: &Url) -> Navigation {
    if same_origin(url, app_origin)
        || url.scheme() == crate::protocol::SCHEME
        || url.as_str() == "about:blank"
    {
        return Navigation::InApp;
    }
    match url.scheme() {
        "http" | "https" | "mailto" => Navigation::External,
        _ => Navigation::Refused,
    }
}
// ANCHOR_END: decide

/// Scheme, host and port all match. (`Url::origin` is opaque for
/// `tauri://`, so it can't be used.)
fn same_origin(a: &Url, b: &Url) -> bool {
    a.scheme() == b.scheme()
        && a.host_str().is_some()
        && a.host_str() == b.host_str()
        && a.port_or_known_default() == b.port_or_known_default()
}

/// Where the app's page is served: Vite's `devUrl` in a debug build, the
/// bundled `tauri://localhost` otherwise.
#[must_use]
pub fn app_origin<R: Runtime>(app: &tauri::AppHandle<R>) -> Option<Url> {
    let dev = cfg!(debug_assertions)
        .then(|| app.config().build.dev_url.clone())
        .flatten();
    dev.or_else(|| Url::parse("tauri://localhost").ok())
}

/// Set by the desktop e2e tests: external URLs and opened files are written
/// to this file, one per line, instead of opening the tester's browser, mail
/// client or file viewer.
const E2E_OPENED: &str = "MRV_E2E_OPENED";

fn open_outside<R: Runtime>(app: &tauri::AppHandle<R>, url: &Url) {
    if let Some(log) = std::env::var_os(E2E_OPENED) {
        record_opened(&log, url.as_str());
        return;
    }
    if let Err(error) = app.opener().open_url(url.as_str(), None::<&str>) {
        tracing::warn!(%error, "could not open a link in the system handler");
    }
}

/// Opens a file (a cached attachment) in the system's app for its type.
///
/// # Errors
///
/// The opener's message, if no app could be started.
pub fn open_path_outside<R: Runtime>(
    app: &tauri::AppHandle<R>,
    path: &std::path::Path,
) -> Result<(), String> {
    if let Some(log) = std::env::var_os(E2E_OPENED) {
        record_opened(&log, &path.display().to_string());
        return Ok(());
    }
    app.opener()
        .open_path(path.display().to_string(), None::<&str>)
        .map_err(|error| error.to_string())
}

fn record_opened(log: &std::ffi::OsStr, opened: &str) {
    use std::io::Write;
    let file = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(log);
    if let Err(error) = file.and_then(|mut f| writeln!(f, "{opened}")) {
        tracing::warn!(%error, "could not record an opened link");
    }
}

/// Applies [`decide`] to every navigation of every webview: external links
/// open outside and the webview stays put.
pub fn plugin<R: Runtime>() -> TauriPlugin<R> {
    PluginBuilder::new("navigation")
        .on_navigation(|webview, url| {
            let app = webview.app_handle();
            let Some(origin) = app_origin(app) else {
                return false;
            };
            match decide(url, &origin) {
                Navigation::InApp => true,
                Navigation::External => {
                    open_outside(app, url);
                    false
                }
                Navigation::Refused => false,
            }
        })
        .build()
}

/// Popups (`target="_blank"` links in a message) never become app windows.
pub fn on_new_window<R: Runtime>(
    app: tauri::AppHandle<R>,
) -> impl Fn(Url, NewWindowFeatures) -> NewWindowResponse<R> + Send + 'static {
    move |url, _features| {
        let external =
            app_origin(&app).is_some_and(|origin| decide(&url, &origin) == Navigation::External);
        if external {
            open_outside(&app, &url);
        }
        NewWindowResponse::Deny
    }
}

/// Builds the main window from its `tauri.conf.json` entry (which has
/// `create: false`) with the popup rule attached.
pub fn create_main_window<R: Runtime>(app: &tauri::App<R>) -> tauri::Result<()> {
    let Some(config) = app.config().app.windows.first().cloned() else {
        return Ok(());
    };
    WebviewWindowBuilder::from_config(app.handle(), &config)?
        .on_new_window(on_new_window(app.handle().clone()))
        // Started at login (10.5.4a): only the tray icon shows.
        .visible(!crate::features::tray::started_hidden())
        .build()?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn url(text: &str) -> Url {
        Url::parse(text).unwrap()
    }

    #[test]
    fn the_app_and_message_content_stay_inside() {
        for origin in ["tauri://localhost", "http://localhost:1420"] {
            let app = url(origin);
            assert_eq!(
                decide(&url(&format!("{origin}/index.html?window=reader")), &app),
                Navigation::InApp
            );
        }
        let app = url("tauri://localhost");
        assert_eq!(
            decide(&url("mrv://localhost/message/1/body"), &app),
            Navigation::InApp
        );
        assert_eq!(decide(&url("about:blank"), &app), Navigation::InApp);
    }

    #[test]
    fn web_and_mail_links_go_outside() {
        let app = url("http://localhost:1420");
        for link in [
            "https://example.com/a",
            "http://example.com",
            "mailto:a@example.com",
            "http://localhost:8080/",
        ] {
            assert_eq!(decide(&url(link), &app), Navigation::External, "{link}");
        }
    }

    #[test]
    fn everything_else_is_refused() {
        let app = url("tauri://localhost");
        for link in [
            "javascript:alert(1)",
            "file:///etc/passwd",
            "data:text/html,x",
            "ftp://example.com/",
            "tauri://evil/",
            "blob:null/x",
        ] {
            assert_eq!(decide(&url(link), &app), Navigation::Refused, "{link}");
        }
    }
}
