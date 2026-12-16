# Live views

**In one sentence:** a live view is the core's half of the message list: it
knows which messages belong (a filter), in what order (a key query), and hands
the UI windows of rows.

**Where it lives:** `crates/mrv-mailbox/src/live_view/` · decision 0018

## The idea

Thunderbird's Panorama has a `LiveView` per open list. It builds one SQL
statement from a filter, a sort and a grouping, and streams every matching row
to the front end. mrvmail keeps Panorama's filters and SQL shapes, but never
streams everything: the UI asks for windows by position, and the core keeps
the ordered list of row keys (decision 0018).

## Filters

Each kind of view (one folder, several folders, a tag, unread, starred, a date
range, one conversation) is a `ViewFilter`. It can say which messages belong in
two ways: as a SQL clause over `messages m` for building the list, and as a
plain Rust test on one message for deciding whether newly arrived mail changes
an open view:

```rust,ignore
{{#include ../../../../crates/mrv-mailbox/src/live_view/filter.rs:view_filter}}
```

Two adaptations from Panorama:

- Panorama stores one `folderId` per message. Here a message can live in
  several folders (a Gmail label is one more location), so folder views look in
  `message_locations`, and tag views look in `message_tags`.
- View dates arrive in milliseconds and messages store seconds. Rounding the
  bounds up keeps the half-open range `[start, end)` exact.

## Key queries

The key query lists a view's rows in order and nothing else, so it stays cheap
even for half a million messages:

```rust,ignore
{{#include ../../../../crates/mrv-mailbox/src/live_view/order_query.rs:key_query}}
```

Sorting follows `SelectMessages`, including two tricks for flag columns:

```rust,ignore
{{#include ../../../../crates/mrv-mailbox/src/live_view/order_query.rs:sort_expression}}
```

Threaded mode uses a SQLite rule Panorama relies on too: in a query with
`max(m.date)` and `GROUP BY m.thread_id`, the other columns come from the row
that has the maximum. So each thread is represented by its newest message, and
sorting threads by date puts the most recently active conversation first.

## Date groups

A list grouped by date shows headings: Future, Today, Yesterday, Last 7 days,
Last 14 days, then years. Panorama computes them with a SQL function; here
they're computed in Rust, from the same boundaries:

```rust,ignore
{{#include ../../../../crates/mrv-mailbox/src/live_view/date_group.rs:date_group}}
```

Boundaries are local midnights counted on the calendar. On the day clocks
spring forward, the day has 23 hours, so "24 hours before midnight" lands on the
wrong day. Thunderbird works around that by doing its arithmetic at noon; a
time-zone-aware library makes it unnecessary.

## The view

A `LiveView` holds a filter, the options (sort and grouping), which threads are
open, and the ordered row keys:

```rust,ignore
{{#include ../../../../crates/mrv-mailbox/src/live_view/view.rs:live_view}}
```

A key is a message, a thread or a group heading. Rebuilding runs on a read
connection, so the writer never waits for a list to refresh:

```rust,ignore
{{#include ../../../../crates/mrv-mailbox/src/live_view/keys.rs:compute_keys}}
```

**Threaded views.** An open thread's messages follow its row, oldest first, as
Panorama's `SelectMessagesInGroup` lists them, and only the messages that
match the view (a thread can span folders). One extra query fetches the
messages of every open thread at once. Which threads are open is stored as
"all or none, plus exceptions", so expanding every thread (`*` in Thunderbird)
doesn't need a list of half a million thread IDs.

**Grouped views.** A heading goes before each run of messages with the same
group value, carrying the run's length:

```rust,ignore
{{#include ../../../../crates/mrv-mailbox/src/live_view/keys.rs:with_group_headers}}
```

Within a subject, sender or recipients group, the newest message comes first,
as in Panorama.

## Windows

The UI asks for rows by position: "rows 5,000 to 5,099". The view slices its
keys and fetches exactly those rows. Every message the slice needs, including
the newest message each thread row shows, comes back from one query that
takes the IDs as an array (`rarray`, a SQLite table function), and thread
counts come from one more:

```rust,ignore
{{#include ../../../../crates/mrv-mailbox/src/live_view/window.rs:fetch_window}}
```

That's why a window deep in a half-million-row folder costs the same as the
first one: there's no `OFFSET` for SQLite to scan through. Dates go to the UI
in milliseconds, as JavaScript expects. A thread's counts are for the whole
conversation, across folders.

## Opening from the first rows

On the 500,000-message corpus, ordering the Inbox's 200,000 keys took about
110 ms, and start-up waited for it although the screen shows thirty rows. So
a view sorted by date over folders, without threads or groups, opens from a
prefix: the first 200 keys (two of the list's pages), read along the date
index with `LIMIT`, and a count that reads only the folder index:

```rust,ignore
{{#include ../../../../crates/mrv-mailbox/src/live_view/fast_open.rs:prefix_and_count}}
```

`open_view` stores the prefix and the count and answers at once. The full
order is built in the background 150 ms later, if the view is still open, and
swapped in only if no option changed in the meantime (each change bumps the
view's generation). A window past the prefix that arrives first builds the
order itself:

```rust,ignore
{{#include ../../../../crates/mrv-mailbox/src/live_view/fast_open.rs:open_view}}
```

The wait matters. Without it, a view opened and closed at once (a benchmark
loop, or someone clicking through folders) still ordered 200,000 rows on the
read pool, and the next opens queued behind it: B3 went from 93 to 114 ms.
With it, opening the Inbox takes about 5 ms, and the app's start-up 360 ms.
Decision 0018 records the change to `open_view`'s contract.

## Open views and new mail

The core keeps every open view in a registry, by handle. The UI opens a view,
asks for windows and counts, changes sort, grouping or open threads, and closes
it when the list goes away. At most 64 stay open; opening one more closes the
least recently used, so a forgotten tab can't hold memory forever:

```rust,ignore
{{#include ../../../../crates/mrv-mailbox/src/live_view/registry.rs:live_views}}
```

When mail arrives, every open view whose filter matches one of the new messages
is rebuilt, and the UI is told which views changed. Arrivals within 100 ms are
handled together, so a large import rebuilds each affected view a few times
rather than once per chunk:

```rust,ignore
{{#include ../../../../crates/mrv-mailbox/src/live_view/changes.rs:view_changes}}
```

This is where the `matches` half of each filter earns its keep: deciding
whether a new message touches a view costs a lookup of its folders, tags and
flags, not a query per view.

## Connecting the app

Eight Tauri commands expose the mailbox to the webview: `list_folders`,
`open_view`, `update_view`, `set_thread_expanded`, `set_all_threads_expanded`,
`view_window`, `view_count` and `close_view`. Each is a thin wrapper around the
mailbox service, and `bindings.ts` is generated from them. The desktop
transport now calls them instead of the demo mailbox:

```typescript
{{#include ../../../../apps/desktop/src/shared/core-client/tauri-transport.ts:tauri_transport}}
```

The demo mailbox stays for browser mode, tests and the design preview, and it
learned the same new calls (sort changes and opening threads), so one contract
test suite holds both to the same behavior.

The sidebar shows one root node per account. A root isn't a folder, so its ID
is the account's ID negated, which no folder row can have:

```rust,ignore
{{#include ../../../../crates/mrv-mailbox/src/folders.rs:account_roots}}
```

Listing folders first makes sure "Local Folders" exists, as Thunderbird always
has it, so a new profile opens with an empty Local Folders account.

## How it's tested

- `crates/mrv-mailbox/tests/live_view_sql.rs` ports every clause from
  Thunderbird's `test_liveViewSQL.js` (adapted as above). It also runs each
  clause against real rows and checks it selects exactly the messages
  `matches` accepts.
- `crates/mrv-mailbox/src/live_view/order_query_tests.rs` snapshots the key
  query for all six sorts in all three groupings, and checks each one is valid
  SQL against the real schema.
- `crates/mrv-mailbox/src/live_view/view_tests.rs` seeds six messages in three
  threads across two folders. It checks unthreaded order, threads sorted by
  their newest message, an open thread oldest first, and expand-all with one
  exception (a message in another folder stays out). It also checks date and
  subject headings with their counts, and options changing on rebuild.
- `crates/mrv-mailbox/tests/live_view_window.rs` builds a 10,000-message folder.
  A window from the middle equals the same slice of a full `SELECT`, the last
  window is clamped, and thread rows show exactly their newest message with
  whole-thread counts.
- `crates/mrv-mailbox/tests/live_view.rs` ports Thunderbird's
  `test_liveView.js` on its own ten-message fixture: every `testInitWith*`
  case (counts, unread counts and order), `testSort` (date, subject with its
  accented and hyphenated titles, read and starred both ways) and
  `testEmojiCharacters`. It adds a test that new mail rebuilds only the views
  it matches, in one round for two reports, and one for the 64-view cap.
- `crates/mrv-mailbox/src/live_view/fast_open_tests.rs` seeds 1,000 messages
  over two folders. The prefix and count equal the full order's, both ways and
  over several folders; a fast-opened view's count, first window and a window
  at row 700 equal the full order's; the full order arrives in the
  background; a stale build isn't swapped in; a view closed at once builds
  nothing; threads, other sorts and other filters take the full path.

  ```rust,ignore
  {{#include ../../../../crates/mrv-mailbox/src/live_view/fast_open_tests.rs:fast_open_test}}
  ```
- `crates/mrv-mailbox/tests/folders.rs`: a new profile lists one empty Local
  Folders account (and listing twice doesn't add a second); folders hang below
  their account's root.
- `apps/desktop/src/shared/core-client/transport.contract.test.ts` covers
  updating sort and grouping, opening one thread oldest first, and opening all
  of them.
- `crates/mrv-mailbox/src/live_view/date_group_tests.rs` checks every band on
  both sides of its boundary, the day clocks went forward in March 2026, and
  that the year is the local one (04:30 UTC on 1 January is still December in
  New York).
