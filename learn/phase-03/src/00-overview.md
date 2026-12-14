# Overview

Phase 3 builds the frame every later phase plugs into: a window with tabs, the
three-pane mail layout over a demo mailbox, a keyboard layer with a command
palette, and a settings tab. Tabs, pane sizes, collapsed sidebar sections and
the theme are saved in the core's new `settings` table, so they come back after
a restart.

## What we built

- **Settings in the core:** migration `0301_settings.sql`, a repository,
  `SettingsService` with key and size checks, the `settings_get` and
  `settings_set` commands, and a `SettingChanged` event.
- **Core events to queries:** every core event reaches the webview, and each
  feature registers which queries an event makes stale. Nothing refetches on a
  timer.
- **The view contract:** `ViewSpec`, `ViewOptions` and windows of `ViewRow`s,
  the shape Phase 4's live views return. Until then a demo source answers it
  with two accounts, 14 folders and 2,000 messages.
- **The three-pane layout:** sidebar, message list and reader, with dividers
  that remember their pixel sizes, F8 and the layout modes.
- **The sidebar and the list:** folders in Thunderbird's special-folder order,
  collapsible account sections, message rows with unread dots, a sort menu,
  and the reader's subject header.
- **Typed tabs:** mail, message, compose, search, settings and the dev-only
  design preview. Drag or Space-and-arrows to reorder, middle-click to close,
  Ctrl+Shift+T to reopen, and the whole session restored on start.
- **Keyboard:** a shortcut registry matched the way Thunderbird's
  `ShortcutsManager` does, the Ctrl+K command palette, and the `?` shortcut
  sheet.
- **Settings:** a settings tab with its page list; Appearance (theme, density,
  text size, saved), Shortcuts and About work, and the other pages name the
  phase that fills them.

## The demo in five steps

1. `just dev`. The window opens on Inbox: the tab bar, the sidebar with the
   Work and Personal accounts, the message list and the reader's empty state.
2. Click a message, then press Enter: it opens in a new tab. Ctrl+click
   another to open it behind. Drag a tab, or focus it and press Space, the
   arrow keys and Space again.
3. Middle-click a message tab to close it, and press Ctrl+Shift+T to bring it
   back in the same place. Press F8 to hide the reader and drag the dividers.
4. Press Ctrl+K, type "dark" and press Enter: the theme switches. Press `?`
   for every shortcut, and Ctrl+, for settings → Appearance.
5. Quit and start again: the same tabs in the same order, the same tab
   selected, the same pane sizes and the same theme.

## Screenshots

The shell in light and dark, with three tabs and a message open:

![The mail tab in light: tab bar with three tabs, the sidebar with the Work and Personal accounts, the message list and the reader showing a subject header](images/shell-light.png)

![The same window in the dark theme](images/shell-dark.png)

The command palette filtered by "th", with each command's key on the right:

![The command palette over the dark shell, showing Layout, View, Go to folder and Settings groups](images/palette.png)

The shortcut sheet (`?`):

![The keyboard shortcuts dialog listing View and Tabs commands with their keys](images/shortcut-sheet.png)

Settings → Appearance:

![The settings tab with the page list on the left and the Theme, Density and Text size rows on the right](images/settings-appearance.png)
