# The Add Account UI

_The screens are filled in as steps 6.6.3–6.6.10 land. This page starts with
the commands they call._

## The core builds the real setup

**File:** `crates/mrv-core/src/account_setup.rs`

```rust,ignore
{{#include ../../../../crates/mrv-core/src/account_setup.rs:open_account_setup}}
```

**What it does:** `Core::open` builds one `AccountSetup` with the pieces
that reach the network for real: `TcpDialer` for guessing and logins, the
system's DNS for MX lookups, and the HTTP client for autoconfig files.
**Why it's written this way:** the setup session (6.5.6) is generic over the
dialer and the resolver so its tests can use fakes. Only the core names the
production types, so the Tauri commands stay one line each.

## The password stays a `Secret`

**File:** `apps/desktop/src-tauri/src/features/accounts/commands.rs`

```rust,ignore
{{#include ../../../../apps/desktop/src-tauri/src/features/accounts/commands.rs:account_setup_verify}}
```

**What it does:** the webview sends the password as a plain string, as IPC
must; the command wraps it in a `Secret` on its first line. A `Secret`
prints as `Secret(***)` and zeroes its memory when dropped, and no command
is traced with its arguments, so the password never reaches the log.

## Browser mode plays the flow from fixtures

**File:** `apps/desktop/src/shared/core-client/mock-account-setup-calls.ts`

```ts
{{#include ../../../../apps/desktop/src/shared/core-client/mock-account-setup-calls.ts:mock_account_setup}}
```

**What it does:** `MockTransport` answers the same six calls and emits the
same `AccountSetupProgress` stages as the core. What happens depends on
what is typed: `nobody@example.invalid` finds nothing, `selfsigned@…`
asks to trust a certificate, the password `wrong` is refused, and any
other address is found. Component tests and the e2e flow drive all four
without a network.

## The step machine

**File:** `apps/desktop/src/features/account-setup/account-setup.logic.ts`

```ts
{{#include ../../../../apps/desktop/src/features/account-setup/account-setup.logic.ts:apply_stage}}
```

**What it does:** the screens follow Thunderbird's `#states` in
`views/email.mjs`: email, looking up, then the found card or the manual
form, the password, verifying and success. The core's stages drive the
moves, and a stage for another setup, or one that no longer fits (a late
`guessing` after Back), changes nothing.

```ts
{{#include ../../../../apps/desktop/src/features/account-setup/account-setup.logic.ts:previous_step}}
```

**Why it's written this way:** Back follows each state's `previousStep`.
Pure functions make every path testable without React or a transport;
the Zustand store only holds the result.
