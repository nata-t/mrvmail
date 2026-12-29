//! Incremental sync with QRESYNC (RFC 7162 §3.2): one `SELECT` brings
//! every expunge and flag change since the stored MODSEQ, and new mail is
//! whatever it reports that we don't have.
use std::sync::Arc;

use mrv_store::{Store, known_uids, set_folder_property};
use mrv_types::{SelectMode, UidSet};
use rusqlite::types::Value;

use super::incremental::{
    IncrementalReport, apply_flag_updates, apply_vanished, fetch_new, record_position, stored_state,
};
use super::initial_sync::BatchTarget;
use super::{SyncContext, SyncFolder, SyncStrategy};
use crate::{MailBackend, SyncError};

/// The folder property that sends a folder down the plain path for good.
pub const CONDSTORE_BROKEN: &str = "imap.condstore_broken";

// ANCHOR: qresync_sync
/// `SELECT (QRESYNC …)`, then, each in its own transaction: vanished UIDs
/// out, newer flags in, headers for the UIDs we don't have, and the new
/// `HIGHESTMODSEQ` and `UIDNEXT`. A changed UIDVALIDITY writes nothing and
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
    let (updates, new_uids) = split_changes(selected.changed.clone(), &known);
    report.flags_changed = apply_flag_updates(store, folder, updates, cx.events).await?;
    let target = BatchTarget {
        folder,
        uids: &new_uids,
    };
    report.added = fetch_new(backend, store, cx, &target).await?;
    record_position(store, state, &selected).await?;
    Ok(report)
}
// ANCHOR_END: qresync_sync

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
