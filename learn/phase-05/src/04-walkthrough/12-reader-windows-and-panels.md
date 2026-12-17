# Reader windows and panels

**In one sentence:** the reader runs in three places (the mail tab's
pane, a message tab, and a window of its own) and carries a slot for
panels beside it; a reader window may call only the reader's commands.

**Where it lives:** `apps/desktop/src-tauri/src/features/windows/`,
`src/app_commands.rs`, `capabilities/` · `apps/desktop/src/app/window-route.ts`,
`reader-window-app.tsx` · `apps/desktop/src/features/reader/reader-window/`,
`side-panel/` · tests in `app_commands_tests.rs`,
`e2e-desktop/reader-window.spec.ts`, `e2e/reader.spec.ts` and
`reader-side-panel.test.tsx`

## Tabs: one message or the conversation

Thunderbird has two commands: open the message (`mailMessageTab`, Enter) and
open its conversation (`key_openConversation`, Ctrl+Shift+O). The message
tab remembers which one it is, and the reader takes a `show` that overrides
the `reading.conversation_view` setting.

## A window of its own

Ctrl+O (`key_openMessage`) asks the core to open a window:

```rust,ignore
{{#include ../../../../apps/desktop/src-tauri/src/features/windows/commands.rs:open_reader_window}}
```

One window per message: asking again focuses it. The window loads the same
page with `?window=reader&message=<id>`, and the page decides what to draw
from the URL:

```ts
{{#include ../../../../apps/desktop/src/app/window-route.ts:window_route}}
```

```tsx
{{#include ../../../../apps/desktop/src/features/reader/reader-window/reader-window.tsx:reader_window}}
```

## Only the reader's commands

A window shows a message from the outside world, so it gets as little as it
needs. Tauri can grant commands per window, but only once the app declares
its commands; from then on every command needs a grant. The list lives in
one file, which `build.rs` includes:

```rust,ignore
{{#include ../../../../apps/desktop/src-tauri/src/app_commands.rs}}
```

`capabilities/default.json` grants all of them to the main window, and
`capabilities/reader-window.json` grants a `reader-*` window only these:
`get_message`, the settings it reads, opening and saving attachments, and
allowing remote content. A test fails if the list, `bindings.ts` and the two
capabilities disagree, and the desktop test calls `list_folders` from a
reader window and gets "not allowed".

## The side-panel slot

```ts
{{#include ../../../../apps/desktop/src/features/reader/side-panel/reader-panels.ts:reader_panel}}
```

Later phases plug in here (the summary in Phase 36, chat in Phase 39), so
the reader never has to know about them. The open panel and its width are
saved in `ui.reader.panel`:

```tsx
{{#include ../../../../apps/desktop/src/features/reader/side-panel/reader-side-panel.tsx:reader_side_panel}}
```

Phase 5's own panel, Details, lays out like the "Page overview" in the
Notion page reference:

```tsx
{{#include ../../../../apps/desktop/src/features/reader/side-panel/details-panel.tsx:details_panel}}
```

![The Details panel beside a message](../images/details-panel.png)

## B6: opening a message in 80 ms

B6 times selecting a message to its body on screen. The open card marks the
moment:

```tsx
{{#include ../../../../apps/desktop/src/features/reader/message-card/use-focused-card.ts:mark_rendered}}
```

The first measurement on the 500k corpus missed badly: a median of 194 ms.
The plan's remedy was a cache of sanitized bodies, but one message alone
rendered in about 46 ms, so sanitizing wasn't the cost. The conversation
view was: the corpus's top threads have 20 unread messages, every unread
card starts open, and each one loaded its own body at once. Each key press
also rebuilt the whole thread.

Four changes brought the median to 28 ms (p95 165 ms):

- The picked body loads alone; the others wait for it, then load only as
  they come near the screen:

  ```ts
  {{#include ../../../../apps/desktop/src/features/reader/message-body/use-near-viewport.ts:use_near_viewport}}
  ```

- Cards waiting for that body don't ask the core for their details yet.
- The thread view stays mounted while the selection moves inside one
  conversation; the picked card opens in place, and if its body is already
  on screen it is marked at once.
- Cards are memoized, so moving the selection re-renders only the two cards
  it touches.

Entering a new 20-message conversation still costs 115–340 ms; that is the
p95.
