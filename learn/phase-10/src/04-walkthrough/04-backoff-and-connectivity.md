# Backoff and connectivity

**In one sentence:** a lost connection is retried after a random, growing
wait, nothing is tried while the computer is offline, and the account
reconnects at once when the network returns or the laptop wakes.

**Where it lives:** `crates/mrv-sync/src/supervisor/backoff.rs` ·
`supervisor/retry_class.rs` · `supervisor/connection_state.rs` ·
`supervisor/transitions.rs` · `crates/mrv-net/src/connectivity/` ·
`crates/mrv-net/src/tcp/keepalive.rs` · `crates/mrv-core/src/connectivity.rs`,
`sleep.rs` · `apps/desktop/src/features/sync-status/connection-state/`

## The idea

When a server stops answering, retrying at once just hammers it, and many
accounts retrying in step hammer it together. So each failure waits a random
time between zero and a ceiling that doubles from 1 s up to 5 minutes. This
is "full jitter" backoff. A success starts it over.

Not every failure deserves a retry. A refused password won't fix itself:
the account waits for "Sign in again". A refused certificate won't either.
A server that answers the login with `[UNAVAILABLE]` (RFC 5530) is busy, not
saying the password is wrong. Thunderbird's `fServerUnavailable` skips the
password prompt for that, and so does `ImapError::Unavailable`.

Retrying while the computer is offline wastes the backoff, and after the
network returns the account can sit out a five-minute wait. Decision 0030
follows NetworkManager over D-Bus: offline means no attempts at all, and
online resets the backoff and connects at once. A suspend kills IDLE
sockets without a word, so logind's `PrepareForSleep(false)` makes every
account drop its connections and poll on fresh ones. TCP keepalive (first
probe after 60 s of silence) catches the dead sockets no signal reports.

All of this is one pure function, `next_state`, so every transition has a
table test, and the supervisor only carries out its effects.

## The code

**File:** `crates/mrv-sync/src/supervisor/backoff.rs`

```rust
{{#include ../../../../crates/mrv-sync/src/supervisor/backoff.rs:next_delay}}
```

**File:** `crates/mrv-sync/src/supervisor/retry_class.rs`

```rust
{{#include ../../../../crates/mrv-sync/src/supervisor/retry_class.rs:classify}}
```

**Why it's written this way:** anything not known to be permanent is
transient. A wrong guess costs one retry; the other way, it costs a dead
account.

**File:** `crates/mrv-sync/src/supervisor/connection_state.rs`

```rust
{{#include ../../../../crates/mrv-sync/src/supervisor/connection_state.rs:next_state}}
```

**File:** `crates/mrv-sync/src/supervisor/transitions.rs`

```rust
{{#include ../../../../crates/mrv-sync/src/supervisor/transitions.rs:apply}}
```

```rust
{{#include ../../../../crates/mrv-sync/src/supervisor/transitions.rs:offline}}
```

**What it does:** `apply` runs `next_state`, reports the new state as
`CoreEvent::AccountConnection`, and stops push or resets the backoff when
told. `offline` waits for the network and answers commands with an error
meanwhile.

**File:** `crates/mrv-net/src/connectivity/nm_monitor.rs`

```rust
{{#include ../../../../crates/mrv-net/src/connectivity/nm_monitor.rs:nm_state_is_online}}
```

```rust
{{#include ../../../../crates/mrv-net/src/connectivity/nm_monitor.rs:nm_start}}
```

**Why it's written this way:** `NM_STATE_CONNECTED_LOCAL` counts as online,
so a mail server on the LAN works without internet access. `zbus` was
already in the build for the keyring; it runs with the same features.

**File:** `crates/mrv-core/src/sleep.rs`

```rust
{{#include ../../../../crates/mrv-core/src/sleep.rs:forward_wakes}}
```

**File:** `crates/mrv-net/src/tcp/keepalive.rs`

```rust
{{#include ../../../../crates/mrv-net/src/tcp/keepalive.rs:set_keepalive}}
```

**File:** `apps/desktop/src/features/sync-status/connection-state/connection-state.logic.ts`

```ts
{{#include ../../../../apps/desktop/src/features/sync-status/connection-state/connection-state.logic.ts:describe_connection}}
```

## Try it

```bash
cargo nextest run -p mrv-sync backoff connection_state retry_class
cargo nextest run -p mrv-sync -E 'binary(reconnect_backoff)'
```

In the app, run `nmcli networking off`: the sync status shows "Offline".
Run `nmcli networking on`: it shows "Live" again within seconds.
