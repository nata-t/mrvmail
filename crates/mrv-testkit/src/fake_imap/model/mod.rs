//! The fake server's account: mailboxes, messages and namespaces
//! (`mailnews/test/fakeserver/Imapd.sys.mjs`: `ImapDaemon`, `ImapMailbox`,
//! `ImapMessage`).

mod daemon;
mod daemon_edit;
mod mailbox;
mod message;
mod model_error;
mod namespace;

pub use daemon::{FakeDaemon, INBOX};
pub use mailbox::FakeMailbox;
pub use message::FakeMessage;
pub use model_error::ModelError;
pub use namespace::{FakeNamespace, NamespaceKind};

#[cfg(test)]
#[path = "model_tests.rs"]
mod tests;
