//! Batch threading with Jamie Zawinski's algorithm
//! (<https://www.jwz.org/doc/threading.html>): one container per Message-ID,
//! placeholders for messages we don't have, links from each References chain,
//! then pruning. Used for a full rebuild and as the reference the incremental
//! threader is tested against.

mod build;
mod container;
mod prune;
mod subject_group;

use std::collections::BTreeMap;

pub use build::thread_batch;

/// One message as threading sees it. `key` is any stable identity, such as
/// the database row ID.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct JwzMessage {
    pub key: i64,
    pub message_id: Option<String>,
    /// Oldest first, without the message's own ID.
    pub references: Vec<String>,
    pub subject_key: String,
    /// The subject had a reply prefix.
    pub has_re: bool,
}

/// One thread: its messages (sorted by key) and its root message, `None`
/// when the root is a placeholder for a message we don't have.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct JwzThread {
    pub messages: Vec<i64>,
    pub root: Option<i64>,
}

/// The result: threads sorted by their first key, and each message's parent,
/// the nearest ancestor we actually have.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Threading {
    pub threads: Vec<JwzThread>,
    pub parents: BTreeMap<i64, Option<i64>>,
}

#[cfg(test)]
#[path = "jwz_tests.rs"]
mod tests;
