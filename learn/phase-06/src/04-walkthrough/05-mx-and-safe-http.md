# MX and safe HTTP

Discovery talks to the network in two ways: it fetches small XML files over
HTTP, and it asks DNS for a domain's mail servers. Both live in `mrv-net`,
which knows nothing about accounts or the database (decision 0021).

## The HTTP client

```rust,ignore
{{#include ../../../../crates/mrv-net/src/http/client.rs:fetch_options}}
```

`HttpClient` is `reqwest` on rustls, with no cookies and no default
features. The timeout covers the whole request, body included: 5 seconds by
default, as in Thunderbird, and 10 for the ISPDB.

```rust,ignore
{{#include ../../../../crates/mrv-net/src/http/client.rs:fetch}}
```

## Redirects and credentials

`reqwest` could follow redirects by itself, but then it would decide where
a password goes. So the client follows them by hand, at most five, and sends
credentials only to the origin that was asked. When an authenticated
request fails after a redirect (usually a 401, because the credentials
stayed behind), it is repeated once at the new address, but only if that is
safe:

```rust,ignore
{{#include ../../../../crates/mrv-net/src/http/redirect.rs:can_forward_credentials}}
```

"Same site" means the same registrable domain, so `https://test.test` may
hand its credentials to `https://alt.test.test`, but not to `https://dav.test`
and never to plain `http://`. A redirect to another https site comes back as
`RedirectNeedsConsent`, so the app can ask the user. One more guard: if an
authenticated https request ends up on plain http and gets an answer, that
answer is refused (`Downgraded`), because anyone on the way could have sent
it.

```rust,ignore
{{#include ../../../../crates/mrv-net/src/http/redirect.rs:retry_with_auth}}
```

## Registrable domains

`bbc.co.uk` and `example.com` are both "a name plus a public suffix", but the
suffixes are `co.uk` and `com`. Only the public suffix list knows that, so
`psl` answers:

```rust,ignore
{{#include ../../../../crates/mrv-net/src/dns/base_domain.rs:registrable_domain}}
```

## MX records

```rust,ignore
{{#include ../../../../crates/mrv-net/src/dns/mx.rs:mx_resolver}}
```

The real resolver is `hickory-resolver` with the system's settings. Tests use
`FakeMxResolver`, a table in memory, so no test sends a DNS query.

```rust,ignore
{{#include ../../../../crates/mrv-net/src/dns/mx.rs:best_mx_host}}
```

## Asking the MX host's provider

A company domain often publishes no config, but its MX host belongs to a
provider that does: `mx.example.com` points to `aspmx.l.google.com`, so the
Google entry applies. `for_mx` asks the provider and the ISPDB about the MX
host's domains, its parent domain first (to tell Microsoft 365's
`mail.protection.outlook.com` from plain `outlook.com`):

```rust,ignore
{{#include ../../../../crates/mrv-accounts/src/autoconfig/sources.rs:for_mx}}
```

## Testing without the network

Thunderbird's tests run a local HTTP server and an HTTPS proxy with a test
certificate. `mrv_net::testing::MockSite` does the same: a `wiremock` server
behind one local port that answers both plain HTTP and HTTPS (it peeks at
the first byte: `0x16` starts a TLS handshake), with a fresh `rcgen`
certificate. Its client sends every made-up host name (`autoconfig.test.test`,
`alt.test.test`) to that port and trusts the certificate, so the code under
test fetches `https://autoconfig.test.test/…` exactly as it would in real
life. Hosts can be marked http only; an https request to them then fails, as
it would against a server without TLS.
