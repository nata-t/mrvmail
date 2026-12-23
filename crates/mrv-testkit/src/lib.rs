//! Test support for mrvmail: temporary data folders, the benchmark corpus,
//! an HTTP probe, auth-only fake IMAP and SMTP servers, and a fake `OAuth2`
//! authorization server.
#![cfg_attr(test, allow(clippy::unwrap_used, clippy::expect_used))]

pub mod corpus;
mod data_dir;
pub mod fake_imap;
pub mod fake_oauth;
mod fake_server;
pub mod fake_smtp;
mod http_probe;
pub mod sasl_decode;

pub use data_dir::TempDataDir;
pub use fake_server::{
    Credentials, DEFAULT_CERT_NAMES, FakeCert, FakeServer, OAuthLogins, TlsMode,
};
pub use http_probe::{COUNT_PATH, HttpProbe};
