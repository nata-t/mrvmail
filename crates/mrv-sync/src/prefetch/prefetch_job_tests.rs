//! `test_imapAutoSync.js`, `test_downloadOffline.js` and
//! `test_autosync_stops.js` on the prefetch job, against the fake server.
use std::sync::Arc;

use mrv_jobs::{JobContext, JobHandler, JobRow, JobState, NoJobEvents, ProgressReporter};
use mrv_store::{SettingScope, delete_folder, set_setting};
use mrv_testkit::fake_imap::model::FakeMessage;
use mrv_testkit::fake_imap::{FakeImap, Profile};
use mrv_types::{AccountId, CancelToken, JobId};

use super::*;
use crate::bodies::{BodyService, PartCache};
use crate::folder_sync::sync_rig::Rig;
use crate::{BackendSource, MailBackend, NoSyncEvents, SyncEvents};

fn message(n: u32, body_lines: usize) -> FakeMessage {
    let mut raw = format!(
        "From: a{n}@example.org\r\nSubject: M{n}\r\nMessage-ID: <m{n}@example.org>\r\n\
         Date: Mon, 0{} Jan 2024 10:00:00 +0000\r\n\r\n",
        (n % 9) + 1
    );
    for _ in 0..body_lines {
        raw.push_str("The quick brown fox jumps over the lazy dog, again and again.\r\n");
    }
    FakeMessage::new(raw)
}

struct OneBackend(Arc<dyn MailBackend>);

impl BackendSource for OneBackend {
    fn backend(&self, _account: AccountId) -> Option<Arc<dyn MailBackend>> {
        Some(Arc::clone(&self.0))
    }
}

struct NoServer;

impl BackendSource for NoServer {
    fn backend(&self, _account: AccountId) -> Option<Arc<dyn MailBackend>> {
        None
    }
}

fn make_job(
    rig: &Rig,
    backends: Arc<dyn BackendSource>,
    activity: Arc<UserActivity>,
) -> (PrefetchJob, Arc<BodyService>) {
    let events: Arc<dyn SyncEvents> = Arc::new(NoSyncEvents);
    let parts = PartCache::new(rig.data_dir.path());
    let bodies = Arc::new(BodyService::new(
        Arc::clone(&rig.store),
        Arc::clone(&backends),
        events,
        parts,
    ));
    let job = PrefetchJob::new(
        Arc::clone(&rig.store),
        backends,
        Arc::clone(&bodies),
        activity,
    )
    .eager();
    (job, bodies)
}

fn context(rig: &Rig) -> (JobRow, JobContext) {
    let row = JobRow {
        id: JobId(1),
        kind: PREFETCH_JOB.into(),
        payload: format!("{{\"account\": {}}}", rig.folder.account.0),
        priority: 90,
        state: JobState::Running,
        attempts: 1,
        run_after: 0,
        progress_done: None,
        progress_total: None,
        last_error: None,
    };
    let writer = rig.store.writer().clone();
    let reporter = ProgressReporter::new(
        JobId(1),
        PREFETCH_JOB.into(),
        writer.clone(),
        Arc::new(NoJobEvents),
    );
    let ctx = JobContext {
        job_id: JobId(1),
        kind: PREFETCH_JOB.into(),
        cancel: CancelToken::new(),
        writer,
        reporter: Arc::new(reporter),
    };
    (row, ctx)
}

async fn body_states(rig: &Rig) -> Vec<(u32, i64)> {
    let folder = rig.folder.id;
    rig.store
        .readers()
        .read(move |c| {
            let mut stmt = c.prepare(
                "SELECT l.remote_uid, m.body_state FROM messages m JOIN message_locations l ON l.message_id = m.id
                 WHERE l.folder_id = ?1 ORDER BY l.remote_uid",
            )?;
            let rows = stmt.query_map([folder.0], |r| Ok((r.get(0)?, r.get(1)?)))?;
            Ok(rows.collect::<Result<Vec<_>, _>>()?)
        })
        .await
        .unwrap()
}

async fn rig_with(messages: Vec<FakeMessage>) -> Rig {
    let options = FakeImap::profile(Profile::ModernDovecot);
    {
        let mut daemon = options.daemon.lock().unwrap();
        let inbox = daemon.mailbox_mut("INBOX").unwrap();
        for message in messages {
            inbox.add_message(message);
        }
    }
    Rig::synced(options, 0).await
}

// test_imapAutoSync.js / test_downloadOffline.js: after the idle run every
// message of the folder has its body, apart from those the limits exclude.
#[tokio::test]
async fn idle_prefetch_downloads_every_body_within_the_limits() {
    let rig = rig_with(vec![message(1, 2), message(2, 2), message(3, 400)]).await;
    let account = rig.folder.account;
    rig.store
        .writer()
        .write(move |tx| {
            set_setting(
                tx,
                &SettingScope::Account(account),
                "sync.prefetch_max_message_kb",
                "4",
            )
        })
        .await
        .unwrap();
    assert!(body_states(&rig).await.iter().all(|(_, state)| *state == 1));
    let backend = Arc::clone(&rig.backend) as Arc<dyn MailBackend>;
    let (job, _) = make_job(
        &rig,
        Arc::new(OneBackend(backend)),
        Arc::new(UserActivity::default()),
    );
    let (row, ctx) = context(&rig);
    job.run(row, ctx).await.unwrap();
    assert_eq!(
        body_states(&rig).await,
        vec![(1, 3), (2, 3), (3, 1)],
        "the 24 KB message stays"
    );
    assert_eq!(job.kind(), "sync.prefetch");
}

#[tokio::test]
async fn an_active_user_or_a_waiting_reader_pauses_the_job() {
    let rig = rig_with(vec![message(1, 2)]).await;
    let activity = Arc::new(UserActivity::default());
    let backend = Arc::clone(&rig.backend) as Arc<dyn MailBackend>;
    let (job, _bodies) = make_job(&rig, Arc::new(OneBackend(backend)), Arc::clone(&activity));
    assert!(job.allowed(rig.folder.account));
    activity.set_idle(false);
    assert!(!job.allowed(rig.folder.account), "a click pauses it");
    activity.set_idle(true);
    assert!(job.allowed(rig.folder.account));
    let (job, _) = make_job(&rig, Arc::new(NoServer), activity);
    assert!(!job.allowed(rig.folder.account), "offline pauses it");
}

// test_autosync_stops.js: a folder (or the account) gone mid-run doesn't
// keep the job alive or fail it.
#[tokio::test]
async fn a_deleted_folder_ends_the_run_quietly() {
    let rig = rig_with(vec![message(1, 2)]).await;
    let folder = rig.folder.id;
    rig.store
        .writer()
        .write(move |tx| delete_folder(tx, folder))
        .await
        .unwrap();
    let backend = Arc::clone(&rig.backend) as Arc<dyn MailBackend>;
    let (job, _) = make_job(
        &rig,
        Arc::new(OneBackend(backend)),
        Arc::new(UserActivity::default()),
    );
    let (row, ctx) = context(&rig);
    job.run(row, ctx).await.unwrap();
}

#[tokio::test]
async fn a_disabled_setting_downloads_nothing() {
    let rig = rig_with(vec![message(1, 2)]).await;
    let account = rig.folder.account;
    rig.store
        .writer()
        .write(move |tx| {
            set_setting(
                tx,
                &SettingScope::Account(account),
                "sync.prefetch_enabled",
                "false",
            )
        })
        .await
        .unwrap();
    let backend = Arc::clone(&rig.backend) as Arc<dyn MailBackend>;
    let (job, _) = make_job(
        &rig,
        Arc::new(OneBackend(backend)),
        Arc::new(UserActivity::default()),
    );
    let (row, ctx) = context(&rig);
    job.run(row, ctx).await.unwrap();
    assert_eq!(
        body_states(&rig).await,
        vec![(1, 1)],
        "nothing downloaded when off"
    );
}
