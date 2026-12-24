//! The fake server's command loop and command handlers
//! (`Imapd.sys.mjs` `IMAP_RFC3501_handler`).

mod append_copy;
mod auth_cmds;
mod fetch;
mod list;
mod mailbox_cmds;
mod message_cmds;
mod names;
mod reader;
mod search;
mod sections;
mod seqset;
mod session;
mod state;

pub(crate) use session::serve;

#[cfg(test)]
#[path = "handler_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "mailbox_tests.rs"]
mod mailbox_tests;

#[cfg(test)]
#[path = "message_tests.rs"]
mod message_tests;
