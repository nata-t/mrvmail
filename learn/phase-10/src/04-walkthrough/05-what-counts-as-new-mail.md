# What counts as new mail

**In one sentence:** a message notifies when a sync brought it in after the
folder's first sync, it sits in the Inbox or an ordinary folder, it is
unread and not junk, and it is newer than anything already announced there.

**Where it lives:** `crates/mrv-sync/src/folder_sync/mark_new.rs` ·
`crates/mrv-mailbox/src/new_flag.rs` · `crates/mrv-core/src/notify/`

## The idea

Thunderbird keeps a runtime-only `New` flag (`nsMsgMessageFlags::New`):
"arrived since the folder was last looked at". mrvmail sets it on mail an
incremental sync fetches, after IDLE, NOTIFY or a poll reported a change.
It does not set it on a folder's first sync, a UIDVALIDITY refill or an
import, so a fresh account doesn't announce ten years of mail. Opening a
folder clears it.

`MailNotificationManager.sys.mjs` then decides what to announce.
`_getFirstRealFolderWithNewMail` skips every special folder except the
Inbox (Sent, Drafts, Trash, Junk, Archive, Templates) and every virtual
folder. Gmail's All Mail counts as an archive here, or Gmail mail would
notify twice. `_getNewMsgKeysNotNotified` compares each message's `Date`
with the newest one already announced in that folder, so a message never
notifies twice. Thunderbird keeps that date in memory; mrvmail stores it in
`folder_properties` as `notify.newest_notified_at`.

The rules are one pure function with table tests. The core runs it on every
`MessagesIngested`, saves the dates, and joins bursts within 2 s into one
notice.

## The code

**File:** `crates/mrv-sync/src/folder_sync/mark_new.rs`

```rust
{{#include ../../../../crates/mrv-sync/src/folder_sync/mark_new.rs:mark_new}}
```

**File:** `crates/mrv-mailbox/src/new_flag.rs`

```rust
{{#include ../../../../crates/mrv-mailbox/src/new_flag.rs:clear_new}}
```

**File:** `crates/mrv-core/src/notify/new_mail_rules.rs`

```rust
{{#include ../../../../crates/mrv-core/src/notify/new_mail_rules.rs:notifiable_messages}}
```

**Why it's written this way:** a message in two folders (a Gmail label and
the Inbox) is announced once, in the first folder in order, which is always
the Inbox.

**File:** `crates/mrv-core/src/notify/new_mail_load.rs`

```rust
{{#include ../../../../crates/mrv-core/src/notify/new_mail_load.rs:load_input}}
```

**File:** `crates/mrv-core/src/notify/notifier.rs`

```rust
{{#include ../../../../crates/mrv-core/src/notify/notifier.rs:notifier_loop}}
```

## Try it

```bash
cargo nextest run -p mrv-sync mark_new
cargo nextest run -p mrv-core new_mail_rules -E 'binary(new_mail_notifier)'
```
