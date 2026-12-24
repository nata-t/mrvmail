//! A fake IMAP server (`mailnews/test/fakeserver/Imapd.sys.mjs`):
//! mailboxes and messages in a shared [`model::FakeDaemon`], the RFC 3501
//! commands in `handler/`, extensions mixed in through [`extensions`], and a
//! [`Transcript`] of every line. It backs server guessing (6.4), login checks
//! (6.5) and the IMAP client tests from Phase 8 on.
//!
//! Phase 8.7 adds server profiles and fault injection.

pub mod extensions;
mod handler;
pub mod model;
pub mod mutf7;
mod server;
mod transcript;

pub use handler::{Flow, SessionCtx};
pub use server::{CramMd5Reply, FakeImap, SharedDaemon};
pub use transcript::{Transcript, TranscriptGuard};

#[cfg(test)]
#[path = "fake_imap_tests.rs"]
mod tests;
