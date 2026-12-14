# Session restore

**In one sentence:** the open tabs are saved into the `ui.tabs` setting after
every change, and restored when the app starts, and a broken save gives a
fresh window rather than a crash.

**Where it lives:** `apps/desktop/src/features/tabs/session/`

## The idea

Thunderbird's `SessionStoreManager` writes the open tabs to `session.json`
every five minutes and on quit, in the shape `persistTabs` returns:
`{ rev, selectedIndex, tabs: [{ mode, state }] }`. We keep that shape and
store it in the core's `settings` table as `ui.tabs`. Instead of a timer, we
save 500 ms after each change, so a crash loses at most half a second of tab
changes.

Three rules come straight from Thunderbird:

- **A tab type decides what it saves.** `persist` may return `null`
  ("nothing worth keeping"), as a compose placeholder does. `selectedIndex`
  then points into the saved list, not into the open tabs.
- **Bad state means no state.** A session that doesn't parse, an entry of an
  unknown type, or a state its type rejects is skipped. The window always
  starts with its first mail tab, which can't close.
  `test_bad_session_file_simple` writes `"BAD SESSION FILE"` and expects a
  normal start; our test does the same.
- **Nothing is saved before the restore.** If startup fails halfway, the last
  good session must not be overwritten with an empty one (`_restored` in
  `SessionStoreManager`).

## The code

**File:** `apps/desktop/src/features/tabs/session/session.logic.ts`

```ts
{{#include ../../../../apps/desktop/src/features/tabs/session/session.logic.ts:persist_tabs}}
```

```ts
{{#include ../../../../apps/desktop/src/features/tabs/session/session.logic.ts:restore_tabs}}
```

**What it does:** `persistTabs` builds the saved shape; `restoreTabs` builds
open tabs back from anything at all, valid or not.

**Why it's written this way:** `restoreTabs` takes `unknown` and never
throws. Each type's `restore` checks its own state with zod, so a session
saved by an older version loses only the tabs it can't read.

**File:** `apps/desktop/src/features/tabs/session/use-session-persistence.ts`

```ts
{{#include ../../../../apps/desktop/src/features/tabs/session/use-session-persistence.ts:use_session_persistence}}
```

**What it does:** restores once, then saves after changes and when the window
closes.

**Why it's written this way:** on close, Tauri's `onCloseRequested` waits for
the save before closing the window, which needs the `core:window:allow-destroy`
permission. In browser mode the page's `pagehide` event does the same job. A
write is skipped when the saved JSON hasn't changed.

## Try it

```bash
just dev-web
```

Open a message in a new tab and pick "Archives" in the first tab. Reload the
page: both tabs come back, the first titled "Archives".
