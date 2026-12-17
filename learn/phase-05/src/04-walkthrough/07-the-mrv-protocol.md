# The mrv protocol

**In one sentence:** the webview loads message content from `mrv://`, a
URL scheme the app answers itself: a route parser and a `serve` function in
the core, and a thin adapter in the Tauri shell.

**Where it lives:** `crates/mrv-core/src/content/` ·
`apps/desktop/src-tauri/src/protocol.rs` ·
`apps/desktop/src/shared/core-client/content-url.ts` · tests in
`crates/mrv-core/tests/content.rs`

## Why a scheme

The message body needs its own document, its own origin and its own
security policy (decision 0010). IPC can't give it any of that: a command
returns data to the app's page, which would then have to put the HTML
somewhere. A custom scheme makes the core a tiny web server that only the
app can reach. Each response is a separate document with its own headers.

On Linux, Tauri serves a custom scheme as `mrv://localhost/<path>`. The plan
writes `mrv://message/…` for short.

## Routes

```rust,ignore
{{#include ../../../../crates/mrv-core/src/content/route.rs:content_route}}
```

The parser is strict. Anything it doesn't recognize, such as `../`, a zero
ID or an extra segment, is `NotFound`. A part number is checked by
`PartId::parse`, and `$` travels as `%24`.

## Serving

```rust,ignore
{{#include ../../../../crates/mrv-core/src/content/serve.rs:serve}}
```

The core returns a plain `ContentResponse`: status, type, headers and bytes.
The shell only translates it into Tauri's HTTP type, so the core never
depends on an HTTP library:

```rust,ignore
{{#include ../../../../apps/desktop/src-tauri/src/protocol.rs:protocol}}
```

Every response carries `X-Content-Type-Options: nosniff`,
`Referrer-Policy: no-referrer` and `Cache-Control: no-store`. A part served
on its own (a `cid:` image, say) also gets `default-src 'none'; sandbox`, so
an HTML part reached directly can never run as a page.

## The body document

```rust,ignore
{{#include ../../../../crates/mrv-core/src/content/body_document.rs:body_document}}
```

The reader stylesheet copies the design tokens' colors, because a
cross-origin frame can't read the app's CSS variables:

```rust,ignore
{{#include ../../../../crates/mrv-core/src/content/reader_style.rs:reader_style}}
```

## The CSP

```rust,ignore
{{#include ../../../../crates/mrv-core/src/content/csp.rs:csp_for}}
```

`default-src 'none'` closes everything; each directive then opens only what
a body needs. The one script allowed is named by its SHA-256, so a script
the sanitizer missed still can't run. Remote content stays blocked until
5.5 decides per message.
