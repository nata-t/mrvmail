//! An auth-only fake IMAP server (`mailnews/test/fakeserver/Imapd.sys.mjs`:
//! `IMAP_RFC3501_handler` and `IMAP_RFC2195_extension`, cut down to
//! `CAPABILITY`, `STARTTLS`, `LOGIN`, `AUTHENTICATE`, `NOOP` and `LOGOUT`).
//! It backs server guessing (6.4) and login checks (6.5).
//!
//! Phase 8.1a turns it into the full server with mailboxes and messages, and
//! Phase 8.7 adds server profiles and fault injection.

mod handler;
pub mod model;
pub mod mutf7;
mod server;

pub use server::{CramMd5Reply, FakeImap, SharedDaemon};

#[cfg(test)]
#[path = "fake_imap_tests.rs"]
mod tests;
