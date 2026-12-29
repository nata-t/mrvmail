//! One folder brought up to date: the planner picks the strategy, the
//! strategy runs, and the two answers that change the plan (a new
//! UIDVALIDITY, a broken CONDSTORE) are handled here so callers see one
//! outcome.
use std::sync::Arc;
use std::time::{Duration, Instant};

use mrv_store::{
    SettingScope, Store, get_folder_property, get_setting, get_sync_state, record_sync_error,
};

use super::condstore_sync::Run;
use super::qresync_sync::CONDSTORE_BROKEN;
use super::{
    FolderSyncSettings, SyncContext, SyncFolder, SyncStrategy, choose_strategy, condstore_sync,
    initial_sync, plain_sync, qresync_sync, reset_folder,
};
use crate::{MailBackend, SyncError};

/// What one folder sync did, for the status popover and `mrv sync folder --stats`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FolderSyncStats {
    pub strategy: SyncStrategy,
    pub elapsed: Duration,
    pub added: u64,
    pub vanished: u64,
    pub flags_changed: u64,
    /// The folder was reset for a new UIDVALIDITY and filled again.
    pub reset: bool,
}

// ANCHOR: sync_folder
/// Syncs one folder the way `choose_strategy` says. A changed UIDVALIDITY
/// resets the folder and fills it again; a folder marked broken for
/// MODSEQ mid-sync continues on the plain path. A failure is recorded in
/// the folder's sync state before it is returned.
///
/// # Errors
///
/// Server and store errors as they happen.
pub async fn sync_folder(
    backend: &dyn MailBackend,
    store: &Arc<Store>,
    folder: &SyncFolder,
    cx: &mut SyncContext<'_>,
) -> Result<FolderSyncStats, SyncError> {
    let started = Instant::now();
    let result = run(backend, store, folder, cx).await;
    match result {
        Ok(mut stats) => {
            stats.elapsed = started.elapsed();
            Ok(stats)
        }
        Err(error) => {
            let (folder_id, text) = (folder.id, error.to_string());
            store
                .writer()
                .write(move |tx| record_sync_error(tx, folder_id, &text))
                .await?;
            Err(error)
        }
    }
}
// ANCHOR_END: sync_folder

async fn run(
    backend: &dyn MailBackend,
    store: &Arc<Store>,
    folder: &SyncFolder,
    cx: &mut SyncContext<'_>,
) -> Result<FolderSyncStats, SyncError> {
    let strategy = plan(backend, store, folder).await?;
    if strategy == SyncStrategy::Initial {
        let report = initial_sync(backend, store, folder, cx).await?;
        return Ok(stats(SyncStrategy::Initial, (report.fetched, 0, 0), false));
    }
    let run = Run {
        backend,
        store,
        folder,
    };
    let report = incremental(&run, cx, strategy).await?;
    if let Some(new_validity) = report.uid_validity_changed {
        reset_folder(store, folder.id, new_validity, cx.events).await?;
        let filled = initial_sync(backend, store, folder, cx).await?;
        return Ok(stats(SyncStrategy::Initial, (filled.fetched, 0, 0), true));
    }
    if report.condstore_broken {
        let plain = plain_sync(backend, store, folder, cx).await?;
        let counts = (plain.added, plain.vanished, plain.flags_changed);
        return Ok(stats(SyncStrategy::Plain, counts, false));
    }
    let counts = (report.added, report.vanished, report.flags_changed);
    Ok(stats(report.strategy, counts, false))
}

async fn incremental(
    run: &Run<'_>,
    cx: &mut SyncContext<'_>,
    strategy: SyncStrategy,
) -> Result<super::IncrementalReport, SyncError> {
    let (backend, store, folder) = (run.backend, run.store, run.folder);
    match strategy {
        SyncStrategy::Qresync => qresync_sync(backend, store, folder, cx).await,
        SyncStrategy::Condstore => condstore_sync(backend, store, folder, cx).await,
        SyncStrategy::Plain | SyncStrategy::Initial => plain_sync(backend, store, folder, cx).await,
    }
}

/// The strategy from the server's capabilities, the account's
/// `imap.use_condstore` and the folder's `imap.condstore_broken`.
async fn plan(
    backend: &dyn MailBackend,
    store: &Arc<Store>,
    folder: &SyncFolder,
) -> Result<SyncStrategy, SyncError> {
    let capabilities = backend.capabilities().await?;
    let (folder_id, account) = (folder.id, folder.account);
    let (state, settings) = store
        .readers()
        .read(move |conn| {
            let state = get_sync_state(conn, folder_id)?;
            let scope = SettingScope::Account(account);
            let use_condstore =
                get_setting(conn, &scope, "imap.use_condstore")?.as_deref() != Some("false");
            let broken = get_folder_property(conn, folder_id, CONDSTORE_BROKEN)?.is_some();
            Ok((
                state,
                FolderSyncSettings {
                    use_condstore,
                    condstore_broken: broken,
                },
            ))
        })
        .await?;
    Ok(choose_strategy(&capabilities, state.as_ref(), &settings))
}

/// `counts` is `(added, vanished, flags_changed)`.
fn stats(strategy: SyncStrategy, counts: (u64, u64, u64), reset: bool) -> FolderSyncStats {
    FolderSyncStats {
        strategy,
        elapsed: Duration::ZERO,
        added: counts.0,
        vanished: counts.1,
        flags_changed: counts.2,
        reset,
    }
}
