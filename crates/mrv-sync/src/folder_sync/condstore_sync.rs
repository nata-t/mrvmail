//! Incremental sync with CONDSTORE but no QRESYNC, the path of
//! `nsImapProtocol::ProcessMailboxUpdate` with `UseCondStore()`: flags by
//! `CHANGEDSINCE`, new mail above the highest known UID, and expunges
//! found when the counts don't add up.
use std::sync::Arc;

use mrv_imap::ImapError;
use mrv_store::{FolderSyncState, Store, known_uids, set_folder_property, uid_count};
use mrv_types::{FolderId, SelectInfo, SelectMode, UidSet};
use rusqlite::types::Value;

use super::incremental::{
    IncrementalReport, apply_flag_updates, apply_vanished, fetch_new, record_position, stored_state,
};
use super::initial_sync::BatchTarget;
use super::mark_new::Arrival;
use super::qresync_sync::CONDSTORE_BROKEN;
use super::{SyncContext, SyncFolder, SyncStrategy};
use crate::{BackendError, MailBackend, SyncError};

// ANCHOR: condstore_sync
/// `SELECT (CONDSTORE)`; nothing to do when `HIGHESTMODSEQ`, `EXISTS` and
/// `UIDNEXT` all match what we stored. Otherwise: flags changed since our
/// MODSEQ, headers for UIDs above the highest known, and, when `EXISTS`
/// still disagrees with the local count (Thunderbird's expunge test), a
/// `UID SEARCH ALL` to remove what is gone. A `BAD` to `CHANGEDSINCE`
/// marks the folder `imap.condstore_broken` for the plain path.
///
/// # Errors
///
/// [`SyncError::NoSyncState`] before an initial sync; server and store
/// errors as they happen.
pub async fn condstore_sync(
    backend: &dyn MailBackend,
    store: &Arc<Store>,
    folder: &SyncFolder,
    cx: &mut SyncContext<'_>,
) -> Result<IncrementalReport, SyncError> {
    let mut report = IncrementalReport::new(SyncStrategy::Condstore);
    let state = stored_state(store, folder.id).await?;
    let selected = timed(
        "select",
        backend.select(&folder.path, SelectMode::Condstore),
    )
    .await?;
    if Some(selected.uid_validity) != state.uid_validity {
        report.uid_validity_changed = Some(selected.uid_validity);
        return Ok(report);
    }
    if selected.no_modseq {
        mark_broken(store, folder.id).await?;
        report.condstore_broken = true;
        return Ok(report);
    }
    let (known, local_count) = local_view(store, folder.id).await?;
    let run = Run {
        backend,
        store,
        folder,
    };
    if !is_unchanged(&selected, &state, local_count) {
        let since = state.highest_modseq.unwrap_or(0);
        let Some(changed) = timed("flags since", flags_since(&run, cx, &known, since)).await?
        else {
            report.condstore_broken = true;
            return Ok(report);
        };
        report.flags_changed = changed;
        (report.added, report.vanished) =
            timed("new and gone", catch_up(&run, cx, &selected, &known)).await?;
    }
    record_position(store, state, &selected).await?;
    Ok(report)
}
// ANCHOR_END: condstore_sync

/// One strategy's server, store and folder.
/// Awaits `step` and logs how long it took, at debug level: run with
/// `RUST_LOG=info,mrv_sync=debug` to see where an incremental sync spends
/// its time.
async fn timed<T>(step: &str, work: impl Future<Output = T>) -> T {
    let started = std::time::Instant::now();
    let out = work.await;
    let ms = started.elapsed().as_millis();
    tracing::debug!(step, ms, "condstore sync step");
    out
}

pub(crate) struct Run<'a> {
    pub(crate) backend: &'a dyn MailBackend,
    pub(crate) store: &'a Arc<Store>,
    pub(crate) folder: &'a SyncFolder,
}

/// Flags changed since `modseq`, applied; `None` when the server answered
/// `BAD`, after marking the folder broken for MODSEQ.
async fn flags_since(
    run: &Run<'_>,
    cx: &mut SyncContext<'_>,
    known: &UidSet,
    modseq: u64,
) -> Result<Option<u64>, SyncError> {
    let fetched = run
        .backend
        .fetch_flags(&run.folder.path, known, Some(modseq))
        .await;
    match fetched {
        Ok(updates) => Ok(Some(
            apply_flag_updates(run.store, run.folder, updates, cx.events).await?,
        )),
        Err(BackendError::Imap(ImapError::Bad { .. })) => {
            mark_broken(run.store, run.folder.id).await?;
            Ok(None)
        }
        Err(error) => Err(error.into()),
    }
}

/// New mail above the highest known UID, then the expunge test. Returns
/// `(added, vanished)`.
async fn catch_up(
    run: &Run<'_>,
    cx: &mut SyncContext<'_>,
    selected: &SelectInfo,
    known: &UidSet,
) -> Result<(u64, u64), SyncError> {
    let new_uids = new_range(known, selected.uid_next);
    let target = BatchTarget {
        folder: run.folder,
        uids: &new_uids,
        arrival: Arrival::New,
    };
    let added = fetch_new(run.backend, run.store, cx, &target).await?;
    let expected = Expected {
        folder: run.folder,
        exists: selected.exists,
    };
    let vanished = remove_missing(run.backend, run.store, cx, &expected).await?;
    Ok((added, vanished))
}

/// `ProcessMailboxUpdate`'s "needFolderSync" test, inverted: the same
/// MODSEQ, the same count and (when reported) the same UIDNEXT mean
/// nothing happened.
fn is_unchanged(selected: &SelectInfo, state: &FolderSyncState, local_count: u32) -> bool {
    selected.highest_modseq == state.highest_modseq
        && selected.exists == local_count
        && selected
            .uid_next
            .is_none_or(|next| Some(next) == state.uid_next)
}

pub(crate) async fn local_view(
    store: &Arc<Store>,
    folder: FolderId,
) -> Result<(UidSet, u32), SyncError> {
    Ok(store
        .readers()
        .read(move |conn| Ok((known_uids(conn, folder)?, uid_count(conn, folder)?)))
        .await?)
}

/// UIDs above the highest known one, up to `UIDNEXT`; without a `UIDNEXT`
/// the search in `remove_missing` finds them instead.
pub(crate) fn new_range(known: &UidSet, uid_next: Option<u32>) -> UidSet {
    let highest = known.max().unwrap_or(0);
    match uid_next {
        Some(next) if next > highest + 1 => UidSet::range(highest + 1, next - 1),
        _ => UidSet::new(),
    }
}

/// What the server said the folder holds.
pub(crate) struct Expected<'a> {
    pub(crate) folder: &'a SyncFolder,
    pub(crate) exists: u32,
}

/// `ProcessMailboxUpdate`'s expunge test: when the server's `EXISTS` and
/// our count still differ after the new mail, ask for every UID and drop
/// the ones we have that the server doesn't (and fetch any we lack).
pub(crate) async fn remove_missing(
    backend: &dyn MailBackend,
    store: &Arc<Store>,
    cx: &mut SyncContext<'_>,
    expected: &Expected<'_>,
) -> Result<u64, SyncError> {
    let folder = expected.folder;
    let (known, local_count) = local_view(store, folder.id).await?;
    if local_count == expected.exists {
        return Ok(0);
    }
    let on_server = backend.search_all_uids(&folder.path).await?;
    let gone = known.difference(&on_server);
    let missing = on_server.difference(&known);
    let target = BatchTarget {
        folder,
        uids: &missing,
        arrival: Arrival::New,
    };
    fetch_new(backend, store, cx, &target).await?;
    apply_vanished(store, folder, gone, cx.events).await
}

pub(crate) async fn mark_broken(store: &Arc<Store>, folder: FolderId) -> Result<(), SyncError> {
    store
        .writer()
        .write(move |tx| set_folder_property(tx, folder, CONDSTORE_BROKEN, &Value::Integer(1)))
        .await?;
    Ok(())
}
