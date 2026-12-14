# 0014: Tab drag and drop

- Status: Accepted
- Date: 2026-12-14
- Phase: 3.5

## Context
Tabs reorder by dragging (3.5.3), with Thunderbird's rules from
`TB/mail/base/content/widgets/tabmail-tabs.js`: a tab that can't close can't be
dragged, nothing drops in front of it, and the dropped tab becomes selected.
The same reorder must also work from the keyboard, for accessibility and so
tests can drive it.

Two ways to build the drag:

- **Native HTML5 drag** (`draggable`, `dragstart`, `drop`). Tauri installs its
  own drag-and-drop handler on the webview to produce `DragDropEvent`s (file
  drops from the desktop). Its config docs say that handler must be disabled
  for HTML5 drag and drop to work on Windows. Phase 13 relies on those file
  drops for attachments. HTML5 drag also has no keyboard path, and WebKitGTK
  draws its own drag image.
- **Pointer-based drag with dnd-kit** (`@dnd-kit/core`, `@dnd-kit/sortable`).
  It listens to pointer and keyboard events, never to HTML5 drag events, so
  Tauri's handler can stay on. It has a keyboard sensor (Space to lift, arrows
  to move, Space to drop) and screen-reader announcements.

## Options
1. **dnd-kit**: works the same in WebKitGTK, WebView2 and the Chromium used by
   tests; keyboard reorder built in; leaves Tauri's file-drop handler alone. Costs
   about 20 kB of JavaScript, plus a little glue for Thunderbird's rules.
2. **Native HTML5 drag**: no dependency, but it would need Tauri's drag-drop
   handler switched off (Windows), it has no keyboard reorder, and it behaves
   differently per engine.

## Decision
dnd-kit, horizontal axis only, with the pointer and keyboard sensors. Tabs
whose type can't close are not draggable. The drop index is clamped behind
them by `moveTab` (`tabs.logic.ts`), and the dropped tab is selected.
Dragging tabs between windows is skipped, as the phase plan says.

## Consequences
- Tauri's `dragDropEnabled` stays on, so Phase 13 gets file-drop events for
  attachments without a conflict.
- Keyboard reordering comes for free and is what the tab-bar tests use.
- Other sortable lists later (folders in Phase 18, views in Phase 12) reuse
  the same library.
- Revisit if dnd-kit stops being maintained or its size grows a lot.
