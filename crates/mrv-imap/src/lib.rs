//! The IMAP client of mrvmail (Phase 8): connecting with TLS or STARTTLS,
//! capabilities, logins, the session setup, the per-server connection pool
//! folder listing, from Phase 9 the messages inside a folder, and from Phase 10
//! IDLE. Built on `imap-next`'s sans-IO client (decision
//! 0009); this crate owns the I/O. It speaks protocol only and never touches
//! the store.
#![cfg_attr(test, allow(clippy::unwrap_used, clippy::expect_used))]

mod auth;
mod connection;
mod error;
mod folders;
mod idle;
mod messages;
mod notify;
mod qresync;

pub use auth::{AccessTokens, Credential, Login};
pub use connection::{
    AccountImapSettings, Capabilities, CapabilityFlags, Completed, Connector, Endpoint,
    ImapConnection, ImapPool, PoolLimits, PooledConn, Purpose, SessionInfo,
};
pub use error::ImapError;
pub use folders::{
    ListPlan, MailboxStatus, Namespace, NamespaceKind, NamespaceList, RemoteMailbox, RoleChoices,
    StatusItems, assign_special_roles, build_folder_tree, decode_mailbox_name, encode_mailbox_name,
    folder_flags_for, list_subscribed_is_broken, status,
};
pub use idle::{DoneMode, IdleEvent, IdleSession};
pub use messages::{
    HEADER_FIELDS, Preview, fetch_flags, fetch_headers, fetch_message, fetch_part, fetch_previews,
    flags_from_imap, flags_to_imap, search_all_uids, select_mailbox,
};
pub use notify::{NotifySpec, notify_set};
pub use qresync::{QresyncParams, Vanished, parse_vanished, select_qresync};
