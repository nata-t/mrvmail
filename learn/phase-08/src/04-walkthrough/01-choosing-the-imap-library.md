# Choosing the IMAP library

**In one sentence:** before writing `mrv-imap`, we ran the same IMAP session
through two Rust libraries against a real Dovecot and picked the one that
covered more of what later phases need.

**Where it lives:** [decision 0009](../../../../plan/decisions/0009-imap-library.md)
· the spike, `spikes/imap-compare/`, is in commit `54d473b` (deleted after the
decision)

## The idea

Thunderbird has its own IMAP parser (`nsImapServerResponseParser.cpp`), and
most of its oddities are about real servers: a reply split across two reads,
an old Zimbra that forgets a space, an `ID` with nothing after it. We wanted a
library that parses all of IMAP correctly, plus a way to repair the few broken
lines real servers send.

Two candidates:

- **`imap-codec` + `imap-next`.** A codec for both directions, plus a
  *sans-IO* state machine. It never touches a socket. You hand it bytes with
  `enqueue_input`, and it tells you what to write and what it understood.
- **`async-imap`.** An async client with one method per command, which owns
  the socket.

## What the spike did

Both spike binaries logged in to the local Dovecot and ran the session later
phases depend on: `ENABLE QRESYNC`, `SELECT INBOX (QRESYNC (…))`,
`UID FETCH 1:* (FLAGS) (CHANGEDSINCE 1 VANISHED)`, a LIST with
`RETURN (SUBSCRIBED SPECIAL-USE)`, five seconds of IDLE, then
`COMPRESS DEFLATE`.

- **Coverage.** `imap-codec` has typed values for every QRESYNC piece: SELECT
  parameters, `VANISHED (EARLIER)` and `MODSEQ`. It also covers NAMESPACE,
  LITERAL+, SASL-IR and `literal8`. `async-imap` needed raw text for the
  QRESYNC select. It also passes VANISHED through a bounded channel that
  drops entries when it fills.
- **Quirks.** The same byte fixtures went through both parsers, split at
  awkward places. Both handled a CRLF or a literal split across reads.
  Neither parsed Zimbra's `UID 5MODSEQ (7)` or XLIST. But `imap-next` reports
  the broken line, hands back its bytes and carries on, so we can fix the
  line and parse it again. `async-imap` lost the next response as well.
- **A server for tests.** `imap-codec` parses commands too, so the fake IMAP
  server (8.1a) speaks exactly the grammar the client does.
- **Speed.** Both parse about a million FETCH lines a second, so speed didn't
  decide anything.

## The trade-off we accepted

`imap-codec` is still a `2.0.0-alpha`, so its versions are pinned exactly and
each upgrade is a planned step. Sans-IO also means `mrv-imap` writes its own
driver: TLS from `mrv-net`, DEFLATE, timeouts. That's about 90 lines in the
spike. We wanted that control anyway. Thunderbird starts COMPRESS only after
login, and decompresses the bytes it already read first, which is easiest to
get right when the code doing the reading is ours.

## Try it

```bash
git show 54d473b:plan/decisions/0009-imap-library.md | less
```

To rerun the spike, check out `54d473b`, start Dovecot with `just dovecot-up`,
and run `cargo run --manifest-path spikes/imap-compare/Cargo.toml --bin next`
(or `--bin async`, `--bin quirks`, `--release --bin throughput`).
