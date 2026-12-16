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

There is a short gap between a worker claiming a job (the row says
"running") and registering its cancel token. A cancel in that gap once found
no token, marked the row cancelled, and the job then ran forever. Now a
cancelled token waits for the job, which stops as soon as it starts:

```rust,ignore
{{#include ../../../../crates/mrv-jobs/src/runner/cancel.rs:cancel_claimed}}
```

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

## Imports as jobs

An import is the first kind of job. Its payload is the `ImportSource` as JSON,
for example `{"kind":"Mbox","path":"/home/me/Archive"}`, and its handler runs
the same import the CLI uses:

```rust,ignore
{{#include ../../../../crates/mrv-import/src/job.rs:import_job_handler}}
```

The import reports progress from inside its commit loop, where it can't stop
to wait. So it drops the latest numbers in a watch channel, which only ever
holds the newest value, and a small task hands them to the job's reporter.
Progress counts bytes of the source files: their total is known before the
first message is read, unlike the number of messages in an mbox.

The core owns the runner and starts it on first use. The app also starts it
at launch, so an import cut off by quitting carries on by itself:

```rust,ignore
{{#include ../../../../crates/mrv-core/src/jobs.rs:core_jobs}}
```

The webview reaches all this through three commands: `start_import`,
`cancel_job` and `list_jobs`. To let the user pick a file or folder, the app
gets the dialog plugin with a single permission, `dialog:allow-open`: it can
show an open dialog and nothing else, no saving and no reading files itself.

## The import dialog

"Import mail" in the command palette opens a dialog with four cards: a
Thunderbird folder, an mbox file, a maildir, or a folder of `.eml` files. The
system's open dialog fills in the path, and Start queues the job. The cards
follow the option cards on Notion's "Switch from Evernote" page: an edge,
rounded corners, an icon over a title and one line of description.

The dialog is mounted once and only hidden when closed, so a running import
still ends with a toast after the window is gone. One hook follows the job:

```typescript
{{#include ../../../../apps/desktop/src/features/import/use-import-job.ts:use_import_job}}
```

Three details matter:

- A tiny import can finish before `startImport` returns its ID. The hook keeps
  every import's ending, so it can look its own up afterwards.
- `JobFinished` doesn't say how many messages arrived. The folder tree
  already has the counts, so the hook sums them before and after.
- A failed job would retry by itself after a back-off. The dialog shows the
  error and cancels the job, so the user decides whether to try again.

An import interrupted by quitting resumes by itself when the app opens
(recovery, above), but at first nothing on screen showed it: the Inbox just
grew. So the dialog asks the core for unfinished jobs once at start-up and,
if an import is still going, opens on its progress bar, as if it had started
the job itself:

```typescript
{{#include ../../../../apps/desktop/src/features/import/use-resumed-import.ts:use_resumed_import}}
```

When any import ends, even a cancelled one, the folder tree is refetched:
batches committed before the end stay.

```typescript
{{#include ../../../../apps/desktop/src/features/import/import.queries.ts:import_finished_rule}}
```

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

`crates/mrv-core/tests/import_job.rs` imports generated mboxes through the
core:

- A 2,500-message import sends progress that never goes back and ends at the
  file's full size, finishes `ok`, and leaves no active job.
- A 20,000-message import cancelled after its first batch ends `cancelled`.
  Only whole batches of 1,000 are kept, at least one and fewer than all.

`apps/desktop/src/features/import/import-dialog.test.tsx` drives the dialog
over the mock transport, pushing the core's events by hand: progress moves the
bar ("512 B of 2.0 KB" is 25%), an ending toasts the count, Stop cancels and
keeps what was imported, a failure shows the error and stops the retries, and
events for other jobs are ignored. An import the core resumed at start-up is
opened in the dialog and toasted when it ends, and its failure is a toast if
the dialog was closed meanwhile:

```typescript
{{#include ../../../../apps/desktop/src/features/import/import-dialog.test.tsx:resumed_import_test}}
```

It also checks the palette command and that an import's end refetches the
folder tree.

`crates/mrv-jobs/src/runner/cancel.rs` checks that a job cancelled before it
starts starts cancelled, and `queue_tests.rs` that `cancel_job` reports the
state it stopped. The race showed up as a test that hung for twenty minutes;
nextest now stops any test still running after five.
