# Proving convergence

**In one sentence:** random server changes, Thunderbird's own scenarios, a
real Dovecot and the stopwatch all agree that a sync ends with the local
folder equal to the server.

**Where it lives:** `crates/mrv-sync/tests/prop_sync_converges.rs` ·
`crates/mrv-sync/tests/tb_*.rs` · `crates/mrv-sync/tests/real_message_sync.rs`
· `crates/mrv-bench/src/imap_sync.rs`

## The idea

Every strategy in this phase was tested on its own. The property test asks
the question that matters instead: after *any* sequence of appends,
expunges, flag and keyword changes and UIDVALIDITY bumps, does one
`sync_folder` leave the store equal to the server? `proptest` generates
rounds of mutations and runs them on four fake servers: `ModernDovecot`
(QRESYNC), a CONDSTORE-only Dovecot, the plain Dovecot and Zimbra. Half the
cases also drop the connection 300 bytes into the sync, so the resume paths
are covered too. After each sync three things must hold: the UID → (flags,
keywords) view matches the server's, no message is stored twice or left
without a location, and a second sync writes nothing. Default runs use 24
cases per profile; `PROPTEST_CASES=1000` is the budget the plan asks for,
and the regression file is not kept, since a seed that fails is a bug to
fix, not a case to replay.

The test caught two real bugs. `fetch_new` counted the UIDs it asked for,
not the headers it got, so a Zimbra sync reported one added message when a
UID had vanished between `SELECT` and `FETCH`. And `replace_keywords`
reported a change whenever a message had keywords, so a no-op sync said one
flag changed. The real Dovecot found a third: with `known-uids` given, it
answers the QRESYNC `SELECT` only for those UIDs, so new mail never appeared
in the reply. The QRESYNC path now also fetches everything above the highest
known UID and runs the `EXISTS` count check, as the CONDSTORE path did.

The fourteen `tb_*` tests port Thunderbird's xpcshell scenarios one file
each: chunked bodies and the chunk that ends between CR and LF, the
truncated offline body, flag changes on every strategy, the high-water mark,
autosync ordering and its stops. Each file names its source in the first
line. `real_message_sync` runs in the `integration` profile against the
Dovecot of `just dovecot-up`: `load-corpus.sh` fills INBOX with 2,000
generated messages through `doveadm import`, the test syncs, then another
client marks ten read, expunges five and appends one with `doveadm`, and the
QRESYNC sync must report exactly `(1, 5, 10)` and match `doveadm fetch`.

The two budgets are measured on the same Dovecot with 50,000 messages:
B8, the first header sync, took 11.0 s against a limit of 30; B9, an
unchanged QRESYNC sync, 51 ms against 200. Both figures live in
`bench/baseline.json`.

## The code

**File:** `crates/mrv-sync/tests/prop_sync_converges.rs`

```rust
{{#include ../../../../crates/mrv-sync/tests/prop_sync_converges.rs:converges}}
```

**File:** `crates/mrv-sync/tests/real_message_sync.rs`

```rust
{{#include ../../../../crates/mrv-sync/tests/real_message_sync.rs:real_message_sync}}
```

**File:** `crates/mrv-bench/src/imap_sync.rs`

```rust
{{#include ../../../../crates/mrv-bench/src/imap_sync.rs:timed_dovecot_sync}}
```

## Try it

```bash
PROPTEST_CASES=1000 cargo nextest run -p mrv-sync --test prop_sync_converges
cargo nextest run -p mrv-sync --test 'tb_*'
just dovecot-up
cargo nextest run --profile integration -p mrv-sync real_message_sync
just bench-imap
```
