# Phase 30: Performance against Thunderbird

> Part J: Quality, performance and release · Previous: [Phase 29](phase-29-tb-import-export.md) · Next: [Phase 31](phase-31-a11y-i18n.md)

## Goal and visible result

**Goal:** Measure Thunderbird on the same machine with the same corpus, measure
every budget in [13-performance-budgets.md](../foundations/13-performance-budgets.md)
for mrvmail the same way, fix whatever is slower, and lock the numbers in with a
nightly regression gate.

**Visible result:**

1. Run `just bench-report`. It writes `bench/report.md` and `bench/report.json`:
   one row per budget B1–B16 with mrvmail's median, Thunderbird's median, the
   budget and a pass or fail mark. Every row passes.
2. Run `just dev` and open the **Benchmarks** dev panel (command palette →
   "Dev: Benchmarks", or `?view=bench-report`). It shows the same table, a bar
   per budget comparing mrvmail with Thunderbird, and the machine the numbers
   came from.
3. Open `learn/site/phase-30/index.html`. The "Results" walkthrough page shows
   the same table, pulled from `bench/report.md` at build time.

## Pre-phase checklist

- [ ] Phase 29 is marked done in `plan/README.md`.
- [ ] Every budget that an earlier phase measured has a row in `bench/baseline.json` (4.9, 5, 9, 10, 11, 13, 15).
- [ ] `mrv corpus generate --seed 42` works and its output is on a local SSD with at least 30 GB free.
- [ ] The Docker Dovecot (`just dovecot-up`, Phase 6.5.7; also in `tools/docker/compose.integration.yml`, 8.7.5) can be loaded with the corpus through `tools/docker/load-corpus.sh` (9.10.3).
- [ ] **User action:** download the current Thunderbird release tarball from thunderbird.net and unpack it into `~/bench/thunderbird/`. Agents ask before downloading anything. Record the exact version.
- [ ] **User action:** run the benchmarks in an **X11 session** (for example "GNOME on Xorg"). The video method in 30.1 uses `ffmpeg -f x11grab`, which does not work under Wayland.
- [ ] **User action:** allow `sudo` for dropping the page cache (`echo 3 | sudo tee /proc/sys/vm/drop_caches`) during cold-start runs, or run those commands yourself when asked.
- [ ] Tools installed: `ffmpeg`, `xdotool`, `cargo-flamegraph` (`cargo install flamegraph`), `perf`, `hyperfine`, Python 3 with `numpy` and `pillow` (for the frame scripts).
- [ ] Read every file in "Thunderbird reference files" below.
- [ ] Open every design surface listed in "Notion Mail design reference" in `design/references/catalog.md`.
- [ ] **Design-first:** run `python3 .claude/skills/mrvmail/scripts/design.py refs 30` and open every Figma frame (Figma tools; `design.py figma <label>` gives fileKey/nodeId) and screenshot it lists. Build from those references, never from memory (rules §6).

## Thunderbird reference files

| Path | What to study | Copy / Simplify / Skip |
|---|---|---|
| `TB/mail/base/docs/performance.md` | Keep any UI block under 100 ms; chunked rendering with `scheduler.postTask`, `scheduler.yield()` and an `AbortController` so a stale render stops | **Copy** the rule and the abort pattern. WebKitGTK has no `scheduler` API, so use the documented fallback path |
| `TB/mail/base/content/widgets/tree-view.mjs` | `#calculateToleranceBufferSize` (2× visible rows), `#fillToleranceBuffer(deadline)` filling off-screen rows in idle time, `#ensureVisibleRowsAreDisplayed`, `TreeViewTableRow.fillRow` deferred one frame, `_setRowAriaAttributes` skipping work when a11y is off | **Copy** the buffer sizing and idle fill for our virtual list. **Skip** the a11y shortcut: we always set `aria-rowindex`, but compute it from the window offset in O(1) |
| `TB/mail/base/docs/trees.md` | Why rows must have a fixed `ROW_HEIGHT`; spacer rows above and below | **Copy**: confirms fallback 1 in 13-performance-budgets |
| `TB/mail/components/MailGlue.sys.mjs` | `_onFirstWindowLoaded`, `_scheduleStartupIdleTasks`, `_scheduleBestEffortUserIdleTasks`: gloda, sync and chat start only after the first window paints | **Copy** the idea as a `StartupScheduler` in `mrv-core` (30.4.6) |
| `TB/mail/components/StartupRecorder.sys.mjs` | Records which modules load in each startup phase, keyed on the first-paint notification | **Simplify** into one e2e test that checks which JS chunks load before `mrv:first-rows` |
| `TB/mail/base/test/browser/performance/browser_startup.js` | Allowlist and denylist of modules per startup phase | **Copy** the denylist idea (30.4.7) |
| `TB/mailnews/db/panorama/src/LiveView.cpp` | The SQL behind a live view, how it pages with `LIMIT`/`OFFSET`, which indexes it relies on | **Copy** as the reference when reading our `EXPLAIN QUERY PLAN` output |
| `TB/mailnews/local/public/nsIMsgLocalMailFolder.idl` | `getDatabaseWithReparse`, used to time Thunderbird's mbox summary build for B7 | **Use** only for the baseline script; nothing to build |
| `TB/mail/components/about-support/content/aboutSupport.js` | What Thunderbird reports about itself (version, profile, build) | **Copy** the list of facts into the `machine` block of the baseline file |

**Thunderbird tests to port:** `TB/mail/base/test/browser/performance/browser_startup.js` (as the startup chunk denylist test in 30.4.7). No other TB test covers performance.

## Notion Mail design reference

| Surface | Used in steps | Notes |
|---|---|---|
| `settings-modal` | 30.5.4 | Layout of the content area only; the panel is dev-only |
| `label-pill` | 30.5.4 | Pass and fail pills (success and danger tokens) |
| `list-header` | 30.5.4 | Title bar with the machine summary and "Reload" button |
| `empty-state` | 30.5.4 | Shown when no report exists yet, with the command to run |

The Benchmarks panel is a developer tool with no Notion reference. Follow the
surfaces above and add a `missing-reference` note in the catalogue.

**Library entries** (from `design/references/usage-map.md`; `design.py refs 30` lists the exact Figma entries):
every icon comes from **U1** icons (Notion Icons); this phase also builds from **U2** illustrations (Notion Club, Office Club); **U3** delivery and payment illustrations (Ecommerce Club); **U5** document layout (Page 1, Page 2, Wikis); **U9** option cards and security settings (Pricing, Enterprise); **U11** security visuals (Enterprise); **U17** wallpapers (Notion Wallpapers).
Each UI file records the entries it used in its `// design-ref:` line.

## Data model changes

None planned. If 30.4 shows a missing index, add
`crates/mrv-store/migrations/3001_<name>.sql` with the exact `CREATE INDEX`,
copy the DDL into this section in the same commit, and add a query-plan
snapshot test for it (30.4.2).

## Sub-phases and steps

### 30.1 Thunderbird baseline runs

**Outcome:** `bench/thunderbird-baseline.json` holds Thunderbird's numbers for
B1–B10, B12, B14 and B15, and `bench/thunderbird-method.md` says exactly how
each one was taken, so anyone can repeat it.

- [ ] **30.1.1 Write the measurement tools.** All under `tools/bench/`:
  - `video/record.sh <out.mkv>`: `ffmpeg -f x11grab -framerate 60 -use_wallclock_as_timestamps 1 -i :0 -c:v libx264 -qp 0`; prints its PID.
  - `video/first_change.py --video V --region x,y,w,h --after <unix-ts>`: extracts frames with their wall-clock PTS and prints the first time the region differs from the frame at `--after` by more than 2% of pixels. Resolution is one frame (16.7 ms).
  - `video/frame_stalls.py --video V --region R --from T1 --to T2`: counts runs of identical consecutive frames in the region during a scroll and prints the longest stall in ms and the count of stalls over 32 ms.
  - `memory/pss_tree.sh <pid>`: sums `Pss` from `/proc/<pid>/smaps_rollup` for the process and all descendants (Thunderbird and WebKitGTK are both multi-process).
  - `stats.py`: median and p95 of a list of runs.

  Each script has a `--help` and a unit test with a tiny synthetic video or fake `/proc` tree in `tools/bench/tests/`.
  **Check:** `python3 -m pytest tools/bench/tests`.
- [ ] **30.1.2 Prepare the Thunderbird profile.**
  - `~/bench/thunderbird/thunderbird -CreateProfile "bench ~/bench/tb-profile"`.
  - Write `~/bench/tb-profile/user.js` (script: `tools/bench/tb/user.js`, committed) that turns off update checks, telemetry, the start page and "What's new", and fixes the window to 1280×800.
  - Generate the corpus (`mrv corpus generate --seed 42 --out ~/bench/corpus`) and copy each folder's mbox into `~/bench/tb-profile/Mail/Local Folders/` under its folder name, with no `.msf`.

  **Check:** Thunderbird starts with `-P bench -no-remote` and shows the 100 folders.
- [ ] **30.1.3 B7: mbox summary build.** Thunderbird has no mbox import in `about:import`, so B7 for Thunderbird is copy time plus summary build time.
  - Time the copy from 30.1.2 with `hyperfine --runs 3`.
  - Paste `tools/bench/tb/reparse-all.js` into the Browser Toolbox console. It walks `MailServices.accounts.localFoldersServer.rootFolder.descendants`, calls `getDatabaseWithReparse` one folder at a time, and logs total `ChromeUtils.now()` time.
  - Delete the `.msf` files between runs. Three runs; take the median.

  **Check:** three totals are written in `bench/thunderbird-method.md`.
- [ ] **30.1.4 Let gloda finish.** Start Thunderbird and leave it until the Activity Manager shows no indexing. Record how long it took (informational, compare with B13). Gloda must be done before B12, B14 and B15.
  **Check:** Browser Toolbox: `GlodaIndexer.indexing` is `false`.
- [ ] **30.1.5 B1 and B2: start to first rows.** For each run: drop caches (B1 only), start `record.sh`, log the launch wall-clock, launch Thunderbird with Inbox selected, wait 10 s, stop recording. `first_change.py` with the message-list region gives the time. B1: 5 cold runs. B2: 5 warm runs right after a quit. Also record `Services.startup.getStartupInfo()` (`process`, `firstPaint`, `sessionRestored`) as supporting data.
  **Check:** medians and every run are in the method file.
- [ ] **30.1.6 B3, B5, B6: folder open, sort change, message open.** Use `xdotool` to click at fixed coordinates (Inbox in the folder pane; the Date column header in table view; the first row) at a logged wall-clock time, and `first_change.py` on the list or reader region. 5 runs each. Bodies for B6 must already be on disk (local folders).
  **Check:** medians recorded.
- [ ] **30.1.7 B4: scrolling.** With Inbox open in table view, run `xdotool click --repeat 300 --delay 16 5` (wheel down) while recording, then `frame_stalls.py` over the scroll interval. Also take one Firefox Profiler recording from the Browser Toolbox Performance tab as evidence. 3 runs.
  **Check:** longest stall and stall count recorded.
- [ ] **30.1.8 B12: full-text search.** Type a fixed query from `bench/queries.json` (written in 30.2.6, the same queries mrvmail uses) into the global search bar with `xdotool type`, press Enter, and measure until the first results render. 5 queries × 3 runs.
  **Check:** median per query recorded.
- [ ] **30.1.9 B14 and B15: memory and size.** B14: start Thunderbird with Inbox open, wait 60 s idle, run `pss_tree.sh` on its PID; 3 runs. B15: the sum of all `*.msf` files plus `global-messages-db.sqlite`. Also record the total mbox size (compare it with the blob store size; informational).
  **Check:** values recorded.
- [ ] **30.1.10 B8–B10 over IMAP.** Load the corpus into the Docker Dovecot (`just dovecot-up`, 6.5.7; extend 9.10.3's `tools/docker/load-corpus.sh` in this step to take the corpus mbox folder). Add a Thunderbird IMAP account with "Keep messages on this computer" **off** (headers only, which is what B8 measures). Run with `MOZ_LOG=IMAP:4,timestamp,sync MOZ_LOG_FILE=~/bench/tb-imap.log`.
  - B8: time between the `SELECT` of the 50k folder and the last header `FETCH` response in the log.
  - B9: reopen the synced folder with no changes; time from `SELECT` to the end of the CONDSTORE flag fetch. Thunderbird does not use QRESYNC; note that.
  - B10: `tools/bench/tb/append.sh` APPENDs a message through `doveadm` and logs its wall-clock; the time is until `* N EXISTS` in the log, plus the video time until the row appears.

  3 runs each. **Check:** values recorded.
- [ ] **30.1.11 Write `bench/thunderbird-baseline.json`.** Schema (also used by mrvmail results): `{ "machine": { cpu, cores, ram_gb, disk, kernel, distro, session: "x11", webkitgtk, thunderbird_version }, "corpus": { seed, messages, generator_version }, "results": [ { "id": "B1", "value": 0.0, "unit": "ms", "runs": [...], "method": "video" | "toolbox-script" | "moz-log" | "pss" | "du", "notes": "" } ] }`. Add `bench/schema/bench-results.schema.json` and validate against it.
  **Check:** `pnpm dlx ajv-cli validate -s bench/schema/bench-results.schema.json -d bench/thunderbird-baseline.json`.
- [ ] **30.1.12 Commit.** `perf(bench): record thunderbird baseline and method`.

### 30.2 Core benchmarks

**Outcome:** One command runs every headless budget against the corpus and
writes results in the same schema as the Thunderbird file.

- [ ] **30.2.1 Unify the scenario runner.** In `crates/mrv-bench/src/scenarios/`, give every scenario from earlier phases the trait `trait Scenario { fn id(&self) -> BudgetId; fn prepare(&mut self, env: &BenchEnv) -> Result<(), BenchError>; fn run_once(&mut self, env: &BenchEnv) -> Result<Duration, BenchError>; }`. `src/runner.rs` runs warm-up plus N runs and records every run. `src/results.rs` writes the schema from 30.1.11.
  **Check:** `cargo nextest run -p mrv-bench runner`.
- [ ] **30.2.2 B3 and B5 scenarios.** `scenarios/open_view.rs` and `scenarios/resort.rs` wrap the Phase 4.9.3 benches `benches/open_view.rs` and `sort_switch.rs`. `open_view` opens a `ViewSpec` for the 200k Inbox and fetches the first window of 100 rows through `MailboxService`. `resort` changes the sort to sender and toggles threading, timing until the first window is ready again.
  **Check:** `cargo run -p mrv-bench --release -- run B3 B5 --corpus ~/bench/corpus`.
- [ ] **30.2.3 B7 scenario.** `scenarios/import_mbox.rs` wraps 4.9.3's `benches/import.rs` and imports the 100 mbox files into a fresh data dir through the Phase 4.4 importer and waits until the import job is done. Run count 3 (it is long).
  **Check:** `mrv-bench run B7` finishes and writes 3 runs.
- [ ] **30.2.4 B8 and B9 scenarios.** `scenarios/imap_first_sync.rs` and `scenarios/imap_noop_sync.rs` wrap 9.10.4's `benches/imap_sync.rs` (`first_header_sync_50k`, `noop_qresync`) and run against the Docker Dovecot when `MRV_BENCH_IMAP=host:port` is set, and are skipped with a message otherwise.
  **Check:** `MRV_BENCH_IMAP=127.0.0.1:10993 mrv-bench run B8 B9` (IMAPS port from 6.5.7).
- [ ] **30.2.5 B10 scenario.** Bring 10.6.5's `scenarios/new_mail_latency.rs` under the `Scenario` trait: it APPENDs from a second connection and times until `MessagesChanged` includes that message.
  **Check:** `mrv-bench run B10` against Dovecot.
- [ ] **30.2.6 B12 and B13 scenarios.** `bench/queries.json` holds 5 fixed queries (one word, two words, a phrase, `from:` plus a word, a rare word). `scenarios/fts_query.rs` times the first 50 results for each. `scenarios/index_throughput.rs` re-indexes 50k messages and reports messages per second.
  **Check:** `mrv-bench run B12 B13`.
- [ ] **30.2.7 B14 and B15 scenarios.** `scenarios/db_size.rs` runs `PRAGMA wal_checkpoint(TRUNCATE)` and reads the size of `mrvmail.sqlite`, and also records the blob store size (informational). B14 is measured from the desktop app in 30.3.5, because the webview counts.
  **Check:** `mrv-bench run B15`.
- [ ] **30.2.8 Criterion micro-benchmarks for the hot paths.** `crates/mrv-bench/benches/`: `view_window.rs` (window fetch at offsets 0, 100k, 199k), `thread_build.rs` (JWZ on 10k messages), `fts_match.rs`, `header_parse.rs`. These catch regressions inside a budget.
  **Check:** `cargo bench -p mrv-bench -- --quick`.
- [ ] **30.2.9 Commit.** `perf(bench): unify core scenarios for all headless budgets`.

### 30.3 UI benchmarks

**Outcome:** B1, B2, B4, B6, B14 and B16 are measured in the real Tauri app,
automatically, and cross-checked against the video method.

- [ ] **30.3.1 Record decision 0070 (UI benchmark harness).** 13-performance-budgets says "Playwright with `tauri-driver`", but Playwright does not speak WebDriver, and 05-testing-strategy already uses WebdriverIO with `tauri-driver` for the desktop app. Options: WebdriverIO + `tauri-driver`; Playwright against browser mode only; both. Recommended: WebdriverIO for the real-app numbers, Playwright browser mode as a fast proxy in PR CI. Note also that WebKitGTK does not support the `long-animation-frame` entry type, so B4 uses a `requestAnimationFrame` sampler. Write `plan/decisions/0070-ui-benchmark-harness.md` and log the foundations fix in `PLAN-CHANGES.md`.
  **Check:** the decision file exists.
- [ ] **30.3.2 Check the performance marks.** `apps/desktop/src/shared/platform/perf-marks.ts` exports `markFirstRows()`, `markMessageRendered(id)`, `markComposerReady()`; each calls `performance.mark("mrv:...")` once per event. Confirm the list, reader and composer call them (`mrv:first-rows` from 4.8.5, `mrv:message-rendered` from 5.3.5, `mrv:composer-ready` from 13.8.6); add any that are missing. `perf-marks.test.ts` checks the names.
  **Check:** `just test-web`.
- [ ] **30.3.3 Promote the frame sampler.** Move 4.8.1's `frame-sampler.logic.ts` to `shared/platform/frame-sampler.logic.ts` and give it this API: `startFrameSampler()` records `requestAnimationFrame` deltas; `stop()` returns `{ frames, over32ms, longestMs }`. If `PerformanceObserver.supportedEntryTypes` includes `long-animation-frame`, it also counts those. Exposed on `window.__mrvBench` only when the app runs with `MRV_BENCH=1`.
  **Check:** `frame-sampler.logic.test.ts` with fake timers.
- [ ] **30.3.4 Write the desktop bench specs.** Move the earlier `apps/desktop/e2e-desktop/perf/*.perf.ts` specs (4.8.1, 4.9.4, 5.8.4) and 13.8.6's `apps/desktop/e2e/perf/composer-open.spec.ts` to `apps/desktop/e2e-desktop/bench/` as `*.bench.ts`:
  - `startup.bench.ts` (B1, B2): launches the release build with `MRV_DATA_DIR` pointing at a corpus import, reads `performance.timeOrigin` and the `mrv:first-rows` mark. Cold runs drop caches through `tools/bench/drop-caches.sh` (asks for sudo).
  - `scroll.bench.ts` (B4): starts the sampler, scrolls the list 300 wheel steps, stops.
  - `open-message.bench.ts` (B6) and `composer.bench.ts` (B16): click, then wait for the mark.

  `apps/desktop/e2e-desktop/bench/run.ts` writes results in the shared schema.
  **Check:** `just bench-ui` writes `bench/results/<date>-<sha>-ui.json`.
- [ ] **30.3.5 B14 for mrvmail.** `memory.bench.ts` waits 60 s idle with Inbox open and runs `tools/bench/memory/pss_tree.sh` on the app PID (Rust process plus WebKit web and network processes).
  **Check:** the value appears in the UI results file.
- [ ] **30.3.6 Cross-check with video.** Run 30.1.5 and 30.1.7 against mrvmail with the same scripts. The video numbers must agree with the mark numbers within 2 frames; if not, a mark is in the wrong place. Record both in `bench/thunderbird-method.md` under "mrvmail cross-check".
  **Check:** the cross-check table is filled in.
- [ ] **30.3.7 Commit.** `perf(bench): measure ui budgets in the desktop app`.

### 30.4 Fixing the hot spots

**Outcome:** Every budget is met and every fix is backed by a profile.

- [ ] **30.4.1 Add the profiling recipes.**
  - `Cargo.toml`: `[profile.bench] debug = true` and `[profile.profiling] inherits = "release", debug = true`.
  - `just flamegraph <scenario>` runs `cargo flamegraph --profile profiling -p mrv-bench -- run <scenario>` and saves `bench/profiles/<scenario>-<sha>.svg` (gitignored).
  - `just dev-profile` runs the app with React Profiler enabled (`<Profiler>` wrappers in `app/app.tsx` around the list, reader and composer, active only when `import.meta.env.VITE_PROFILE` is set) and logs commits slower than 16 ms to the console.
  - `bench/profiling.md` explains how to open the WebKit inspector in dev builds (right click → Inspect Element → Timelines) and what to record.

  **Check:** `just flamegraph B3` writes an SVG.
- [ ] **30.4.2 Snapshot the query plans.** `crates/mrv-mailbox/tests/query_plans.rs` builds every SQL statement the live views use (each sort, threaded and flat, unread filter, view windows) against a 10k test DB, runs `EXPLAIN QUERY PLAN`, and stores the plan with `insta`. A helper fails the test if a hot query contains `SCAN messages` or `USE TEMP B-TREE FOR ORDER BY`. Compare with how `LiveView.cpp` relies on its indexes.
  **Check:** `cargo nextest run -p mrv-mailbox query_plans`.
- [ ] **30.4.3 Write the hot-spot log.** `bench/hotspots.md`: for each budget that misses its target or Thunderbird's number, one row with the measured value, the profile file, the cause, the planned fix and the result after. Then add one step per hot spot below, numbered `30.4.6a`, `30.4.6b`, … (rules §9). Each such step names the file, the change and the scenario that proves it.
  **Check:** every failing budget has a row.
- [ ] **30.4.4 Right-size the list buffer.** Following `tree-view.mjs`, set the virtual list overscan in `features/message-list/virtual/use-virtual-rows.ts` to 2× the visible rows and fill the extra rows after paint (`requestIdleCallback` where present, else `setTimeout(0)`). Check fixed row height, `contain: strict` on the scroller, and no per-row popover mounted until hover.
  **Check:** `scroll.bench.ts` B4 stall count does not go up; `virtual-rows.logic.test.ts` covers the buffer maths.
- [ ] **30.4.5 Chunk long renders.** Add `shared/platform/chunked-render.logic.ts` with `renderInChunks(items, renderOne, signal)`: yields every 50 items through `scheduler.yield` if present, else a `MessageChannel` tick, and stops on `signal.aborted`. This is the pattern in `TB/mail/base/docs/performance.md`. Use it for the folder tree with many folders and the conversation view with long threads.
  **Check:** `chunked-render.logic.test.ts` (abort mid-render stops appending).
- [ ] **30.4.6 Defer startup work.** `crates/mrv-core/src/startup/scheduler.rs`: `StartupScheduler` with two phases, `AfterFirstRows` and `Idle`. The UI calls the new command `ui_first_rows_painted` once; account supervisors, the job runner's low-priority workers, FTS backfill and update checks register for `AfterFirstRows` or `Idle`. This mirrors `MailGlue._scheduleStartupIdleTasks`. A 3 s fallback timer starts them if the UI never reports.
  **Check:** `crates/mrv-core/tests/startup_scheduler.rs` (paused tokio clock) and B1 re-measured.
- [ ] **30.4.7 Keep startup chunks small.** Lazy-load the composer, calendar, contacts, settings, design preview and this phase's dev panel with `React.lazy`. `apps/desktop/e2e-desktop/bench/startup-chunks.spec.ts` lists resource entries loaded before `mrv:first-rows` and fails if any matches the denylist in `startup-chunks.denylist.json`, like `browser_startup.js`.
  **Check:** the spec passes; removing one `lazy` makes it fail.
- [ ] **30.4.8 Re-run everything.** `just bench` and `just bench-ui`, three times on an idle machine. Update `bench/baseline.json` and the budgets in 13-performance-budgets that are now "Thunderbird's number or better" (log in `PLAN-CHANGES.md`).
  **Check:** `mrv-bench report --compare bench/thunderbird-baseline.json` shows no failing row.
- [ ] **30.4.9 Commit.** One commit per fix (`perf(mailbox): ...`, `perf(desktop): ...`), then `docs(bench): hot-spot log and new baseline`.

### 30.5 Benchmarks in CI and the report

**Outcome:** A nightly job fails on a regression over 10%, and the comparison
report is visible in the app and the learning site.

- [ ] **30.5.1 Write the report generator.** `crates/mrv-bench/src/report/`: `compare.rs` joins mrvmail results with the Thunderbird baseline and budgets (`budgets.toml`, copied from 13-performance-budgets with a `lower_is_better` flag and B14's "Thunderbird − 20%" rule); `markdown.rs` writes the table; `json.rs` writes `bench/report.json`. CLI: `mrv-bench report --results bench/results/latest --compare bench/thunderbird-baseline.json`. Recipe `just bench-report`.
  **Check:** `report/compare.rs` unit tests (pass, fail, missing Thunderbird value, B14 rule).
- [ ] **30.5.2 Write the regression gate.** `mrv-bench gate --baseline bench/baseline-ci.json --current <file> --max-regression 0.10` exits 1 and prints each regressed budget. CI hardware differs from the comparison machine, so CI has its own baseline file, refreshed only by a commit that says why.
  **Check:** a unit test with a 12% slower fake result fails the gate.
- [ ] **30.5.3 Add the nightly `bench` job** to `.github/workflows/ci.yml` (`on.schedule: cron "0 3 * * *"`, job runs only on schedule or `workflow_dispatch`). Steps: cache the corpus keyed on seed and generator version, `just bench`, `xvfb-run just bench-ui`, `mrv-bench gate`, upload `bench/results/` and flamegraphs on failure. Pushing the workflow needs the user's approval.
  **Check:** `act -j bench` if available; otherwise review by eye.
- [ ] **30.5.4 Build the Benchmarks dev panel.** `apps/desktop/src/features/bench-report/` in the standard feature layout:
  - `bench-report.tsx` (table plus machine summary), `budget-bar/budget-bar.tsx` (mrvmail vs Thunderbird vs budget bar, tokens only), `use-bench-report.ts`, `bench-report.queries.ts`, `bench-report.fixtures.ts`.
  - Data comes from the dev-only command `bench_latest_report` in `src-tauri/src/features/bench/commands.rs`, which reads `bench/report.json` from `MRV_BENCH_DIR` and exists only in debug builds. Browser mode uses the fixture.
  - Register the tab type `bench-report` (`TabTypeDefinition` in `app/tab-types.ts`, 3.5.5) and the palette entry "Dev: Benchmarks" only when `import.meta.env.DEV`.

  **Design refs:** `settings-modal`, `label-pill`, `list-header`, `empty-state`.
  **Check:** `bench-report.test.tsx` renders pass and fail rows from fixtures.
- [ ] **30.5.5 Commit.** `feat(bench): nightly regression gate and benchmarks panel`.

## Learning site pages

Site: `learn/phase-30/`. Walkthrough topics:

1. `04-walkthrough/01-measuring-thunderbird.md`: the video, Browser Toolbox, MOZ_LOG and PSS methods; pulls in `tools/bench/video/first_change.py` (`first_change`) and `tools/bench/tb/reparse-all.js`.
2. `04-walkthrough/02-scenario-runner.md`: the `Scenario` trait and the runner; anchors `scenario_trait`, `run_scenario`.
3. `04-walkthrough/03-performance-marks-and-frames.md`: `perf-marks.ts` and the rAF frame sampler, and why long-animation-frame is not used on WebKitGTK.
4. `04-walkthrough/04-reading-a-flamegraph.md`: one real flamegraph from a hot spot, before and after.
5. `04-walkthrough/05-query-plans.md`: `EXPLAIN QUERY PLAN` snapshots and the scan detector; anchor `assert_no_scan`.
6. `04-walkthrough/06-deferring-startup.md`: `StartupScheduler` compared with `MailGlue._scheduleStartupIdleTasks`; anchor `startup_scheduler`.
7. `04-walkthrough/07-regression-gate.md`: `compare.rs`, the gate and the nightly job.
8. `04-walkthrough/08-results.md`: `{{#include ../../../../bench/report.md}}` plus the cross-check table.

## How to test

**Automated**

| Test | Location | Covers |
|---|---|---|
| Frame and video tools | `tools/bench/tests/` | First-change detection, stall counting, PSS summing |
| Scenario runner | `crates/mrv-bench/src/runner.rs` | Warm-up, run count, results schema |
| Report and gate | `crates/mrv-bench/src/report/compare.rs` | Pass/fail, B14 rule, 10% gate |
| Query plans | `crates/mrv-mailbox/tests/query_plans.rs` | No full scans or temp sorts in live views |
| Startup scheduler | `crates/mrv-core/tests/startup_scheduler.rs` | Deferred services start after first rows or the fallback timer |
| Frame sampler | `apps/desktop/src/shared/platform/frame-sampler.logic.test.ts` | Frame deltas and counts |
| Chunked render | `apps/desktop/src/shared/platform/chunked-render.logic.test.ts` | Yields and abort |
| Startup chunks | `apps/desktop/e2e-desktop/bench/startup-chunks.spec.ts` | No heavy chunk before first rows |
| Benchmarks panel | `apps/desktop/src/features/bench-report/bench-report.test.tsx` | Renders report rows |

Command: `just test` (plus `just bench`, `just bench-ui`, `just bench-report`)

**Manual checks**

1. `just bench-report` → `bench/report.md` lists B1–B16, each with mrvmail, Thunderbird, budget and a pass mark.
2. `just dev`, Ctrl+K, "Dev: Benchmarks" → the panel shows the same rows with bars, and the machine block names the CPU, kernel and Thunderbird version.
3. Make the view query skip its index (temporary edit), run `just bench B3` → the gate reports B3 regressed. Revert.
4. Run `tools/bench/video/record.sh` while starting mrvmail cold → `first_change.py` agrees with the `mrv:first-rows` mark within 2 frames.
5. `just learn-phase 30`, open the Results page → the table matches `bench/report.md`.

## Done criteria

- [ ] The visible result works as described, checked by hand.
- [ ] Every step above is ticked.
- [ ] `just ci` passes (lint, sizes, tests, bindings fresh).
- [ ] `bench/thunderbird-baseline.json` and `bench/thunderbird-method.md` cover B1–B10, B12, B14 and B15, each with every run recorded.
- [ ] Every budget B1–B16 meets both its target and Thunderbird's number (B14: at most Thunderbird − 20%), on the comparison machine, median of the recorded runs.
- [ ] The nightly `bench` job exists and its gate fails on a 10% regression (unit-tested).
- [ ] Decision 0070 is recorded.
- [ ] The learning site `learn/phase-30/` builds with `just learn-phase 30`, every walkthrough page above exists, and all includes resolve.
- [ ] The hub lists this phase.

## Post-phase checklist

- [ ] Remove dead code, debug logging and stray `TODO`s (each remaining TODO names a future step). Profiler wrappers stay behind `VITE_PROFILE`.
- [ ] Record any decisions in `plan/decisions/` and any plan changes in `plan/PLAN-CHANGES.md` (including the 13-performance-budgets harness fix and updated budgets).
- [ ] Update `design/references/catalog.md` (the Benchmarks panel's missing reference).
- [ ] Design provenance audit: every UI `.tsx` added in this phase starts with a `// design-ref:` line naming real surfaces and library entries, `check_work.py` passes, and no screen was invented where the library had a reference.
- [ ] Take demo screenshots into `learn/phase-30/src/images/` and fill `00-overview.md`.
- [ ] Build the learning site (`just learn`), add the phase row to `learn/hub/src/phases.md`, and merge the glossary.
- [ ] Mark the phase done in `plan/README.md`.
- [ ] Commit: `docs(plan): complete phase 30`.
- [ ] Demo the visible result to the user. List what was built, anything skipped and why, and any open questions.
