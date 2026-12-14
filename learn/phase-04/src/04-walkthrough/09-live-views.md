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

## How it's tested

- `crates/mrv-mailbox/tests/live_view_sql.rs` ports every clause from
  Thunderbird's `test_liveViewSQL.js` (adapted as above). It also runs each
  clause against real rows and checks it selects exactly the messages
  `matches` accepts.
- `crates/mrv-mailbox/src/live_view/order_query_tests.rs` snapshots the key
  query for all six sorts in all three groupings, and checks each one is valid
  SQL against the real schema.
- `crates/mrv-mailbox/src/live_view/date_group_tests.rs` checks every band on
  both sides of its boundary, the day clocks went forward in March 2026, and
  that the year is the local one (04:30 UTC on 1 January is still December in
  New York).
