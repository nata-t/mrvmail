//! One turn of the IDLE loop: sync if asked, settle, then one IDLE round.
use super::IdleLoopCtx;
use crate::{PushOutcome, SyncError};

/// What the loop does after a turn.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Turn {
    /// The watched folder changed: sync it, then IDLE again.
    SyncNext,
    /// The IDLE ran its full time: IDLE again, no sync needed.
    IdleNext,
    /// This server can't push; the account polls instead.
    NoPush,
}

// ANCHOR: idle_cycle
/// Syncs first when `sync_first`, waits `settle`, then IDLEs for at most
/// `refresh`. Other folders NOTIFY named are synced right away.
pub(super) async fn idle_cycle(ctx: &IdleLoopCtx, sync_first: bool) -> Result<Turn, SyncError> {
    if sync_first {
        ctx.syncer.sync_folder(&ctx.folder).await?;
        tokio::time::sleep(ctx.timing.settle).await;
    }
    let path = &ctx.folder.path;
    let outcome = ctx
        .backend
        .wait_for_changes(path, ctx.timing.refresh)
        .await?;
    Ok(match outcome {
        PushOutcome::Changed { watched, elsewhere } => {
            if !elsewhere.is_empty() {
                ctx.syncer.sync_paths(elsewhere).await?;
            }
            if watched {
                Turn::SyncNext
            } else {
                Turn::IdleNext
            }
        }
        PushOutcome::Timeout => Turn::IdleNext,
        PushOutcome::Unsupported => Turn::NoPush,
    })
}
// ANCHOR_END: idle_cycle
