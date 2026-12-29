//! Networking for mrvmail: the HTTP client that fetches autoconfig files, MX
//! lookups, TLS with certificate pinning, and the SASL tokens of the mail
//! protocols. Protocol crates use this one; nothing here knows about the
//! database.
#![cfg_attr(test, allow(clippy::unwrap_used, clippy::expect_used))]

pub mod connectivity;
pub mod dial;
pub mod dns;
pub mod http;
pub mod sasl;
pub mod tcp;
#[cfg(any(test, feature = "test-support"))]
pub mod testing;
pub mod tls;

pub use connectivity::{
    AlwaysOnline, Connectivity, ConnectivityMonitor, LogindSleep, NmMonitor, NoSleepSignals, Sleep,
    SleepSignals, nm_state_is_online, sleep_event, system_connectivity, system_sleep_signals,
};
pub use dial::{Dialer, TcpDialer};
pub use dns::{DnsError, HickoryMxResolver, LazyMxResolver, MxRecord, MxResolver};
pub use http::{
    BasicAuth, FetchOptions, FormResponse, HttpBody, HttpClient, HttpClientBuilder, HttpError,
};
pub use sasl::{
    OAuthErrorStatus, SaslClient, SaslError, SaslMechanism, mechanisms_for, parse_error_challenge,
};
pub use tls::{CertProblem, CertProblemKind, Fingerprint, TlsError, TlsPolicy, TlsStream};
pub use url::Url;
