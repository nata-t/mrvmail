# Live list updates

**In one sentence:** when new mail lands in the open list, it slides in at
the top, or, if you have scrolled down, the rows you are reading stay
exactly where they are, and the selected message stays selected.

**Where it lives:** `crates/mrv-mailbox/src/live_view/position.rs` ·
`apps/desktop/src/features/message-list/live/` ·
`apps/desktop/src/features/message-list/selection/` ·
`crates/mrv-bench/src/scenarios/new_mail_latency.rs`

## The idea

**The core already rebuilds the view.** Since Phase 4.6.6, a sync that adds
mail rebuilds every open view it touches and emits
`MessagesChanged { view_ids }`. The list then refetches its pages. The
query keys stay the same, so TanStack Query keeps the old rows on screen
until the new ones land. That's why no skeleton flashes.

**Where did my row go?** Rows are positions in the view. If three messages
land above the row at the top of your screen, every row moves down by
three. On each `MessagesChanged` the list records its anchor: the message
in the top row, its index and the scroll offset. Once the refetch has
landed, it looks up that message again: first among the loaded rows, and
if it isn't there, with `view_position`. The core keeps a message → index
map next to each view's row keys, built on the first lookup after the keys
change. `computeScrollAdjust` turns the move into pixels, and the list
scrolls by them in the same frame as the new rows, so nothing visibly jumps.

**At the top it's different.** If the list is scrolled to the top, it stays
there and the new rows animate in. `arrivedAbove` names them: the rows above
the first message the list held before. They fade and slide in with the
motion tokens (`--duration-slow`, `--ease-out`), which drop to 0 ms when
reduced motion is on. Rows are keyed by message (`rowKey`), so React moves
the existing rows instead of redrawing them.

**When did the change land?** A fast transport, like the browser-mode mock,
can answer before React ever renders a "fetching" state. So a change counts
as landed once the view is settled *and* its loaded rows are a different
object from the ones it had when the event arrived.

**The selected message left.** Phase 4.8.5 keeps the selection by message
ID, which covers a message that moved within the view. If another client
moved or deleted it, `reconcileSelection` selects the row that is now at
its old index. That is what Thunderbird does after a delete. This only
happens after live changes; collapsing a thread doesn't move the selection.

**Measuring it (B10).** The bench runs an account supervisor against the
local Dovecot with the Inbox open as a live view. A second connection
APPENDs a message, and the bench times how long until the view is rebuilt
with it. It does this 20 times. On a 50,000-message Inbox the p95 was
1.67 s, inside the 3 s budget. About 0.5 s of that is Dovecot waking the
IDLE client.

The bench also found a bug. Under NOTIFY, Dovecot puts changes it was
holding back into its reply to `NOTIFY SET`, before the IDLE starts. The
client used to drop that reply's untagged data, so mail that arrived
between the last sync and the first IDLE was missed until the next change.
Now `notify_set` returns those events, and the IDLE round ends at once
when they report new mail.

## The code

**File:** `crates/mrv-mailbox/src/live_view/position.rs`

```rust
{{#include ../../../../crates/mrv-mailbox/src/live_view/position.rs:position_of}}
```

**File:** `apps/desktop/src/features/message-list/live/anchor.logic.ts`

```ts
{{#include ../../../../apps/desktop/src/features/message-list/live/anchor.logic.ts:compute_scroll_adjust}}
```

**File:** `apps/desktop/src/features/message-list/live/use-live-window.ts`

```ts
{{#include ../../../../apps/desktop/src/features/message-list/live/use-live-window.ts:use_live_window}}
```

**File:** `apps/desktop/src/features/message-list/live/arrived.logic.ts`

```ts
{{#include ../../../../apps/desktop/src/features/message-list/live/arrived.logic.ts:arrived_above}}
```

**File:** `apps/desktop/src/features/message-list/selection/reconcile.logic.ts`

```ts
{{#include ../../../../apps/desktop/src/features/message-list/selection/reconcile.logic.ts:reconcile_selection}}
```

**File:** `crates/mrv-imap/src/notify/notify_set.rs`

```rust
{{#include ../../../../crates/mrv-imap/src/notify/notify_set.rs:notify_set}}
```

**File:** `crates/mrv-bench/src/scenarios/new_mail_latency.rs`

```rust
{{#include ../../../../crates/mrv-bench/src/scenarios/new_mail_latency.rs:time_one_arrival}}
```

## Try it

```bash
cargo nextest run -p mrv-mailbox view_position
pnpm -C apps/desktop exec vitest run src/features/message-list
pnpm -C apps/desktop exec playwright test e2e/live-updates.spec.ts --project=chromium
just dovecot-up && cargo run -p mrv-bench -- new-mail-latency
```

In browser mode, `just dev-web` and open `/?mail=arrives`. Each F5 ("Check
mail now") then delivers a new message to Work's Inbox.
