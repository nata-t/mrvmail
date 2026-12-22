# The Add Account UI

Adding an account follows Thunderbird's Account Hub (`views/email.mjs`):
the address, a lookup, the found settings or a manual form, the password,
then the saved account. This page goes from the commands the screens call
to the screens themselves, and ends with the tests that run them without a
network.

## The core builds the real setup

**File:** `crates/mrv-core/src/account_setup.rs`

```rust,ignore
{{#include ../../../../crates/mrv-core/src/account_setup.rs:open_account_setup}}
```

**What it does:** `Core::open` builds one `AccountSetup` with the pieces
that reach the network for real: `TcpDialer` for guessing and logins, the
system's DNS for MX lookups, and the HTTP client for autoconfig files.

```rust,ignore
{{#include ../../../../crates/mrv-net/src/dns/lazy.rs:lazy_mx_resolver}}
```

The resolver is built on the first MX lookup, not in `Core::open`: a
machine whose `/etc/resolv.conf` can't be read still opens the app, and
only that lookup fails (with a warning in the log), which discovery treats
like any other failed source.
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

## The welcome screen

**Files:** `apps/desktop/src/features/account-setup/welcome/`

```ts
{{#include ../../../../apps/desktop/src/features/account-setup/welcome/welcome.logic.ts:shows_welcome}}
```

**What it does:** while there is no account but Local Folders (the core
always lists that one), `app/app.tsx` shows the welcome screen instead of
the tabs. **Add email account** opens the `account-setup` tab, which hides
the welcome while it is open; **Use local folders only** saves
`ui.welcome` so the welcome never comes back.

![The welcome screen](../images/welcome.png)

## One hook drives the core

**File:** `apps/desktop/src/features/account-setup/use-setup-flow.ts`

```ts
{{#include ../../../../apps/desktop/src/features/account-setup/use-setup-flow.ts:use_setup_flow}}
```

**What it does:** the screens call `start`, `back`, `retest`, `verify` and
`trustCertificate`; each one calls the transport and moves the store
through the pure functions above. Stages of the current setup go to
`applyStage`, and a `found` stage fetches the config at once.
**Why it's written this way:** Tauri doesn't promise that an event arrives
before the reply of the command that caused it, so stages that come before
`accountSetupStart` resolves are kept and replayed, and a login's rejection
only shows its own message when no `failed` stage explains it
(`callFailed`). The password stays in the hook, never in the store, so it
can sign in again after a certificate is trusted.

## Email, lookup and the found settings

![The email step](../images/add-account-email.png)

The email step is a react-hook-form form over a zod schema
(`email-step.schema.ts`); **Continue** waits until both fields are valid.
While the core looks the domain up, the screen says where it is asking, then
which host it is trying once guessing starts:

![Looking up settings](../images/add-account-looking-up.png)

```ts
{{#include ../../../../apps/desktop/src/features/account-setup/config-found/config-found.logic.ts:source_label}}
```

The found card names where the settings came from, and marks a server
without encryption with a red "Not encrypted" badge
(`email-config-found.mjs`). An OAuth-only provider can't continue yet:
browser sign-in arrives in Phase 7.

![Configuration found](../images/add-account-found.png)

## The manual form and Re-test

When nothing is found the screen says so first, then offers the form:

![Nothing found](../images/add-account-not-found.png)

```ts
{{#include ../../../../apps/desktop/src/features/account-setup/manual-config/manual-config.logic.ts:config_of}}
```

**Re-test** sends what was typed to the core, which guesses again from it:

```rust,ignore
{{#include ../../../../crates/mrv-accounts/src/service/setup_session/lookup.rs:retest_setup}}
```

**What it does:** a host that is filled in is the only one tried, and an
empty port (sent as 0) is detected, exactly as `guess_config` treats a
partial config (6.4.7). The stages that follow are the lookup's, so the
same screens show the probes and the result.

![Manual configuration](../images/add-account-manual.png)

## Signing in

```ts
{{#include ../../../../apps/desktop/src/features/account-setup/password-step/verify-error.logic.ts:failure_copy}}
```

**What it does:** every way the core's verifier can fail (`VerifyError`,
sent as `SetupFailure`) has a title that says what happened and a line that
says what to try, without blaming anyone. The title starts with the server
the login failed on, from the `failed` stage's `role`, so "couldn't connect"
never leaves the user guessing which of the two servers to fix. The error
box also links back to the manual form with the settings as they were
tried:

```ts
{{#include ../../../../apps/desktop/src/features/account-setup/account-setup.logic.ts:edit_server_settings}}
```

![A refused password](../images/add-account-password-error.png)

A self-signed or expired certificate stops the login and asks first. The
dialog shows the server and the SHA-256 fingerprint to compare; trusting it
pins that fingerprint for this account (decision 0025) and signs in again.
A certificate for another host name is never offered: it shows as an error.

```ts
{{#include ../../../../apps/desktop/src/features/account-setup/cert-dialog/cert-dialog.tsx:cert_dialog}}
```

![The certificate dialog](../images/add-account-certificate.png)

## Saved, and in the sidebar

![The account is ready](../images/add-account-success.png)

```ts
{{#include ../../../../apps/desktop/src/features/sidebar/accounts-section/accounts-section.tsx:accounts_section}}
```

**What it does:** the sidebar lists the mail accounts at the bottom, with
an **Add account** row under them that opens the same tab. The list is a
query that `AccountsChanged` invalidates (`accounts.queries.ts`), so a
saved account appears without a reload.

![The accounts in the sidebar](../images/sidebar-accounts.png)

## Settings and removal

Once added, an account is edited in **Settings → Accounts**, reached from
the settings tab or by clicking the account in the sidebar.

```ts
{{#include ../../../../apps/desktop/src/features/account-settings/open-account-settings.ts:open_account_settings}}
```

The settings tab never imports the account pages: the app registers them,
because `account-settings` uses the settings rows and an import back would
make a cycle.

```ts
{{#include ../../../../apps/desktop/src/features/settings/settings-page-registry.ts:register_settings_page}}
```

**Typed keys with Thunderbird's defaults.** Each option is a key with a
kind and a default copied from `mailnews.js`; only changed values are
stored, and a value of the wrong kind is refused when saved and ignored
when read.

```rust,ignore
{{#include ../../../../crates/mrv-accounts/src/settings/keys.rs:account_defaults}}
```

The same file's neighbour reads the app-wide `autoconfig.*` keys when the
core opens, so the ISPDB and guessing switches of decision 0022 take
effect:

```rust,ignore
{{#include ../../../../crates/mrv-accounts/src/settings/autoconfig_keys.rs:setup_options}}
```

**An account name.** An account is called by its address until it is
renamed. The **Account name** row at the top of its page saves when the
field is left or Enter is pressed; the sidebar's folder heading and the
Accounts list then show the new name, with the address in muted text or
on hover. Clearing the field brings the address back.

```ts
{{#include ../../../../apps/desktop/src/features/account-settings/account-name/account-name-row.tsx:account_name_row}}
```

The core trims the name, refuses one over 100 characters, and swaps an
empty name for the address (Local Folders go back to "Local Folders"):

```rust,ignore
{{#include ../../../../crates/mrv-accounts/src/service/rename.rs:rename_account}}
```

**A server edit signs in first.** Thunderbird saves what was typed; here a
changed login is proven with the saved password, the pinned certificate
(kept only while the host stays the same) and the same login code the
setup uses, before anything is written:

```rust,ignore
{{#include ../../../../crates/mrv-accounts/src/service/edit.rs:update_server}}
```

![An account's settings](../images/account-settings.png)

The page keeps the typed values when the check fails and shows the core's
reason under the rows; **Undo changes** brings back the saved ones.

```ts
{{#include ../../../../apps/desktop/src/features/account-settings/server-form/server-form.tsx:server_form}}
```

**Change password** reads the field when the form is submitted and sends
it straight to `set_password`; the password never sits in React state.

```ts
{{#include ../../../../apps/desktop/src/features/account-settings/password/change-password.tsx:change_password}}
```

**Removal** asks first, with "Also remove the saved password" checked:

```ts
{{#include ../../../../apps/desktop/src/features/account-settings/remove-dialog/remove-dialog.tsx:remove_dialog}}
```

![Removing an account](../images/remove-account.png)

In the core, one transaction removes the rows and both settings scopes,
then the keychain entries no remaining server uses go
(`removeAccount.js`'s rule):

```rust,ignore
{{#include ../../../../crates/mrv-accounts/src/service/remove.rs:remove_account}}
```

## What the tests run on

The screens are tested with Vitest and Testing Library over
`MockTransport`, one file per step, and end to end by
`apps/desktop/e2e/account-setup.spec.ts` (found, not found, wrong
password, certificate) in browser mode. Under them, the core's setup is
tested in `crates/mrv-accounts/tests/setup_flow.rs` against a wiremock
ISPDB and the auth-only fake servers of 6.4.1 (`FakeImap`, `FakeSmtp`):
real sockets, real SASL, a real self-signed certificate, reached through a
`MapDialer`, including a re-test that finds the servers from typed hosts.
Editing and removal run on the same fakes and the in-memory keychain
(`service/edit_tests.rs`, `service/remove_tests.rs`), the pages over
`MockTransport` (`account-settings/**/*.test.tsx`), and
`apps/desktop/e2e/account-settings.spec.ts` edits and removes an account
in browser mode.
