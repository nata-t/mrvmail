# Architecture

mrvmail has two halves. The full description is in
`plan/foundations/02-architecture.md`; this page keeps the big picture.

```text
React UI (apps/desktop/src)
  features/*  ──►  shared/design-system: tokens, primitives, mail blocks, icons
      │
      └──────►  shared/core-client  ──►  Transport
                                              │
               TauriTransport (desktop) ◄─────┴────► MockTransport (browser, tests)
                      │
src-tauri (thin glue): commands call the core, events go to the webview
                      │
mrv-core (crates/): Core facade ─► mrv-mailbox (ingest, threading, live views)
                                 ─► mrv-import, mrv-jobs, later sync, search, …
                                 ─► mrv-store: one SQLite database and a blob store
```

## The rules that shape everything

1. **Local-first.** The UI only reads the local database. The network fills it
   in the background, and every user action writes locally first, then reaches
   the server through a queue.
2. **One database.** All metadata lives in one SQLite file, like Thunderbird's
   new Panorama design.
3. **A headless core.** Everything works from the `mrv` command and from tests,
   with no window. The desktop shell holds no mail logic.
4. **Windows, not lists.** The UI asks for a window of rows from a live view
   the core keeps; it never receives a whole folder.
5. **Bodies outside JSON.** Message bodies are served, already sanitized,
   through the `mrv://` scheme.
6. **Every long task is a job** that survives restarts and reports progress.
7. **Built from the reference library.** Every screen is assembled from the
   design system, whose tokens and components are measured from the user's
   Notion references. Nothing is styled from scratch in a feature.
8. **Events, not polling.** The core announces every change as a `CoreEvent`;
   each feature says which of its queries an event makes stale, and nothing
   refetches on a timer.
9. **Everything the keyboard does is a command.** Keys, the command palette
   and the shortcut sheet all run the same commands, and the keymap is data.

Each phase site's **Architecture** page shows how that phase's pieces fit in.
