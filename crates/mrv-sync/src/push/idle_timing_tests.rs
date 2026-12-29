//! The IDLE loop's timing with paused time: sync, 2 s of quiet, IDLE for
//! 29 minutes, then `DONE` and a new `IDLE` at once; a change syncs again.
use std::collections::VecDeque;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use mrv_types::{AccountId, FolderId, RemoteFolder};
use tokio::time::Instant;
use tokio_util::sync::CancellationToken;

use super::*;
use crate::push::{FolderSyncer, IdleLoopCtx, IdleLoopEnd, run_idle_loop};
use crate::{BackendError, FolderStatus, MailBackend, PushOutcome, SyncError, SyncFolder};

/// A server whose IDLE rounds end as scripted; each round is recorded with
/// when it started and how long it was allowed. A `Timeout` lasts the
/// whole wait, a `Changed` one second; after the script, it idles forever.
#[derive(Default)]
struct ScriptedPush {
    script: Mutex<VecDeque<PushOutcome>>,
    rounds: Mutex<Vec<(Instant, Duration)>>,
}

#[async_trait::async_trait]
impl MailBackend for ScriptedPush {
    async fn list_folders(&self) -> Result<Vec<RemoteFolder>, BackendError> {
        Ok(Vec::new())
    }

    async fn folder_status(&self, path: &str) -> Result<FolderStatus, BackendError> {
        Err(BackendError::NoSuchFolder(path.to_owned()))
    }

    async fn wait_for_changes(
        &self,
        _path: &str,
        max_wait: Duration,
    ) -> Result<PushOutcome, BackendError> {
        self.rounds.lock().unwrap().push((Instant::now(), max_wait));
        let next = self.script.lock().unwrap().pop_front();
        match &next {
            Some(PushOutcome::Timeout) => tokio::time::sleep(max_wait).await,
            Some(PushOutcome::Changed { .. }) => tokio::time::sleep(Duration::from_secs(1)).await,
            Some(PushOutcome::Unsupported) => {}
            None => std::future::pending().await,
        }
        Ok(next.unwrap_or(PushOutcome::Timeout))
    }
}

#[derive(Default)]
struct RecordingSyncer {
    at: Mutex<Vec<Instant>>,
    paths: Mutex<Vec<String>>,
    fail: bool,
}

/// A change in the watched folder, and in `elsewhere` when not empty.
fn changed(elsewhere: &[&str]) -> PushOutcome {
    PushOutcome::Changed {
        watched: elsewhere.is_empty(),
        elsewhere: elsewhere.iter().map(|p| (*p).to_owned()).collect(),
    }
}

#[async_trait::async_trait]
impl FolderSyncer for RecordingSyncer {
    async fn sync_folder(&self, _folder: &SyncFolder) -> Result<(), SyncError> {
        self.at.lock().unwrap().push(Instant::now());
        if self.fail {
            return Err(SyncError::Backend(BackendError::Protocol("gone".into())));
        }
        Ok(())
    }

    async fn sync_paths(&self, paths: Vec<String>) -> Result<(), SyncError> {
        self.paths.lock().unwrap().extend(paths);
        Ok(())
    }
}

fn ctx(script: &[PushOutcome], syncer: &Arc<RecordingSyncer>) -> (IdleLoopCtx, Arc<ScriptedPush>) {
    let backend = Arc::new(ScriptedPush::default());
    backend
        .script
        .lock()
        .unwrap()
        .extend(script.iter().cloned());
    let folder = SyncFolder {
        id: FolderId(1),
        account: AccountId(1),
        path: "INBOX".into(),
    };
    let ctx = IdleLoopCtx {
        backend: Arc::clone(&backend) as Arc<dyn MailBackend>,
        folder,
        syncer: Arc::clone(syncer) as Arc<dyn FolderSyncer>,
        timing: IdleTiming::default(),
    };
    (ctx, backend)
}

#[tokio::test(start_paused = true)]
async fn idle_is_renewed_at_exactly_29_minutes_and_a_change_syncs_again() {
    let syncer = Arc::new(RecordingSyncer::default());
    let (ctx, backend) = ctx(&[PushOutcome::Timeout, changed(&[])], &syncer);
    let shutdown = CancellationToken::new();
    let start = Instant::now();
    let task = tokio::spawn(run_idle_loop(ctx, shutdown.clone()));
    tokio::time::sleep(Duration::from_hours(1)).await;
    shutdown.cancel();
    assert!(matches!(task.await.unwrap(), IdleLoopEnd::Shutdown));

    let rounds = backend.rounds.lock().unwrap().clone();
    let syncs = syncer.at.lock().unwrap().clone();
    let (settle, refresh) = (Duration::from_secs(2), Duration::from_mins(29));
    assert_eq!(rounds.len(), 3);
    assert!(rounds.iter().all(|(_, wait)| *wait == refresh));
    assert_eq!(syncs[0], start, "the Inbox is synced before the first IDLE");
    assert_eq!(rounds[0].0, start + settle, "IDLE after 2 s of quiet");
    assert_eq!(
        rounds[1].0,
        rounds[0].0 + refresh,
        "DONE and IDLE again at 29 min"
    );
    assert_eq!(syncs.len(), 2, "the refresh doesn't sync; the change does");
    assert_eq!(syncs[1], rounds[1].0 + Duration::from_secs(1));
    assert_eq!(rounds[2].0, syncs[1] + settle);
}

#[tokio::test(start_paused = true)]
async fn the_loop_ends_when_the_server_cannot_push() {
    let syncer = Arc::new(RecordingSyncer::default());
    let (ctx, _backend) = ctx(&[PushOutcome::Unsupported], &syncer);
    let end = run_idle_loop(ctx, CancellationToken::new()).await;
    assert!(matches!(end, IdleLoopEnd::Unsupported));
}

#[tokio::test(start_paused = true)]
async fn a_failed_sync_ends_the_loop_with_its_error() {
    let syncer = Arc::new(RecordingSyncer {
        fail: true,
        ..RecordingSyncer::default()
    });
    let (ctx, backend) = ctx(&[], &syncer);
    let end = run_idle_loop(ctx, CancellationToken::new()).await;
    assert!(matches!(end, IdleLoopEnd::Failed(_)));
    assert!(backend.rounds.lock().unwrap().is_empty());
}

// 10.2.5: NOTIFY named another folder: it is synced, the Inbox isn't, and
// IDLE goes on without the 2 s settle.
#[tokio::test(start_paused = true)]
async fn a_change_elsewhere_syncs_that_folder_and_idles_again() {
    let syncer = Arc::new(RecordingSyncer::default());
    let (ctx, backend) = ctx(&[changed(&["Work"])], &syncer);
    let shutdown = CancellationToken::new();
    let task = tokio::spawn(run_idle_loop(ctx, shutdown.clone()));
    tokio::time::sleep(Duration::from_mins(5)).await;
    shutdown.cancel();
    task.await.unwrap();
    assert_eq!(*syncer.paths.lock().unwrap(), ["Work"]);
    assert_eq!(
        syncer.at.lock().unwrap().len(),
        1,
        "only the first Inbox sync"
    );
    let rounds = backend.rounds.lock().unwrap().clone();
    assert_eq!(rounds[1].0, rounds[0].0 + Duration::from_secs(1));
}
