//! The IDLE loop of one account (10.1.5): the Inbox synced, then watched
//! in IDLE, synced again on each change, until the server can't push, an
//! error ends it, or the account shuts down.
use std::sync::Arc;

use tokio_util::sync::CancellationToken;

use super::IdleTiming;
use super::idle_cycle::{Turn, idle_cycle};
use crate::{MailBackend, SyncError, SyncFolder};

/// Runs the incremental sync of one folder. The supervisor does it, so the
/// IDLE loop and the poll loop never sync the same folder at once.
#[async_trait::async_trait]
pub trait FolderSyncer: Send + Sync {
    /// # Errors
    ///
    /// What the sync failed with.
    async fn sync_folder(&self, folder: &SyncFolder) -> Result<(), SyncError>;

    /// Syncs the account's folders with these server names, as NOTIFY
    /// reported them (10.2.5); unknown names are skipped.
    ///
    /// # Errors
    ///
    /// What the sync failed with.
    async fn sync_paths(&self, paths: Vec<String>) -> Result<(), SyncError>;
}

/// What the IDLE loop works with.
pub struct IdleLoopCtx {
    pub backend: Arc<dyn MailBackend>,
    /// The folder held in IDLE: the Inbox.
    pub folder: SyncFolder,
    pub syncer: Arc<dyn FolderSyncer>,
    pub timing: IdleTiming,
}

/// Why the loop ended.
#[derive(Debug)]
pub enum IdleLoopEnd {
    /// No IDLE on this server: poll instead (10.2).
    Unsupported,
    /// `shutdown` was cancelled.
    Shutdown,
    /// A sync or the IDLE connection failed; the supervisor reconnects.
    Failed(SyncError),
}

// ANCHOR: run_idle_loop
/// Sync, settle, IDLE; on a change sync again, after the 29-minute limit
/// IDLE again without syncing.
pub async fn run_idle_loop(ctx: IdleLoopCtx, shutdown: CancellationToken) -> IdleLoopEnd {
    tokio::select! {
        () = shutdown.cancelled() => IdleLoopEnd::Shutdown,
        end = turns(&ctx) => end,
    }
}

async fn turns(ctx: &IdleLoopCtx) -> IdleLoopEnd {
    let mut sync_first = true;
    loop {
        match idle_cycle(ctx, sync_first).await {
            Ok(Turn::SyncNext) => sync_first = true,
            Ok(Turn::IdleNext) => sync_first = false,
            Ok(Turn::NoPush) => return IdleLoopEnd::Unsupported,
            Err(error) => return IdleLoopEnd::Failed(error),
        }
    }
}
// ANCHOR_END: run_idle_loop
