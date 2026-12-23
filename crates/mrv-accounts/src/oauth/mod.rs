//! `OAuth2` sign-in for Google and Microsoft (Phase 7): client registrations,
//! and from later steps the provider table, PKCE, the loopback redirect and
//! token handling (`OAuth2.sys.mjs`, `OAuth2Module.sys.mjs`).
mod client_ids;
mod error;

pub use client_ids::{ClientCredentials, ClientIds, ClientKey};
pub use error::OAuthError;
