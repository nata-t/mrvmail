use std::time::Duration;

use mrv_net::{HttpClient, MxResolver};

/// Thunderbird's public ISPDB (`mailnews.auto_config_url`).
pub const DEFAULT_ISPDB_URL: &str = "https://live.thunderbird.net/autoconfig/v1.1/";

/// How long an ISPDB request may take (`fetchConfigFromDB`).
pub const ISPDB_TIMEOUT: Duration = Duration::from_secs(10);

// ANCHOR: autoconfig_options
/// The settings that shape discovery. They come from the `autoconfig.*`
/// settings keys (6.7.1); the defaults follow decision 0022.
#[derive(Debug, Clone)]
pub struct AutoconfigOptions {
    /// `autoconfig.use_ispdb`: ask Thunderbird's ISPDB.
    pub use_ispdb: bool,
    /// `autoconfig.send_email_address`: add `?emailaddress=` to the
    /// provider's autoconfig URL
    /// (`mailnews.auto_config.fetchFromISP.sendEmailAddress`).
    pub send_email_address: bool,
    /// `autoconfig.ispdb_url`: the ISPDB; `{{domain}}` is replaced by the
    /// domain, or the domain is appended.
    pub ispdb_url: String,
    /// Never ask the provider over plain http
    /// (`mailnews.auto_config.fetchFromISP.sslOnly`, off by default).
    pub isp_https_only: bool,
}
// ANCHOR_END: autoconfig_options

impl Default for AutoconfigOptions {
    fn default() -> Self {
        Self {
            use_ispdb: true,
            send_email_address: true,
            ispdb_url: DEFAULT_ISPDB_URL.to_owned(),
            isp_https_only: false,
        }
    }
}

/// Which of the provider's URLs [`from_isp`](super::from_isp) tries.
#[derive(Debug, Clone, Copy)]
pub struct IspOptions {
    /// Skip the `http://` URLs.
    pub https_only: bool,
    /// Also try `https://<domain>/.well-known/autoconfig/…`.
    pub use_well_known: bool,
}

/// What the lookups need: an HTTP client, an MX resolver and the options.
/// Tests pass a `MockSite` client and a fake resolver.
pub struct Autoconfig<R> {
    pub http: HttpClient,
    pub dns: R,
    pub options: AutoconfigOptions,
}

impl<R: MxResolver> Autoconfig<R> {
    #[must_use]
    pub fn new(http: HttpClient, dns: R, options: AutoconfigOptions) -> Self {
        Self { http, dns, options }
    }
}
