# The view contract

**In one sentence:** the message list never asks for "all messages in a
folder"; it opens a *view*, asks for windows of rows, and closes it, so the
same components work on 2,000 demo messages now and on a real mailbox from
Phase 4.

**Where it lives:** `crates/mrv-types/src/views/` ·
`apps/desktop/src/shared/core-client/transport.ts` ·
`apps/desktop/src/shared/core-client/demo/`

## The idea

Thunderbird's new database layer, Panorama, has `LiveView`
(`TB/mailnews/db/panorama/public/nsILiveView.idl`). You create one with an
`initWith…` call that says *which* messages (a folder, several folders, a tag,
unread, starred, a date range, one conversation), set *how* to order them
(`sortColumn`, `sortDescending`, `grouping`), then ask for rows a slice at a
time.

We copy that shape. `ViewSpec` has one variant per `initWith…` call.
`ViewOptions` holds the sort column, the direction and the grouping, with
Panorama's defaults: newest first, not threaded. The UI calls `openView(spec,
options)` and gets a `ViewHandle`. `viewWindow(handle, offset, limit)` returns
a `ViewWindow`: the rows, where they start and how many there are in total.
`closeView` releases it.

Phase 3 has no mail in the database yet, so a **demo source** plays the core's
part. It generates 2,000 messages in 14 folders from a fixed seed, so every run
and every screenshot sees the same mailbox. It filters, sorts and threads them
in memory. In Phase 4.6.7 the transport sends the same calls to Rust instead,
and no component changes.

## The code

**File:** `crates/mrv-types/src/views/view_spec.rs`

```rust
{{#include ../../../../crates/mrv-types/src/views/view_spec.rs:view_spec}}
```

**What it does:** names every kind of view, each linked to the Panorama call it
copies.

**Why it's written this way:** `#[serde(tag = "kind", content = "value")]` makes
TypeScript see a tagged union, `{ kind: "Folder"; value: 3 }` or
`{ kind: "Unread" }`, which a `switch` on `kind` narrows safely.

**File:** `crates/mrv-types/src/views/view_options.rs`

```rust
{{#include ../../../../crates/mrv-types/src/views/view_options.rs:view_options}}
```

**What it does:** mirrors `nsILiveView::SortColumn` and `Grouping` by name.

**File:** `crates/mrv-types/src/views/view_row.rs`

```rust
{{#include ../../../../crates/mrv-types/src/views/view_row.rs:view_row}}
```

**What it does:** a row is a message, a collapsed thread drawn from its newest
message (as Panorama's threaded mode returns), or a group heading.

**Why it's written this way:** rows only travel from the core to the UI, so
they derive `Serialize` but not `Deserialize`. The bindings are also generated
with `disable_serde_phases()`. Without it, specta writes separate read and
write TypeScript types for every struct with an optional field.

**File:** `apps/desktop/src/shared/core-client/demo/demo-view.logic.ts`

```ts
{{#include ../../../../apps/desktop/src/shared/core-client/demo/demo-view.logic.ts:build_view_rows}}
```

**What it does:** filters the demo messages by the spec, sorts them, and either
lists them or collapses each thread into one row.

**Why it's written this way:** it copies Panorama's rules that the UI can see.
Subjects sort without "Re:", unread sorts first on the read column, starred
sorts first on the star column, and a conversation always reads oldest first.
Tests written against the demo then keep passing against the real core.

## Try it

```bash
pnpm -C apps/desktop exec vitest run src/shared/core-client
```

`transport.contract.test.ts` opens the Work inbox, checks that the view's
count matches the folder's count, and checks that a threaded view of the same
folder has fewer rows whose message counts add up to the same total.
