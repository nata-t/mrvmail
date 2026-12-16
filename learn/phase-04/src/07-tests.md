# Tests

| What | Where | Covers |
|---|---|---|
| Schema | `crates/mrv-store/tests/schema.rs` | Migrations 0401–0403, snapshot of every table and index |
| Writer and pool | `crates/mrv-store/src/writer/`, `read_pool/` tests | Writes in queue order, rollback on error, reads beside a write |
| Blob store | `crates/mrv-store/src/blobs/` tests | Round trip, dedupe, rollback, batched durability |
| Header ingestion | `crates/mrv-mime/tests/message_ingestion.rs` | Thunderbird's `test_messageIngestion.js`, ported |
| References and subjects | `crates/mrv-mime/src/headers/` tests | Thunderbird's msgdb and gtest tables |
| Mbox reading | `crates/mrv-import/tests/mbox_read.rs` | Thunderbird's `TestMsgMboxRead.cpp`, ported |
| Importers | `crates/mrv-import/tests/*.rs` | eml, maildir, the Local Folders walk, the corpus |
| Ingest | `crates/mrv-mailbox/tests/ingest*.rs` | Counts, re-import skips, events, threads |
| Threading | `crates/mrv-mailbox/src/threading/` tests, `tests/prop_threading.rs` | JWZ cases, any arrival order |
| Live views | `crates/mrv-mailbox/tests/live_view*.rs`, `src/live_view/*_tests.rs` | Panorama's `test_liveView.js` and `test_liveViewSQL.js`, windows, the fast open |
| Jobs | `crates/mrv-jobs/src/` tests, `crates/mrv-core/tests/import_job.rs` | Claim, backoff, recovery after a crash, cancel |
| UI | `apps/desktop/src/features/message-list/`, `features/import/` | Pages, skeleton rows, threads, group headings, the dialog |
| Budgets | `crates/mrv-bench`, `apps/desktop/e2e-desktop/perf/` | B1–B5, B4b, B7 |

At the end of the phase `just ci` runs 322 Rust tests, 509 Vitest tests in
129 files, 9 browser-mode Playwright tests and the visual baselines.

## One test, explained

Threading runs two ways: batch JWZ rebuilds a whole account, and incremental
threading places each message as it arrives. They must agree, whatever order
the mail comes in. The property test makes up a thousand mailboxes, with
messages that never arrived and `References` headers trimmed to their last
few IDs, as some mailers do. It threads each mailbox in a random order, one
message at a time, and compares the result with batch JWZ on the whole set:

```rust,ignore
{{#include ../../../crates/mrv-mailbox/tests/prop_threading.rs:property}}
```

When a chain was trimmed, batch JWZ can learn a missing message's parent from
other messages, which a message threaded alone can't. So parents are compared
only when every chain is complete; threads are compared every time.

```bash
just test          # Rust and Vitest
just e2e           # Playwright: browser mode, then the visual baselines
just bench         # the core's budgets on the prepared corpus
just e2e-desktop   # the real window: scrolling and start-up
```
