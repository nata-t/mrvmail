//! Networking for mrvmail: the HTTP client that fetches autoconfig files, MX
//! lookups, and TLS with certificate pinning for the mail protocols. Protocol
//! crates use this one; nothing here knows about the database.
#![cfg_attr(test, allow(clippy::unwrap_used, clippy::expect_used))]

pub mod dial;
pub mod dns;
pub mod http;
#[cfg(any(test, feature = "test-support"))]
pub mod testing;
pub mod tls;

pub use dial::{Dialer, TcpDialer};
pub use dns::{DnsError, HickoryMxResolver, MxRecord, MxResolver};
pub use http::{BasicAuth, FetchOptions, HttpBody, HttpClient, HttpClientBuilder, HttpError};
pub use tls::{CertProblem, CertProblemKind, Fingerprint, TlsError, TlsPolicy, TlsStream};
pub use url::Url;
