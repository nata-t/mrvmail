//! Accounts: the server and identity model, the account service, and from
//! later steps of Phase 6 credentials, autoconfig discovery, guessing and
//! login verification.
#![cfg_attr(test, allow(clippy::unwrap_used, clippy::expect_used))]

mod autoconfig;
mod credentials;
mod error;
mod events;
mod guess;
mod model;
mod service;

pub use autoconfig::{
    Autoconfig, AutoconfigError, AutoconfigOptions, DEFAULT_ISPDB_URL, IspOptions, discover,
    first_successful, for_mx, from_isp, from_ispdb, oauth_provider_for_host, parse_client_config,
};
#[cfg(any(test, feature = "test-support"))]
pub use credentials::MemoryStore;
pub use credentials::{
    CREDENTIAL_SERVICE, CredentialError, CredentialKey, CredentialStore, KeyringStore, Secret,
};
pub use error::AccountsError;
pub use events::{AccountEvents, NoEvents};
pub use guess::{
    EHLO_NAME, HostTry, ProbeError, advertised_auth_methods, choose_best_auth_method, has_starttls,
    probe,
};
pub use model::{
    AccountConfig, ConfigSource, IdentityDraft, PlaceholderValues, ServerConfig,
    replace_placeholders,
};
pub use service::{AccountService, NewAccount};
