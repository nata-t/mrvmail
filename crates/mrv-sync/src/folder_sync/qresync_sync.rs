//! Incremental sync with QRESYNC (RFC 7162 §3.2): one `SELECT` brings
//! every expunge and flag change since the stored MODSEQ, and new mail is
//! whatever it reports that we don't have.
use std::sync::Arc;

use mrv_store::{Store, known_uids, set_folder_property};
use mrv_types::{SelectMode, UidSet};
use rusqlite::types::Value;

use super::condstore_sync::{Expected, new_range, remove_missing};
use super::incremental::{
    IncrementalReport, apply_flag_updates, apply_vanished, fetch_new, record_position, stored_state,
};
use super::initial_sync::BatchTarget;
use super::mark_new::Arrival;
use super::{SyncContext, SyncFolder, SyncStrategy};
use crate::{MailBackend, SelectInfo, SyncError};

/// The folder property that sends a folder down the plain path for good.
pub const CONDSTORE_BROKEN: &str = "imap.condstore_broken";

// ANCHOR: qresync_sync
/// `SELECT (QRESYNC …)`, then, each in its own transaction: vanished UIDs
/// out, newer flags in, headers for the UIDs we don't have (reported, or
/// above the highest known), and the new `HIGHESTMODSEQ` and `UIDNEXT`. A changed UIDVALIDITY writes nothing and
/// is reported for the reset (9.6); `[NOMODSEQ]` marks the folder broken
/// for MODSEQ and leaves the rest to the plain path.
///
/// # Errors
///
/// [`SyncError::NoSyncState`] before an initial sync; server and store
/// errors as they happen.
pub async fn qresync_sync(
    backend: &dyn MailBackend,
    store: &Arc<Store>,
    folder: &SyncFolder,
    cx: &mut SyncContext<'_>,
) -> Result<IncrementalReport, SyncError> {
    let mut report = IncrementalReport::new(SyncStrategy::Qresync);
    let state = stored_state(store, folder.id).await?;
    let folder_id = folder.id;
    let known = store
        .readers()
        .read(move |conn| known_uids(conn, folder_id))
        .await?;
    let mode = SelectMode::Qresync {
        uid_validity: state.uid_validity.unwrap_or(0),
        modseq: state.highest_modseq.unwrap_or(1),
        known_uids: known.clone(),
    };
    let selected = backend.select(&folder.path, mode).await?;
    if Some(selected.uid_validity) != state.uid_validity {
        report.uid_validity_changed = Some(selected.uid_validity);
        return Ok(report);
    }
    if selected.no_modseq {
        mark_condstore_broken(store, folder_id).await?;
        report.condstore_broken = true;
        return Ok(report);
    }
    let vanished = selected
        .vanished
        .difference(&selected.vanished.difference(&known));
    report.vanished = apply_vanished(store, folder, vanished, cx.events).await?;
    let (updates, reported) = split_changes(selected.changed.clone(), &known);
    report.flags_changed = apply_flag_updates(store, folder, updates, cx.events).await?;
    let new_uids = reported.union(&new_range(&known, selected.uid_next));
    let (added, missing) =
        fetch_and_check(backend, store, cx, (folder, &new_uids, &selected)).await?;
    report.added = added;
    report.vanished += missing;
    record_position(store, state, &selected).await?;
    Ok(report)
}
// ANCHOR_END: qresync_sync

/// Headers for the new UIDs, then the count check. With `known-uids` given,
/// a server may answer only for those UIDs (Dovecot does), so new mail is
/// also whatever lies above the highest known UID, and `EXISTS` disagreeing
/// afterwards means messages vanished without a `VANISHED` line.
async fn fetch_and_check(
    backend: &dyn MailBackend,
    store: &Arc<Store>,
    cx: &mut SyncContext<'_>,
    (folder, new_uids, selected): (&SyncFolder, &UidSet, &SelectInfo),
) -> Result<(u64, u64), SyncError> {
    let target = BatchTarget {
        folder,
        uids: new_uids,
        arrival: Arrival::New,
    };
    let added = fetch_new(backend, store, cx, &target).await?;
    let expected = Expected {
        folder,
        exists: selected.exists,
    };
    let missing = remove_missing(backend, store, cx, &expected).await?;
    Ok((added, missing))
}

/// The `FETCH`es of a QRESYNC `SELECT` name changed messages we have and
/// new ones we don't: the first become flag updates, the second a UID set
/// to fetch.
fn split_changes(
    changed: Vec<mrv_types::FlagUpdate>,
    known: &UidSet,
) -> (Vec<mrv_types::FlagUpdate>, UidSet) {
    let mut updates = Vec::new();
    let mut new_uids = UidSet::new();
    for update in changed {
        if known.contains(update.uid) {
            updates.push(update);
        } else {
            new_uids.insert(update.uid);
        }
    }
    (updates, new_uids)
}

async fn mark_condstore_broken(
    store: &Arc<Store>,
    folder: mrv_types::FolderId,
) -> Result<(), SyncError> {
    store
        .writer()
        .write(move |tx| set_folder_property(tx, folder, CONDSTORE_BROKEN, &Value::Integer(1)))
        .await?;
    Ok(())
}
