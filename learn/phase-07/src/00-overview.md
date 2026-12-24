# Overview

Phase 7 signs in to Gmail and Microsoft accounts the way their providers
want: in your own browser, with OAuth2, instead of giving mrvmail your
password. Type a Gmail address and the found settings offer **Sign in with
Google**. Your browser opens Google's page, you click Allow, and the account is
added. mrvmail keeps a refresh token in the system keychain and logs in to
IMAP and SMTP with short-lived access tokens.

![Sign in with Google on the found settings](images/oauth-found.png)

## What we built

- **Registrations** (7.1): mrvmail's own Google client, never Thunderbird's,
  loaded from the build or `.env.local`; a guide to registering
  (`docs/dev/oauth-providers.md`); decision 0023 (Google stays in Testing,
  Microsoft deferred until there is a directory to register in).
- **The browser sign-in** (7.2): the provider table, PKCE, a one-shot
  loopback listener on `127.0.0.1`, the `state` and RFC 9207 `iss` checks,
  the token exchange, one sign-in per provider and a 3-second cooldown,
  tested end to end against a fake authorization server.
- **Tokens** (7.3): refresh tokens in the keychain, access tokens cached
  with a 30-second grace time and one shared refresh, renewal five minutes
  ahead, and a refused grant turning into a "needs sign-in" mark.
- **Logins** (7.4): XOAUTH2 and OAUTHBEARER for IMAP and SMTP, SASL-IR,
  one retry with a fresh token, the server's own words when it still
  refuses, and a login check at startup.
- **The UI** (7.5): the provider button and the "Continue in your browser"
  screen, the app-password path, and **Sign in again** from the sidebar's
  warning mark, a toast and the account's settings.

![The waiting screen](images/oauth-waiting.png)

The live test (`just smoke-live`) signed in to a real Gmail account on
2026-12-24: IMAP and SMTP accepted the token, and a refreshed one too.

## Not in this phase

- **Microsoft** works in code and tests, but its sign-in button stays hidden
  until a Microsoft registration exists (decision 0023's amendment).
- Nothing runs the five-minute refresher in the app yet; Phase 8's account
  supervisor starts it. Until then a token refreshes when a login needs it.
