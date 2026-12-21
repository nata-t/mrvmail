# Autoconfig XML

Many mail providers publish their server settings as a small XML file, the
`config-v1.1.xml` format Thunderbird invented. The provider serves it from
`autoconfig.<domain>`, and Thunderbird's ISPDB keeps copies for the big
providers. A file looks like this (trimmed):

```xml
<clientConfig version="1.1">
  <emailProvider id="imap.test">
    <domain>imap.test</domain>
    <incomingServer type="imap">
      <hostname>mail.imap.test</hostname>
      <port>993</port>
      <socketType>SSL</socketType>
      <authentication>plain</authentication>
      <username>%EMAILLOCALPART%</username>
    </incomingServer>
    <outgoingServer type="smtp">…</outgoingServer>
  </emailProvider>
</clientConfig>
```

## Reading it

`parse_client_config` turns the file into an `AccountConfig`
(`readFromXML.sys.mjs`):

```rust,ignore
{{#include ../../../../crates/mrv-accounts/src/autoconfig/xml.rs:parse_client_config}}
```

The file is read with `quick-xml` into a small tree of elements first, so the
code can ask for "the first `<hostname>`" or "every `<incomingServer>`" the way
Thunderbird asks its JXON object.

Files are written for many clients and many years, so reading is forgiving:
a server that can't be used is skipped, not fatal. An `imap5` server, a
`key-from-DNSSEC` socket type or an unknown authentication method each drop
just that server. The first usable server wins; the other usable ones become
alternatives the user can pick. Only when no server is usable does the whole
file fail, with the error of the last server tried. Incoming POP3 servers are
skipped until Phase 20.

## Authentication

Each `<authentication>` value is looked up in a table, first match wins:

```rust,ignore
{{#include ../../../../crates/mrv-accounts/src/autoconfig/xml_servers.rs:read_auth}}
```

`password-cleartext` (and the old `plain`) become `Password`;
`password-encrypted` (and `secure`) become `CramMd5`. An outgoing server may
also say `none`, `client-IP-address` or `smtp-after-pop`, which all mean "no
login". `OAuth2` only counts when we have an OAuth app registered for the
host; until Phase 7 adds that table, a config that offers OAuth2 and a
password falls back to the password.

## Checking values

Host names come from the network, so they are checked before use
(`InputSanitizer.hostname`):

```rust,ignore
{{#include ../../../../crates/mrv-accounts/src/autoconfig/sanitize.rs:hostname}}
```

A host may also be a placeholder pattern such as `imap.%EMAILDOMAIN%`, which
`replace_placeholders` fills in later. Ports are read the way JavaScript's
`parseInt` reads them, so `587abc` is 587, and must be 1 to 65535.

## Tests

The Thunderbird fixtures live in `crates/mrv-testkit/fixtures/autoconfig/`,
together with the XML strings `test_autoconfigXML.js` inlines, one file per
test. The ported tests are in `autoconfig/xml_tests.rs`; the two that need
a known OAuth host are ignored until Phase 7.2.1.
