//! Incremental sync without MODSEQ, the oldest path of
//! `nsImapProtocol::ProcessMailboxUpdate`: new mail above the highest
//! known UID, every known message's flags read again in chunks, and the
//! UIDs the server no longer lists removed.
use std::sync::Arc;

use mrv_store::Store;
use mrv_types::{SelectMode, UidSet};

use super::condstore_sync::{Run, local_view, new_range};
use super::incremental::{
    IncrementalReport, apply_flag_updates, apply_vanished, fetch_new, record_position, stored_state,
};
use super::initial_sync::BatchTarget;
use super::mark_new::Arrival;
use super::{SyncContext, SyncFolder, SyncStrategy};
use crate::{MailBackend, SyncError};

// ANCHOR: plain_sync
/// `SELECT`; then headers for the UIDs between the highest known and
/// `UIDNEXT`; then `UID SEARCH ALL`, which both finds the expunged UIDs and
/// catches new mail when the `SELECT` had no `[UIDNEXT]`
/// (`nsImapMailFolder::UpdateImapMailboxInfo` keeps the old value, and so
/// do we); then the flags of every known UID, in adaptive chunks.
///
/// # Errors
///
/// [`SyncError::NoSyncState`] before an initial sync; server and store
/// errors as they happen.
pub async fn plain_sync(
    backend: &dyn MailBackend,
    store: &Arc<Store>,
    folder: &SyncFolder,
    cx: &mut SyncContext<'_>,
) -> Result<IncrementalReport, SyncError> {
    let mut report = IncrementalReport::new(SyncStrategy::Plain);
    let state = stored_state(store, folder.id).await?;
    let selected = backend.select(&folder.path, SelectMode::Plain).await?;
    if Some(selected.uid_validity) != state.uid_validity {
        report.uid_validity_changed = Some(selected.uid_validity);
        return Ok(report);
    }
    let run = Run {
        backend,
        store,
        folder,
    };
    (report.added, report.vanished, report.flags_changed) = reconcile(&run, cx, &selected).await?;
    record_position(store, state, &selected).await?;
    Ok(report)
}
// ANCHOR_END: plain_sync

/// New mail, expunges and flags, in that order. Returns
/// `(added, vanished, flags_changed)`.
async fn reconcile(
    run: &Run<'_>,
    cx: &mut SyncContext<'_>,
    selected: &mrv_types::SelectInfo,
) -> Result<(u64, u64, u64), SyncError> {
    let (known, _) = local_view(run.store, run.folder.id).await?;
    let above = new_range(&known, selected.uid_next);
    let mut added = fetch_uids(run, cx, &above).await?;
    let on_server = run.backend.search_all_uids(&run.folder.path).await?;
    let (known, _) = local_view(run.store, run.folder.id).await?;
    added += fetch_uids(run, cx, &on_server.difference(&known)).await?;
    let gone = known.difference(&on_server);
    let kept = known.difference(&gone);
    let vanished = apply_vanished(run.store, run.folder, gone, cx.events).await?;
    let flags = refresh_flags(run, cx, &kept).await?;
    Ok((added, vanished, flags))
}

async fn fetch_uids(
    run: &Run<'_>,
    cx: &mut SyncContext<'_>,
    uids: &UidSet,
) -> Result<u64, SyncError> {
    let target = BatchTarget {
        folder: run.folder,
        uids,
        arrival: Arrival::New,
    };
    fetch_new(run.backend, run.store, cx, &target).await
}

/// The plain flag scan: every known UID's flags, one chunk of the
/// account's header batch size at a time, applied where they differ.
async fn refresh_flags(
    run: &Run<'_>,
    cx: &mut SyncContext<'_>,
    known: &UidSet,
) -> Result<u64, SyncError> {
    let size = usize::try_from(cx.sizes.current)
        .unwrap_or(usize::MAX)
        .max(1);
    let mut changed = 0;
    for chunk in known.chunks_descending(size) {
        let started = std::time::Instant::now();
        let updates = run
            .backend
            .fetch_flags(&run.folder.path, &chunk, None)
            .await?;
        cx.sizes.record(started.elapsed(), chunk.len());
        changed += apply_flag_updates(run.store, run.folder, updates, cx.events).await?;
    }
    Ok(changed)
}
