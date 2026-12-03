//! Types shared by every mrv-core crate.
#![cfg_attr(test, allow(clippy::unwrap_used, clippy::expect_used))]

mod ids;
mod version;

pub use ids::{AccountId, FolderId, JobId, MessageId, ThreadId};
pub use version::CORE_VERSION;
