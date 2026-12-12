# Architecture

Phase 3 adds the path every later feature uses to read and change data:

```text
 webview (React)                          desktop shell (Tauri)        mrv-core
 ───────────────                          ─────────────────────        ────────
 feature component
   │ useSetting / useQuery(featureKeys…)
   ▼
 Transport ── settingsGet/settingsSet ──▶ settings_get/settings_set ──▶ SettingsService ──▶ settings table
   ▲    │                                                                   │
   │    └─ listFolders/openView/viewWindow ─▶ demo source (until 4.6.7)     │ emits
   │                                                                        ▼
 CoreEventBridge ◀── core-event-payload ◀── forward_core_events ◀──── EventBus (CoreEvent)
   │
   └─ runs the invalidation rules registered for the event's kind
      (each feature's *.queries.ts) → TanStack Query refetches
```

- **One way in.** Components never call Tauri. They call the `Transport`,
  which is `TauriTransport` in the app and `MockTransport` in browser mode,
  tests and the design preview.
- **One way back.** The core announces changes as `CoreEvent`s. Queries never
  go stale on a timer (`staleTime: Infinity`); an event marks exactly the
  queries it affects as stale.
- **Typed end to end.** `bindings.ts` is generated from the Rust types:
  commands, `CommandError`, `CoreEventPayload` and the view contract
  (`ViewSpec`, `ViewOptions`, `ViewWindow`, `FolderNode`).
- **Mail is faked for now.** Folder and view calls go to an in-memory demo
  mailbox with the same contract Phase 4 implements in Rust.

The window itself (tabs, panes, sidebar, list, palette and settings) is built
on top of this from sub-phase 3.2 on.
