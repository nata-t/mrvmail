# Polling with STATUS

**In one sentence:** every few minutes each folder is asked one cheap
question, `STATUS`, and only the folders whose answer changed are synced.

**Where it lives:** `crates/mrv-sync/src/push/poll_settings.rs` ·
`push/poll_targets.rs` · `push/status_probe.rs` · `push/poll_pass.rs` ·
`crates/mrv-sync/src/supervisor/poll_clock.rs` ·
`crates/mrv-imap/src/folders/status.rs`

## The idea

IDLE watches one folder. Phase 9 kept every other folder current by
syncing all of them every ten minutes. That is a SELECT and a FETCH per
folder, even when nothing happened.

Thunderbird's biff does better. With `mail.imap.use_status_for_biff` on (the
default), `nsImapMailFolder::UpdateStatus` sends `STATUS` and compares the
answer with what it knows. `STATUS Work (MESSAGES UIDNEXT UNSEEN)` costs one
line each way. A new UIDNEXT means new mail. A new HIGHESTMODSEQ (with
CONDSTORE) means flags changed. Other counts than the stored ones mean an
expunge, or a message read on another device. The ported
`test_imapBiff.js` checks that case: one old message read elsewhere and four
new ones end at 7 messages and 4 unread after one check.

The checks are spread out with Thunderbird's jitter
(`nsMsgBiffManager::SetNextBiffTime`): up to 5% of the interval either way,
at least 1 s and at most 30 s. Many accounts then don't all poll at the same
moment. The folder open in the UI is also probed every 2 minutes, and F5
("Check mail now", `key_getNewMessages`) polls every account at once.

## The code

**File:** `crates/mrv-sync/src/push/poll_settings.rs`

```rust
{{#include ../../../../crates/mrv-sync/src/push/poll_settings.rs:poll_settings}}
```

**File:** `crates/mrv-sync/src/push/poll_targets.rs`

```rust
{{#include ../../../../crates/mrv-sync/src/push/poll_targets.rs:folders_to_probe}}
```

**What it does:** every folder Phase 9 syncs, Inbox first, except the one
held in IDLE. A `Visible` tick probes only the open folder.
**Why it's written this way:** Thunderbird checks only the Inbox unless
`check_all_folders_for_new` is on. Here every folder is synced anyway, and a
`STATUS` per folder is cheap, so the option isn't copied.

**File:** `crates/mrv-imap/src/folders/status.rs`

```rust
{{#include ../../../../crates/mrv-imap/src/folders/status.rs:status}}
```

**File:** `crates/mrv-sync/src/push/status_probe.rs`

```rust
{{#include ../../../../crates/mrv-sync/src/push/status_probe.rs:status_changed}}
```

**What it does:** compares one `STATUS` answer with the folder's sync state
and its stored counts.
**Why it's written this way:** without CONDSTORE, the counts are the only
sign of an expunge or a flag changed elsewhere. A failed or never-run sync
always counts as changed, so it is retried.

**File:** `crates/mrv-sync/src/push/poll_pass.rs`

```rust
{{#include ../../../../crates/mrv-sync/src/push/poll_pass.rs:poll_account}}
```

**What it does:** lists the folders again with `reconcile_tree`, probes, and
syncs what changed. The probe writes the counts it got, so the sidebar
updates before the sync ends.
**Why it's written this way:** `refresh_folders` used to send its own
`STATUS` to every folder, which would have doubled the probes and
overwritten the counts the probe compares with. Its listing half is split
out as `reconcile_tree`.

**File:** `crates/mrv-sync/src/supervisor/poll_clock.rs`

```rust
{{#include ../../../../crates/mrv-sync/src/supervisor/poll_clock.rs:jittered}}
```

## Try it

```bash
cargo nextest run -p mrv-sync test_imap_biff poll_ status_changed
```

In the app, press F5: every account's status shows a check.
