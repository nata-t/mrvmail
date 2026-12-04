# Architecture

```text
apps/desktop/src (React)
  app/          providers: QueryClient + the transport
  features/app-status/   the Core status card, useCoreInfo()
  shared/core-client/    Transport ─┬─ TauriTransport → commands.coreInfo()
                                    └─ MockTransport  → fixtures (browser, tests)
        │  invoke("core_info")
apps/desktop/src-tauri (thin glue)
  core_state.rs   opens Core in setup, Tauri manages it
  features/app_info/commands.rs   core_info → Core::info()
  bindings.rs     tauri-specta → bindings.ts
        │
crates/
  mrv-core    Core::open / info / optimize / shutdown, CoreConfig, EventBus, logging
  mrv-store   open_database (pragmas) → migrate (0101_app_meta) → Store
  mrv-types   IDs, CORE_VERSION
  mrv-cli     `mrv info`        mrv-testkit   TempDataDir
```

The arrows only point down. `mrv-core` doesn't know Tauri exists, which is
why the `mrv` command and the tests can open it directly. `src-tauri` holds no
mail logic: a command turns its arguments into a core call and the result into
something serializable.

The UI never talks to Tauri directly either. It talks to a `Transport`, so the
same screen runs in the app, in a browser and in tests.
