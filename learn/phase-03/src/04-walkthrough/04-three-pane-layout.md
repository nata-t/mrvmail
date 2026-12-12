# The three-pane layout

**In one sentence:** `ThreePane` lays out the sidebar, the message list and the
reader with draggable dividers, in three modes, and remembers the sizes the
user chose in pixels.

**Where it lives:** `apps/desktop/src/features/three-pane/`

## The idea

Thunderbird's mail tab has a folder pane, a thread pane and a message pane.
The pref `mail.pane_config.dynamic` picks the layout (`pane-layout.mjs`):
classic puts the message below the list, vertical puts it beside the list, and
wide stretches the list across the window. Splitters (`pane-splitter.mjs`)
resize the panes and store each size in pixels. Which panes are visible is
saved per tab (`restoreState` in `about3Pane.js`), but sizes are global.

We keep two layouts and add Notion Mail's full view. `split-vertical` is
Notion's split view and Thunderbird's vertical layout. `split-horizontal` is
Thunderbird's classic layout. `full` shows the list, or the open message with a
back button, never both. The wide layout is skipped.

`panelsFor(layout, focus)` is a pure function that turns a `PaneLayout` into a
plan: whether the sidebar shows, how list and reader share the space, and
whether to offer "back to list". The component only follows the plan, so every
combination is tested without rendering.

## The code

**File:** `apps/desktop/src/features/three-pane/three-pane.logic.ts`

```ts
{{#include ../../../../apps/desktop/src/features/three-pane/three-pane.logic.ts:panels_for}}
```

**What it does:** maps mode, visibility and focus to the panes to draw.

**File:** `apps/desktop/src/features/three-pane/three-pane.tsx`

```tsx
{{#include ../../../../apps/desktop/src/features/three-pane/three-pane.tsx:three_pane}}
```

**What it does:** an outer group holds the sidebar and the content, and an
inner group splits the content into list and reader.

**Why it's written this way:**

- **Pixel widths on window resize.** The sidebar and the list use
  `groupResizeBehavior="preserve-pixel-size"`, so a wider window widens only
  the reader. That is Thunderbird's `resize-with-window` message pane, and
  what Notion does with its sidebar.
- **The layout effect.** React runs a child's layout effects before its
  parent's. The inner group therefore sizes the list before the outer group
  has given the sidebar its width, which would clamp a saved list width. The
  parent's effect runs last, and puts the saved size back before the first
  paint.

**File:** `apps/desktop/src/features/three-pane/use-pane-sizes.ts`

```ts
{{#include ../../../../apps/desktop/src/features/three-pane/use-pane-sizes.ts:use_pane_sizes}}
```

**What it does:** keeps `ui.panes`, `{ sidebarWidth, listWidth, listHeight }` in
pixels, through `useSetting`. Reports are merged and saved 300 ms after the
last one, or at once when the layout unmounts.

**Why it's written this way:** only changes the user makes are saved
(`useSavedResize` checks `isUserInteraction`). If the window gets too small
for the minimum sizes, the library squeezes the panes, but that squeeze never
replaces the sizes the user chose. This copies Thunderbird, which saves a
splitter's size on `splitter-resized`, not on every layout pass.

**File:** `apps/desktop/src/features/three-pane/pane-actions.ts`

```ts
{{#include ../../../../apps/desktop/src/features/three-pane/pane-actions.ts:pane_actions}}
```

**What it does:** pure transforms that the mail tab applies to its own
`PaneLayout`. F8 runs `toggleReader` from 3.6.

## Try it

```bash
just dev-web
```

Drag the divider between the list and the reader, reload the page, and the
divider is where you left it. Widen the window: only the reader grows.
