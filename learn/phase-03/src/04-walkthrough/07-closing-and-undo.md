# Closing and undo

**In one sentence:** closing a tab picks the next tab the way Thunderbird
does, and Ctrl+Shift+T brings back the last ten closed tabs where they were.

**Where it lives:** `apps/desktop/src/features/tabs/tabs.logic.ts` ·
`apps/desktop/src/features/tabs/tabs-close.logic.ts` ·
`apps/desktop/src/features/tabs/tabs.store.ts`

## The idea

Which tab should show after you close one? Thunderbird's answer, in
`closeTab` and `updateTabState` in `tabmail.js`, has two parts:

- **Opener.** Opening a tab remembers the tab that was active (the
  *opener*), even when the new tab opens in the background. If you close
  the new tab without having switched tabs in between, you land back on the
  opener. Open a message from the inbox, glance at it, close it: you're back
  in the inbox.
- **Neighbour.** Once you switch tabs, the opener is forgotten. Closing then
  shows the tab that slides into the closed tab's place, or the one before it
  when you closed the last tab.

Closing a tab that isn't active changes nothing about which tab shows. The
first mail tab can't close at all; its type says so through `canClose`.

Every closed tab goes on a list for Ctrl+Shift+T, newest first, ten at most.
Two kinds of tab are left off the list: those closed "without undo", and those
whose type's `persist` says there's nothing worth keeping. Undo restores the
saved state through the type's `restore`, at the tab's old position (or the
end if the strip got shorter), and selects it.

All of this is plain functions from one `TabsState` to the next. The Zustand
store only calls them, which is why every rule above is a unit test.

## The code

**File:** `apps/desktop/src/features/tabs/tabs.logic.ts`

```ts
{{#include ../../../../apps/desktop/src/features/tabs/tabs.logic.ts:open_tab}}
```

**What it does:** appends the tab, records the opener, and respects
`maxTabs`, so a second "open settings" switches to the open one.

**File:** `apps/desktop/src/features/tabs/tabs-close.logic.ts`

```ts
{{#include ../../../../apps/desktop/src/features/tabs/tabs-close.logic.ts:close_tab}}
```

**What it does:** removes the tab, remembers it for undo, and picks the next
active tab: the opener if it's still valid, else the neighbour.

**Why it's written this way:** `openerId` is cleared by every switch and every
close, the same moments Thunderbird resets `mLastTabOpener`. The rule then
stays a single comparison instead of a history of who opened whom.

**File:** `apps/desktop/src/features/tabs/tabs.store.ts`

```ts
{{#include ../../../../apps/desktop/src/features/tabs/tabs.store.ts:tabs_store}}
```

## The tests

`tabs.logic.test.ts` ports Thunderbird's own browser tests to plain function
calls:

- from `browser_closing.js`: back to the opener; to the neighbour once you
  switched; the right neighbour, or the left one for the last tab; the first
  tab never closes;
- from `browser_dragndrop.js`: `test_tab_undo` (two undoes bring tabs back
  at index 2, and a `noUndo` close is skipped), `test_tab_recentlyClosed`
  (only the newest ten are kept) and `test_tab_reorder_tabbar`.

## Try it

```bash
pnpm -C apps/desktop exec vitest run src/features/tabs
```
