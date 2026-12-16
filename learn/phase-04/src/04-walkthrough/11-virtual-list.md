# The virtual list

**In one sentence:** the message list keeps only the rows near the viewport
in the page, so a folder of 200,000 messages scrolls like one of 30.

**Where it lives:** `apps/desktop/src/features/message-list/virtual/` ·
budget B4 (13-performance-budgets)

## Measure first

B4 says the list scrolls at 60 frames a second with no frame over 32 ms. It
was measured before any other list work, so problems would show up while
they were still cheap to fix.

A development build has a measuring page, `?perf=list`: the real message row
over 200,000 made-up messages, with no app around it. Each message is
generated from its position, so the page needs no core:

```typescript
{{#include ../../../../apps/desktop/src/features/message-list/virtual/perf-transport.ts:perf_message}}
```

The app runs in WebKitGTK, which can't report slow frames itself. So the page
counts the time between `requestAnimationFrame` callbacks while it scrolls:

```typescript
{{#include ../../../../apps/desktop/src/features/message-list/virtual/perf-harness.ts:scroll_for}}
```

```typescript
{{#include ../../../../apps/desktop/src/features/message-list/virtual/frame-sampler.logic.ts:summarize_frames}}
```

`just e2e-desktop` starts the real Tauri window through WebdriverIO and
`tauri-driver`, scrolls the page three times for ten seconds, and writes the
median run to `bench/baseline.json`. Playwright can't drive a Tauri window,
which is why this one test uses a different tool.

## What the first measurements found

The first version managed 11.5 frames a second. Two fixes brought it to 60
in Chromium:

- **Date formatters.** Each row built about seven `Intl.DateTimeFormat`
  objects to print its date. Building 210 of them took 19.5 ms, a whole
  frame; reusing them took 0.5 ms. The formatters are now made once:

  ```typescript
  {{#include ../../../../apps/desktop/src/shared/format/relative-time.logic.ts:cached_formatter}}
  ```

- **Memoized rows.** Every frame re-rendered all thirty rows, though only two
  or three were new. Memoized rows draw only the ones coming into view.

In WebKitGTK the list then ran at about 58 frames a second, with one to four
frames of 34 to 46 ms in each ten seconds, and the numbers jumped around from
run to run. The cause turned out to be the laptop, not the list: on battery,
with the "balanced" power profile, the CPU idles at 400 MHz and every frame
waits for it to wake. On mains power with the "performance" profile, every
run held 60 frames a second with no frame over 23 ms. Each attempt is in
`bench/B4-attempts.md`, and the script now records the power state with every
number. Whether B4 must also hold on battery is decided on imported mail.

On imported mail (the 100,000-message benchmark corpus) the real list held
60 frames a second with the "performance" profile, even on battery. With
"balanced" on battery it managed a median of 54, and its first scroll had a
104 ms frame while the CPU woke up. So B4 is judged with the performance
profile, and a second target, B4b, covers battery with a power-saving
profile: a median of at least 50 frames a second and no frame over 66 ms.

To find the 104 ms frame, the perf script now traces every frame: how many
rows came into the page and whether a page of rows arrived from the core.

```typescript
{{#include ../../../../apps/desktop/src/features/message-list/virtual/frame-trace.ts:frame_trace}}
```

The next two runs on battery met B4b (medians of 57 and 58, worst frames of
40 and 52 ms). Every slow frame had mounted the usual three rows, and almost
none coincided with a page arriving: they come from the CPU on battery, not
from work the list could skip.

## Only the visible rows

TanStack Virtual decides which rows exist. Every row is exactly
`--row-height` tall, so a row's position is its index times the height:
nothing is measured, and the virtualizer just does arithmetic. The height is
read from CSS, and read again when the density changes:

```typescript
{{#include ../../../../apps/desktop/src/features/message-list/virtual/use-virtual-rows.ts:use_virtual_rows}}
```

The rows sit in one container that moves as you scroll. Moving one element a
frame, rather than repositioning each row, was one of the B4 fixes:

```typescript
{{#include ../../../../apps/desktop/src/features/message-list/virtual/virtual-rows.tsx:virtual_rows}}
```

## Pages of rows

The core hands out rows in windows (previous chapter). The list asks for them
in pages of 100: every page the visible rows touch, plus the next one, so
rows are usually ready before they scroll into view. Thunderbird's tree view
keeps a similar "tolerance buffer" of rows beyond the edge:

```typescript
{{#include ../../../../apps/desktop/src/features/message-list/virtual/virtual-rows.logic.ts:pages_for}}
```

## The real list

The message list now works this way on every folder. It asks the core how
many rows the view has (`view_count`), then fetches only the pages the
visible rows need. Each page is its own query, so pages arrive independently
and a change in the view refetches just the pages on screen:

```typescript
{{#include ../../../../apps/desktop/src/features/message-list/use-message-window.ts:use_message_window}}
```

A row whose page hasn't arrived yet draws as a skeleton row, the same one the
loading list uses. Rows are memoized and receive callbacks that never change,
so scrolling renders only the rows coming into view:

```typescript
{{#include ../../../../apps/desktop/src/features/message-list/row/list-row.tsx:list_row}}
```

Keyboard selection works on the loaded rows: the visible pages and the buffer
page. Moving the selection scrolls the list to the new row by its position
(`scrollToIndex`), since a row far away isn't in the page to scroll to.

```typescript
{{#include ../../../../apps/desktop/src/features/message-list/selection/use-list-actions.ts:use_list_actions}}
```

## Threads and group headings

In a threaded view each conversation is one row with its message count. Its
chevron asks the core to open the thread; which threads are open belongs to
the view in the core, so the list then refetches the view and the thread's
messages appear below it, set in:

```typescript
{{#include ../../../../apps/desktop/src/features/message-list/use-thread-expansion.ts:use_thread_expansion}}
```

`*` and `\` open and close every thread, as Thunderbird's
`key_expandAllThreads` and `key_collapseAllThreads` do.

"Group by sort" puts a heading before each run of rows with the same value
of the sort column. The core sends a key; the list turns it into words:

```typescript
{{#include ../../../../apps/desktop/src/features/message-list/row/group-label.logic.ts:group_label}}
```

A heading is one more row of the same height, so the virtual list's
arithmetic still holds. The same memoized row draws all four kinds: message,
thread, heading, and a skeleton while its page loads:

```typescript
{{#include ../../../../apps/desktop/src/features/message-list/row/list-row.tsx:list_row}}
```

## Measuring the first paint

When a view's first rows reach the screen, the list leaves a
`performance.mark` named `mrv:first-rows`. The benchmark scripts read it to
time how long a folder takes to open (B1), the same way in every build:

```typescript
{{#include ../../../../apps/desktop/src/features/message-list/use-first-rows-mark.ts:first_rows_mark}}
```

The selected message is kept by its ID in the tab's state, not by its
position, so when new mail arrives and the view refetches, the same message
stays selected even if it moved.

## How it's tested

- `frame-sampler.logic.test.ts`: averages, the worst frame, an empty run, and
  that the sampler records the gaps between callbacks until stopped.
- `virtual-rows.logic.test.ts`: the pages for a range, the buffer page, no
  buffer past the end, a range running past the end, an empty list.
- `use-virtual-rows.test.tsx`: the list is `--row-height` × rows tall, and
  changes when the density does.
- `e2e-desktop/perf/scroll.perf.ts`: the B4 measurement itself.
- `virtual-list.test.tsx` renders the 200,000-row view and checks that fewer
  than 60 rows exist in the page, that scrolling to row 50,000 fetches pages
  500 and 501 and shows that row's subject, and that a page still loading
  draws skeleton rows. jsdom lays nothing out, so the test setup gives the
  list's scroller a window-sized box.

```typescript
{{#include ../../../../apps/desktop/src/features/message-list/virtual/virtual-list.test.tsx:scroll_to_50000}}
```
- `row/thread-rows.test.tsx`: a thread's toggle opens it without selecting
  the row; an open thread's messages are set in; a heading is named, counted
  and not selectable; in a live view, opening a thread asks the core and its
  messages appear.
- `row/group-label.logic.test.ts`: date bands, years, read and starred groups,
  empty values.
- `message-list.commands.test.tsx`: `*` and `\` open and close every thread.
- `message-list.test.tsx`: the selected message stays selected after the
  view refreshes, and `mrv:first-rows` is marked once per view.
