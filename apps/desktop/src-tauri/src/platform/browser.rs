//! Opens `OAuth2` sign-in pages in the user's own browser (RFC 8252 §4),
//! through Tauri's opener plugin.
use mrv_accounts::BrowserOpener;
use mrv_net::Url;
use tauri::AppHandle;
use tauri_plugin_opener::OpenerExt;

/// The system browser, as the core's `BrowserOpener`.
pub struct SystemBrowser(pub AppHandle);

impl BrowserOpener for SystemBrowser {
    fn open(&self, url: &Url) -> Result<(), String> {
        self.0
            .opener()
            .open_url(url.as_str(), None::<&str>)
            .map_err(|error| error.to_string())
    }
}
