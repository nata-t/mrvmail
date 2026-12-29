//! Types shared by every mrv-core crate.
#![cfg_attr(test, allow(clippy::unwrap_used, clippy::expect_used))]

mod account_status;
mod accounts;
mod cancel;
mod connection_state;
mod flags;
mod ids;
mod jobs;
mod reader;
mod remote_folder;
mod server;
mod setup;
mod sync;
mod uid_set;
mod version;
mod views;

pub use account_status::AccountStatus;
pub use accounts::AccountSummary;
pub use cancel::CancelToken;
pub use connection_state::ConnectionState;
pub use flags::{FolderFlags, MessageFlags};
pub use ids::{
    AccountId, FolderId, IdentityId, JobId, MessageId, ServerId, SetupId, TagId, ThreadId,
};
pub use jobs::{ImportSource, JobState, JobSummary};
pub use reader::{
    AttachmentView, BodyAvailability, BodyInfo, BodyKind, EmailAddress, HeaderView, MessageDetail,
    MessageInfo, OpenAttachmentOutcome, PartOutline, RemotePermissionView, RemoteScope,
    RemoteSummary, SavedAttachments, ThreadDetail,
};
pub use remote_folder::RemoteFolder;
pub use server::{AccountKind, AuthMethod, Protocol, Security, ServerRole};
pub use setup::{CertIssue, OAuthFailure, OAuthProvider, SetupFailure, SetupStage};
pub use sync::{
    AccountSyncStatus, AdaptiveSize, BodyPart, DecodedPart, Envelope, EnvelopeAddress,
    FetchedHeader, FlagUpdate, SelectInfo, SelectMode, SyncProgress, SyncStage,
};
pub use uid_set::{UidSet, UidSetParseError};
pub use version::CORE_VERSION;
pub use views::{
    FolderNode, GroupHeaderRow, Grouping, MessageRow, SortColumn, ThreadRow, ViewHandle,
    ViewOptions, ViewRow, ViewSpec, ViewWindow,
};
