//! The fake server's command loop and command handlers
//! (`Imapd.sys.mjs` `IMAP_RFC3501_handler`).

mod append_copy;
mod auth_cmds;
mod dispatch;
mod fetch;
mod imap_string;
mod list;
mod mailbox_cmds;
mod message_cmds;
mod names;
mod part_sections;
mod reader;
mod sasl;
mod search;
mod sections;
mod seqset;
mod session;
mod state;
mod store_cmds;
mod structure;

pub(crate) use append_copy::{Copied, append_reply, appended};
pub(crate) use list::{ListRequest, list_lines, status_lines_for};
pub(crate) use mailbox_cmds::{Reply, status_line_named};
pub(crate) use sasl::AuthRequest;
pub(crate) use seqset::{resolve, seq};
pub(crate) use session::serve;
pub use session::{Flow, SessionCtx};
pub(crate) use store_cmds::expunge_lines;

#[cfg(test)]
#[path = "handler_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "mailbox_tests.rs"]
mod mailbox_tests;

#[cfg(test)]
#[path = "message_tests.rs"]
mod message_tests;

#[cfg(test)]
#[path = "structure_tests.rs"]
mod structure_tests;
