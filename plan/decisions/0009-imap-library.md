# 0009: IMAP library

- Status: Accepted
- Date: 2026-12-24
- Phase: 8.1

## Context
`mrv-imap` (8.2 onward) needs an IMAP parser and command encoder that cover
everything Phases 8–19 use: CONDSTORE and QRESYNC (RFC 7162) for flag and
expunge sync, IDLE, MOVE, UIDPLUS, ENABLE, ID, NAMESPACE, LIST-EXTENDED and
SPECIAL-USE, COMPRESS=DEFLATE, literals (synchronizing, LITERAL+, `literal8`),
UTF8=ACCEPT, SASL-IR and BINARY. It has to survive the server quirks
Thunderbird works around (`TB/mailnews/imap/src/nsImapServerResponseParser.cpp`):
responses split across reads, pre-5.08 Zimbra's `UID 5MODSEQ (7)`, an `ID`
with no argument, huge sequence numbers, very long lines. The fake IMAP server
(8.1a) should parse commands with the same codec, so client and server agree
on the grammar.

Two candidates, both MIT OR Apache-2.0:

1. **`imap-codec` 2.0.0-alpha.10 + `imap-next` 0.3.4** (types in
   `imap-types` 2.0.0-alpha.8). A complete codec for both directions and a
   sans-IO client and server state machine: the caller does the reading and
   writing.
2. **`async-imap` 0.12.0** (parser `imap-proto` 0.17.0). An async client that
   owns the stream and exposes one method per command.

### The spike
`spikes/imap-compare/` (deleted with this record; see commit 54d473b) ran
the same session through both against the local Dovecot 2.4.5
(`just dovecot-up`): TLS, LOGIN, CAPABILITY, three APPENDs, STORE, EXPUNGE, `ENABLE QRESYNC`, STATUS, `SELECT INBOX (QRESYNC (<uidvalidity> 1))`,
`UID FETCH 1:* (FLAGS) (CHANGEDSINCE 1 VANISHED)`, a raw
`LIST "" "*" RETURN (SUBSCRIBED SPECIAL-USE)`, IDLE for 5 s, then
`COMPRESS DEFLATE` followed by NOOP and LIST over the compressed stream.

- `--bin next`: finished in 5.13 s. COMPRESS needed a 90-line driver of our
  own (tokio-rustls plus `flate2` raw DEFLATE), because `imap-next`'s bundled
  `Stream` has no compression; NOOP and LIST over DEFLATE took 170 bytes on
  the wire.
- `--bin async`: finished in 5.91 s. The SELECT with QRESYNC and the
  LIST-EXTENDED command had to be sent as text through `run_command`, and
  their replies read by hand with `read_response`.
- `--bin quirks`: the fixtures in the table below, fed chunk by chunk through
  `imap_next::client::Client` and through `async_imap::Client` over a
  chunked reader.
- `--bin throughput` (release): 100 000 `FETCH (UID FLAGS MODSEQ)` lines,
  6.2 MB in 16 kB chunks: `imap-next` 98 ms, `async-imap` 69 ms. Both are
  about a million responses a second, far inside the sync budgets (B8, B9).

## Coverage

S = shown in the spike session against Dovecot, Q = shown by the quirks run,
src = read in the crate source (links at the end).

| Feature | imap-codec + imap-next | async-imap |
|---|---|---|
| CONDSTORE/QRESYNC: `HIGHESTMODSEQ` | Supported: STATUS item and `[HIGHESTMODSEQ]` code (S, Q) | Supported: `status.highest_modseq` and the code (S, Q) |
| `MODSEQ` fetch item | Supported: `MessageDataItem::ModSeq` (S) | Supported: `Fetch::modseq` (S) |
| `CHANGEDSINCE` | Supported: `FetchModifier::ChangedSince` [src][t-mod] (S) | Partial: written into the query text (S) |
| `VANISHED (EARLIER)` | Supported: `Data::Vanished` in the normal event stream (S, Q) | Partial: parsed, but delivered only through `unsolicited_responses`, a bounded(100) channel filled with `try_send`, so a large reply drops entries [src][a-uns] (S) |
| SELECT parameters (`CONDSTORE`, `QRESYNC (…)`) | Supported: `SelectParameter::{CondStore, QResync}` [src][t-sel] (S) | Missing: `select_condstore` only; QRESYNC sent as text and the reply read by hand (S) |
| `UNCHANGEDSINCE`, `[MODIFIED]` | Supported: `StoreModifier`, `Code::Modified` [src][t-mod] | Missing (text query; code not parsed) |
| IDLE | Supported: `CommandBody::Idle`, `set_idle_done` (S) | Supported: `idle()`, `wait_with_timeout` (S) |
| MOVE | Supported: `CommandBody::Move` [src][t-cmd] | Supported: `mv`, `uid_mv` [src][a-cli] |
| UIDPLUS: `APPENDUID`, `COPYUID`, `UID EXPUNGE` | Supported: codes and `ExpungeUid` (Q) | Partial: codes parse (Q), but `append()` returns `()` and drops `APPENDUID` [src][a-cli] |
| ENABLE | Supported: `CommandBody::Enable`, `Data::Enabled` (S); QRESYNC goes through `CapabilityEnable::Other` | Partial: no method; `* ENABLED` comes back as `Capabilities` (S) |
| ID | Supported: `CommandBody::Id`, `Data::Id` (Q `ID NIL`) | Supported: `id()`, `id_nil()` (Q `ID NIL`) |
| NAMESPACE | Supported: `Data::Namespace`, including a comma inside a prefix (Q) | Missing: `imap-proto` has no NAMESPACE parser; the reply is a parse error (Q) |
| LIST-EXTENDED: selection and `RETURN` options | Missing in the command type (`List { reference, mailbox_wildcard }` only) [src][t-cmd]; a raw write through our own driver worked and the reply parsed (S) | Partial: written as text (S) |
| LIST-EXTENDED: extended data (`CHILDINFO`, `OLDNAME`) | Missing: the line is a parse error (Q); only sent for `RECURSIVEMATCH`, which we don't use | Missing: parse error (Q) |
| SPECIAL-USE attributes | Supported as `FlagNameAttribute::Extension` atoms (S) | Supported as `NameAttribute::Extension` (S) |
| XLIST | Missing: parse error (Q); rewriting `XLIST` to `LIST` and decoding again works (Q) | Missing: parse error (Q) |
| COMPRESS=DEFLATE | Partial: command and `[COMPRESSIONACTIVE]` code; the stream is ours to deflate, 90 lines with `flate2` (S) | Supported: `compress()` with the `compress` feature (S) |
| Synchronizing literals | Supported, including the server rejecting one (`Event::CommandRejected`) (S) | Supported for APPEND (S) |
| LITERAL+ / LITERAL- | Supported: `LiteralMode::NonSync` (S); the 4096-byte LITERAL- limit is the caller's check | Missing: APPEND always waits for the continuation [src][a-cli] |
| `literal8` (BINARY) | Supported: `LiteralOrLiteral8`, `MessageDataItem::Binary` (Q) | Missing: parse error (Q) |
| UTF8=ACCEPT | Supported: `ext_utf8` feature, `CapabilityEnable::Utf8` [src][t-en] | Partial: strings decoded with `from_utf8_lossy`; no ENABLE method [src][p-core] |
| SASL-IR | Supported: `Authenticate { initial_response }` [src][t-cmd] | Missing: `authenticate` always waits for a continuation [src][a-cli] |
| BINARY fetch | Supported: `BINARY[…]`, `BINARY.SIZE` (Q) | Missing (literal8 fails, Q) |
| STARTTLS | Supported: `starttls` feature, `Options::discard_greeting` for the restart | Supported: `Client::new` over the upgraded stream |
| Server side (commands parsed for the fake server) | Supported: `CommandCodec` and `imap_next::server::Server` | Missing: client-only parser |

How a missing item would be added with option 1: the LIST-EXTENDED `RETURN`
options and XLIST go upstream as `imap-types` patches (both crates are
maintained in the open and take pull requests); until a release has them,
`mrv-imap` writes those two commands itself through the driver it owns, and a
small rectify step rewrites the lines the parser returns as `MalformedMessage`
(XLIST → LIST, Zimbra's missing space, a bare `ID`) and decodes them again
with `ResponseCodec`. With option 2, SELECT parameters, NAMESPACE, LITERAL+,
SASL-IR and literal8 would need patches to two crates (`imap-proto` and
`async-imap`), and VANISHED delivery would need a design change in
`async-imap`.

## Quirk fixtures

| Fixture | imap-next | async-imap |
|---|---|---|
| CRLF split across two reads | Parsed | Parsed |
| Literal split in the middle of its bytes | Parsed | Parsed |
| Zimbra `UID 5MODSEQ (7)` | `MalformedMessage` with the discarded line; rewritten and decoded again, it parses | Parse error |
| `* ID NIL` | `Data::Id { parameters: None }` | `Id(None)` |
| `* ID` with no argument (`test_imapIDNoParenGroup.js`) | `MalformedMessage` (dropped; the rectify step can turn it into `ID NIL`) | Parse error |
| FETCH 16777217 and 1073741823 (`test_imapHugeFetchIndex.js`) | Parsed | Parsed |
| 100 kB line (`test_imapLongLine.js`) | Parsed; with `max_response_size = 64 kB` it fails with `ResponseTooLong`, Thunderbird's behavior | Parsed; no limit option |
| Bad line followed by a good one | Bad line reported, next line parsed | Error, and the next line is lost with it |
| `VANISHED (EARLIER)`, `[HIGHESTMODSEQ]` | Parsed | Parsed |
| `APPENDUID`, `COPYUID` | Parsed | Parsed |
| NAMESPACE with a comma in a prefix (`test_imapNamespaceComma.js`) | Parsed | Parse error |
| `literal8` in a FETCH | Parsed | Parse error |
| `CHILDINFO` extended data | Parse error | Parse error |
| XLIST | Parse error (fixed by the rewrite) | Parse error |
| Modified UTF-7 name `Entw&APw-rfe` | Kept raw | Kept raw |

Neither decodes modified UTF-7; `mrv-imap` does that itself (8.4.2), so the
raw name stays available for commands.

## Testability and maintenance

| | imap-codec + imap-next | async-imap (+ imap-proto) |
|---|---|---|
| Byte fixtures | `Client::enqueue_input` and `next()`: no runtime, no socket, any chunking | Needs a mock `AsyncRead + AsyncWrite` and a runtime |
| Same codec in the fake server | Yes: `CommandCodec`, `ResponseCodec` encoding, `imap_next::server::Server` | No |
| Releases since 2025-12-24 | imap-codec 4 (alpha.7–10), imap-types 3, imap-next 1 (0.3.4, 2026-02-18) | async-imap 3 (0.11.2–0.12.0), imap-proto 2 |
| Open issues (GitHub, 2026-12-24) | imap-codec 53, imap-next 26 | async-imap 20, imap-proto 12 |
| Last push | imap-codec 2026-12-21, imap-next 2026-04-24 | async-imap 2026-12-16, imap-proto 2026-12-16 |
| Users (crates.io reverse dependencies) | imap-codec 10, imap-next 2 | async-imap 70, imap-proto 32 |
| MSRV | 1.85 | 1.88 (imap-proto 1.70) |
| License | MIT OR Apache-2.0 | MIT OR Apache-2.0 |
| Stability | Pre-release (`2.0.0-alpha`): API changes between alphas | Stable 0.x releases; used by Delta Chat (chatmail) |
| Runtime | None (sans-IO); we drive it with tokio | tokio through the `runtime-tokio` feature; also pulls `async-channel`, `stop-token`, `pin-utils` |

## Options
1. **`imap-codec` + `imap-next`.** Pros: the widest typed coverage of what we
   need (all of QRESYNC, NAMESPACE, LITERAL+, SASL-IR, literal8, UTF8); the
   same codec parses commands in the fake server; sans-IO means we own TLS
   (`mrv-net`), COMPRESS, timeouts and the pool, which 8.2–8.3 build anyway,
   including Thunderbird's "inflate the bytes already read" order; it keeps
   going after a bad line and hands back the bytes for a rectify step; byte
   fixtures need no runtime. Cons: alpha releases, so versions are pinned
   exactly and each upgrade is a deliberate step; a small user base and one
   main maintainer; LIST-EXTENDED options and XLIST need a patch or our own
   writes; we write the COMPRESS layer (done in the spike).
2. **`async-imap`.** Pros: stable releases and more users; COMPRESS, IDLE
   and most commands ready-made; a slightly faster parser. Cons: no SELECT
   parameters, no NAMESPACE, LITERAL+, SASL-IR or literal8; VANISHED can be
   dropped from a bounded channel; a parse error loses the following
   response; client-only, so the fake server would need its own parser; the
   library owns the stream, which fits badly with our pool, timeouts and
   COMPRESS ordering.

## Decision
Option 1, approved by the user on 2026-12-24: `imap-codec`
and `imap-next`, pinned with `=` to `2.0.0-alpha.10` and `0.3.4`, with the
features `ext_condstore_qresync`, `ext_id`, `ext_namespace`, `ext_utf8` and
`starttls`.

- `mrv-imap` owns the I/O driver: an `mrv-net` TLS stream, optional raw
  DEFLATE, per-command timeouts.
- A rectify step handles `MalformedMessage` for the known quirks (Zimbra
  UID/MODSEQ, XLIST, a bare `ID`). Anything else is logged and the line is
  dropped, as Thunderbird does.
- LIST-EXTENDED `RETURN` options and XLIST are written by `mrv-imap` and
  proposed upstream.
- The fake IMAP server (8.1a) parses commands with `CommandCodec` and
  encodes responses with `ResponseCodec`.

## Consequences
- 8.2–8.3 build the driver, COMPRESS and timeouts that option 2 would have
  hidden. The spike was deleted with this record; its driver is
  `spikes/imap-compare/src/next_driver.rs` in commit 54d473b.
- Upgrading `imap-codec` is a planned task with the fake server and quirk
  tests as the safety net. Revisit this record when 2.0.0 is released, or if
  the crates go a year without a release.
- If upstream rejects the LIST-EXTENDED or XLIST patches, our own writes stay
  in `mrv-imap/src/folders/list.rs`.

[t-mod]: https://docs.rs/imap-types/2.0.0-alpha.8/imap_types/command/enum.FetchModifier.html
[t-sel]: https://docs.rs/imap-types/2.0.0-alpha.8/imap_types/command/enum.SelectParameter.html
[t-cmd]: https://docs.rs/imap-types/2.0.0-alpha.8/imap_types/command/enum.CommandBody.html
[t-en]: https://docs.rs/imap-types/2.0.0-alpha.8/imap_types/extensions/enable/enum.CapabilityEnable.html
[a-cli]: https://docs.rs/async-imap/0.12.0/async_imap/struct.Session.html
[a-uns]: https://docs.rs/async-imap/0.12.0/src/async_imap/client.rs.html
[p-core]: https://docs.rs/imap-proto/0.17.0/src/imap_proto/core.rs.html
