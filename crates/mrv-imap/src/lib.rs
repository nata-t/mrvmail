//! The IMAP client of mrvmail (Phase 8): connecting with TLS or STARTTLS,
//! capabilities, logins, the session setup, the per-server connection pool
//! and folder listing. Built on `imap-next`'s sans-IO client (decision
//! 0009); this crate owns the I/O. It speaks protocol only and never touches
//! the store.
#![cfg_attr(test, allow(clippy::unwrap_used, clippy::expect_used))]

mod auth;
mod connection;
mod error;

pub use auth::{AccessTokens, Credential, Login};
pub use connection::{
    AccountImapSettings, Capabilities, CapabilityFlags, Completed, Connector, Endpoint,
    ImapConnection, ImapPool, PoolLimits, PooledConn, Purpose, SessionInfo,
};
pub use error::ImapError;
