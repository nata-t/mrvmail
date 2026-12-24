//! Server extensions mixed into the base server, as `mixinExtension` adds
//! `*_extension` objects to `IMAP_RFC3501_handler` in `Imapd.sys.mjs`.
//! Each one advertises capabilities and may take over commands; the base
//! handlers run when no extension does.

mod advertise;
mod compress;
mod enable;
mod id;
mod list_extended;
mod namespace;
mod oauth2;
mod raw_args;
mod special_use;
mod xlist;

use std::io;

use imap_codec::imap_types::command::Command;

pub use advertise::Advertise;
pub use compress::Compress;
pub use enable::Enable;
pub use id::Id;
pub use list_extended::ListExtended;
pub use namespace::Namespace;
pub use oauth2::OAuth2;
pub use special_use::SpecialUse;
pub use xlist::Xlist;

use super::{Flow, SessionCtx};

// ANCHOR: imap_extension
/// One extension of the fake server.
#[async_trait::async_trait]
pub trait ImapExtension: Send + Sync {
    /// The capability names it adds, such as `ENABLE` or `SASL-IR`.
    fn capabilities(&self) -> Vec<String>;

    /// Runs `command` if this extension handles it, writing its responses
    /// through `ctx`; `None` leaves it to the next extension or the base.
    ///
    /// # Errors
    ///
    /// When writing to the connection fails.
    async fn handle(
        &self,
        command: &Command<'static>,
        ctx: &mut SessionCtx,
    ) -> io::Result<Option<Flow>>;

    /// A line the codec can't parse, such as LIST with `RETURN` options or
    /// XLIST, which `imap-types` has no command for. `None` leaves it to the
    /// next extension, and a `BAD` if none takes it.
    ///
    /// # Errors
    ///
    /// When writing to the connection fails.
    async fn handle_unparsed(
        &self,
        _tag: &str,
        _line: &str,
        _ctx: &mut SessionCtx,
    ) -> io::Result<Option<Flow>> {
        Ok(None)
    }
}

#[cfg(test)]
#[path = "extensions_tests.rs"]
mod tests;
// ANCHOR_END: imap_extension
