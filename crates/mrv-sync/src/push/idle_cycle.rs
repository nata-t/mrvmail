//! One turn of the IDLE loop: sync if asked, settle, then one IDLE round.
use super::IdleLoopCtx;
use crate::{PushOutcome, SyncError};

/// What the loop does after a turn.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Turn {
    /// The server reported a change: sync, then IDLE again.
    SyncNext,
    /// The IDLE ran its full time: IDLE again, no sync needed.
    IdleNext,
    /// This server can't push; the account polls instead.
    NoPush,
}

// ANCHOR: idle_cycle
/// Syncs first when `sync_first`, waits `settle`, then IDLEs for at most
/// `refresh`.
pub(super) async fn idle_cycle(ctx: &IdleLoopCtx, sync_first: bool) -> Result<Turn, SyncError> {
    if sync_first {
        ctx.syncer.sync_folder(&ctx.folder).await?;
        tokio::time::sleep(ctx.timing.settle).await;
    }
    let path = &ctx.folder.path;
    Ok(
        match ctx
            .backend
            .wait_for_changes(path, ctx.timing.refresh)
            .await?
        {
            PushOutcome::Changed => Turn::SyncNext,
            PushOutcome::Timeout => Turn::IdleNext,
            PushOutcome::Unsupported => Turn::NoPush,
        },
    )
}
// ANCHOR_END: idle_cycle
