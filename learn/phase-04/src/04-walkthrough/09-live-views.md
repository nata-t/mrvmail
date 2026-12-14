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
- `crates/mrv-mailbox/src/live_view/date_group_tests.rs` checks every band on
  both sides of its boundary, the day clocks went forward in March 2026, and
  that the year is the local one (04:30 UTC on 1 January is still December in
  New York).
