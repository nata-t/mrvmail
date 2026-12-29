//! The first sync of a folder: every header, newest first, in batches the
//! connection's speed decides, through the normal ingest path. Interrupted
//! half-way, it resumes: what is already stored is never fetched again.
use super::mark_new::{Arrival, mark_new};
use std::sync::Arc;
use std::time::Instant;

use mrv_mailbox::{IngestBatch, LocationInput, PrepareContext};
use mrv_store::{FolderSyncState, Store, get_sync_state, known_uids, upsert_sync_state};
use mrv_types::{AccountId, FolderId, SelectInfo, SelectMode, SyncProgress, SyncStage, UidSet};

use super::{AdaptiveSize, to_prepared};
use crate::{MailBackend, SyncError, SyncEvents};

/// The folder a sync works on.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SyncFolder {
    pub id: FolderId,
    pub account: AccountId,
    /// The server's name for it.
    pub path: String,
}

/// What every folder sync needs besides the server and the store.
pub struct SyncContext<'a> {
    pub events: &'a dyn SyncEvents,
    pub prepare: &'a PrepareContext,
    /// The header batch size, learned across folders of the account.
    pub sizes: &'a mut AdaptiveSize,
}

/// What an initial sync did.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct InitialSyncReport {
    /// Messages on the server.
    pub total: u64,
    /// Messages fetched this run (fewer than `total` on a resume).
    pub fetched: u64,
    pub batches: usize,
}

// ANCHOR: initial_sync
/// `SELECT`, `UID SEARCH ALL`, then the headers of every UID not yet
/// stored, in descending batches, each committed in its own writer
/// transactions with the UID and MODSEQ as the message's location. The
/// sync state keeps UIDVALIDITY from the start, so a run cut short resumes
/// under the same validity, and UIDNEXT and HIGHESTMODSEQ at the end.
///
/// # Errors
///
/// [`SyncError::Backend`] when the server fails (what was committed stays),
/// [`SyncError::Store`] when a write does.
pub async fn initial_sync(
    backend: &dyn MailBackend,
    store: &Arc<Store>,
    folder: &SyncFolder,
    cx: &mut SyncContext<'_>,
) -> Result<InitialSyncReport, SyncError> {
    let (selected, state) = begin(backend, store, folder).await?;
    let folder_id = folder.id;
    let on_server = backend.search_all_uids(&folder.path).await?;
    let known = store
        .readers()
        .read(move |conn| known_uids(conn, folder_id))
        .await?;
    let missing = on_server.difference(&known);
    let mut report = InitialSyncReport {
        total: on_server.len(),
        ..InitialSyncReport::default()
    };
    let mut done = known.len();
    for batch in missing.chunks_descending(batch_size(cx.sizes)) {
        let started = Instant::now();
        let target = BatchTarget {
            folder,
            uids: &batch,
            arrival: Arrival::Backfill,
        };
        fetch_batch(backend, store, cx, &target).await?;
        cx.sizes.record(started.elapsed(), batch.len());
        done += batch.len();
        report.fetched += batch.len();
        report.batches += 1;
        cx.events
            .sync_progress(progress(folder, done, report.total));
    }
    finish(store, state, &selected).await?;
    Ok(report)
}
// ANCHOR_END: initial_sync

/// Opens the folder and pins its UIDVALIDITY in the sync state before any
/// message is written, so a run cut short resumes under the same validity.
async fn begin(
    backend: &dyn MailBackend,
    store: &Arc<Store>,
    folder: &SyncFolder,
) -> Result<(SelectInfo, FolderSyncState), SyncError> {
    let selected = backend.select(&folder.path, SelectMode::Plain).await?;
    let folder_id = folder.id;
    let uid_validity = selected.uid_validity;
    let state = store
        .writer()
        .write(move |tx| {
            let mut state =
                get_sync_state(tx, folder_id)?.unwrap_or_else(|| FolderSyncState::empty(folder_id));
            state.uid_validity = Some(uid_validity);
            upsert_sync_state(tx, &state)?;
            Ok(state)
        })
        .await?;
    Ok((selected, state))
}

fn batch_size(sizes: &AdaptiveSize) -> usize {
    usize::try_from(sizes.current).unwrap_or(usize::MAX).max(1)
}

fn progress(folder: &SyncFolder, done: u64, total: u64) -> SyncProgress {
    SyncProgress {
        account: folder.account,
        folder: folder.id,
        stage: SyncStage::Headers,
        done,
        total,
    }
}

/// One batch of one folder.
pub(crate) struct BatchTarget<'a> {
    pub(crate) folder: &'a SyncFolder,
    pub(crate) uids: &'a UidSet,
    /// Whether these messages get `New` (10.4.2).
    pub(crate) arrival: Arrival,
}

/// One batch: fetch, map, commit. The commit threads the messages and
/// emits `messages_ingested` and `folder_counts_changed`. Returns how many
/// messages were written: fewer than asked when UIDs in the range no
/// longer exist on the server.
pub(crate) async fn fetch_batch(
    backend: &dyn MailBackend,
    store: &Arc<Store>,
    cx: &mut SyncContext<'_>,
    target: &BatchTarget<'_>,
) -> Result<u64, SyncError> {
    use futures_util::StreamExt;
    let folder = target.folder;
    let mut stream = backend.fetch_headers(&folder.path, target.uids).await?;
    let mut batch = IngestBatch::new(folder.account);
    while let Some(header) = stream.next().await {
        let header = header?;
        let location = LocationInput {
            folder: folder.id,
            remote_uid: Some(header.uid),
            modseq: header.modseq,
        };
        let mut prepared = to_prepared(header, cx.prepare);
        mark_new(&mut prepared, target.arrival);
        batch.push(prepared, location);
    }
    drop(stream);
    let report = batch
        .commit(store.writer(), cx.events.as_mailbox_events())
        .await?;
    Ok(report.ingested.len() as u64)
}

/// Records where the folder stands now. `uid_next` is kept when the
/// `SELECT` left it out.
async fn finish(
    store: &Arc<Store>,
    mut state: FolderSyncState,
    selected: &SelectInfo,
) -> Result<(), SyncError> {
    let now = mrv_mailbox::unix_now();
    state.uid_next = selected.uid_next.or(state.uid_next);
    state.highest_modseq = selected.highest_modseq;
    state.last_sync_at = Some(now);
    state.last_full_sync_at = Some(now);
    state.last_error = None;
    store
        .writer()
        .write(move |tx| upsert_sync_state(tx, &state))
        .await?;
    Ok(())
}
