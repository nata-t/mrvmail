//! Server extensions mixed into the base server, as `mixinExtension` adds
//! `*_extension` objects to `IMAP_RFC3501_handler` in `Imapd.sys.mjs`.
//! Each one advertises capabilities and may take over commands; the base
//! handlers run when no extension does. Some (CONDSTORE, QRESYNC, CHILDREN,
//! BINARY) only announce themselves: the base handlers check for them and
//! call the helpers these modules export.

mod advertise;
pub(crate) mod binary;
mod children;
mod compress;
pub(crate) mod condstore;
mod enable;
mod gmail;
mod id;
mod idle;
mod idle_hub;
mod list_extended;
mod move_;
mod namespace;
mod notify;
mod oauth2;
pub(crate) mod qresync;
mod raw_args;
mod special_use;
mod uidplus;
mod xlist;

use std::io;

use imap_codec::imap_types::command::Command;

pub use advertise::Advertise;
pub use binary::Binary;
pub use children::Children;
pub use compress::Compress;
pub use condstore::CondStore;
pub use enable::Enable;
pub use gmail::Gmail;
pub use id::Id;
pub use idle::Idle;
pub use idle_hub::IdleHub;
pub use list_extended::ListExtended;
pub use move_::Move;
pub use namespace::Namespace;
pub use notify::Notify;
pub use oauth2::OAuth2;
pub use qresync::QResync;
pub use special_use::SpecialUse;
pub use uidplus::UidPlus;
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

/// An extension that only announces a capability; the base handlers do the
/// work when they see it.
macro_rules! announce_only {
    ($(#[$meta:meta])* $name:ident, $capability:literal) => {
        $(#[$meta])*
        pub struct $name;

        #[::async_trait::async_trait]
        impl $crate::fake_imap::extensions::ImapExtension for $name {
            fn capabilities(&self) -> Vec<String> {
                vec![$capability.to_owned()]
            }

            async fn handle(
                &self,
                _: &::imap_codec::imap_types::command::Command<'static>,
                _: &mut $crate::fake_imap::SessionCtx,
            ) -> ::std::io::Result<Option<$crate::fake_imap::Flow>> {
                Ok(None)
            }
        }
    };
}
pub(crate) use announce_only;

#[cfg(test)]
#[path = "extensions_tests.rs"]
mod tests;
// ANCHOR_END: imap_extension

#[cfg(test)]
#[path = "rfc_tests.rs"]
mod rfc_tests;

#[cfg(test)]
#[path = "rfc_sync_tests.rs"]
mod rfc_sync_tests;
