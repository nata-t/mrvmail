//! The fake server's command loop and command handlers
//! (`Imapd.sys.mjs` `IMAP_RFC3501_handler`).

mod auth_cmds;
mod reader;
mod session;
mod state;

pub(crate) use session::serve;

#[cfg(test)]
#[path = "handler_tests.rs"]
mod tests;
