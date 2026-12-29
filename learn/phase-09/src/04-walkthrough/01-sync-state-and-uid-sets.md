# Sync state and UID sets

**In one sentence:** every synced folder remembers where it stands, UIDs are
a compact tested type, and a planner picks how the next sync will run.

**Where it lives:** `crates/mrv-store/migrations/0901_folder_sync_state.sql` ·
`crates/mrv-store/src/repos/sync_state/` · `crates/mrv-types/src/uid_set/` ·
`crates/mrv-types/src/sync/` · `crates/mrv-sync/src/backend/` · `crates/mrv-sync/src/folder_sync/strategy.rs`

## The idea

IMAP identifies a message in a folder by a UID that never changes while the
folder's UIDVALIDITY stays the same (RFC 9051 §2.3.1.1). A sync therefore
boils down to three questions: which UIDs do we have, which does the server
have, and which flags changed. Thunderbird keeps the answer to the first
question in `nsImapFlagAndUidState`, two parallel arrays rebuilt on every
SELECT. We keep it in the database: `message_locations` already has one row
per message and folder with its `remote_uid` and `modseq`, so a view over
that table is the cache.

What the table doesn't hold is the folder's own position: the UIDVALIDITY
it was synced under, the UIDNEXT and HIGHESTMODSEQ the last SELECT reported,
and when it last finished. That is the new `folder_sync_state` row. Its
`uid_next` is deliberately kept by the caller when a SELECT omits
`[UIDNEXT]`, the rule from `nsImapMailFolder::UpdateImapMailboxInfo` ("some
servers don't return UIDNEXT on SELECT - don't crunch existing values").

## The code

**File:** `crates/mrv-store/src/repos/sync_state/folder_sync_state_repo.rs`

```rust
{{#include ../../../../crates/mrv-store/src/repos/sync_state/folder_sync_state_repo.rs:folder_sync_state}}
```

**What it does:** one row per folder, every column optional, so "never
synced" and "synced without CONDSTORE" are both representable.
**Why it's written this way:** `upsert_sync_state` writes the whole row and
`record_sync_error` only the error, so a failure never erases the position
the next attempt resumes from.

**File:** `crates/mrv-types/src/uid_set.rs`

```rust
{{#include ../../../../crates/mrv-types/src/uid_set.rs:uid_set}}
```

```rust
{{#include ../../../../crates/mrv-types/src/uid_set.rs:insert_range}}
```

**What it does:** stores UIDs as ascending, disjoint ranges and merges a new
range into the ones it overlaps or touches with two binary searches.
**Why it's written this way:** a folder of 50,000 messages is the single
range `1:50000`, and the normalized form means equal sets compare equal,
which the property test in `tests/prop_uid_set.rs` leans on.

```rust
{{#include ../../../../crates/mrv-types/src/uid_set.rs:difference}}
```

```rust
{{#include ../../../../crates/mrv-types/src/uid_set/chunks.rs:chunks_descending}}
```

**What it does:** the UIDs in one set that another lacks: the server's
`UID SEARCH ALL` minus our `known_uids` is what an interrupted initial sync
still has to fetch, and the other way round is what was expunged.

**File:** `crates/mrv-types/src/uid_set/sequence_set.rs`

```rust
{{#include ../../../../crates/mrv-types/src/uid_set/sequence_set.rs:parse_sequence_set}}
```

**What it does:** reads the wire form `1:5,8,10:12`, in either range order
and with overlaps, into the normalized set; `to_sequence_set` prints it back.
**Why it's written this way:** `*` is refused rather than guessed, because
only the server knows the largest UID; callers build open-ended fetches
(`<highest+1>:*`) as strings.

**File:** `crates/mrv-store/src/repos/sync_state/locations_repo.rs`

```rust
{{#include ../../../../crates/mrv-store/src/repos/sync_state/locations_repo.rs:known_uids}}
```

**What it does:** the folder's UIDs as a set. `flags_by_uid` and
`remove_uids` query one range of a set at a time with `BETWEEN`, so a large
set never hits SQLite's parameter limit.

**File:** `crates/mrv-types/src/sync/select.rs`

```rust
{{#include ../../../../crates/mrv-types/src/sync/select.rs:select_mode}}
```

```rust
{{#include ../../../../crates/mrv-types/src/sync/select.rs:select_info}}
```

**What it does:** the three ways to open a folder and everything a SELECT can
report, including the QRESYNC-only `vanished` and `changed` lists.

**File:** `crates/mrv-sync/src/backend/mail_backend.rs`

```rust
{{#include ../../../../crates/mrv-sync/src/backend/mail_backend.rs:message_methods}}
```

**What it does:** the message half of `MailBackend`. Every method defaults
to `BackendError::Unsupported`, so the IMAP backend adds them one step at a
time and a POP3 backend later simply leaves `select` out.

**File:** `crates/mrv-sync/src/folder_sync/strategy.rs`

```rust
{{#include ../../../../crates/mrv-sync/src/folder_sync/strategy.rs:sync_strategy}}
```

**What it does:** no stored state means an initial sync; otherwise the most
the server, the account switch and the folder allow, in the order QRESYNC,
CONDSTORE, plain (decision 0027).
**Why it's written this way:** QRESYNC needs a MODSEQ to resume from, so a
folder synced before the server gained CONDSTORE takes the CONDSTORE path
once, stores its MODSEQ, and is on QRESYNC from the next sync.

## Try it

```bash
cargo nextest run -p mrv-types uid_set
cargo nextest run -p mrv-store sync_state
cargo nextest run -p mrv-sync strategy
```
