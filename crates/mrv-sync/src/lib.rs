//! The sync engine of mrvmail (Phase 8.6 onward). It talks to servers
//! through the [`MailBackend`] trait, keeps the local `folders` table equal
//! to each server's folder list, and runs one supervisor per account.
//! Protocol crates never touch the store; this crate does (02-architecture).
#![cfg_attr(test, allow(clippy::unwrap_used, clippy::expect_used))]

mod backend;
mod bodies;
mod error;
mod events;
mod folder_sync;
mod imap_backend;
mod prefetch;
mod push;
mod supervisor;

pub use backend::{FolderStatus, HeaderStream, MailBackend, PushOutcome, SelectInfo, SelectMode};
pub use bodies::{
    BodyPriority, BodyService, FULL_FETCH_MAX_KB, FULL_FETCH_MAX_KB_DEFAULT, PartCache,
    attachments_from_structure,
};
pub use error::{BackendError, SyncError};
pub use events::{NoSyncEvents, SyncEvents};
pub use folder_sync::{
    AdaptiveSize, Applied, FolderSyncSettings, FolderUpdate, LocalFolder, ReconcilePlan,
    RefreshReport, SyncStrategy, apply_reconcile, choose_strategy, fetch_counts, plan_reconcile,
    reconcile_tree, refresh_folders, to_prepared, write_counts,
};
pub use folder_sync::{
    BackendSource, CONDSTORE_BROKEN, FolderSyncStats, IncrementalReport, InitialSyncReport,
    PREVIEW_BATCH, PREVIEW_BYTES, ResetReport, SNIPPETS_JOB, SnippetsJob, SyncContext, SyncFolder,
    condstore_sync, fill_snippets, initial_sync, plain_sync, qresync_sync, reset_folder,
    sync_folder,
};
pub use imap_backend::{
    AccountConnector, FolderRules, ImapBackend, LoginSecret, OAuthTokens, SessionFacts,
};
pub use prefetch::{
    Candidate, DEFAULT_GROUP_BYTES, FIRST_PASS_SIZE, GROUP_RETRY_COUNT, Group, IDLE_AFTER,
    PREFETCH_JOB, PrefetchJob, PrefetchSettings, Queue, UserActivity, folder_rank, is_excluded,
    next_group, sort_candidates,
};
pub use push::{
    FolderSyncer, IdleLoopCtx, IdleLoopEnd, IdleTiming, PollSettings, PollTargetInput, PollTick,
    folders_to_probe, poll_account, run_idle_loop, status_changed,
};
pub use supervisor::{
    AccountSupervisor, AccountSyncReport, Backoff, PROGRESS_EVERY, RetryClass, StatusReport,
    SupervisorConfig, SupervisorDeps, SupervisorEffect, SupervisorHandle, SupervisorInput,
    SupervisorState, SyncCommand, SyncPass, SyncRequester, ThrottledEvents, classify,
    classify_sync, next_state, sync_account, sync_one,
};
