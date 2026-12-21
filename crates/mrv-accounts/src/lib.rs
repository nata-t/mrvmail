//! Accounts: the server and identity model, and from later steps of Phase 6
//! credentials, autoconfig discovery, guessing and login verification.
#![cfg_attr(test, allow(clippy::unwrap_used, clippy::expect_used))]

mod error;
mod model;

pub use error::AccountsError;
pub use model::{
    AccountConfig, ConfigSource, IdentityDraft, PlaceholderValues, ServerConfig,
    replace_placeholders,
};
