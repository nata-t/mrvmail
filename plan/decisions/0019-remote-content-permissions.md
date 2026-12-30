# 0019: Remote-content permissions

- Status: Accepted
- Date: 2026-12-17
- Phase: 5.5

## Context
Remote content (images, fonts, media from the network) is blocked by default
because it tells the sender when and where a message was read. The user can
allow it for one sender address or for a whole domain, or deny it.
Thunderbird stores these as `nsIPermissionManager` "image" permissions on
`chrome://messenger/content/email=<pattern>`, where the pattern is
`user@example.com` or `@example.com` (`nsMsgContentPolicy.cpp`,
`RemoteContentUtils.sys.mjs`). The reader looks a sender up on every message
it opens, so the lookup has to be cheap, and Settings lists and removes them.

## Options
1. **A table, `remote_content_senders(pattern PRIMARY KEY, action, created_at)`.**
   Pros: one indexed lookup per pattern (address, then each parent domain);
   adding or removing one entry touches one row; Settings lists them with
   `ORDER BY`; a later phase can import Thunderbird's permissions row by row.
   Cons: one more table and migration.
2. **A JSON list in `settings` (`privacy.remote_content.allowed`).**
   Pros: no migration; the settings UI already reads JSON.
   Cons: every message open reads and parses the whole list; every change
   rewrites it, so two quick changes can lose one; the list grows without
   bound for people who allow many senders.

## Decision
Option 1: the table, with Thunderbird's action values (1 allow, 2 deny) and
patterns normalized as `RemoteContentUtils` does (lowercase ACE domain,
`@domain` for domains). Trusted domains, a short admin-style list, stay a
setting (`privacy.remote_content.trusted_domains`, Thunderbird's
`mail.trusteddomains`).

## Consequences
- Migration `0502_remote_content`; repository in
  `crates/mrv-store/src/repos/remote_content/`.
- `decide` (5.5.3) looks up the exact address, then `@domain` and each
  parent domain down to the public suffix, one primary-key read each.
- Importing Thunderbird's permissions (Phase 29) maps rows one to one.

## Amendment (2026-12-30)
The user chose to keep remote content blocked by default and to add a global
switch, Settings → Privacy → "Load remote content"
(`privacy.remote_content.load_all`, off by default; Thunderbird's
`mailnews.message_display.disable_remote_image` turned around). With it on,
every message loads remote content except senders set to Block. Loading
images but blocking known trackers waits for the tracker list (0066,
Phases 25–26).
