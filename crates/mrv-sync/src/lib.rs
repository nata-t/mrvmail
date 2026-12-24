//! The sync engine of mrvmail (Phase 8.6 onward). It talks to servers
//! through the [`MailBackend`] trait, keeps the local `folders` table equal
//! to each server's folder list, and runs one supervisor per account.
//! Protocol crates never touch the store; this crate does (02-architecture).
#![cfg_attr(test, allow(clippy::unwrap_used, clippy::expect_used))]

mod backend;
mod error;
mod folder_sync;
mod imap_backend;

pub use backend::{FolderStatus, MailBackend};
pub use error::BackendError;
pub use folder_sync::{FolderUpdate, LocalFolder, ReconcilePlan, plan_reconcile};
pub use imap_backend::{FolderRules, ImapBackend, SessionFacts};
