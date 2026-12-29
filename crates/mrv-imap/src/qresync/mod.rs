//! QRESYNC (RFC 7162 §3.2): one `SELECT` that replays every expunge and
//! flag change since the MODSEQ we stored. Thunderbird has no QRESYNC, so
//! this module follows the RFC.
mod select_qresync;
mod vanished;

pub use select_qresync::{QresyncParams, select_qresync};
pub use vanished::{Vanished, parse_vanished};

pub(crate) use select_qresync::resync_results;

#[cfg(test)]
#[path = "qresync_tests.rs"]
mod tests;
