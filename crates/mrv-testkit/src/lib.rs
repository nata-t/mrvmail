//! Test support for mrvmail: temporary data folders, the benchmark corpus,
//! an HTTP probe, and auth-only fake IMAP and SMTP servers.
#![cfg_attr(test, allow(clippy::unwrap_used, clippy::expect_used))]

pub mod corpus;
mod data_dir;
pub mod fake_imap;
mod fake_server;
pub mod fake_smtp;
mod http_probe;
pub mod sasl_decode;

pub use data_dir::TempDataDir;
pub use fake_server::{Credentials, DEFAULT_CERT_NAMES, FakeCert, FakeServer, TlsMode};
pub use http_probe::{COUNT_PATH, HttpProbe};
