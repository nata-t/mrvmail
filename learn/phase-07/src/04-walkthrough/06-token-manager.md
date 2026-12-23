# The token manager

After the browser sign-in, the app holds two tokens. The **access token**
logs in to IMAP and SMTP and lasts about an hour. The **refresh token** gets
new access tokens without the browser and lasts until it is revoked (or, for
Google apps in Testing, seven days). This page follows both from the keychain
to a login.

## Where the refresh token lives

```rust,ignore
{{#include ../../../../crates/mrv-accounts/src/oauth/token_store.rs:load}}
```

- The refresh token goes in the system keychain under
  `oauth://<issuer>/<username>`, Thunderbird's login origin plus the user.
  The database only ever holds that name.
- The granted scope isn't secret, so it sits in the account's settings as
  `oauth.granted_scope`.
- `load` returns the token only when its scope covers what the logins need
  (Thunderbird's superset match in `getRefreshToken`). IMAP and SMTP for one
  user share one grant.

```rust,ignore
{{#include ../../../../crates/mrv-accounts/src/oauth/token_store.rs:save}}
```

A new or rotated token replaces the old one, with the scope it came with. A
refresh that returns no new token keeps the old one, and the scope can only
widen. That is the behavior of `setRefreshToken`, checked by the ported
`testSetRefreshToken` and `testSetRefreshTokenWithNewScope`.

## The 30-second grace time

```rust,ignore
{{#include ../../../../crates/mrv-accounts/src/oauth/token_manager.rs:expired}}
```

A token that will expire within 30 seconds already counts as expired
(`OAUTH_GRACE_TIME_MS`): a login that starts with 5 seconds left might arrive
after the deadline, and the two clocks may disagree a little.

## One refresh for everyone

```rust,ignore
{{#include ../../../../crates/mrv-accounts/src/oauth/token_manager.rs:access_token}}
```

The cache sits behind an async mutex that stays held during a refresh. If
five connections ask at once after expiry, the first refreshes and the other
four wait and then get the new token: one request to the provider, not five.
A test spawns five callers and checks that the fake server saw one refresh.

## Refreshing ahead

```rust,ignore
{{#include ../../../../crates/mrv-accounts/src/oauth/refresher.rs:spawn_refresher}}
```

Thunderbird refreshes only when a login needs it. mrvmail also renews five
minutes before expiry, so a sync never waits on the token endpoint. A token
that lives less than five minutes waits at least 30 seconds between renewals,
so the loop can't spin, and every wait ends at once when the account is
removed.

## When the grant is refused

```rust,ignore
{{#include ../../../../crates/mrv-accounts/src/oauth/token_manager.rs:lose_grant}}
```

`invalid_grant` means the grant is dead: access was revoked in the Google
account page, the password changed, or the seven days of Testing ran out. The
manager deletes the stored token, sets `auth.state = "needs_auth"` on the
account, and emits `AccountNeedsAuth` once. Later calls find no grant
(`NoGrant`) and stay quiet, so five failing connections still give one
event. Thunderbird opens the browser at this point; mrvmail lets the UI ask
first (7.5.3), and a new sign-in clears the mark.

## Testing with time

The tests don't wait an hour. They pause tokio's clock, move it forward, and
resume it before any network call:

```rust,ignore
tokio::time::pause();
tokio::time::advance(by).await;
tokio::time::resume();
```

Leaving the clock paused during real network calls would let tokio skip ahead
to the next timer while a socket waits, and a 30-second request timeout would
fire at once.
