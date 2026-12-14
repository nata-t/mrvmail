# Phase 3: App shell, tabs and navigation

> Part A: Foundations · Previous: [Phase 2](phase-02-design-language.md) · Next: [Phase 4](phase-04-local-store-import.md)

## Goal and visible result

**Goal:** Build the app frame every later phase plugs into: the core-client
pattern (query keys, core events, invalidation), the three-pane mail layout,
typed tabs with session restore, a shortcut registry, the command palette and
the settings shell. Mail data comes from demo fixtures. Tab, pane and theme
state is saved through new core commands `settings_get` and `settings_set`.

**Visible result:** Run `just dev`. The window shows a tab bar and a mail tab
with a sidebar of demo accounts and folders, a message list and a reader
placeholder.

- Drag the pane dividers. Press F8 to hide the reader.
- Press Enter on a message to open it in a new tab. Drag tabs to reorder them,
  and middle-click one to close it. Ctrl+Shift+T brings it back.
- Ctrl+K opens the command palette. `?` opens the shortcut sheet. Ctrl+, opens
  the settings tab. Switch to dark theme there.
- Quit and start again. The tabs, the selected tab, the pane sizes and the
  theme all come back.

## Pre-phase checklist

- [x] Phase 2 is marked done in `plan/README.md`.
- [x] `design/references/catalog.md` has entries for `app-frame`, `sidebar`, `sidebar-item`, `inbox-list`, `inbox-row`, `list-header`, `reader-split`, `command-palette`, `settings-modal`. `tab-bar` and `keyboard-shortcuts-sheet` may be `missing-reference`; follow the nearest surface and tell the user.
- [x] **Design-first:** run `python3 .claude/skills/mrvmail/scripts/design.py refs 3` and open every Figma frame (Figma tools; `design.py figma <label>` gives fileKey/nodeId) and screenshot it lists. Build from those references, never from memory (rules §6). *Done from the Figma exports (`figma-values.md`, `figma-export/`) and the screenshots, with no new Figma calls (monthly call budget).*
- [x] **User decision:** Ctrl+K opens the command palette. Thunderbird uses Ctrl+K to focus the quick filter (`key_quickSearchFocus`). Confirm the palette gets Ctrl+K; the quick filter (Phase 15.7) then uses Ctrl+Shift+K.
- [x] Read every file in "Thunderbird reference files" below.
- [x] Open every design surface listed in "Notion Mail design reference" in `design/references/catalog.md`.

## Thunderbird reference files

| Path | What to study | Copy / Simplify / Skip |
|---|---|---|
| `TB/mail/base/content/tabmail.js` | The doc comment above `MozTabmail` (tab types, modes, `persistTab`/`restoreTab`, `maxTabs`), `registerTabType`, `openTab`, `closeTab` (opener selection, `recentlyClosedTabs` capped at 10), `undoCloseTab`, `moveTabTo`, `persistTabs` (`rev`, `selectedIndex`), `restoreTabs` | **Copy** the tab-type contract and close/undo rules. **Skip** tab monitors and XUL panels |
| `TB/mail/base/content/mailTabs.js` | `mail3PaneTab` (`isDefault`, `canClose = !tab.first`, `persistTab` saves `folderURI`, `folderPaneVisible`, `messagePaneVisible`), `mailMessageTab` | **Copy** what a mail tab persists |
| `TB/mail/base/content/widgets/tabmail-tabs.js` | Drag start refuses tabs that can't close; drop indicator | **Copy** the rule; **Skip** dragging tabs between windows |
| `TB/mail/modules/SessionStoreManager.sys.mjs` | `_loadSessionFile` (a bad file means "no state", never a crash), `_saveState`, periodic save, save on quit | **Simplify**: save on every change (debounced) into `settings`, not a JSON file |
| `TB/mail/modules/ShortcutsManager.sys.mjs` | `shortcuts[]` entries (`id`, `key`, per-platform `modifiers`, `context`), `matches()` (exact modifier match, context filter, throws when two shortcuts match) | **Copy** the data shape and the matcher |
| `TB/mail/base/content/mainKeySet.inc.xhtml` | The default keys (`key_close`, `key_undoCloseTab`, `key_toggleMessagePane`, `key_nextMsg`, `key_nextUnreadMsg`, `NUM_SELECT_TAB_MODIFIER` = Alt on GNOME); letters come from `TB/mail/locales/en-US/chrome/messenger/messenger.dtd`, except `closeCmd.key` (W) in `TB/mail/locales/en-US/chrome/communicator/utilityOverlay.dtd` | **Copy** as the starting keymap |
| `TB/mail/base/content/about3Pane.js` | `restoreState` (per-tab pane visibility), `folderPane`, `threadPane`, `sortController` commands | **Copy** the behaviors |
| `TB/mail/base/content/widgets/pane-layout.mjs`, `widgets/pane-splitter.mjs` | `paneLayout`: `mail.pane_config.dynamic` layouts (default 2, vertical, in `all-thunderbird.js`), splitter sizes stored globally | **Copy** the behaviors; **Skip** the wide layout |
| `TB/mail/base/content/mailCommon.js`, `TB/mailnews/base/src/nsMsgDBView.cpp` | `_navigate` and `NavigateFromPos` (L5019): next-unread wraps, previous-unread doesn't | **Copy**; **Skip** jumping to the next folder (`msgViewNavigation.js`) for now |
| `TB/mailnews/db/panorama/src/FolderComparator.cpp` | Special-folder order: Inbox, Drafts, Templates, Sent, Archives, Junk, Trash, Virtual, Outbox, then by name | **Copy** for the folder tree |

**Thunderbird tests to port:**

- `TB/mail/test/browser/tabmail/browser_closing.js`: closing returns to the opener only if you didn't switch away; closing the last of several message tabs selects its neighbor.
- `TB/mail/test/browser/tabmail/browser_dragndrop.js`: `test_tab_reorder_tabbar`, `test_tab_undo`, `test_tab_recentlyClosed`.
- `TB/mail/test/browser/session-store/browser_sessionStore.js`: `test_bad_session_file_simple`, `test_message_pane_width_persistence`, `test_message_pane_height_persistence`. All three are `.skip()` upstream (Bug 1753963); port the scenarios anyway.
- `TB/mailnews/db/panorama/test/xpcshell/test_sort.js`: `testSpecialFolders`.

## Notion Mail design reference

| Surface | Used in steps | Notes |
|---|---|---|
| `app-frame` | 3.2.1 | Title bar area, outer padding, pane arrangement |
| `reader-split` | 3.2.2, 3.2.4 | Split view and full view; divider hover and drag states |
| `sidebar`, `sidebar-section`, `sidebar-item` | 3.3.1–3.3.3 | Default, hover, selected, collapsed section, unread count |
| `inbox-list`, `inbox-row`, `list-header` | 3.4.1–3.4.3 | Unread and read rows, selected row, sort menu |
| `thread-view` | 3.4.5 | Subject header only (body comes in Phase 5) |
| `tab-bar` | 3.5.3 | Active, inactive, hover, dragging, overflow |
| `command-palette` | 3.6.5 | Groups, items with shortcut, empty results |
| `keyboard-shortcuts-sheet` | 3.6.6 | Grouped list with key hints |
| `tooltip`, `dropdown-menu` | 3.4.3, 3.6.7 | Shortcut hint slot, sort menu |
| `settings-modal`, `settings-row` | 3.7.1–3.7.3 | Navigation, content area, a few rows on Appearance |
| `empty-state`, `loading-state`, `error-state` | 3.3.5, 3.4.5, 3.7.1 | No folder, no message selected, empty settings pages |

**Library entries** (from `design/references/usage-map.md`; `design.py refs 3` lists the exact Figma entries):
every icon comes from **U1** icons (Notion Icons); this phase also builds from **U2** illustrations (Notion Club, Office Club); **U3** delivery and payment illustrations (Ecommerce Club); **U4** sidebar chrome (Page 1, Page 2, Notion, Homepage); **U5** document layout (Page 1, Page 2, Wikis); **U9** option cards and security settings (Pricing, Enterprise); **U10** forms (Contact Sales); **U11** security visuals (Enterprise); **U14** help lists (Guides); **U17** wallpapers (Notion Wallpapers).
Each UI file records the entries it used in its `// design-ref:` line.

## Data model changes

`crates/mrv-store/migrations/0301_settings.sql`, as in 06-data-model:

```sql
CREATE TABLE settings (scope TEXT NOT NULL, key TEXT NOT NULL, value TEXT NOT NULL,  -- JSON
  PRIMARY KEY(scope, key));                            -- scope: 'app' | 'account:<id>' | 'identity:<id>'
```

Keys written in this phase (scope `app`): `ui.tabs`, `ui.panes` (`{ sidebarWidth, listWidth, listHeight }` in pixels), `ui.sidebar`,
`ui.theme`.

## Sub-phases and steps

### 3.1 The core-client and mock transport

**Outcome:** Settings round-trip through the core. The `Transport` covers
settings, core events and the view contract that Phase 4 implements. Query
keys, `useCoreEvent` and invalidation rules form the pattern every later
feature follows.

- [x] **3.1.1 Add the settings table and repository.**
  - Add `0301_settings.sql` and register it in `src/db/migrate.rs`.
  - `crates/mrv-store/src/repos/settings/scope.rs`: `enum SettingScope { App, Account(AccountId) }` with `fn as_db_key(&self) -> String` (`app`, `account:<id>`). `Identity` arrives in 6.1.
  - `crates/mrv-store/src/repos/settings/settings_repo.rs`: `get_setting(conn, &SettingScope, key) -> Result<Option<String>, StoreError>`, `set_setting(conn, scope, key, json)` (upsert), `delete_setting`.
  - `Store::with_conn(|c| …)` wraps the Phase 1 mutex. Keep `TODO(phase-4.1.2)`.

  **Check:** `cargo nextest run -p mrv-store settings` (upsert, missing key, two scopes).
- [x] **3.1.2 Add `SettingsService` to `mrv-core`.**
  - `crates/mrv-core/src/settings/key.rs`: `SettingKey::parse(&str)` accepts `^[a-z][a-z0-9_]*(\.[a-z0-9_]+)*$`, at most 128 bytes.
  - `crates/mrv-core/src/settings/service.rs`: `get(&self, scope, key) -> Result<Option<serde_json::Value>, CoreError>` and `set(&self, scope, key, value)`. `set` rejects values over 256 KiB and emits `CoreEvent::SettingChanged { scope, key }`.
  - `Core::settings() -> &SettingsService`.

  **Check:** `crates/mrv-core/tests/settings.rs`: set, get, invalid key, oversize value, event emitted.
- [x] **3.1.3 Expose settings commands and forward core events.**
  - `src-tauri/src/error.rs`: `CommandError { kind: CommandErrorKind, message: String }` (serde, specta), built from `CoreError`.
  - `src-tauri/src/features/settings/commands.rs`: `settings_get(scope, key)` and `settings_set(scope, key, value)`, each under 15 lines.
  - `src-tauri/src/events.rs`: `CoreEventPayload` (`#[serde(tag = "kind")]`, `tauri_specta::Event`) mirrors `CoreEvent`. A task reads `core.events()` and emits each event to the webview.

  **Check:** `just bindings` writes `settingsGet`, `settingsSet` and the `CoreEventPayload` type.
- [x] **3.1.4 Define the view contract in `mrv-types`.** Phase 4 implements it;
  defining it now means demo fixtures are typed by the real bindings.
  - `crates/mrv-types/src/views/view_spec.rs`: `enum ViewSpec { Folder(FolderId), Folders(Vec<FolderId>), Tag(String), Unread, Flagged, DateRange { start, end }, Thread(ThreadId) }`, one variant per `LiveView::InitWith*` in `TB/mailnews/db/panorama/src/LiveView.cpp`.
  - `view_options.rs`: `ViewOptions { sort: SortColumn, descending: bool, grouping: Grouping }`. `SortColumn` and `Grouping` copy the enums in `TB/mailnews/db/panorama/public/nsILiveView.idl`.
  - `view_row.rs`: `ViewHandle(u32)`; `enum ViewRow { Message(MessageRow), Thread(ThreadRow), GroupHeader(GroupHeaderRow) }`; `ViewWindow { offset: u32, rows: Vec<ViewRow>, total: u32 }`.
  - `folder_node.rs`: `FolderNode { id, account_id, parent_id, name, flags, total_count, unread_count, children }`.
  - Add `CoreEvent::MessagesChanged { view_ids }` and `CoreEvent::FolderCountsChanged { folder_ids }`, with a comment that live views emit them from 4.6.
  - Export the types with `tauri_specta::Builder::typ::<T>()`.

  **Check:** `cargo nextest run -p mrv-types views` (insta JSON snapshots) and `just bindings`.
- [x] **3.1.5 Grow the `Transport`.**
  - `shared/core-client/transport.ts` adds `settingsGet`, `settingsSet`, `onEvent(listener) => Unsubscribe`, `listFolders`, `openView`, `viewWindow`, `viewCount`, `closeView`.
  - `shared/core-client/demo/demo-mail.fixtures.ts`: 2 accounts, 14 folders, 2,000 messages generated from a fixed seed, with threads, typed with the bindings.
  - `demo/demo-mail-source.ts` serves folders and views from those fixtures. `demo/demo-view.logic.ts` sorts and threads in memory for `Unthreaded` and `Threaded`.
  - `tauri-transport.ts` sends settings and events to the core and view calls to the demo source, marked `TODO(phase-4.6.7)`.
  - `mock-transport.ts` uses the demo source, keeps settings in a `Map` mirrored to `localStorage` in browser mode, and has `emit(event)` for tests.
  - `core-error.ts`: the `CoreError` union and `toCoreError(unknown)`.

  **Check:** `shared/core-client/transport.contract.test.ts` runs one suite against `MockTransport`.
- [x] **3.1.6 Add query keys, the event hook and invalidation rules.**
  - `shared/core-client/query/query-keys.ts`: `defineQueryKeys("settings", { value: (scope, key) => [...] })` returns typed key builders.
  - `query/query-client.ts`: `createQueryClient()` with `staleTime: Infinity`, because core events, not timers, mark data stale.
  - `events/use-core-event.ts`: `useCoreEvent(kind, handler)`.
  - `events/invalidation-registry.ts`: `registerInvalidation(kind, (event, queryClient) => void)`. Features register their rules in their own `*.queries.ts`.
  - `events/core-event-bridge.tsx`: mounted once in `app/providers.tsx`. It subscribes to `transport.onEvent` and runs the matching rules.
  - First rule: `SettingChanged` invalidates `settingsKeys.value(scope, key)`.

  **Check:** a test emits `SettingChanged` through `MockTransport` and sees the query refetch.
- [x] **3.1.7 Add `useSetting`.** `shared/core-client/settings/use-setting.ts`:
  `useSetting(key, schema, fallback)` returns `[value, setValue]`. It parses
  with zod, and a stored value that fails parsing gives the fallback plus a
  warning, never a crash (`test_bad_session_file_simple`). `setValue` updates
  the cache first, then calls `settingsSet`. **Check:** `use-setting.test.tsx`
  (valid, invalid, missing, optimistic write).
- [x] **3.1.8 Commit.** `feat(core-client): settings commands, core events and view contract`.

### 3.2 Layout and resizable panes

**Outcome:** The window has its frame, and the mail layout has three
resizable panes whose sizes survive restarts.

- [x] **3.2.1 Create `features/app-shell/`** in the standard feature layout.
  `app-shell.tsx` renders the title-bar area, the tab bar slot and the tab
  host slot. `app/app.tsx` renders `<AppShell/>`; the Phase 1 status card moves
  to the About settings page in 3.7.5. **Check:** component test renders both
  slots. **Design refs:** `app-frame`.
- [x] **3.2.2 Create `features/three-pane/`.**
  - `three-pane.tsx` uses the shadcn `ResizablePanelGroup` with three panels (sidebar, list, reader) and slots for each.
  - `three-pane.logic.ts`: `panelsFor(layout: PaneLayout)`. `PaneLayout = { mode: "split-vertical" | "split-horizontal" | "full", sidebarVisible, readerVisible }`.
    - `split-vertical` is Notion's split view and Thunderbird's vertical layout.
    - `split-horizontal` puts the reader below the list, like Thunderbird's classic layout.
    - `full` shows the list, or the reader with a back button, never both.
    - Skip Thunderbird's "wide" layout.

  **Check:** `three-pane.logic.test.ts` covers each mode with each pane hidden.
  **Design refs:** `reader-split`, `app-frame`.
- [x] **3.2.3 Persist pane sizes.** `three-pane/use-pane-sizes.ts` reads and
  writes `ui.panes` (`{ sidebarWidth, listWidth, listHeight }`, in pixels,
  `null` for the default) through `useSetting`, debounced 300 ms after a
  layout change the user made (`onLayoutChanged` with `isUserInteraction`), as
  Thunderbird saves on `splitter-resized`. Minimum sizes come from
  `--sidebar-width`, `--list-min-width`, `--reader-min-width` and
  `--pane-min-height`; react-resizable-panels 4 takes pixel sizes directly.
  **Check:** a test moves a
  divider, remounts, and gets the same sizes (ported
  `test_message_pane_width_persistence` and `…_height_persistence`).
- [x] **3.2.4 Add pane toggles.** `three-pane/pane-actions.ts` exports
  `toggleSidebar`, `toggleReader` and `cycleLayoutMode`. Visibility is per mail
  tab (`restoreState` in `about3Pane.js`); sizes are global. Keys are bound in
  3.6.4. **Check:** a component test hides and shows the reader.
  **Design refs:** `reader-split`.
- [x] **3.2.5 Commit.** `feat(app-shell): window frame and resizable three-pane layout`.

### 3.3 Sidebar with demo data

**Outcome:** The sidebar lists demo accounts and folders in Thunderbird's
order, with counts, selection and keyboard navigation.

- [x] **3.3.1 Create `features/sidebar/`.** `sidebar.tsx` stacks one
  `sidebar-section/` per account. Collapsed sections are saved in
  `ui.sidebar.collapsed`. **Check:** a test collapses a section and remounts.
  **Design refs:** `sidebar`, `sidebar-section`.
- [x] **3.3.2 Create `features/folder-tree/`.**
  - `folder-tree.queries.ts`: `folderKeys.all`, plus an invalidation rule on `FolderCountsChanged`.
  - `folder-tree.logic.ts`:
    - `sortFolders` uses the special-folder order from `FolderComparator.cpp`, with flag bits from `nsMsgFolderFlags.idl`;
    - `flattenVisible(tree, expanded)`.
  - `folder-row/folder-row.tsx`: an icon chosen by special flag, the name, an unread `count-badge`, and hover and selected states.

  **Check:** `folder-tree.logic.test.ts` ports `testSpecialFolders`.
  **Design refs:** `sidebar-item`.
- [x] **3.3.3 Add tree keyboard navigation.** `folder-tree/tree-keyboard.logic.ts`
  (Up/Down move, Right expands or enters, Left collapses or goes to the parent,
  Home/End) and `use-tree-keyboard.ts` with a roving `tabindex` and
  `role="tree"`/`treeitem`. **Check:** logic tests plus a jsx-a11y-clean
  component test. **Design refs:** `sidebar-item`.
- [x] **3.3.4 Selecting a folder updates the mail tab.** The mail tab state
  (`MailTabState` in `three-pane`: `{ folderId, sidebarVisible, readerVisible,
  first }`) holds `folderId`; selecting a row calls `updateTabState`. Until the
  tab store exists (3.5.2), `app/mail-workspace.tsx` keeps that state with an
  `updateTabState` of the same shape. A new tab starts on the first account's
  Inbox. **Check:** `app/mail-workspace.test.tsx` selects "Archives" and the
  list pane is given "Archives" (its header shows it from 3.4.3).
- [x] **3.3.5 Add loading and error states** with `list-skeleton` and
  `error-state` (retry calls `refetch`). **Check:** a MockTransport that fails
  once shows the error, then the tree after retry. **Design refs:**
  `loading-state`, `error-state`.
- [x] **3.3.6 Commit.** `feat(sidebar): folder tree on demo data`.

### 3.4 Message list and reader placeholders

**Outcome:** The list shows demo messages through the view contract, with
sort, threading, selection and a reader placeholder. Swapping the transport in
Phase 4 changes no component.

- [x] **3.4.1 Create `features/message-list/`.**
  - `message-list.queries.ts`: `messageListKeys.window(handle, page)`, `.count(handle)`. An invalidation rule on `MessagesChanged { view_ids }` invalidates the windows and counts of those handles.
  - `use-message-view.ts` calls `openView` on mount and `closeView` on unmount, and reopens when the spec or `ViewOptions` change. It is an effect, not a query: a view opened after the list let go of it (StrictMode's double mount) is closed at once.
  - `message-list.tsx` renders the first window (200 rows) without virtualization. Mark it `TODO(phase-4.8.3)`.

  **Check:** a test emits `MessagesChanged` for the open handle and the rows refetch.
  **Design refs:** `inbox-list`.
- [x] **3.4.2 Add `row/message-row.tsx`.** One line, as in Notion Mail: the
  sender, subject, snippet and time, plus `unread-dot`, an attachment icon and
  the thread count for `ThreadRow`. The sender turns bold when unread. No
  `sender-avatar` (Notion Mail's list has none; it serves the message header). Time format lives in
  `row/relative-time.logic.ts` (today: time; this year: day and month; older:
  full date). **Check:** row tests per state; `relative-time.logic.test.ts`
  with a fixed clock. **Design refs:** `inbox-row`.
- [x] **3.4.3 Add `list-header/`.** It shows the folder name, count and a sort
  menu: Date, Subject, Sender, Recipients, Read, Starred; ascending or
  descending; Unthreaded or Threaded. These are the columns of
  `sortController` in `about3Pane.js`. Grouping by sort comes in 4.6. **Check:**
  choosing "Subject" reopens the view and the first row changes. **Design
  refs:** `list-header`, `dropdown-menu`.
- [x] **3.4.4 Add selection logic.**
  - `selection/selection.logic.ts`: `selectNext`, `selectPrevious`, `selectNextUnread` and `selectPreviousUnread`. Next and previous stop at the ends. `selectNextUnread` wraps to the top and returns nothing when the only unread message is the current one; `selectPreviousUnread` stops at the top. This is `nextUnreadMessage` and `previousUnreadMessage` in `nsMsgDBView::NavigateFromPos`.
  - `selection/use-selection.ts` keeps the selected `MessageId` in the mail tab state.
  - Multi-select is Phase 11.

  **Check:** `selection.logic.test.ts`.
- [x] **3.4.5 Create `features/reader/` as a placeholder.** `reader.tsx` shows
  the subject, sender and date of the selected row in the `thread-view` header
  style, and an `empty-state` ("No message selected") otherwise. The body area
  is a skeleton marked `TODO(phase-5.3.6)`. **Check:** component test for both
  states. **Design refs:** `thread-view`, `empty-state`.
- [x] **3.4.6 Commit.** `feat(message-list): list and reader placeholders on the view contract`.

### 3.5 Tab system

**Outcome:** Typed tabs open, close, reorder, undo-close and survive restarts.
The design preview is a dev-only tab.

- [x] **3.5.1 Add the tab-type registry.** `features/tabs/tab-registry.ts`:
  `registerTabType(def: TabTypeDefinition<S>)`.
  - The definition has `type`, `maxTabs?`, `canClose(state)`, `title(state)`, `icon`, `render(props)`, `persist(state): S | null` and `restore(raw: unknown): S | null` (zod).
  - Registering the same type twice is ignored, as in `registerTabType`.

  **Check:** `tab-registry.test.ts`.
- [x] **3.5.2 Add tab logic and the store.** `features/tabs/tabs.logic.ts` holds pure functions; `tabs.store.ts` (Zustand) only calls them.
  - `openTab(type, state, { background })`. When `maxTabs` is reached, switch to the existing tab instead.
  - `closeTab(id, { noUndo })` respects `canClose` and pushes `{ tab, index }` onto `recentlyClosed` (newest first, max 10). Tabs closed with `noUndo`, and tabs whose `persist` returns null, are not pushed.
    - It selects the opener if the user hasn't switched tabs since opening. Any switch clears the opener.
    - Otherwise it selects the tab now at the closed index, or the previous one.
    - Closing a tab that isn't selected leaves the selection alone.
  - `undoCloseTab()` restores the newest entry at `min(index, tabs.length)` and selects it.
  - `moveTab(id, toIndex)`: the first mail tab stays at index 0.
  - `switchTo(id)`, `updateTabState(id, patch)`.

  **Check:** `tabs.logic.test.ts` ports the three `browser_closing.js` scenarios and `test_tab_undo`.
- [x] **3.5.3 Build `tab-bar/`.**
  - `tab-bar.tsx` and `tab-item.tsx`: icon, title, close button on hover. The tab strip scrolls when it overflows.
  - Middle-click closes a tab (`onAuxClick`, `button === 1`).
  - Drag to reorder with `@dnd-kit/sortable` on the horizontal axis. Tabs that can't close can't be dragged, nothing drops in front of them, and the dropped tab becomes selected (`tabmail-tabs.js`).
  - Write decision `plan/decisions/0014-tab-drag-and-drop.md`: dnd-kit versus native HTML5 drag on WebKitGTK.

  **Check:** component tests for middle-click and keyboard reorder (dnd-kit keyboard sensor), ported from `test_tab_reorder_tabbar`.
  **Design refs:** `tab-bar`, `tooltip`.
- [x] **3.5.4 Build `tab-host.tsx`.** It renders every open tab. Inactive tabs
  get `hidden` so they keep their state, like Thunderbird's per-tab panels.
  Focus returns to the last focused element of a tab when you switch back
  (`rememberLastActiveElement`). **Check:** scroll position in a mail tab
  survives a tab switch.
- [x] **3.5.5 Register the tab types.** `app/tab-types.ts` registers each
  feature's exported definition:
  - `mail` (from `three-pane`): state `{ folderId, folderName, messageId, sidebarVisible, readerVisible, first }`, as `mail3PaneTab` persists (`folderName` titles the tab; `messageId` is kept in the tab but not persisted). The default type; the first one can't close.
  - `message` (from `reader`): state `{ message }`, the row it was opened from, so the tab can title and show itself until Phase 5 loads messages by id.
  - `compose` (`features/composer/`) and `search` (`features/search/`): placeholders that show an `empty-state` naming Phase 13 and Phase 15.
  - `settings`: `maxTabs: 1`, defined in 3.7.1.
  - `design-preview`: `maxTabs: 1`, registered only when `import.meta.env.DEV`. Delete the `?view=design-preview` route and the Phase 2 dev button. The visual and overlay tests open `preview.html`, a dev-only page with the preview alone (Vite builds only `index.html`).

  **Check:** `app/tab-types.test.ts`; `just dev-web` opens the preview from the palette in 3.6.5.
- [x] **3.5.6 Save and restore the session.**
  - `tabs/session/session.logic.ts`:
    - `persistTabs(tabs, activeId)` returns `{ rev: 1, selectedIndex, tabs: [{ type, state }] }`, the shape of `persistTabs`.
    - `restoreTabs(raw, registry)` skips unknown types and states that fail `restore`, always starts with a mail tab (`openFirstTab`), and falls back to the default session on invalid input.
  - `tabs/session/use-session-persistence.ts`:
    - Load `ui.tabs` before the tab host renders; show `list-skeleton` while waiting.
    - Save debounced 500 ms after a change, and right away on the Tauri window's `onCloseRequested`.

  **Check:** `session.logic.test.ts` covers the round trip, an unknown type and garbage input.
- [x] **3.5.7 Open messages in tabs.** Enter or double-click on a row opens a
  `message` tab in the foreground (`mail.tabs.loadInBackground` is false by
  default). Ctrl+Enter or Ctrl+click opens it in the background. **Check:**
  `apps/desktop/e2e/tabs.spec.ts`.
- [x] **3.5.8 Commit.** `feat(tabs): typed tabs with reorder, undo close and session restore`.

### 3.6 Command palette and shortcuts

**Outcome:** One registry maps keys to commands. The palette and the shortcut
sheet read the same registry.

- [x] **3.6.1 Add the shortcut matcher.**
  - `shared/keyboard/shortcut.types.ts`: `KeyCombo { key, ctrl, shift, alt, meta }` and `ShortcutContext = "global" | "mail" | "message" | "list" | "tree"`.
  - `parse-combo.logic.ts`: `"Ctrl+Shift+T"` → `KeyCombo`.
  - `format-combo.logic.ts`: display text, and the `aria-keyshortcuts` value.
  - `match-shortcut.logic.ts`: ports `ShortcutsManager.matches`. The key compares case-insensitively, the modifiers must match exactly, and the context filters. Two matches throw `ShortcutConflictError`.

  **Check:** `match-shortcut.logic.test.ts`.
- [x] **3.6.2 Add the command and shortcut registries.**
  - `shared/keyboard/command-registry.ts`: `registerCommand({ id, title, group, run(ctx), isEnabled?(ctx) })`.
  - `shared/keyboard/default-keymap.ts` starts from Thunderbird's keys:

    | Command | Keys | Thunderbird source |
    |---|---|---|
    | `palette.open` | Ctrl+K | ours (Thunderbird: quick filter) |
    | `tabs.close` | Ctrl+W, Ctrl+F4 | `key_close`, `key_close2` |
    | `tabs.undoClose` | Ctrl+Shift+T | `key_undoCloseTab` |
    | `tabs.next` / `tabs.previous` | Ctrl+Tab, Ctrl+PageDown / Ctrl+Shift+Tab, Ctrl+PageUp | tabmail |
    | `tabs.select1` … `tabs.select8`, `tabs.selectLast` | Alt+1 … Alt+8, Alt+9 | `NUM_SELECT_TAB_MODIFIER` (GNOME), `key_selectLastTab` |
    | `layout.toggleReader` | F8 | `key_toggleMessagePane` |
    | `list.next` / `list.previous` | F / B | `key_nextMsg`, `key_previousMsg` |
    | `list.nextUnread` / `list.previousUnread` | N / P | `key_nextUnreadMsg`, `key_previousUnreadMsg` |
    | `message.openInTab` | Enter | `mailMessageTab` |
    | `compose.new` | Ctrl+N, Ctrl+M | `key_newMessage2`, `key_newMessage` |
    | `search.open` | Ctrl+Shift+F | `search-messages` |
    | `settings.open` | Ctrl+, | ours |
    | `shortcuts.show` | ? | ours |
    | `theme.toggle` | Ctrl+Shift+D | ours (Ctrl+L is Forward, Ctrl+Shift+L Reply to List in Thunderbird) |

  - `shared/keyboard/shortcut-registry.ts`: binds combos to command ids per context, and runs `assertNoConflicts()` at startup.

  **Check:** a test asserts the default keymap has no conflicts.
- [x] **3.6.3 Add the global key listener.** `shared/keyboard/use-global-shortcuts.ts`
  adds one `keydown` listener. It ignores keys typed into inputs, textareas and
  `contenteditable` unless the combo has Ctrl, Alt or Meta. The context comes
  from the active tab type and the focused region. Mount it in `app-shell.tsx`.
  **Check:** test that "n" in a text input doesn't move the selection.
- [x] **3.6.4 Register the commands.** Each feature has `<feature>.commands.ts`
  (`tabs.commands.ts`, `three-pane.commands.ts`, `message-list.commands.ts`, …).
  `app/register-commands.ts` calls them all, plus `theme.toggle` and
  `dev.openDesignPreview`. **Check:** each command has a test that runs it
  against MockTransport.
- [x] **3.6.5 Build `features/command-palette/`.** It uses shadcn
  `CommandDialog` (cmdk) with these groups: enabled commands, "Go to folder"
  (from `folderKeys.all`), open tabs, and settings pages. Every item shows its
  combo with `kbd-hint`. Escape closes the palette and returns focus. **Check:**
  `command-palette.test.tsx` types "arch", presses Enter, and the Archives
  folder is selected. **Design refs:** `command-palette`.
- [x] **3.6.6 Build `features/shortcuts-sheet/`.** It lists the commands by
  group, each with its keys. `?` opens it, and so does the palette.
  `shortcut-list/` is exported for the settings page. **Check:** component test.
  **Design refs:** `keyboard-shortcuts-sheet`.
- [x] **3.6.7 Show shortcut hints in tooltips.** `icon-button` takes an optional
  `commandId` and shows the bound combo in its tooltip. **Check:** design
  preview entry plus a test. **Design refs:** `tooltip`.
- [x] **3.6.8 Commit.** `feat(keyboard): shortcut registry, command palette and shortcut sheet`.

### 3.7 Settings shell

**Outcome:** A settings tab with the `settings-modal` layout and empty pages.
The Appearance page saves theme, density and font scale.

- [x] **3.7.1 Create `features/settings/`.**
  - `settings-pages.ts` lists the pages: General, Appearance, Reading, Composing, Notifications, Privacy, Accounts, Shortcuts, About.
  - `settings.tsx` has the page list on the left and the page on the right. Each empty page shows an `empty-state` naming the step that fills it (28.3, or 6.7 for Accounts).
  - The `settings` tab type persists `{ pageId }`. `openSettings(pageId?)` opens or focuses it.

  **Check:** component test for navigation.
  **Design refs:** `settings-modal`, `empty-state`.
- [x] **3.7.2 Add `settings-page/settings-row.tsx`:** label, description and
  control slot, used by Appearance now and by every settings page later.
  **Check:** component test. **Design refs:** `settings-row`.
- [x] **3.7.3 Save theme, density and font scale.** This resolves
  `TODO(phase-3.7.3)` from 2.3.3.
  - The Appearance page changes the theme through `useTheme()`; every change is
    saved to `ui.theme` (`{ theme, density, fontScale }`) through `useSetting`.
  - `theme-provider.tsx` stays storage-agnostic and reports changes through
    `onChange`; `app/persisted-theme.tsx` saves them.
  - `app/boot.ts` loads `ui.theme` before the first render so the theme doesn't flash.

  **Check:** switch to dark, restart `just dev`, and the app opens dark.
  **Design refs:** `settings-row`.
- [x] **3.7.4 Shortcuts page.** It renders `shortcut-list` read-only.
  Customization is Phase 28.5. **Check:** component test.
- [x] **3.7.5 About page.** Move `<AppStatus/>` here. **Check:** the Phase 1
  e2e test now opens settings → About.
- [x] **3.7.6 Add e2e and visual tests.**
  - `apps/desktop/e2e/app-shell.spec.ts`: open three tabs, reorder, middle-click close, Ctrl+Shift+T, reload, and the session is restored. Also Ctrl+K runs a command and F8 hides the reader.
  - `e2e/visual/app-shell.spec.ts`: baselines of the shell in light and dark.

  **Check:** `just e2e`.
- [x] **3.7.7 Commit.** `feat(settings): settings shell and persisted appearance`.

## Learning site pages

Site: `learn/phase-03/`. Walkthrough topics:

1. `04-walkthrough/01-settings-in-the-core.md`: `0301_settings.sql`, `settings_repo.rs`, `SettingsService` and its event (anchors `set_setting`, `settings_service_set`).
2. `04-walkthrough/02-core-events-to-queries.md`: `events.rs` forwarding, `core-event-bridge.tsx`, `registerInvalidation` and the `MessagesChanged` rule.
3. `04-walkthrough/03-the-view-contract.md`: `ViewSpec`, `ViewOptions`, `ViewRow`, compared with `nsILiveView.idl`, and the demo source behind it.
4. `04-walkthrough/04-three-pane-layout.md`: `three-pane.logic.ts`, `use-pane-sizes.ts`, and the comparison with `about3Pane.js`.
5. `04-walkthrough/05-folder-tree.md`: `sortFolders` versus `FolderComparator.cpp`, and the keyboard logic.
6. `04-walkthrough/06-tab-types.md`: `TabTypeDefinition` next to `registerTabType`'s documented contract.
7. `04-walkthrough/07-closing-and-undo.md`: `closeTab` opener rules and `recentlyClosed`, with the ported tests.
8. `04-walkthrough/08-session-restore.md`: `persistTabs`/`restoreTabs` and why bad state falls back.
9. `04-walkthrough/09-shortcuts-and-commands.md`: `match-shortcut.logic.ts` versus `ShortcutsManager.matches`, and the default keymap table.
10. `04-walkthrough/10-command-palette.md`: cmdk, groups and `kbd-hint`.

## How to test

**Automated**

| Test | Location | Covers |
|---|---|---|
| Settings repo | `crates/mrv-store/src/repos/settings/settings_repo.rs` | Upsert, scopes, missing keys |
| Settings service | `crates/mrv-core/tests/settings.rs` | Key validation, size limit, `SettingChanged` |
| View types | `crates/mrv-types/src/views/*.rs` | JSON shape snapshots |
| Transport contract | `src/shared/core-client/transport.contract.test.ts` | MockTransport honors the contract |
| Invalidation | `src/shared/core-client/events/*.test.ts(x)` | Events refetch the right queries |
| `useSetting` | `src/shared/core-client/settings/use-setting.test.tsx` | Invalid stored values fall back |
| Pane layout | `src/features/three-pane/*.test.ts(x)` | Modes, toggles, size persistence |
| Folder order | `src/features/folder-tree/folder-tree.logic.test.ts` | Ported `testSpecialFolders` |
| Tab logic | `src/features/tabs/tabs.logic.test.ts` | Ported `browser_closing.js`, undo, maxTabs |
| Session | `src/features/tabs/session/session.logic.test.ts` | Round trip, unknown types, garbage |
| Shortcuts | `src/shared/keyboard/*.test.ts` | Matching, conflicts, editable targets |
| Palette | `src/features/command-palette/command-palette.test.tsx` | Search and run |
| E2E | `apps/desktop/e2e/app-shell.spec.ts`, `tabs.spec.ts` | Full flows in browser mode |
| Visual | `apps/desktop/e2e/visual/app-shell.spec.ts` | Shell in light and dark |

Command: `just test && just e2e`

**Manual checks**

1. `just dev` → the shell shows the tab bar, the sidebar with two demo accounts, the list and the reader placeholder.
2. Drag the divider between list and reader, then restart → the divider is where you left it.
3. Press F8 → the reader hides; press it again → it returns.
4. Select a row and press Enter → a message tab opens and is active.
5. Middle-click that tab → it closes and the mail tab is active again. Press Ctrl+Shift+T → it reopens at the same position.
6. Drag the message tab to the left of the mail tab → it refuses to move before the first mail tab.
7. Press Ctrl+K and type "dark" → "Toggle theme" shows with its shortcut; Enter switches the theme.
8. Press `?` → the shortcut sheet lists F, B, N, P, F8, Ctrl+W and the rest.
9. Press Ctrl+, → the settings tab opens on General; Appearance switches density; Reading shows an empty state naming Phase 28.
10. Open three tabs, quit and start again → the same tabs, in the same order, with the same tab selected.
11. In `just dev`, open the palette and run "Open Design Preview" → the preview opens as a tab; `?view=design-preview` no longer does anything.

## Done criteria

- [x] The visible result works as described, checked by hand.
- [x] Every step above is ticked.
- [x] `just ci` passes (lint, sizes, tests, bindings fresh, visual baselines).
- [x] Every surface in the table above has been through the overlay pixel pass, with accepted differences recorded.
- [x] The default keymap has no conflicts (test), and every bound command has a test.
- [x] Session restore survives a garbage `ui.tabs` value (test).
- [x] Decision 0014 (tab drag and drop) is recorded.
- [x] The learning site `learn/phase-03/` builds with `just learn-phase 03`, all 10 walkthrough pages exist, and all includes resolve.
- [x] The hub lists Phase 3.

## Post-phase checklist

- [x] Remove dead code, debug logging and stray `TODO`s. The remaining TODOs are `TODO(phase-4.1.2)`, `TODO(phase-4.6.7)`, `TODO(phase-4.8.3)` and `TODO(phase-5.3.6)`.
- [x] Record decisions in `plan/decisions/` and plan changes in `plan/PLAN-CHANGES.md`.
- [x] Update `design/references/catalog.md`: accepted differences, and missing references for `tab-bar` and `keyboard-shortcuts-sheet` if still missing.
- [x] Design provenance audit: every UI `.tsx` added in this phase starts with a `// design-ref:` line naming real surfaces and library entries, `check_work.py` passes, and no screen was invented where the library had a reference.
- [x] Take screenshots (shell light and dark, palette, shortcut sheet, settings) into `learn/phase-03/src/images/` and fill `00-overview.md`.
- [x] Build the learning site (`just learn`), add the Phase 3 row to `learn/hub/src/phases.md`, and merge the glossary.
- [x] Mark Phase 3 done in `plan/README.md`.
- [x] Commit: `docs(plan): complete phase 3`.__KEEP__
- [x] Demo to the user__KEEP2__: tabs, reorder and undo, restart restore, the palette, shortcuts, pane resizing and the theme setting. List the missing references.
