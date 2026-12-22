//! Finding server settings from published config files: the provider's own
//! autoconfig host, Thunderbird's ISPDB, and the MX host's
//! (`mail/components/accountcreation/modules/`).

/// A file from `crates/mrv-testkit/fixtures/autoconfig/`, for the tests.
#[cfg(test)]
macro_rules! fixture {
    ($name:literal) => {
        include_str!(concat!("../../../mrv-testkit/fixtures/autoconfig/", $name))
    };
}

mod discover;
mod error;
mod first_successful;
mod oauth;
mod options;
mod sanitize;
mod sources;
mod xml;
mod xml_servers;
mod xml_tree;

pub(crate) use discover::cancelled;
pub use discover::discover;
pub use error::AutoconfigError;
pub use first_successful::first_successful;
pub use oauth::oauth_provider_for_host;
pub use options::{Autoconfig, AutoconfigOptions, DEFAULT_ISPDB_URL, IspOptions};
pub(crate) use sanitize::hostname as sanitize_hostname;
pub use sources::{for_mx, from_isp, from_ispdb};
pub use xml::parse_client_config;
