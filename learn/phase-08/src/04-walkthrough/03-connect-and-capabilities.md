# Connect and capabilities

**In one sentence:** `ImapConnection::connect` opens the socket, secures it,
reads the greeting and learns what the server can do. It never goes on in
plain text when TLS was asked for.

**Where it lives:** `crates/mrv-imap/src/connection/` · `connect.rs` ·
`driver.rs` · `transport.rs` · `capabilities.rs` · `rectify.rs`

## The idea

`imap-next` is *sans-IO*: it parses and encodes, but never touches a socket.
`driver.rs` is the other half. It reads bytes, hands them to the client,
writes what the client wants written, and returns the client's events. Owning
this loop is what lets us add TLS, COMPRESS and timeouts our own way.

A connection goes through three steps:

1. **Dial and secure.** IMAPS (port 993) starts TLS at once. STARTTLS
   (port 143) reads the capabilities in plain text, sends `STARTTLS`, and
   upgrades. If the server doesn't offer STARTTLS, or refuses it, the result
   is `ImapError::StartTlsUnavailable`. The client never sends a password in
   plain text instead (`test_imapStartTLS.js`, `test_starttlsFailure.js`).
2. **The greeting.** `* OK` goes on, `* PREAUTH` means already signed in, and
   `* BYE` ends it.
3. **Capabilities.** They come from the greeting's `[CAPABILITY …]` code or a
   `CAPABILITY` command. They're asked for again after STARTTLS, because
   anything read in plain text could have been tampered with.

## The code

**File:** `crates/mrv-imap/src/connection/connect.rs`

```rust,ignore
{{#include ../../../../crates/mrv-imap/src/connection/connect.rs:connect}}
```

**What it does:** the three steps above, inside the 160-second connect
limit.
**Why it's written this way:** after the STARTTLS upgrade, `driver.rs`
throws its client away and starts a new one. Anything a man in the middle
slipped in before the handshake is never read (RFC 3207 §5).

**File:** `crates/mrv-imap/src/connection/capabilities.rs`

```rust,ignore
{{#include ../../../../crates/mrv-imap/src/connection/capabilities.rs:from_names}}
```

**What it does:** turns names into flags, and keeps `AUTH=` mechanisms in a
list.
**Why it's written this way:** Thunderbird keeps capabilities as bits in
`nsImapCore.h`. We keep the idea but match by name, and add what it lacks:
QRESYNC, CHILDREN, BINARY, LITERAL-, SASL-IR, LIST-STATUS. `UTF8=ONLY`
counts as `UTF8=ACCEPT`, as in Thunderbird. Every reply is checked for a new
`[CAPABILITY …]` code, notably the `OK` to a login.

**File:** `crates/mrv-imap/src/connection/rectify.rs`

```rust,ignore
{{#include ../../../../crates/mrv-imap/src/connection/rectify.rs:take_unit}}
```

**What it does:** gives the codec one complete line, or one run of literal
data, at a time, and rewrites the few broken lines real servers send:

- a status with no text (`A1 OK`),
- Zimbra's `UID 5MODSEQ`,
- `XLIST`,
- a bare `* ID`.

**Why it's written this way:** the spike showed `imap-codec` rejects those
lines. Decision 0009 chose to fix them in front of the parser rather than
fork it. Literal data passes through untouched, so a message body that
happens to contain `* XLIST` is never changed.

## Try it

```bash
cargo nextest run -p mrv-imap connect capabilities rectify
```
