# The fake IMAP server

**In one sentence:** `mrv-testkit`'s fake IMAP server is a small but real
IMAP server, so every client test in this phase and later ones runs against
it instead of a mock.

**Where it lives:** `crates/mrv-testkit/src/fake_imap/` · `model/` (the
account) · `handler/` (the commands) · `extensions/` · `transcript.rs`

## The idea

Thunderbird tests its IMAP code against `Imapd.sys.mjs`, a fake server
written in JavaScript. We copied its design, not its code. Phase 6 had only
the login commands. Phase 8 grows it into a full IMAP4rev1 server.

- **The model** is one account: mailboxes and messages, shared by every
  connection. Tests change it directly: add a folder, deliver a message,
  delete something behind the client's back.
- **The handler** parses each command with `imap-codec`, the same codec the
  client uses (decision 0009), so both sides agree on the grammar. It then
  checks the command is allowed in the connection's state and runs it.
- **Extensions** mix in capabilities and commands, as Thunderbird's
  `mixinExtension` does: OAuth logins, ID, ENABLE, COMPRESS, NAMESPACE,
  LIST-EXTENDED (with LIST-STATUS), SPECIAL-USE, XLIST, IDLE, MOVE, UIDPLUS,
  CHILDREN, CONDSTORE, QRESYNC, BINARY and Gmail's `X-GM-EXT-1`.
- **Profiles** pick the extension sets of real servers (`profiles.rs`).
- **Faults** make the server misbehave on purpose (`faults.rs`).
- **The transcript** records every line both ways. When a test fails, its
  guard prints the whole conversation.

## The code

**File:** `crates/mrv-testkit/src/fake_imap/model/daemon.rs`

```rust,ignore
{{#include ../../../../crates/mrv-testkit/src/fake_imap/model/daemon.rs:fake_daemon}}
```

**What it does:** holds every mailbox, keyed by full name (`Projects/2027`).
**Why it's written this way:** `ImapDaemon` keeps a tree with parent
pointers. A flat map keyed by path gives the same answers with far less code,
and it sorts the way LIST output is compared in tests. The create, delete and
rename rules are Thunderbird's. No missing parents are created. Deleting a
mailbox that has children leaves it `\Noselect`. Renaming INBOX moves its
messages and leaves an empty INBOX.

**File:** `crates/mrv-testkit/src/fake_imap/handler/reader.rs`

```rust,ignore
{{#include ../../../../crates/mrv-testkit/src/fake_imap/handler/reader.rs:read_command}}
```

**What it does:** reads a line and tries to decode it. When the codec stops
at a literal (`{12}`), it sends `+` for a synchronizing literal, reads exactly
that many bytes, and tries again.
**Why it's written this way:** the codec tells us where a literal starts, so
the loop never has to understand IMAP syntax itself. Responses are written as
text rather than encoded, so the fault injection of 8.7 can change any byte,
for example to split a CRLF or drop Zimbra's space.

**File:** `crates/mrv-testkit/src/fake_imap/handler/dispatch.rs`

```rust,ignore
{{#include ../../../../crates/mrv-testkit/src/fake_imap/handler/dispatch.rs:dispatch}}
```

**What it does:** logs the command, refuses it if the state doesn't allow it,
then offers it to each extension before the base handlers.
**Why it's written this way:** this is `_dispatchCommand` and
`_enabledCommands`. A test can then check both what the server answered and
which commands the client sent, in order (Thunderbird's `playTransaction`).

**File:** `crates/mrv-testkit/src/fake_imap/extensions/mod.rs`

```rust,ignore
{{#include ../../../../crates/mrv-testkit/src/fake_imap/extensions/mod.rs:imap_extension}}
```

**What it does:** an extension adds capability names and may take over a
command.
**Why it's written this way:** `handle` is async and gets the whole session.
COMPRESS swaps the stream, IDLE waits for `DONE`, and a SASL exchange reads
more lines, so a pure "return some lines" function couldn't express them.

## Profiles

```rust,ignore
{{#include ../../../../crates/mrv-testkit/src/fake_imap/profiles.rs:profile_extensions}}
```

`FakeImap::profile(Profile::Gmail)` is the `configurations` table of
`Imapd.sys.mjs` in Rust: Cyrus, UW, Dovecot, Zimbra (with the ID of a
version whose `LIST (SUBSCRIBED)` is broken), Exchange and Gmail, plus
`ModernDovecot` for the 2.4 server `just dovecot-up` runs, which has
everything Phases 9 and 10 use: CONDSTORE, QRESYNC, MOVE, UIDPLUS, IDLE,
COMPRESS, LIST-STATUS.

## RFC 7162 without a Thunderbird fake

Thunderbird's fake server has no CONDSTORE or QRESYNC, so `condstore.rs`
and `qresync.rs` follow the RFC: `HIGHESTMODSEQ` on SELECT, `MODSEQ` in
FETCH once enabled, `CHANGEDSINCE` and `UNCHANGEDSINCE` with `[MODIFIED]`,
`VANISHED` instead of `EXPUNGE`, and the replay a `SELECT (QRESYNC (…))`
asks for:

```rust,ignore
{{#include ../../../../crates/mrv-testkit/src/fake_imap/extensions/qresync.rs:qresync_select}}
```

## Faults

```rust,ignore
{{#include ../../../../crates/mrv-testkit/src/fake_imap/handler/session.rs:write_out}}
```

Every byte the server sends passes through one function, so a test can arm
a `Fault` and watch the client cope: a reply split between CR and LF or in
the middle of a literal (the parser must read across buffers), a delay, a
connection cut after so many bytes, a canned `NO` or `BAD` for the next
command, a SELECT without `UIDNEXT`, LIST names with a trailing delimiter,
and pre-5.08 Zimbra's `UID 5MODSEQ (7)`. The quirk tests in
`crates/mrv-imap/tests/quirks_*.rs` use them.

## Real servers

`tools/docker/compose.integration.yml` runs Dovecot, Stalwart and GreenMail
on 127.0.0.1, `seed-folders.sh` gives each the same folder set, and
`crates/mrv-sync/tests/real_folders.rs` refreshes folders against all three
(`just integration-up && just test-integration`). Two things the real
servers taught the fake: GreenMail's delimiter is `.`, and Stalwart lists
names in modified UTF-7 even after `UTF8=ACCEPT`, so the client decodes a
name that still looks encoded.

## What it checks for us

The ENVELOPE and BODYSTRUCTURE tests decode the fake's own output with
`imap-codec`'s `ResponseCodec`. If the fake writes something the client can't
read, the testkit's own tests fail first.

## Try it

```bash
cargo nextest run -p mrv-testkit fake_imap
```
