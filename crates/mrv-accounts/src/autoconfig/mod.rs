//! Finding server settings from published config files: the provider's own
//! autoconfig host, Thunderbird's ISPDB, and the MX host's
//! (`mail/components/accountcreation/modules/`).

mod error;
mod first_successful;
mod oauth;
mod sanitize;
mod xml;
mod xml_servers;
mod xml_tree;

pub use error::AutoconfigError;
pub use first_successful::first_successful;
pub use oauth::oauth_provider_for_host;
pub use xml::parse_client_config;
