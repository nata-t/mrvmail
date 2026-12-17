# Remote content

**In one sentence:** a message may load images and other content from the
web only if its own policy, a "Show once", or a stored permission for its
sender says so, and when it may not, the body's Content-Security-Policy
makes sure nothing reaches the network.

**Where it lives:** `crates/mrv-mailbox/src/remote_content/` ·
`crates/mrv-core/src/remote.rs`, `content/csp.rs` ·
`crates/mrv-store/src/repos/remote_content/` ·
`apps/desktop/src/features/reader/remote-content-banner/`,
`features/settings/privacy/` · tests in `policy_tests.rs`,
`normalize_tests.rs`, `crates/mrv-core/tests/remote_content.rs` and
`apps/desktop/e2e-desktop/remote-content.spec.ts`

## Why block at all

A remote image in an email is a read receipt you never agreed to: the
sender's server learns that you opened the message, when, and from which
address. Thunderbird blocks remote content by default and so do we.

## The decision, side by side

Thunderbird asks one question for every request a message makes, in
`nsMsgContentPolicy::ShouldAcceptRemoteContentForMsgHdr`
(`mailnews/base/src/nsMsgContentPolicy.cpp`):

1. Is the message's `remoteContentPolicy` property "allow"?
2. Is it a feed article?
3. Is the image's host in `mail.trusteddomains`?
4. Does the permission manager allow the author?

If none says yes, it rejects the request, and the first time it does, it
stores `remoteContentPolicy = block` on the message.

mrvmail asks once per message, when the body is served:

```rust,ignore
{{#include ../../../../crates/mrv-mailbox/src/remote_content/policy.rs:decide}}
```

The order is the same. Two things differ:

- **Trusted domains go in the CSP.** Thunderbird can check each request's
  host. We decide before the page exists, so a trusted domain becomes
  `https://host https://*.host` in the body's policy, and the browser
  engine checks each request for us.
- **"Show once" is a set in the core**, not a property on the message, so
  it ends when the app closes, as Thunderbird's does.

`decide` is pure: it takes the facts and a lookup function, so its tests
need no database. The service gathers the facts and records the first
block in the same transaction:

```rust,ignore
{{#include ../../../../crates/mrv-mailbox/src/remote_content/service.rs:remote_decision}}
```

## Which permission wins

The permission for `ana@news.example.co.uk` is looked up as the address
first, then `@news.example.co.uk`, then `@example.co.uk`, and it stops
there: `co.uk` is a public suffix, and allowing "everyone at `co.uk`" would
mean nothing. The first pattern that has a stored answer decides, so
"block `ana@`" beats "allow `@example.co.uk`".

```rust,ignore
{{#include ../../../../crates/mrv-mailbox/src/remote_content/normalize.rs:sender_patterns}}
```

Addresses and domains are normalized the way Thunderbird's
`RemoteContentUtils` does it: lower case, internationalized names in their
ASCII (`xn--`) form, and at most 253 bytes. The test table is ported from
`browser_senderDomain.js`.

## Allowing

The banner's three choices all land in one core call. "Show once" adds the
message to the session set; the other two store a pattern. Either way the
core emits `RemoteContentChanged`, the reader refetches the message, and the
body reloads with a new CSP.

```rust,ignore
{{#include ../../../../crates/mrv-core/src/remote.rs:allow_remote_content}}
```

Settings → Privacy lists every stored pattern and can remove one.

## Proving nothing leaks

Unit tests can show that `decide` says "blocked". They can't show that the
webview actually loads nothing. The end-to-end test does: `mrv-testkit`
has a tiny HTTP server that counts every request it gets.

```rust,ignore
{{#include ../../../../crates/mrv-testkit/src/http_probe.rs:http_probe}}
```

A fixture message embeds an image from it. The test opens the message in
the real app, waits, and checks the count is 0. Then it clicks "Show once"
and checks the count is exactly 1:

```ts
{{#include ../../../../apps/desktop/e2e-desktop/remote-content.spec.ts:no_leak}}
```

The second half matters as much as the first. If the count stayed at 0
after "Show once", the image might be blocked for some other reason (mixed
content, a broken URL), and the first 0 would prove nothing.

![The banner on a blocked newsletter](../images/remote-content-banner.png)
