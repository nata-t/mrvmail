# Core events to queries

**In one sentence:** when the core changes something, it says so with a
`CoreEvent`; the desktop shell forwards it to the webview, and a registry of
rules decides which cached queries to refetch.

**Where it lives:** `apps/desktop/src-tauri/src/events.rs` ·
`apps/desktop/src/shared/core-client/events/` ·
`apps/desktop/src/shared/core-client/query/`

## The idea

The UI caches what it reads from the core with TanStack Query. A cache needs a
rule for when its data is out of date. Web apps usually refetch on a timer or
when the window regains focus. Our data lives in a local database that only
the core writes, so the core knows exactly when something changed. The query
client therefore uses `staleTime: Infinity`: nothing goes stale by itself.

Instead, every write in the core emits an event: `SettingChanged`, and from
Phase 4 `MessagesChanged` and `FolderCountsChanged`. The Tauri shell forwards
each one to the webview. In the webview, a single `CoreEventBridge` listens and
runs the **invalidation rules** registered for that event's kind. Each rule
lives next to the queries it affects, in the feature's own `*.queries.ts`, so
nothing central has to know every feature.

Thunderbird does the same job with listeners. A view registers an
`nsIMsgDBChangeListener` and gets callbacks such as `onHdrFlagsChanged`.
Panorama's `LiveView` has a single listener with `onMessageAdded` and
`onMessageRemoved`. Our events are coarser, "these views changed, refetch
them", because a refetch from SQLite is cheap.

## The code

**File:** `apps/desktop/src-tauri/src/events.rs`

```rust
{{#include ../../../../apps/desktop/src-tauri/src/events.rs:core_event_payload}}
```

**What it does:** mirrors `CoreEvent` in a type that derives
`tauri_specta::Event`, so the bindings get a typed `events.coreEventPayload`.

**Why it's written this way:** `mrv-core` must not depend on Tauri, since the
CLI and tests use it too. The mirror lives in the shell, and the compiler
checks that the `From` conversion covers every variant.

```rust
{{#include ../../../../apps/desktop/src-tauri/src/events.rs:forward_core_events}}
```

**What it does:** subscribes to the core's broadcast channel and sends each
event to the webview.

**Why it's written this way:** if the webview falls behind, the channel drops
old events and reports `Lagged`. Events only say *what to refetch*, and the
database still holds the truth, so a missed event costs a stale view, never
lost data.

**File:** `apps/desktop/src/shared/core-client/events/invalidation-registry.ts`

```ts
{{#include ../../../../apps/desktop/src/shared/core-client/events/invalidation-registry.ts:register_invalidation}}
```

**What it does:** stores rules by event kind. The rule's `event` parameter is
typed from the kind, so a `MessagesChanged` rule sees `view_ids`.

**File:** `apps/desktop/src/shared/core-client/settings/settings.queries.ts`

```ts
{{#include ../../../../apps/desktop/src/shared/core-client/settings/settings.queries.ts:setting_changed_rule}}
```

**What it does:** the first rule. A changed setting refetches only the query for
that exact scope and key.

**File:** `apps/desktop/src/features/message-list/message-list.queries.ts`

```ts
{{#include ../../../../apps/desktop/src/features/message-list/message-list.queries.ts:messages_changed_rule}}
```

**What it does:** when the core says rows changed in some open views, only
those views' windows and counts are refetched. Other lists stay as they are.

**File:** `apps/desktop/src/shared/core-client/query/query-keys.ts`

```ts
{{#include ../../../../apps/desktop/src/shared/core-client/query/query-keys.ts:define_query_keys}}
```

**Why it's written this way:** keys are arrays that start with the feature's
name. A rule can invalidate one query (`settingsKeys.value("app", "ui.theme")`)
or all of a feature's queries (`settingsKeys.all`) without spelling out keys by
hand.

## Try it

```bash
pnpm -C apps/desktop exec vitest run src/shared/core-client/events
```

`invalidation.test.tsx` renders a component that reads `ui.theme`, writes the
setting through the mock transport, and checks that the component shows the
new value after exactly one refetch. A `SettingChanged` for a different key
causes no refetch.
