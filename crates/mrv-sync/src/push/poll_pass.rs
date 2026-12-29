//! One poll of an account (10.2.3): the folders a tick asks for are probed
//! with `STATUS`, and only those that changed get the Phase 9 incremental
//! sync. With `sync.use_status` off, every one of them is synced.
use super::status_probe::probe;
use super::{PollSettings, PollTargetInput, PollTick, folders_to_probe};
use crate::folder_sync::reconcile_tree;
use crate::supervisor::{SyncPass, sync_folders, synced_folders};
use crate::{AccountSyncReport, MailBackend, SyncError, refresh_folders};

// ANCHOR: poll_account
/// Lists the folders again on an `All` tick, then probes and syncs the
/// tick's folders. Emits `account_synced` after an `All` tick, as a full
/// pass does.
///
/// # Errors
///
/// When the connection is lost; a folder that fails alone is recorded.
pub async fn poll_account(
    backend: &dyn MailBackend,
    pass: &mut SyncPass<'_>,
    input: PollTargetInput,
    settings: &PollSettings,
) -> Result<AccountSyncReport, SyncError> {
    let (store, account, events) = (pass.store, pass.account, pass.events);
    let all = input.tick == PollTick::All;
    match (all, settings.use_status) {
        (true, true) => drop(reconcile_tree(backend, store, account, events).await?),
        (true, false) => drop(refresh_folders(backend, store, account, events).await?),
        (false, _) => {}
    }
    let folders = synced_folders(store, account).await?;
    let wanted = folders_to_probe(&folders, input);
    let mut targets = folders;
    targets.retain(|folder| wanted.contains(&folder.id));
    if settings.use_status {
        targets = probe(backend, pass, targets).await?;
    }
    let report = sync_folders(backend, pass, targets).await?;
    if all {
        pass.events.account_synced(account);
    }
    Ok(report)
}
// ANCHOR_END: poll_account
