# 0018: Live-view windowing with an in-memory key list

- Status: Accepted
- Date: 2026-12-14
- Phase: 4.6

## Context
The message list must open a 500,000-message folder within 100 ms (B3),
switch sort or grouping within 300 ms (B5), and scroll at 60 fps (B4). The UI
never receives big lists (02-architecture): it asks for windows of rows by
offset and limit.

Thunderbird's Panorama `LiveView` (`TB/mailnews/db/panorama/src/LiveView.cpp`)
builds one SQL statement per view (a filter clause from `LiveViewFilters`,
then sort and grouping), counts first, then streams every row to the UI in
chunks (`onSelectedChunk`). The UI keeps the rows it has been sent.

## Options
1. **`LIMIT ? OFFSET ?` per window.** Pros: no state in the core. Cons: a deep
   offset scans and sorts every earlier row, so scrolling to the middle of a
   big folder slows down the deeper it goes. Inserted rows also shift every
   window under the reader.
2. **Stream everything to the UI, as Panorama does.** Pros: simple core. Cons:
   breaks "the UI never receives big lists"; 500,000 rows of JSON across
   Tauri IPC is far over budget.
3. **The core keeps an ordered list of row keys per open view and serves
   windows from it.** One key query gives every row's ID in order (only IDs,
   from covering indexes); a window is one `WHERE id IN (…)` lookup of at most
   a few hundred rows, put back in key order. Pros: any window costs the same;
   sort and grouping changes rerun one key query; change detection rebuilds
   only views whose filter matches new mail. Cons: memory per open view (8
   bytes a row, 4 MB for 500,000) and a cap on open views.

## Decision
Option 3.
- `ViewFilter` ports Panorama's filters. Each one has a SQL clause over
  `messages m` and an in-memory `matches` for change detection. Folder and tag
  filters look up `message_locations` and `message_tags`, because a message can
  live in several folders.
- `key_query` follows `SelectMessages`'s shapes: sort column then `id`;
  threads grouped by `thread_id` ordered by their newest date; read and
  starred sorts on `flags & 1` and `~flags & 4`; subjects with `COLLATE locale`.
- `LiveView { keys: Vec<RowKey> }`, where a `RowKey` is a message, a thread or
  a group header, with expanded threads' messages inserted after their row.
- `LiveViews` holds at most 64 open views and closes the least recently used.
  On `MessagesIngested`, views whose filter matches a new message rebuild and
  emit `MessagesChanged`, coalesced over 100 ms.

## Consequences
- The view protocol is `open_view`, `update_view`, `view_window`,
  `view_count`, `close_view`, plus thread expansion. The UI fetches pages by
  index.
- Date groups are computed in Rust, not with a SQL function as Panorama does.
- Revisit the 64-view cap and per-view memory if Phase 12's saved views make
  many large views common.

## Amendment 2026-12-16 (4.9.5a)
Ordering all 200,000 keys of the Inbox took about 110 ms of start-up, which
kept B2 over budget. An unthreaded view sorted by date over one or more
folders now opens from a prefix: the first 200 keys (`PREFIX_ROWS`, the
list's first two pages, read along `messages_date` with `LIMIT`) and an
index-only count. The full key list is built in the background 150 ms later,
if the view is still open, and swapped in when no option changed meanwhile.

- `open_view` may return before the view's full order exists. `view_count`
  is exact from the start; `view_window` inside the prefix answers at once,
  and a window past it builds the full order first.
- Threaded views, grouped views, other sorts and other filters keep the
  original path.
- Opening the Inbox: about 110 ms → 18 ms in the app; B3 92.9 → 5.5 ms.
