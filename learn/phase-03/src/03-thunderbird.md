# Thunderbird inspiration

Phase 3 copies how Thunderbird's window behaves: tabs, the three panes, the
keyboard and the folder order. Line numbers are from the checkout studied on
2026-12-12. `TB/` means `../thunderbird-desktop/`.

## Files studied

| File | What it taught us |
|---|---|
| `TB/mail/base/content/tabmail.js` | The tab-type contract, opening, closing, undo, moving, saving and restoring tabs |
| `TB/mail/base/content/mailTabs.js` | What a mail tab and a message tab save |
| `TB/mail/base/content/widgets/tabmail-tabs.js` | Drag-to-reorder rules |
| `TB/mail/modules/SessionStoreManager.sys.mjs` | When the session is saved, and what happens to a bad file |
| `TB/mail/modules/ShortcutsManager.sys.mjs` | The shortcut entry shape and `matches()` |
| `TB/mail/base/content/mainKeySet.inc.xhtml` | The default keys |
| `TB/mail/base/content/widgets/pane-layout.mjs`, `pane-splitter.mjs` | Layouts, splitters, which sizes are saved where |
| `TB/mail/base/content/about3Pane.js` | Per-tab pane visibility, the sort menu |
| `TB/mailnews/base/src/nsMsgDBView.cpp` | Next and previous unread |
| `TB/mailnews/db/panorama/src/FolderComparator.cpp` | Special-folder order |
| `TB/mailnews/db/panorama/public/nsILiveView.idl` | View kinds, sort columns and grouping |

## Tabs (`tabmail.js`)

- **Tab types and modes** (doc comment, L279–432). A mode can set `isDefault`,
  `maxTabs`, `shouldSwitchTo`, `persistTab` (returns JSON, or null for "don't
  save this tab") and `restoreTab`. `registerTabType` (L619) ignores a second
  registration of the same name.
- **Opening** (L748). New tabs go at the end. The current tab is remembered as
  the new tab's *opener*, even for background opens.
- **Switching** (`updateCurrentTab`, L1581) forgets the opener.
- **Closing** (L1026). A tab with `canClose` false stays open. A closed tab is
  pushed onto `recentlyClosedTabs` (newest first, at most 10) unless it was
  closed with `noUndo` or its `persistTab` returned null. If the closed tab was
  selected, Thunderbird selects the opener when there was no switch since the
  tab opened. Otherwise it selects the right neighbour, or the left one if the
  closed tab was last.
- **Undo** (L1003) restores the newest entry at `min(idx, tabs.length)` and
  always selects it.
- **Moving** (L1205). `moveTabTo(tab, i)` means "insert before the tab now at
  `i`". It doesn't protect the first tab itself; the drop handler does.
- **Saving** (L1321) returns `{ rev: 0, selectedIndex, tabs: [{ mode, state }] }`.
  `selectedIndex` points into the saved list. **Restoring** (L1386) skips
  entries that fail and selects index 0 when nothing else fits.

`mailTabs.js`: the first mail tab has `canClose = !tab.first` and saves
`{ firstTab, folderURI, folderPaneVisible, messagePaneVisible }`. On restore,
its saved state is applied to the existing first tab instead of opening a
second one. A message tab saves `{ messageURI }`.

`tabmail-tabs.js`: dragging starts only if the tab can close; while dragging,
the drop index skips past tabs that can't close; the dropped tab is selected.
Thunderbird's drag start checks the *selected* tab instead of the dragged one,
which looks like a slip; we check the dragged tab. Middle-click closes a tab
through the normal close path.

## Session store (`SessionStoreManager.sys.mjs`)

- A missing or unreadable session file gives "no saved state", never an error
  (`_loadSessionFile`, L91).
- Nothing is saved until restore has finished (`_restored`), so a failed
  startup can't overwrite the last good session.
- Saves every 5 minutes and on quit.

## Keyboard (`ShortcutsManager.sys.mjs`, `mainKeySet.inc.xhtml`)

`matches(event, context)` (L282) compares the key case-insensitively, requires
Ctrl, Shift, Alt and Meta to match exactly, and filters by context: with no
context only global shortcuts match, and with a context only shortcuts that
list it. Two matches throw an error naming both.

| Keys | Command | Source |
|---|---|---|
| Ctrl+W, Ctrl+F4 | Close tab | `key_close` (W from `utilityOverlay.dtd`), `key_close2` |
| Ctrl+Shift+T | Undo close tab | `key_undoCloseTab` |
| F8 | Toggle message pane | `key_toggleMessagePane` |
| F / B | Next / previous message | `key_nextMsg`, `key_previousMsg` |
| N / P | Next / previous unread | `key_nextUnreadMsg`, `key_previousUnreadMsg` |
| Ctrl+N, Ctrl+M | New message | `key_newMessage2`, `key_newMessage` |
| Alt+1 … Alt+8, Alt+9 | Tab 1–8, last tab | `NUM_SELECT_TAB_MODIFIER` is Alt on Linux |
| Ctrl+K | Quick filter | `key_quickSearchFocus` |

## Panes (`pane-layout.mjs`, `about3Pane.js`)

- `mail.pane_config.dynamic`: 0 classic (reader below the list), 1 wide,
  2 vertical (reader beside the list). A new Thunderbird profile uses 2.
- Splitter **sizes are global**; pane **visibility is per tab**
  (`restoreState`, L6157).
- The sort menu (`sortController`, L6664) offers ascending, descending,
  threaded, unthreaded and grouped by sort; a new column starts ascending.

## Unread navigation (`nsMsgDBView.cpp`)

`NavigateFromPos` (L5019): next-unread scans forward, then wraps to the top,
and finds nothing if the only unread message is the current one.
Previous-unread stops at the top. Next and previous message stop at the ends.

## Folder order (`FolderComparator.cpp`)

Inbox, Drafts, Templates, Sent, Archives, Junk, Trash, virtual folders,
Outbox, then the rest by name, ignoring case and accents. A folder the user
moved by hand (one with an ordinal) sorts before all of these.

## What we copied, simplified and skipped

- **Copied:** the tab-type contract, close and undo rules, drag rules, the
  shortcut matcher and default keys, next-unread wrapping, the folder order,
  the view enums (`SortColumn`, `Grouping`).
- **Simplified:** the session is saved into the `settings` table, debounced
  after each change, instead of a JSON file on a 5-minute timer. Unknown tab
  types are dropped instead of queued until their type registers.
- **Skipped:** the wide layout, tab monitors, dragging tabs between windows,
  jumping to the next folder when no unread message is left (a later phase),
  and the start page.

Thunderbird's own session-store tests are skipped upstream (Bug 1753963). We
port their scenarios anyway: a bad saved session falls back to defaults, and
pane sizes survive a restart.
