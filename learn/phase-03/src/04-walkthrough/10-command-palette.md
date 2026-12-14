# The command palette

**In one sentence:** Ctrl+K opens one searchable list of every enabled
command (with its keys), every folder and every open tab; Enter runs the
choice and focus goes back where it was.

**Where it lives:** `apps/desktop/src/features/command-palette/` ·
`apps/desktop/src/shared/design-system/primitives/command.tsx`

## The idea

Thunderbird has no command palette; Ctrl+K focuses its quick filter. The user
chose to give Ctrl+K to a palette, as Notion Mail does, and move the quick
filter to Ctrl+Shift+K (Phase 15).

The palette is built on cmdk through the design system's `CommandDialog`,
the dialog restyled from `command-palette__open__dark__01` in Phase 2. It
reads the same command registry the keys run, so a command added by any
feature appears in it with its shortcut, and nothing has to be listed twice.
Disabled commands and key-only ones ("Go to tab 3") are left out.

Three more groups make it a way to get around: "Go to folder" shows the folder
in the active mail tab (or the first one), and "Open tabs" switches tabs.
Settings pages join when the settings tab arrives (3.7).

Two details came from trying it. Typing "dark" should find "Toggle theme",
so commands can carry extra search words. And since the palette opens from a
key, not from a button, the dialog has no trigger to give focus back to; the
store remembers what had focus when it opened, and focus returns there.

## The code

**File:** `apps/desktop/src/features/command-palette/command-palette.tsx`

```tsx
{{#include ../../../../apps/desktop/src/features/command-palette/command-palette.tsx:command_palette}}
```

**What it does:** builds the groups, shows each command's first key with
`KbdHint`, and closes before running the choice.

**Why it's written this way:** closing first means a command that moves focus
(opening a tab, selecting a folder) isn't fighting the dialog for it.

## Try it

```bash
just dev-web
```

Press Ctrl+K, type "arch" and Enter: the Archives folder opens. Press Ctrl+K,
type "dark" and Enter: the theme switches.
