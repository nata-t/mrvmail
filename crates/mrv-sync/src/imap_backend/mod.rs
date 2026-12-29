mod account_connector;
// The plan names the file after the backend (8.6.1), as `02-architecture`
// lays out `src/<kind>_backend/`.
#[allow(clippy::module_inception)]
mod imap_backend;
mod messages;
mod oauth_tokens;
mod push;
mod push_notify;
mod session_facts;
mod status;

pub use account_connector::{AccountConnector, LoginSecret};
pub use imap_backend::{FolderRules, ImapBackend};
pub use oauth_tokens::OAuthTokens;
pub use session_facts::SessionFacts;

#[cfg(test)]
#[path = "imap_backend_tests.rs"]
pub(crate) mod tests;
