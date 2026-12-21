//! Networking for mrvmail: the HTTP client that fetches autoconfig files, and
//! from later steps DNS lookups and TLS for the mail protocols. Protocol
//! crates use this one; nothing here knows about the database.
#![cfg_attr(test, allow(clippy::unwrap_used, clippy::expect_used))]

pub mod http;
#[cfg(any(test, feature = "test-support"))]
pub mod testing;

pub use http::{BasicAuth, FetchOptions, HttpBody, HttpClient, HttpClientBuilder, HttpError};
