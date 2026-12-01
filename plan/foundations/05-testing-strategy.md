# Testing strategy

Tests prove each phase's result, and they protect it in every later phase.

## Test levels

| Level | Tool | Where | What it covers |
|---|---|---|---|
| Rust unit | `cargo nextest` | next to the code (`mod tests`) | Pure logic: parsers, threading, query builder, state machines |
| Rust property | `proptest` | `crates/<crate>/tests/prop_*.rs` | Invariants. Sync converges to the server state; threading is independent of arrival order; the MIME round trip holds |
| Rust snapshot | `insta` | next to the code | Parsed MIME trees, generated SQL, sanitized HTML |
| Rust integration | `cargo nextest` + `mrv-testkit` fake servers | `crates/<crate>/tests/*.rs` | Protocol flows against scriptable servers |
| Real-server integration | Docker: Dovecot, Stalwart, GreenMail | `crates/mrv-sync/tests/real_*.rs` (`integration` profile) | The same flows against real implementations |
| Live-provider smoke | Gmail and Microsoft test accounts | `just smoke-live` (manual, never in CI) | OAuth and provider quirks. Credentials come from `.env.local` |
| Fuzz | `cargo-fuzz` | `crates/<crate>/fuzz/` | MIME parser, IMAP response parser, sanitizer, query parser (phase 27; seeds start earlier) |
| Benchmark | `criterion` + `mrv-bench` | `crates/mrv-bench` | Budgets in [13-performance-budgets.md](13-performance-budgets.md) |
| TS unit | Vitest | `*.test.ts` next to the code | `.logic.ts` files, stores, query helpers |
| Component | Vitest + Testing Library | `*.test.tsx` next to the component | Rendering, interactions, a11y roles |
| E2E (browser) | Playwright + `MockTransport` | `apps/desktop/e2e/<feature>.spec.ts` | User flows with fixture data |
| Visual regression | Playwright `toHaveScreenshot` | `apps/desktop/e2e/visual/` | Design-system components and key screens (phase 2.7) |
| E2E (desktop) | WebdriverIO + `tauri-driver` | `apps/desktop/e2e-desktop/` | A few smoke flows in the real Tauri app with a real core and fake servers |

## Fake servers (`crates/mrv-testkit`)

These are ported from Thunderbird's `TB/mailnews/test/fakeserver/`:

- `fake_imap`:
  - A mailbox model plus a command handler, built from `Imapd.sys.mjs`.
  - Extensions are switched on one by one, like Thunderbird's `mixinExtension`:
    IDLE, MOVE, UIDPLUS, CONDSTORE, QRESYNC, COMPRESS, ID, NAMESPACE,
    SPECIAL-USE, GMAIL, OAUTH2.
  - **Server profiles** match `configurations` in `Imapd.sys.mjs`: Cyrus, UW,
    Dovecot, Zimbra, Exchange, GMail.
- `fake_smtp`: from `Smtpd.sys.mjs`, with PLAIN, LOGIN, CRAM-MD5 and XOAUTH2 auth.
- `fake_pop3`: from `Pop3d.sys.mjs` (phase 20).
- `fake_nntp` (33), `fake_ews` and `fake_graph` (21, from `EwsServer.sys.mjs`
  and `GraphServer.sys.mjs`), `fake_carddav` (22), `fake_caldav` (24) and
  `fake_oauth` (7). The HTTP fakes use axum as a testkit dev-dependency.
- **Built from the RFCs, not from Thunderbird:**
  - Thunderbird's fake IMAP server has no CONDSTORE or QRESYNC, so ours are
    written from RFC 7162.
  - Thunderbird has no OAUTHBEARER, so ours is written from RFC 7628.
- `mrv dev serve-imap|serve-pop3|serve-ews|serve-graph|serve-carddav|serve-caldav`
  runs any fake server by hand, for manual checks.
- **Fault injection** on every fake server:
  - drop the connection after N bytes,
  - slow responses,
  - split CRLF across reads (see `TB/mailnews/imap/src/nsImapServerResponseParser.cpp`),
  - return `NO` or `BAD` for a given command.
- **A transcript recorder** (`crates/mrv-testkit/src/transcript.rs`). Every test can print the exact protocol
  conversation when it fails.

## Porting Thunderbird's tests

When a phase covers a behavior that Thunderbird tests, the phase lists those test
files. For each one:

1. Read the scenario.
2. Write the matching Rust integration test. Name it after the original, for
   example `test_imap_move.rs` ← `TB/mailnews/imap/test/unit/test_imapMove.js`.
3. Note where it came from in a comment at the top of the test.

## Fixtures and corpus

- **Small fixtures** live in `crates/mrv-testkit/fixtures/`:
  - `.eml` files per MIME case (multipart/alternative, related, nested rfc822,
    broken charset, huge headers, …),
  - small `.mbox` files.
- **The benchmark corpus** is made by `mrv corpus generate --messages 500000
  --folders 100 --seed 42`. It builds realistic messages with deterministic
  threads, attachments and charsets. The output is gitignored.
- **UI fixtures**: each feature's `<feature>.fixtures.ts` feeds `MockTransport`.
  Fixtures are typed with the generated bindings, so they break when Rust types
  change.

## Rules

- **Every step that adds behavior adds tests in the same commit.**
- **Every bug fix starts with a failing test.**
- **No sleeps in tests.** Use fake clocks (`tokio::time::pause`) and explicit
  synchronization.
- **Tests never touch the network** except in the `integration` and `smoke-live`
  profiles.
- **Coverage is reported but isn't a gate.** Each phase's done criteria name the
  tests that must exist.

## Manual testing in every phase

Every phase file has a **manual checks** list. Each check is written as
*action → what you should see*, and the user can do them in the running app.
Screenshots of the results go into the phase's learning site (Overview page).
