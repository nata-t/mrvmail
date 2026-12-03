# The core-client and transports

**In one sentence:** features ask a `Transport` for data, and never know whether
Rust or a fixture answered.

**Where it lives:** `apps/desktop/src/shared/core-client/` · `apps/desktop/src/features/app-status/`

## The idea

The UI runs in three places: inside Tauri, in a plain browser (`just dev-web`),
and in tests. Only the first can call Rust. So every core call goes through one
interface, with two implementations:

- `createTauriTransport()` calls the generated commands and turns a typed error
  into a thrown `CoreRequestError`.
- `createMockTransport()` answers from fixtures.

`createTransport()` picks one from `VITE_TRANSPORT`, which browser mode sets to
`"mock"`.

## The code

**File:** `apps/desktop/src/shared/core-client/transport.ts`

```ts
{{#include ../../../../apps/desktop/src/shared/core-client/transport.ts:transport_interface}}
```

**What it does:** lists every call the UI may make. It grows by one method per
command.

**File:** `apps/desktop/src/features/app-status/use-core-info.ts`

```ts
{{#include ../../../../apps/desktop/src/features/app-status/use-core-info.ts:use_core_info}}
```

**What it does:** a TanStack Query hook. The status card renders its loading,
error and success states from it.

**Why it's written this way:** retries are off app-wide. Every query reads the
local core, never the network, so a failure won't fix itself on a second try.

## Try it

```bash
just dev-web    # fixture values in the browser
just dev        # real values from Rust
```
