# Auto-sync

**In one sentence:** while the app sits unused, message bodies download in
Thunderbird's order, inside the limits the account's offline settings set.

**Where it lives:** `crates/mrv-sync/src/prefetch/` · `crates/mrv-core/src/jobs.rs` ·
`apps/desktop/src/features/sync-status/use-user-idle.ts` ·
`apps/desktop/src/features/account-settings/offline-page/`

## The idea

Thunderbird's `nsAutoSyncManager` (`TB/mailnews/imap/src/nsAutoSyncManager.cpp`)
downloads bodies when the app has been idle for `kIdleTimeInSec` (10 s). It
sorts each folder's queue with `nsDefaultAutoSyncMsgStrategy::Sort`: messages
of 60 KB or less first, newest first among them, then the larger ones
smallest first, so most of the mail a person will open is ready soonest.
`GetNextGroupOfMessages` takes the next messages up to `kDefaultGroupSize`
(2 MB), a single bigger message alone; a group that fails is tried
`kGroupRetryCount` (3) times, then skipped. `IsExcluded` drops messages older
than `autosync_max_age_days`, which decision 0028 leaves unlimited.

Here that is a durable job, `sync.prefetch`, one per account, so a half-done
download survives a restart. The webview reports idleness through
`sync_set_user_idle`, and the job also pauses whenever a reader is waiting
for a body (`BodyService::interactive_in_flight`), which is what
`nsAutoSyncManager::Pause` protects. Folders go Inbox, Drafts, Sent, the
rest, then Junk and Trash. Each message goes through the same body service
as an opened message, so the whole-or-partial rule and the events are the
same.

## The code

**File:** `crates/mrv-sync/src/prefetch/strategy.rs`

```rust
{{#include ../../../../crates/mrv-sync/src/prefetch/strategy.rs:sort_candidates}}
```

```rust
{{#include ../../../../crates/mrv-sync/src/prefetch/strategy.rs:is_excluded}}
```

**File:** `crates/mrv-sync/src/prefetch/groups.rs`

```rust
{{#include ../../../../crates/mrv-sync/src/prefetch/groups.rs:next_group}}
```

```rust
{{#include ../../../../crates/mrv-sync/src/prefetch/groups.rs:retry_current}}
```

**File:** `crates/mrv-sync/src/prefetch/prefetch_job.rs`

```rust
{{#include ../../../../crates/mrv-sync/src/prefetch/prefetch_job.rs:allowed}}
```

```rust
{{#include ../../../../crates/mrv-sync/src/prefetch/prefetch_job.rs:run_folder}}
```

**File:** `apps/desktop/src/features/sync-status/use-user-idle.ts`

```ts
{{#include ../../../../apps/desktop/src/features/sync-status/use-user-idle.ts:use_user_idle}}
```

**File:** `apps/desktop/src/features/account-settings/offline-page/offline-page.tsx`

```tsx
{{#include ../../../../apps/desktop/src/features/account-settings/offline-page/offline-page.tsx:offline_page}}
```

**What it does:** `am-offline`'s switch and two limits as settings rows,
saved as they change; the defaults are "keep all" and "any size".

## Try it

```bash
cargo nextest run -p mrv-sync prefetch
pnpm -C apps/desktop exec vitest run src/features/account-settings/offline-page src/features/sync-status
```
