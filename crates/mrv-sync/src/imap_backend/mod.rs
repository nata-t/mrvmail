// The plan names the file after the backend (8.6.1), as `02-architecture`
// lays out `src/<kind>_backend/`.
#[allow(clippy::module_inception)]
mod imap_backend;
mod session_facts;

pub use imap_backend::{FolderRules, ImapBackend};
pub use session_facts::SessionFacts;

#[cfg(test)]
#[path = "imap_backend_tests.rs"]
pub(crate) mod tests;
