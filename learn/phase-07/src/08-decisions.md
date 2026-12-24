# Decisions

- **[0023: OAuth app registration and verification
  level](../../../plan/decisions/0023-oauth-provider-registration.md).**
  Google stays in Testing (named test users, a weekly sign-in, an
  "unverified app" screen); no Microsoft publisher verification, and the
  Microsoft registration is deferred until there is a directory to register
  in (amendment, 2026-12-23).
- **[0024: OAuth implementation](../../../plan/decisions/0024-oauth-implementation.md).**
  A small hand-written client instead of the `oauth2` crate, because the
  loopback listener and Thunderbird's flow rules had to be written anyway.
