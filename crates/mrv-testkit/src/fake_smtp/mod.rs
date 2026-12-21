//! An auth-only fake SMTP server (`mailnews/test/fakeserver/Smtpd.sys.mjs`:
//! `SMTP_RFC2821_handler`, cut down to `EHLO`, `STARTTLS`, `AUTH`, `NOOP`
//! and `QUIT`). It backs server guessing (6.4) and login checks (6.5).
//!
//! Phase 8.1a turns the fakes into full servers, and Phase 8.7 adds server
//! profiles and fault injection.

mod auth_handler;
mod server;

pub use server::FakeSmtp;

#[cfg(test)]
#[path = "fake_smtp_tests.rs"]
mod tests;
