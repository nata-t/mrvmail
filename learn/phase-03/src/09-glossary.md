# Glossary

**Command**: something the app can do, with an id, a title and a group, plus
`run` and an optional `isEnabled`. Keys, the palette and the shortcut sheet
all go through commands.

**Context** (shortcuts): where a shortcut works: `global`, the active tab's
type (`mail`, `message`), or the focused part (`list`, `tree`).

**Core event**: a `CoreEvent` the Rust core sends when data changes, such as
`SettingChanged` or `MessagesChanged`. The webview turns it into stale queries.

**Demo source**: the in-memory mailbox (2 accounts, 14 folders, 2,000
messages) that answers the view contract until Phase 4.

**Handler slot**: a place a mounted component puts its handler so a command can
reach React state, such as the visible list's selection. A hidden tab's list
never answers.

**Invalidation rule**: a feature's statement of which queries an event makes
stale, registered in its `*.queries.ts`.

**Keymap**: the list of key bindings a new profile starts with, each naming the
Thunderbird key it copies.

**Opener**: the tab a tab was opened from. Closing a tab goes back to its
opener when it can, as in Thunderbird.

**Session**: the saved tabs (`ui.tabs`): each tab's type and state, and which
one was selected. A session that can't be read falls back to one mail tab.

**Setting**: a JSON value in the core's `settings` table, under a scope (`app`
or an account) and a key such as `ui.theme`.

**Tab type**: a `TabTypeDefinition`: how a kind of tab renders, titles itself,
saves and restores its state, and how many may be open.

**Transport**: the one object components use to talk to the core:
`TauriTransport` in the app, `MockTransport` in browser mode and tests.

**View contract**: `ViewSpec`, `ViewOptions` and windows of `ViewRow`s, the
shape in which the core hands the list its rows.
