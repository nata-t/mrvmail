# Corpus and benchmarks

**In one sentence:** the performance budgets are measured on a made-up
mailbox that is the same, byte for byte, on every machine and every run.

**Where it lives:** `crates/mrv-testkit/src/corpus/` · 13-performance-budgets

## Why a generated corpus

A budget like "open a 200,000-message folder in 100 ms" only means something
against a fixed mailbox. Real mail can't be shared or committed, and a random
mailbox would give different numbers every run. So the corpus is generated:
the same seed always writes the same bytes, and nobody's mail is involved.

## What it contains

The standard corpus is 500,000 messages in 100 folders, 200,000 of them in
the Inbox. Its mix follows the budgets document:

```rust,ignore
{{#include ../../../../crates/mrv-testkit/src/corpus/spec.rs:corpus_spec}}
```

- **Threads.** Most threads are one message, many a short exchange, and a few
  long discussions of up to 40. A reply usually answers the previous message
  and sometimes an earlier one, so threads branch, and each reply carries real
  `References`:

  ```rust,ignore
  {{#include ../../../../crates/mrv-testkit/src/corpus/threads.rs:plan_threads}}
  ```

- **Attachments and HTML.** A fifth of the messages carry an attachment, and
  three in ten have only an HTML body.
- **Legacy charsets.** One in ten is written in an older charset, with text
  that needs it:

  ```rust,ignore
  {{#include ../../../../crates/mrv-testkit/src/corpus/charsets.rs:charsets}}
  ```

- **People.** 400 made-up people at reserved domains (`example.com`,
  `corpus.test`), so no address can reach anyone.

## Same seed, same bytes

All randomness comes from one `ChaCha8Rng` seeded with `--seed`, drawn in a
fixed order:

```rust,ignore
{{#include ../../../../crates/mrv-testkit/src/corpus/mod.rs:generate_corpus}}
```

Three things would otherwise change from run to run, and each is pinned:

- **Dates** count back from a fixed day (2026-12-01), not from today.
- **Message-IDs** are built from the message number and the seed.
- **MIME boundaries**, which mail-builder makes from the clock unless the
  Content-Type already names one, are named too:

```rust,ignore
{{#include ../../../../crates/mrv-testkit/src/corpus/message_builder.rs:build_message}}
```

Each folder is written as an mbox the way Thunderbird writes Local Folders,
so the same files can be imported into Thunderbird for comparisons:

```rust,ignore
{{#include ../../../../crates/mrv-testkit/src/corpus/writer.rs:mbox_writer}}
```

## Generating one

`mrv corpus generate` writes a corpus; the defaults are the standard one.
The phase's visible result uses a smaller one, every message in the Inbox:

```console
$ mrv corpus generate --messages 100000 --folders 1 --seed 42 --out .devdata/corpus100k
100000 messages in 1 folder, 29576 threads (19850 with attachments, 27059 HTML-only, 10095 non-UTF-8), seed 42, in 0.2 s
```

That is a 67 MB mbox. Generation is fast because nothing is parsed or stored:
the cost of a corpus is in importing it, which the benchmarks measure.

```rust,ignore
{{#include ../../../../crates/mrv-cli/src/commands/corpus.rs:corpus_generate}}
```

## Benchmarks

`crates/mrv-bench` measures the budgets the core owns. Two recipes run it:

```make
{{#include ../../../../justfile:bench}}
```

`just bench-prepare` generates the corpus and imports it into
`.devdata/bench/data`, timing the whole import (B7). `just bench` runs three
Criterion benches against that data and then the report.

- **B3, open a folder:** open a view of the largest folder and fetch its first
  100 rows, as the list does when a folder is picked:

  ```rust,ignore
  {{#include ../../../../crates/mrv-bench/src/scenarios.rs:open_first_window}}
  ```

- **B5, switch sort or threading:** with the view open, move to the next of
  subject order, threads, and date order, and fetch the first rows again:

  ```rust,ignore
  {{#include ../../../../crates/mrv-bench/src/scenarios.rs:switch_options}}
  ```

- **B7, import:** a Criterion bench imports 2,000 messages, and the full figure
  comes from the timed import, projected to 500,000 messages:

  ```rust,ignore
  {{#include ../../../../crates/mrv-bench/src/import_run.rs:timed_import}}
  ```

The report reads Criterion's results and the timed import, compares each with
its budget, and writes `bench/results/<date>-<sha>.json` and a Markdown table,
with the corpus size and the machine it ran on:

```rust,ignore
{{#include ../../../../crates/mrv-bench/src/report/results.rs:rows}}
```

The first run, on the 100,000-message corpus, on battery:

| Budget | Measure | Value | Limit | Met |
|---|---|---|---|---|
| B3 | Open the Inbox (first window of rows) | 71.0 ms | 100 ms | yes |
| B5 | Change the sort or threading | 124.1 ms | 300 ms | yes |
| B7 | Import 500k messages (projected from the timed run) | 551.0 s | 300 s | no |

Import is the one that misses: 907 messages a second against the 1,667 B7
needs. Step 4.9.5 measures on the full 500,000-message corpus and works on
it.

## Start-up: B1 and B2

Start-up is timed in the real app, not in a bench. `just bench-startup`
launches it twice on the prepared corpus through WebdriverIO, the first
launch cold, the second warm. The start comes from the kernel: when the
process started, read from `/proc`:

```typescript
{{#include ../../../../apps/desktop/e2e-desktop/perf/process-start.ts:process_start}}
```

The end is the `mrv:first-rows` mark the list leaves when the Inbox's rows
reach the screen. The page's `performance.timeOrigin` splits the time in two:
before the page starts loading (the app and WebKit starting), and after (the
page's code, the core and the first query).

The first measurement, on the 100,000-message corpus, on battery:

| Launch | Total | To the page loading | Page to first rows | Budget |
|---|---|---|---|---|
| Cold (B1) | 2,297 ms | 1,239 ms | 1,058 ms | 1,000 ms |
| Warm (B2) | 2,449 ms | 1,361 ms | 1,088 ms | 500 ms |

Both miss, by a lot, and both halves are about a second.

## The baseline

On the standard 500,000-message corpus, plugged in with the "performance"
profile, measured on the release app:

| Budget | Measure | Result | Budget | Met |
|---|---|---|---|---|
| B1 | Cold start: page load to first rows | 373 ms | 600 ms | yes |
| B2 | Warm start: page load to first rows | 360 ms | 400 ms | yes |
| B3 | Open the 200k Inbox (first window) | 5.5 ms | 100 ms | yes |
| B4 | Scroll the 200k Inbox | 60 fps, worst 22 ms | 60 fps, ≤ 32 ms | yes |
| B5 | Change sort or threading | 129 ms | 300 ms | yes |
| B7 | Import 500,000 messages | 125.5 s | 300 s | yes |

About 0.9 s more passes before the page loads (Tauri and WebKitGTK
starting), so B1 and B2 budget the part the app controls; the time from
process start is recorded beside them.

Getting there took five fixes, each measured before and after:

- **Blob durability in batches.** Import synced every blob and its directory:
  two waits on the disk per message. Two `syncfs` calls per chunk took a
  100,000-message import from 109 to 36 seconds (B7 from 544 to 125 s).
- **One view, not two.** The Inbox's list remounted during start-up and opened
  its view twice; a released view is now handed back if it is wanted again at
  once.
- **Memory-mapped reads** (`PRAGMA mmap_size`): opening the Inbox in a fresh
  process went from about 165 to 110 ms.
- **Asking early.** The folder list and the first screen's settings are read at
  boot, side by side, instead of one after another as components mount; the
  first page of rows no longer waits for the count.

The trail is in the marks the app leaves for each first core call:

```typescript
{{#include ../../../../apps/desktop/src/shared/core-client/startup-marks.ts:startup_marks}}
```

- **The first rows first.** Opening the Inbox ordered all 200,000 rows before
  answering, about 110 ms, and kept B2 at 435 ms. A date-sorted folder view
  now opens from its first 200 rows; the rest follow in the background
  (chapter 9, "Opening from the first rows"). Opening fell to 18 ms
  and B2 to 360 ms.

## How it's tested

`crates/mrv-testkit/tests/corpus.rs` generates 1,000 messages twice with seed
42 and compares every file:

```rust,ignore
{{#include ../../../../crates/mrv-testkit/tests/corpus.rs:byte_identical}}
```

It also checks that another seed writes different mail, and that the
manifest matches the spec and the mbox files: the Inbox count, the total, and
the shares of attachments, HTML and legacy charsets.

`crates/mrv-import/tests/corpus_import.rs` imports that corpus through the
real reader. Every message arrives, every sender has a name, and threading
rebuilds exactly the threads the generator planned, from the `References`
alone.
