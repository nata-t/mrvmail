# The IDLE loop

**In one sentence:** one connection per account waits in IDLE on the Inbox,
and each change the server reports is synced within about half a second.

**Where it lives:** `crates/mrv-imap/src/idle/` ·
`crates/mrv-sync/src/imap_backend/push.rs` · `crates/mrv-sync/src/push/` ·
`crates/mrv-sync/src/supervisor/push_task.rs`

## The idea

IMAP IDLE (RFC 2177) turns polling around: the client sends `IDLE`, the
server answers `+ idling`, and from then on it reports changes in the
selected mailbox as they happen (`* 4 EXISTS`, `* 2 EXPUNGE`,
`* 3 FETCH (FLAGS (\Seen))`). The client ends the wait with `DONE` and gets a
tagged `OK`.

Thunderbird does this in `nsImapProtocol::Idle` and `EndIdle`
(`TB/mailnews/imap/src/nsImapProtocol.cpp`). Three of its rules are copied
here. Untagged data may arrive before the `+` and still counts. A tagged
`NO` or `BAD` to `IDLE` means "treat the server as one without IDLE", and the
connection stays usable. Data that arrives after `DONE` still leads to a
sync. Its thread loop also waits `kIdleWaitSeconds` (2 s) with no other work
before it enters IDLE, so a burst of commands doesn't enter and leave IDLE
each time.

One thing Thunderbird doesn't do is renew the IDLE. RFC 2177 §3 lets a
server drop a client that has been idle for 30 minutes, so our loop sends
`DONE` and a new `IDLE` every 29 minutes.

The work is split in three layers. `mrv-imap` knows the protocol: start,
events, done. The IMAP backend runs one *round*: enter IDLE, wait for a
change or the 29 minutes, read 250 ms more so one sync covers a burst, then
`DONE`. The loop in `mrv-sync` knows nothing about IMAP. It asks the
supervisor to sync the Inbox, waits 2 s, and calls `wait_for_changes` again,
so a POP3 or Exchange backend can join later without touching the loop.

## The code

**File:** `crates/mrv-imap/src/idle/idle_session.rs`

```rust
{{#include ../../../../crates/mrv-imap/src/idle/idle_session.rs:idle_start}}
```

**What it does:** queues `IDLE` through imap-next, which reports
`IdleAccepted` on the `+` and `IdleRejected` on a tagged `NO` or `BAD`.
Anything untagged before the `+` waits in `pending`.
**Why it's written this way:** a refusal returns `IdleRejected` without
closing the connection, as `HandleIdleResponses` returns false and
Thunderbird goes on using it.

**File:** `crates/mrv-imap/src/idle/idle_event.rs`

```rust
{{#include ../../../../crates/mrv-imap/src/idle/idle_event.rs:idle_event}}
```

```rust
{{#include ../../../../crates/mrv-imap/src/idle/idle_event.rs:next_event}}
```

**What it does:** turns each untagged response into an event, or returns
`None` when the server stays quiet for `timeout`.
**Why it's written this way:** a line the parser can't read at all, such as
`* XFOO bar`, is dropped by the driver before it gets here. That is the
scenario of the ported `test_imapUnsolicitedXDuringIdle.js`: the
`* 1 EXISTS` after it still leads to the fetch.

**File:** `crates/mrv-imap/src/idle/idle_done.rs`

```rust
{{#include ../../../../crates/mrv-imap/src/idle/idle_done.rs:idle_done}}
```

**What it does:** sends `DONE` and waits for the `OK`: 30 s normally, 5 s
when shutting down. Every event not yet handed out comes back, including
those that arrived after `DONE`.

**File:** `crates/mrv-sync/src/imap_backend/push.rs`

```rust
{{#include ../../../../crates/mrv-sync/src/imap_backend/push.rs:wait_for_changes}}
```

```rust
{{#include ../../../../crates/mrv-sync/src/imap_backend/push.rs:idle_round}}
```

**What it does:** keeps one pooled connection for IDLE between rounds. It
remembers a refusal, and answers `Unsupported` when the server has no IDLE
or allows only one connection.
**Why it's written this way:** the connection is marked with
`hold_for_push`, below. If the loop is cancelled mid-IDLE, the `Lease`
closes the connection instead of handing an idling one back to the pool.

**File:** `crates/mrv-imap/src/connection/pooled.rs`

```rust
{{#include ../../../../crates/mrv-imap/src/connection/pooled.rs:hold_for_push}}
```

**Why it exists:** the pool follows Thunderbird and makes work in a mailbox
wait for a busy connection already in it. The IDLE connection is busy for up
to 29 minutes, so without this mark the Inbox sync it triggers would wait
for it forever.

**File:** `crates/mrv-sync/src/push/idle_loop.rs`

```rust
{{#include ../../../../crates/mrv-sync/src/push/idle_loop.rs:run_idle_loop}}
```

**File:** `crates/mrv-sync/src/push/idle_timing.rs`

```rust
{{#include ../../../../crates/mrv-sync/src/push/idle_timing.rs:idle_timing}}
```

**What it does:** sync, settle 2 s, one round; a change syncs again, and a
full 29-minute round just starts the next one.
**Why it's written this way:** the sync goes through the supervisor
(`SyncCommand::SyncFolder`), so the IDLE loop and the 10-minute pass never
sync the Inbox at the same time.

**File:** `crates/mrv-sync/src/supervisor/push_task.rs`

```rust
{{#include ../../../../crates/mrv-sync/src/supervisor/push_task.rs:ensure_push}}
```

**What it does:** starts the loop when `imap.use_idle` is on and the server
lists IDLE, then reports `ConnectionState::Idle`. Otherwise it reports
`Polling`. A loop that fails starts again after a growing wait.

## Try it

```bash
cargo nextest run -p mrv-imap idle test_imap_unsolicited_x_during_idle
cargo nextest run -p mrv-sync idle_new_mail --no-capture
```

The second test prints how long the ingest took after the fake server
received the message (about 0.5 s).
