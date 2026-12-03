# Tauri commands and bindings

**In one sentence:** the `core_info` command passes one core call to the
webview, and `tauri-specta` writes its TypeScript types for us.

**Where it lives:** `apps/desktop/src-tauri/src/` · `apps/desktop/src/shared/core-client/bindings.ts`

## The idea

`src-tauri` is thin glue. A command turns its arguments into a core call and the
result into something serializable, nothing more. Mail logic belongs in
`mrv-core`, where the CLI and the tests can reach it.

Hand-written TypeScript types for commands drift from the Rust ones. With
`tauri-specta` (decision 0007), every command and the types it uses are exported
to `bindings.ts`. The file is generated and never edited; CI regenerates it and
fails if it differs.

Errors are typed too: `ErrorHandlingMode::Result` makes each command resolve to
`{ status: "ok", data }` or `{ status: "error", error }`, where `error` is a
`CommandError` the UI can switch on.

## The code

**File:** `apps/desktop/src-tauri/src/features/app_info/commands.rs`

```rust
{{#include ../../../../apps/desktop/src-tauri/src/features/app_info/commands.rs:core_info_command}}
```

**What it does:** asks the shared `Core` for its info.

**Why it's written this way:** `?` turns a `CoreError` into a `CommandError`, so
the webview never sees a Rust error string it can't type.

## Try it

```bash
just bindings
grep coreInfo apps/desktop/src/shared/core-client/bindings.ts
```
