# The job queue

**In one sentence:** long work, such as an import, is a row in the `jobs` table,
so it survives quitting the app, retries after failures, and reports progress.

**Where it lives:** `crates/mrv-jobs/src/queue/`

## The idea

An import of 500,000 messages takes minutes. If it lives only in memory, quitting
the app loses it, a crash leaves it half done with nobody noticing, and there's
nothing to show progress from after a restart. Writing the work down as a row
first fixes all three: the row says what to do, which state it's in, and how far
it got.

Later phases put more on the same queue: indexing new mail for search (Phase
15), fetching message bodies ahead of time (Phase 9), and computing embeddings
(Phase 35).

## Taking a job

Workers ask for "the next job that may run now". Answering and marking it taken
happen in one statement, so two workers can never take the same job:

```rust,ignore
{{#include ../../../../crates/mrv-jobs/src/queue/claim.rs:claim_next}}
```

A lower priority number runs first. Jobs scheduled for later (`run_after`) wait
until their time.

## Failing and retrying

A failure isn't the end. The job goes back to the queue after a growing pause,
2, 4, 8 and then 16 seconds, so a briefly locked file or a full disk gets a
chance to clear up. After the fifth failure it stays failed, with the last
error kept for the UI to show:

```rust,ignore
{{#include ../../../../crates/mrv-jobs/src/queue/finish.rs:fail}}
```

## Surviving a crash

When the app starts, nothing can be running yet. So any job still marked
running was cut off by a quit or a crash, and it goes straight back to the
queue:

```rust,ignore
{{#include ../../../../crates/mrv-jobs/src/queue/recover.rs:recover_running}}
```

Running a job again has to be safe. For imports it is: ingest skips any message
already in its folder, so a restarted import carries on rather than doubling
the mail.

## Running jobs

Each kind of job has a handler. A handler must be safe to run again, because
after a crash or a failure it will be:

```rust,ignore
{{#include ../../../../crates/mrv-jobs/src/runner/handler.rs:job_handler}}
```

The runner starts one worker per CPU core but one (at least one), so background
work never takes every core from the window. Before the first claim it puts
jobs cut off by the last quit back in the queue:

```rust,ignore
{{#include ../../../../crates/mrv-jobs/src/runner/job_runner.rs:job_runner}}
```

Each worker claims a job, runs it, and records how it ended. An idle worker
sleeps until a new job wakes it, or for a second, so a retry whose back-off has
passed still gets picked up:

```rust,ignore
{{#include ../../../../crates/mrv-jobs/src/runner/worker.rs:run_one}}
```

Cancelling a running job sets its cancel token; the handler notices between
units of work and stops, and the job is kept as failed with the error
"cancelled", so it never retries. A queued job is marked cancelled straight
away.

## Reporting progress

A handler calls `ctx.progress(done, total)` as often as it likes, say once per
message. Writing the row or waking the UI that often would cost more than the
import, so the reporter thins the calls out: the database row changes at most
twice a second and the UI hears at most ten times a second. The last call
(`done` reaching `total`) always goes through, so a finished bar never sticks
at 98%:

```rust,ignore
{{#include ../../../../crates/mrv-jobs/src/progress/reporter.rs:progress_reporter}}
```

`mrv-jobs` sits below the core, so it can't name `CoreEvent`. It reports
through a small trait instead, as the mailbox does, and the core's event bus
implements it. Every run also announces how it ended:

```rust,ignore
{{#include ../../../../crates/mrv-jobs/src/progress/events.rs:job_events}}
```

The webview receives these as `JobProgress` and `JobFinished`. Their `kind`
field already names the event, so the job's kind travels as `job_kind`.

## How it's tested

`crates/mrv-jobs/src/queue/queue_tests.rs`:

- A claimed job is running and can't be claimed again.
- Lower priority numbers and due jobs go first, and a scheduled job waits.
- A failing job retries after 2, 4, 8 and 16 seconds (not a second sooner),
  then stays failed with its last error.
- A completed job never runs again.
- A job cut off by a crash runs again after `recover_running`, and finished
  jobs stay finished.
- Two connections claiming at once get different jobs.
- A queued job can be cancelled before it starts.

`crates/mrv-jobs/src/runner/runner_tests.rs` uses a clock the test moves, so
back-offs don't make it wait:

- A handler that fails twice, then succeeds, ends done after three runs.
- A job kind nobody handles ends failed with a clear error.
- Cancelling a running job stops it, with no retry.
- A job left running by a "crash" runs when the runner starts.
- Every run announces its ending: a failure with its error, then success.

`crates/mrv-jobs/src/progress/reporter_tests.rs` runs on paused time. It reports
every 10 ms for one second and checks the row only changes every 500 ms and
the events every 100 ms, with the final value always landing:

```rust,ignore
{{#include ../../../../crates/mrv-jobs/src/progress/reporter_tests.rs:throttle_test}}
```

`crates/mrv-core/src/events.rs` checks that job reports reach the event bus as
`CoreEvent`s, and the desktop app checks they reach the webview with `job_kind`.
