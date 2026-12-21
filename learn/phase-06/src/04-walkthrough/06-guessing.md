# Guessing

Many small providers publish no config file at all. When discovery finds
nothing, the app does what a patient person would: it knocks on the usual
doors. `imap.example.com` on port 993? `mail.example.com` on 143 with
STARTTLS? Whoever answers like a mail server, and answers best, wins.

## Which doors, in which order

For each side there is a list of host names and a list of port and
encryption pairs:

```rust,ignore
{{#include ../../../../crates/mrv-accounts/src/guess/try_order.rs:try_order}}
```

Incoming tries `imap.<d>`, `mail.<d>` and `<d>`; outgoing tries `smtp.<d>`,
`mail.<d>` and `<d>`. Every host gets every pair, and then one stable sort
puts the safest tries first: implicit TLS, then STARTTLS, then plain. Within
each group the host order stays, so `imap.<d>` still beats `<d>`.

```rust,ignore
{{#include ../../../../crates/mrv-accounts/src/guess/try_order.rs:sort_tries}}
```

With the `autoconfig.guess_ssl_only` setting on, plain tries are dropped
before anything starts. If the user already typed a host, port or
encryption (the **Re-test** button of the manual form), only those are
tried.

## Knocking: the probe

A probe opens one connection and has the shortest possible chat with the
server, the same Thunderbird has: IMAP `1 CAPABILITY` and `2 LOGOUT`, SMTP
`EHLO` and `QUIT`. No password is ever sent.

```rust,ignore
{{#include ../../../../crates/mrv-accounts/src/guess/probe.rs:probe}}
```

Connections go through a `Dialer`. In the app it is plain TCP with the
system's resolver; in tests it is a `MapDialer` that sends made-up names
such as `alt.test.test:993` to fake servers on 127.0.0.1.

```rust,ignore
{{#include ../../../../crates/mrv-net/src/dial.rs:dialer}}
```

The reply also says how the user may sign in. CRAM-MD5 proves the password
without sending it, so it comes first; a plain password comes last, and is
assumed even when not listed, unless IMAP says `LOGINDISABLED`:

```rust,ignore
{{#include ../../../../crates/mrv-accounts/src/guess/auth_methods.rs:advertised_auth_methods}}
```

## Many doors at once: the host detector

Up to 15 tries per side would take minutes one after another. The detector
starts them all, but staggered: try *n* waits *n* × 100 ms. The best tries
start first, and a fast answer from one of them often makes the later ones
unnecessary, so they are dropped before they even connect.

```rust,ignore
{{#include ../../../../crates/mrv-accounts/src/guess/host_detector.rs:run}}
```

For the outgoing side of `d`, where only `d:465` answers:

```text
  0 ms  smtp.d:465  TLS       refused
100 ms  mail.d:465  TLS       refused
200 ms  d:465       TLS       answers; every better try failed, so it wins
300 ms  smtp.d:587  STARTTLS  never starts: dropped when d:465 won
```

As with discovery, the winner is the best answer once it is certain, not
the fastest. A success only counts when every better try has failed:

```rust,ignore
{{#include ../../../../crates/mrv-accounts/src/guess/check_finished.rs:check_finished}}
```

This is Thunderbird's `_checkFinished`, ported as it is. Outgoing stops at
the first certain success. Incoming waits a little longer: Thunderbird
looks for a POP3 server as an alternative to IMAP, so it waits for a success
of the other protocol or for every try to end. Until POP3 arrives in Phase
20, that means incoming waits for the remaining tries, each limited by the
guess timeout (`autoconfig.guess_timeout_s`, 10 s).

## Self-signed certificates

A home server often has a certificate no authority signed. Thunderbird
then tries again with a temporary exception, notes `selfSignedCert`, and
lets the user decide later. We do the same with pinning (decision 0025):

```rust,ignore
{{#include ../../../../crates/mrv-accounts/src/guess/host_detector.rs:try_one}}
```

The second probe accepts exactly the certificate the first one saw, and only
to read the capabilities. The `CertProblem`, with the SHA-256 fingerprint,
travels with the result, so the UI can show it; nothing is trusted until the
user says so. A certificate for another host name is never accepted:

```rust,ignore
{{#include ../../../../crates/mrv-net/src/tls/connector.rs:tls_policy}}
```

## Putting it together

```rust,ignore
{{#include ../../../../crates/mrv-accounts/src/guess/guess_config.rs:guess_config}}
```

Both sides run at the same time. If one finds nothing, the other is dropped
and the user gets the manual form. A config whose incoming server uses
OAuth2 comes back untouched: providers that support browser sign-in are
known well enough not to need guessing.

## Tests

The tests start the fake servers of Thunderbird's `test_guessConfig.js`
(`test.test`, `starttls.test.test`, `alt.test.test`, `expired.test.test`
and the mismatched `mitm.test.test`) with `FakeImap` and `FakeSmtp` from
`mrv-testkit`, each with a throwaway certificate:

```rust,ignore
{{#include ../../../../crates/mrv-testkit/src/fake_imap/server.rs:fake_imap}}
```

They run on real time and check that a full guess against them finishes in
under 2 seconds. One test runs on paused tokio time instead, to check that
five failing tries end exactly 400 ms after the start: the stagger, and
nothing else.
