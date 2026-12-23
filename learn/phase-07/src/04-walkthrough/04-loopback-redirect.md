# The loopback redirect

After you approve in the browser, the provider sends the browser to the app's
`redirect_uri` with the authorization code in the query string. A desktop app
has no web address, so it runs a one-shot web server on your own machine, on a
random free port, for the few minutes the sign-in takes (RFC 8252 §7.3).
`crates/mrv-accounts/src/oauth/loopback.rs` is that server, following
Thunderbird's `ExternalRequest`.

## Binding

```rust,ignore
{{#include ../../../../crates/mrv-accounts/src/oauth/loopback.rs:bind}}
```

- Port 0 asks the operating system for any free port. Providers that allow
  loopback redirects ignore the port when matching, so the app never needs a
  fixed one.
- Google's desktop clients redirect to `127.0.0.1`. Microsoft's registration
  says `localhost`, and a browser may resolve `localhost` to the IPv6 address
  `::1` instead. So for `localhost` the listener binds both, on the same
  port. If the machine has no IPv6, `127.0.0.1` alone still works.
- The URI has no trailing `/`, because the provider compares it with the
  registered value character by character.

## The first request wins

```rust,ignore
{{#include ../../../../crates/mrv-accounts/src/oauth/loopback.rs:serve}}
```

Each connection gets a task that reads only the request line (up to the first
CRLF), never headers or a body. Browsers often open spare connections that
send nothing, and those are simply left waiting. A connection that hangs up
early is ignored. The first connection to complete a line *claims* the
listener: it gets the answer, and returning from `serve` drops the sockets
(the port stops accepting) and aborts every other reader (their connections
close).

The line must be `GET <target>` and at most 8192 bytes. Anything else gets
`400 Bad Request` and fails the sign-in, as in Thunderbird. Unlike
Thunderbird, the limit also applies when the whole oversized line arrives in
one read.

## The answer page

```rust,ignore
{{#include ../../../../crates/mrv-accounts/src/oauth/loopback_http.rs:respond}}
```

The browser gets "You can close this tab" when the caller's check accepts the
URL (right `state`, a `code` present), and an error page otherwise. The page
is plain HTML with no scripts, images or outside requests:

- `Content-Security-Policy: default-src 'none'` forbids loading anything;
- `Cache-Control: no-store` keeps the URL, which holds the code, out of the
  browser cache;
- `Connection: close` ends the exchange.

Thunderbird builds branded pages with a logo; mrvmail sends two small static
pages that follow the browser's light or dark theme.

## Time limit

`wait_for_redirect` gives up after `REDIRECT_TIMEOUT` (5 minutes) with
`OAuthError::TimedOut`, and dropping the listener closes the port.

## Checking the answer

The URL the browser brings back is checked before anything else happens:

```rust,ignore
{{#include ../../../../crates/mrv-accounts/src/oauth/authorize.rs:parse_redirect}}
```

- `state` must be exactly the value this sign-in sent, or a page could hand
  the app a code for someone else's account.
- `iss` (RFC 9207) names who issued the code. Google declares
  `https://accounts.google.com`, so it must be exactly that. For a provider
  that declares nothing, an `iss` that does appear must at least come from
  the same site as the authorization endpoint.
- `error=access_denied` means you clicked **Cancel** on the consent page;
  other errors keep the provider's own text for the UI.
