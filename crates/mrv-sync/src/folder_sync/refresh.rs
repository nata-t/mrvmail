//! One folder refresh: list the server, compare with the store, write the
//! difference, tell the UI.
use std::sync::Arc;

use mrv_store::Store;
use mrv_types::AccountId;

use super::{LocalFolder, apply_reconcile, fetch_counts, plan_reconcile, write_counts};
use crate::{Applied, MailBackend, SyncError, SyncEvents};

/// What a refresh did.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RefreshReport {
    /// How many folders the server listed.
    pub listed: usize,
    pub applied: Applied,
    /// How many folders reported their counts.
    pub counted: usize,
}

// ANCHOR: refresh_folders
/// Lists the server's folders and makes the local tree match, then fetches
/// the counts of the selectable ones. Nothing is written when the listing
/// fails, so a lost connection keeps the tree (`test_imapOutOfStepResponse.js`).
/// Emits `folder_tree_changed` when the tree changed and
/// `folder_counts_changed` for the folders whose counts did.
///
/// # Errors
///
/// [`SyncError::Backend`] when the server fails, [`SyncError::Store`] when
/// a write does.
pub async fn refresh_folders(
    backend: &dyn MailBackend,
    store: &Arc<Store>,
    account: AccountId,
    events: &dyn SyncEvents,
) -> Result<RefreshReport, SyncError> {
    let (listed, applied) = reconcile_tree(backend, store, account, events).await?;
    let counted = refresh_counts(backend, store, account, events).await?;
    Ok(RefreshReport {
        listed,
        applied,
        counted,
    })
}

/// The listing half of a refresh, without the counts: the poll loop
/// (10.2.3) gets those from its own `STATUS` probe. Returns how many
/// folders were listed and what changed.
///
/// # Errors
///
/// As [`refresh_folders`].
pub async fn reconcile_tree(
    backend: &dyn MailBackend,
    store: &Arc<Store>,
    account: AccountId,
    events: &dyn SyncEvents,
) -> Result<(usize, Applied), SyncError> {
    let remote = backend.list_folders().await?;
    let listed = remote.len();
    let applied = store
        .writer()
        .write(move |tx| {
            let local = LocalFolder::load_all(tx, account)?;
            let plan = plan_reconcile(&local, &remote);
            apply_reconcile(tx, account, &plan)
        })
        .await?;
    if applied.changed() {
        events.folder_tree_changed(account);
    }
    Ok((listed, applied))
}

/// STATUS for the selectable folders, written when they differ.
async fn refresh_counts(
    backend: &dyn MailBackend,
    store: &Arc<Store>,
    account: AccountId,
    events: &dyn SyncEvents,
) -> Result<usize, SyncError> {
    let folders = store
        .readers()
        .read(move |conn| LocalFolder::load_all(conn, account))
        .await?;
    let counts = fetch_counts(backend, &folders).await?;
    let counted = counts.len();
    let changed = store
        .writer()
        .write(move |tx| write_counts(tx, &folders, &counts))
        .await?;
    if !changed.is_empty() {
        events.folder_counts_changed(&changed);
    }
    Ok(counted)
}
// ANCHOR_END: refresh_folders
