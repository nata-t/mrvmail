# Performance budgets

"Meet Thunderbird's performance" needs numbers. Thunderbird publishes no
official benchmarks, so we measure it on the same machine with the same data
(Phase 30.1). The budgets below are starting targets, and they get updated to
"Thunderbird's number or better" once the baseline exists.

## The standard corpus

`mrv corpus generate --seed 42` (Phase 4.9) builds:

- 500,000 messages in 100 folders,
- one 200,000-message "Inbox",
- 20% of messages with attachments, 30% HTML-only, 10% non-UTF-8 charsets,
- realistic threads (1–40 messages each) and dates spread over 10 years.

It writes an mbox per folder, which Thunderbird can import as Local Folders, and
a `corpus.json` manifest.

For the IMAP comparison, the same corpus is loaded into the Docker Dovecot
server, which both clients sync from.

## Budgets

| ID | Measure | Budget | First measured |
|---|---|---|---|
| B1 | Cold start: page starting to load to first rows painted (500k corpus, Inbox open); time from process start recorded beside it | ≤ 600 ms | 4.9 |
| B2 | Warm start: the same, on the second launch | ≤ 400 ms | 4.9 |
| B3 | Open a 200k folder (first window of rows) | ≤ 100 ms | 4.9 |
| B4 | Scroll the message list (mains power or the "performance" profile) | 60 fps, no frame > 32 ms | 4.8 |
| B4b | Scroll the message list on battery with a power-saving profile | median run ≥ 50 fps, no frame > 66 ms in any run | 4.8 |
| B5 | Change the sort or switch threading in a 200k folder | ≤ 300 ms | 4.9 |
| B6 | Open a message (cached body) to rendered | ≤ 80 ms | 5 |
| B7 | Import 500k messages from mbox | ≤ 5 min | 4.9 |
| B8 | First header sync of a 50k-message folder (local Dovecot) | ≤ 30 s | 9 |
| B9 | Incremental sync with no changes (QRESYNC) | ≤ 200 ms per folder | 9 |
| B10 | New mail visible after arriving on the server (IDLE) | ≤ 3 s | 10 |
| B11 | Flag change reflected in the UI | ≤ 16 ms (optimistic) | 11 |
| B12 | Full-text search over 500k messages (first 50 results) | ≤ 150 ms | 15 |
| B13 | Indexing throughput | ≥ 2,000 messages/s | 15 |
| B14 | Memory, idle, 500k corpus loaded | ≤ Thunderbird − 20% | 30 |
| B15 | Database size | ≤ Thunderbird's `.msf` + gloda size | 30 |
| B16 | Composer open | ≤ 150 ms | 13 |
| B17 | Hybrid (keyword + semantic) search over 500k messages, first 50 rows, p95; query embedding reported separately | ≤ 300 ms | 38 |

## How they're measured

- **Core budgets** (B3, B5, B7–B9, B12, B13) use Criterion benchmarks and
  `mrv-bench` scenarios that run headless against the corpus.
- **UI budgets** (B1, B2, B4, B6, B16):
  - A WebdriverIO script against the real Tauri app through `tauri-driver`.
    Playwright can't drive the Tauri window, so it is used only in browser mode.
  - The script reads `performance.mark` entries that the app emits at known
    points: `mrv:first-rows`, `mrv:message-rendered`, `mrv:composer-ready`.
  - WebKitGTK has no long-animation-frame API, so scroll smoothness (B4) is
    measured with a `requestAnimationFrame` delta sampler that counts frames
    over 32 ms (decision 0070).
- **AI metrics** (from Phase 35) are reported but have no hard budget, except
  `ai.suggest_p50_ms` ≤ 800 ms. The others are `ai.embed_chunks_per_s`,
  `ai.summary_first_token_ms`, `ai.query_embed_ms` and
  `ai.chat_first_token_ms`.
- **Output:** `mrv-bench report` writes `bench/results/<date>-<git-sha>.json`
  and a Markdown table. The phase's learning site includes that table.
- **Regressions:**
  - From Phase 30, the nightly CI `bench` job fails if any budget gets more than
    10% worse than the stored baseline.
  - Before then, each phase that first measures a budget records its number in
    `bench/baseline.json`.

## WebKitGTK risk

On Linux, Tauri renders with WebKitGTK, which can be slower than Chromium.
B4 (scrolling) is measured in Phase 4.8 on purpose, early, so problems
surface in month one. If it fails, the fallbacks, in order, are:

1. a smaller DOM: fixed row height, no per-row popovers, CSS containment;
2. canvas-drawn rows for the list only;
3. record a decision to look at a different renderer.

Because the core has no UI code, option 3 doesn't touch Rust.
