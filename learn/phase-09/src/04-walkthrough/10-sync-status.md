# Sync status

**In one sentence:** the supervisor syncs every folder on a schedule and on
request, and the sidebar footer always says what is happening.

**Where it lives:** `crates/mrv-sync/src/supervisor/` ·
`crates/mrv-core/src/sync_status.rs` · `apps/desktop/src/features/sync-status/`

## The idea

Thunderbird's `nsImapIncomingServer` runs a biff timer every
`mail.server.default.check_time` minutes and updates the other folders as
they are opened. Our supervisor does one pass over all of them: the folder
list is refreshed, then each selectable folder goes through `sync_folder`,
Inbox first, then Drafts and Sent, the rest, Junk and Trash last. The pass
runs at start, every `server.check_every_minutes`, and on **Sync now**; a
lost connection ends it and the account shows as offline with backoff,
while a `NO` for one folder is recorded in its sync state and the pass goes
on. At the end `account_synced` queues the body prefetch.

`SyncProgress` events would arrive several hundred times a second during a
50,000-message first sync, so the supervisor wraps its listener in
`ThrottledEvents`: at most ten per second per folder, with the report that
completes a folder always let through.

The footer row is one more sidebar footer row from the Page 1 design
(`Settings`, `Help & support`, `Trash`): a 20px icon, a 14px label, pinned
at the bottom. Its label comes from `summarize`, which ranks the accounts so
the row never overstates: a sync in progress, then a sign-in needed, then
offline, then a folder error, then "Up to date" with the oldest last sync.
The popover lists every account with its state, the folder in progress,
the last sync and error, and **Sync now**.

## The code

**File:** `crates/mrv-sync/src/supervisor/sync_loop.rs`

```rust
{{#include ../../../../crates/mrv-sync/src/supervisor/sync_loop.rs:sync_account}}
```

**File:** `crates/mrv-sync/src/folder_sync/sync_folder.rs`

```rust
{{#include ../../../../crates/mrv-sync/src/folder_sync/sync_folder.rs:sync_folder}}
```

**File:** `crates/mrv-sync/src/supervisor/account_supervisor.rs`

```rust
{{#include ../../../../crates/mrv-sync/src/supervisor/account_supervisor.rs:full_pass}}
```

**File:** `crates/mrv-sync/src/supervisor/progress_throttle.rs`

```rust
{{#include ../../../../crates/mrv-sync/src/supervisor/progress_throttle.rs:throttled_progress}}
```

**File:** `crates/mrv-core/src/sync_status.rs`

```rust
{{#include ../../../../crates/mrv-core/src/sync_status.rs:status_all}}
```

**File:** `apps/desktop/src/features/sync-status/sync-status.logic.ts`

```ts
{{#include ../../../../apps/desktop/src/features/sync-status/sync-status.logic.ts:summarize}}
```

**File:** `apps/desktop/src/features/sync-status/sync-status.tsx`

```tsx
{{#include ../../../../apps/desktop/src/features/sync-status/sync-status.tsx:sync_status}}
```

## Try it

```bash
cargo nextest run -p mrv-sync sync_loop
pnpm -C apps/desktop exec vitest run src/features/sync-status
pnpm -C apps/desktop exec playwright test e2e/sync-status.spec.ts --project=chromium
mrv sync folder 1 INBOX --stats
```
