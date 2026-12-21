use std::time::Duration;

/// How long one probe may take (`mailnews.auto_config.guess.timeout`).
pub const DEFAULT_GUESS_TIMEOUT: Duration = Duration::from_secs(10);

// ANCHOR: guess_options
/// The settings that shape guessing, from the `autoconfig.guess_*` settings
/// keys (6.7.1), with Thunderbird's defaults.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GuessOptions {
    /// `autoconfig.guess_timeout_s`: the limit for one probe.
    pub timeout: Duration,
    /// `autoconfig.guess_ssl_only`: never try unencrypted connections
    /// (`mailnews.auto_config.guess.sslOnly`).
    pub ssl_only: bool,
}
// ANCHOR_END: guess_options

impl Default for GuessOptions {
    fn default() -> Self {
        Self {
            timeout: DEFAULT_GUESS_TIMEOUT,
            ssl_only: false,
        }
    }
}
