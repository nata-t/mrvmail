use mrv_store::{Store, open_database};
use mrv_types::JobId;
use rusqlite::Connection;

use super::*;

const NOW: i64 = 1_000_000;

fn db() -> (tempfile::TempDir, Connection) {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("db.sqlite");
    drop(Store::open(&path, "test").unwrap());
    let conn = open_database(&path).unwrap();
    (dir, conn)
}

fn add(conn: &Connection, kind: &str, priority: i64, run_after: i64) -> JobId {
    enqueue(
        conn,
        &NewJob {
            kind,
            payload: "{}",
            priority,
            run_after,
        },
        NOW,
    )
    .unwrap()
}

fn kind_of(job: Option<JobRow>) -> Option<String> {
    job.map(|j| j.kind)
}

#[test]
fn a_claimed_job_is_running_and_not_claimed_again() {
    let (_dir, conn) = db();
    let id = add(&conn, "import_mailbox", 100, NOW);
    let job = claim_next(&conn, NOW).unwrap().unwrap();
    assert_eq!(
        (job.id, job.state, job.attempts),
        (id, JobState::Running, 0)
    );
    assert_eq!(claim_next(&conn, NOW).unwrap(), None);
}

#[test]
fn lower_priority_numbers_and_due_jobs_go_first() {
    let (_dir, conn) = db();
    add(&conn, "later", 100, NOW + 60);
    add(&conn, "normal", 100, NOW);
    add(&conn, "urgent", 10, NOW);
    add(&conn, "normal-2", 100, NOW);
    let order: Vec<_> = (0..4)
        .map(|_| kind_of(claim_next(&conn, NOW).unwrap()))
        .collect();
    assert_eq!(
        order,
        [
            Some("urgent".into()),
            Some("normal".into()),
            Some("normal-2".into()),
            None
        ]
    );
    assert_eq!(
        kind_of(claim_next(&conn, NOW + 60).unwrap()),
        Some("later".into())
    );
}

#[test]
fn failures_back_off_then_stay_failed() {
    let (_dir, conn) = db();
    let id = add(&conn, "flaky", 100, NOW);
    let mut now = NOW;
    for attempt in 1..MAX_ATTEMPTS {
        claim_next(&conn, now).unwrap().unwrap();
        assert_eq!(fail(&conn, id, "boom", now).unwrap(), JobState::Queued);
        let delay = retry_delay(attempt);
        assert_eq!(delay, 1 << attempt);
        assert_eq!(
            claim_next(&conn, now + delay - 1).unwrap(),
            None,
            "too early on attempt {attempt}"
        );
        now += delay;
    }
    claim_next(&conn, now).unwrap().unwrap();
    assert_eq!(
        fail(&conn, id, "boom again", now).unwrap(),
        JobState::Failed
    );
    assert_eq!(claim_next(&conn, now + 1_000_000).unwrap(), None);
    let job = find_job(&conn, id).unwrap().unwrap();
    assert_eq!(
        (job.attempts, job.last_error.as_deref()),
        (MAX_ATTEMPTS, Some("boom again"))
    );
}

#[test]
fn a_completed_job_is_done_for_good() {
    let (_dir, conn) = db();
    let id = add(&conn, "once", 100, NOW);
    claim_next(&conn, NOW).unwrap();
    complete(&conn, id, NOW).unwrap();
    assert_eq!(find_job(&conn, id).unwrap().unwrap().state, JobState::Done);
    assert_eq!(claim_next(&conn, NOW + 1_000).unwrap(), None);
}

#[test]
fn a_job_cut_off_by_a_crash_runs_again_after_restart() {
    let (_dir, conn) = db();
    let cut_off = add(&conn, "import_mailbox", 100, NOW);
    let done = add(&conn, "finished", 100, NOW);
    claim_next(&conn, NOW).unwrap();
    claim_next(&conn, NOW).unwrap();
    complete(&conn, done, NOW).unwrap();
    // The app dies here with `cut_off` still running. On the next start:
    assert_eq!(recover_running(&conn, NOW + 500).unwrap(), 1);
    let job = claim_next(&conn, NOW + 500).unwrap().unwrap();
    assert_eq!(job.id, cut_off);
    assert_eq!(
        find_job(&conn, done).unwrap().unwrap().state,
        JobState::Done
    );
}

#[test]
fn two_connections_never_claim_the_same_job() {
    let (dir, first) = db();
    let second = open_database(&dir.path().join("db.sqlite")).unwrap();
    let a = add(&first, "a", 100, NOW);
    let b = add(&first, "b", 100, NOW);
    let got = [
        claim_next(&first, NOW).unwrap(),
        claim_next(&second, NOW).unwrap(),
        claim_next(&first, NOW).unwrap(),
    ];
    let ids: Vec<_> = got.iter().map(|j| j.as_ref().map(|j| j.id)).collect();
    assert_eq!(ids, [Some(a), Some(b), None]);
}

#[test]
fn a_queued_job_can_be_cancelled_before_it_starts() {
    let (_dir, conn) = db();
    let id = add(&conn, "import_mailbox", 100, NOW);
    assert!(mark_cancelled(&conn, id, NOW).unwrap());
    assert_eq!(claim_next(&conn, NOW).unwrap(), None);
    let job = find_job(&conn, id).unwrap().unwrap();
    assert_eq!(
        (job.state, job.last_error.as_deref()),
        (JobState::Failed, Some(CANCELLED))
    );
    assert!(!mark_cancelled(&conn, id, NOW).unwrap(), "already finished");
}

#[test]
fn listing_active_jobs_leaves_out_finished_ones() {
    let (_dir, conn) = db();
    let first = add(&conn, "import_mailbox", 100, NOW);
    let second = add(&conn, "import_mailbox", 100, NOW);
    claim_next(&conn, NOW).unwrap();
    complete(&conn, first, NOW).unwrap();
    let all: Vec<JobId> = list_jobs(&conn, false)
        .unwrap()
        .iter()
        .map(|j| j.id)
        .collect();
    assert_eq!(all, [second, first], "newest first");
    let active = list_jobs(&conn, true).unwrap();
    assert_eq!(active.len(), 1);
    assert_eq!(active[0].summary().state, JobState::Queued);
}

#[test]
fn cancel_job_reports_the_state_it_stopped() {
    let (_dir, conn) = db();
    let queued = add(&conn, "import_mailbox", 100, NOW);
    let running = add(&conn, "import_mailbox", 100, NOW);
    claim_next(&conn, NOW).unwrap();
    assert_eq!(
        cancel_job(&conn, queued, NOW).unwrap(),
        Some(JobState::Running),
        "claimed first"
    );
    assert_eq!(
        cancel_job(&conn, running, NOW).unwrap(),
        Some(JobState::Queued)
    );
    assert_eq!(
        cancel_job(&conn, running, NOW).unwrap(),
        None,
        "already cancelled"
    );
    assert_eq!(
        cancel_job(&conn, JobId(999), NOW).unwrap(),
        None,
        "no such job"
    );
}
