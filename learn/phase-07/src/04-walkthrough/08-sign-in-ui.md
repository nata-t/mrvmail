# The sign-in UI

The Add Account flow from Phase 6 gains a second way to sign in. When the
lookup finds an `OAuth2` config (Gmail, Outlook.com, Microsoft 365), the found
card asks the core which button to show, `accountSetupOAuthProvider`, and
shows **Sign in with Google** or **Sign in with Microsoft** in place of
Continue. A build without that provider's client ID shows no button, and the
app-password link is the way on.

## Waiting for the browser

```tsx
{{#include ../../../../apps/desktop/src/features/account-setup/oauth-waiting/oauth-waiting.tsx:oauth_waiting}}
```

The core runs the browser flow in the background and reports stages:
`waitingForBrowser` (with the 3-second cooldown, so **Open the browser
again** turns on only after it), then `verifying` once the browser came back,
then `verified` or a failure. The screen follows them:

```ts
{{#include ../../../../apps/desktop/src/features/account-setup/oauth.logic.ts:apply_oauth_stage}}
```

There is nothing left to type after a browser sign-in, so a `verified` stage
saves the account at once:

```ts
{{#include ../../../../apps/desktop/src/features/account-setup/oauth-flow.ts:finish_after_browser}}
```

The tokens never reach the UI. The core keeps them in the setup session, and
`finish_setup` stores the refresh token under the new account's ID.

## The app-password path

```ts
{{#include ../../../../apps/desktop/src/features/account-setup/config-found/config-found.logic.ts:with_password_sign_in}}
```

**Use an app password instead** switches both servers to password sign-in
and goes to the password step, with each provider's advice (Google needs
2-Step Verification). The account's settings page offers the same switch:
the password goes to the keychain, then each server changes to password
sign-in, which the core proves with a real login first.

## When a grant stops working

```ts
{{#include ../../../../apps/desktop/src/features/account-settings/reauth/use-needs-auth-toast.ts:use_needs_auth_toast}}
```

`AccountNeedsAuth` (7.3.4) now reaches the webview. The sidebar marks the
account with a warning, a toast offers **Sign in again**, and the server page
has **Sign in again** and **Test connection** rows. Signing in again runs the
same browser flow with the address as `login_hint` and clears the mark. The
browser opens only when you ask, never from inside a sync.

## The live test

`just smoke-live` runs the whole thing against the real Google account in
`.env.local`: the browser sign-in (you click Allow), IMAP and SMTP logins
with the token, then a forced refresh and both logins again. It is never run
in CI. It passed on 2026-12-24.
