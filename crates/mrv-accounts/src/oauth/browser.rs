//! Opening the system browser. A trait, so `mrv-accounts` doesn't depend on
//! the app: Tauri's opener plugin, the CLI's `open` crate, and in tests a
//! client that follows the fake server's redirect (RFC 8252 §4: use the
//! user's own browser, never an embedded one).
use url::Url;

/// Opens a URL in the user's browser.
pub trait BrowserOpener: Send + Sync {
    /// Starts the browser on `url` and returns once it is launched, without
    /// waiting for the user.
    ///
    /// # Errors
    /// A short reason when no browser could be started.
    fn open(&self, url: &Url) -> Result<(), String>;
}
