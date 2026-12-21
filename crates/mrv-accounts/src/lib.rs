//! Accounts: the server and identity model, the account service, and from
//! later steps of Phase 6 credentials, autoconfig discovery, guessing and
//! login verification.
#![cfg_attr(test, allow(clippy::unwrap_used, clippy::expect_used))]

mod error;
mod events;
mod model;
mod service;

pub use error::AccountsError;
pub use events::{AccountEvents, NoEvents};
pub use model::{
    AccountConfig, ConfigSource, IdentityDraft, PlaceholderValues, ServerConfig,
    replace_placeholders,
};
pub use service::{AccountService, NewAccount};
