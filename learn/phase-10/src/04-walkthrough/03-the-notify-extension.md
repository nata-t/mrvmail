# The NOTIFY extension

**In one sentence:** with NOTIFY, the idling Inbox connection also hears
about new mail in every other folder, so those folders need no polling.

**Where it lives:** `crates/mrv-imap/src/notify/` ·
`crates/mrv-sync/src/imap_backend/push_notify.rs` ·
`crates/mrv-sync/src/push/notify_hints.rs` ·
`crates/mrv-testkit/src/fake_imap/extensions/notify.rs`

## The idea

IDLE reports changes only in the selected mailbox. NOTIFY (RFC 5465) widens
that. After `NOTIFY SET (selected (…)) (personal (MessageNew
MessageExpunge))`, the server sends `* STATUS Work (MESSAGES 12 UIDNEXT 40
UNSEEN 3)` when a message arrives in `Work`, on the same connection. That
connection is the one already waiting in IDLE.

Thunderbird never needed NOTIFY. It checks the Inbox, and other folders
only when asked to (`check_all_folders_for_new`) or when opened. mrvmail
keeps every folder in sync, so NOTIFY turns most of its polling into push.
Polling stays as a safety net, stretched to 30 minutes while NOTIFY is on.

The server may give up: `* OK [NOTIFICATIONOVERFLOW]` (§5.8) means it stopped
sending events. A `NO` or `BAD` to `NOTIFY SET` means it won't start. In
both cases NOTIFY is off for that connection and the normal interval
returns. A new connection, after a reconnect, tries again.

## The code

**File:** `crates/mrv-imap/src/notify/notify_set.rs`

```rust
{{#include ../../../../crates/mrv-imap/src/notify/notify_set.rs:notify_spec}}
```

```rust
{{#include ../../../../crates/mrv-imap/src/notify/notify_set.rs:notify_set}}
```

**File:** `crates/mrv-sync/src/imap_backend/push_notify.rs`

```rust
{{#include ../../../../crates/mrv-sync/src/imap_backend/push_notify.rs:ensure_notify}}
```

**What it does:** turns NOTIFY on once per connection, right before its
first IDLE.
**Why it's written this way:** the events must arrive on the connection
that waits. NOTIFY on an ordinary pooled connection would put `STATUS`
lines into the middle of some other command's replies.

**File:** `crates/mrv-sync/src/push/notify_hints.rs`

```rust
{{#include ../../../../crates/mrv-sync/src/push/notify_hints.rs:notify_hints}}
```

**What it does:** sorts one IDLE round's events: the watched folder
changed, these other folders changed, or NOTIFY overflowed. The IDLE loop
asks the supervisor to sync the other folders (`SyncCommand::SyncPaths`),
then goes back to IDLE without syncing the Inbox.

**File:** `crates/mrv-testkit/src/fake_imap/extensions/notify.rs`

```rust
{{#include ../../../../crates/mrv-testkit/src/fake_imap/extensions/notify.rs:fake_notify}}
```

**What it does:** gives the fake server NOTIFY. While a session idles with
NOTIFY on, any other mailbox whose message count changes is reported as a
`* STATUS` line. `Notify { refuse: true }` answers `BAD`, to test the
fallback.

## Try it

```bash
cargo nextest run -p mrv-sync -E 'binary(notify_other_folder)'
cargo nextest run -p mrv-sync notify_hints
```
