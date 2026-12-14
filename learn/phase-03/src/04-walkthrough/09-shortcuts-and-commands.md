# Shortcuts and commands

**In one sentence:** everything the keyboard can do is a *command* with an
id. A keymap binds keys to command ids per context, and one window-wide
listener matches each key press the way Thunderbird's `ShortcutsManager`
does.

**Where it lives:** `apps/desktop/src/shared/keyboard/` · each feature's
`*.commands.ts` · `apps/desktop/src/app/register-commands.tsx`

## The idea

Thunderbird has two keyboard systems: XUL `<key>` elements in
`mainKeySet.inc.xhtml`, and the newer `ShortcutsManager.sys.mjs`, which keeps
shortcuts as data (`id`, `key`, `modifiers`, `context`) and matches them in
`matches()`. We follow the second. A key compares without case, the four
modifiers must match exactly, and a shortcut fires only in its context. Two
shortcuts matching one key press is a bug in the keymap. `matches()` throws
then, and so does our matcher. The app checks the whole keymap once at
startup with `assertNoConflicts()`.

The contexts are the active tab's type (`mail`, `message`) plus the part of
the tab that has focus, which marks itself with `data-shortcut-context`
(`list`, `tree`). A `global` shortcut works everywhere. One window-wide
`keydown` listener does the matching. It ignores plain keys typed into text
fields: "n" in a search box types an n. It also ignores keys a component has
already handled, such as Enter in the message list.

Commands are separate from keys. A command has an id, a title and a group,
plus a `run` and an optional `isEnabled`. That's what lets the palette (next
page) and the shortcut sheet list the same commands the keys run. Some
commands act on React state: the visible list's selection, or the theme.
The component that owns that state *provides* a handler while it's mounted
and active, and the command calls it. A hidden tab's list never answers N.

## The code

**File:** `apps/desktop/src/shared/keyboard/match-shortcut.logic.ts`

```ts
{{#include ../../../../apps/desktop/src/shared/keyboard/match-shortcut.logic.ts:match_shortcut}}
```

**Why it's written this way:** punctuation such as `?` is typed with Shift on
most layouts, so Shift isn't compared for it. For letters it is: N and
Shift+N stay different shortcuts.

**File:** `apps/desktop/src/shared/keyboard/default-keymap.ts`

```ts
{{#include ../../../../apps/desktop/src/shared/keyboard/default-keymap.ts:default_keymap}}
```

**What it does:** lists the keys a new profile starts with, each with the
Thunderbird key it copies. Ctrl+K is ours (Thunderbird uses it for the quick
filter); the user chose that in Phase 3's pre-phase questions.

**File:** `apps/desktop/src/shared/keyboard/use-global-shortcuts.ts`

```ts
{{#include ../../../../apps/desktop/src/shared/keyboard/use-global-shortcuts.ts:use_global_shortcuts}}
```

**File:** `apps/desktop/src/shared/keyboard/handler-slot.ts`

```ts
{{#include ../../../../apps/desktop/src/shared/keyboard/handler-slot.ts:handler_slot}}
```

## Try it

```bash
just dev-web
```

Press N to jump to the next unread message, F8 to hide the reader, Ctrl+N for
a new message tab and Ctrl+W to close it. Click into a text field and type n:
the selection doesn't move.
