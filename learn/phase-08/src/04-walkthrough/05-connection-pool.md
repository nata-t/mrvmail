# The connection pool

**In one sentence:** `ImapPool` keeps a few signed-in connections per
server and hands them out by Thunderbird's rules, so work in one folder
doesn't have to wait for work in another.

**Where it lives:** `crates/mrv-imap/src/connection/` · `pool.rs` ·
`pool_state.rs` · `pooled.rs` · `pool_limits.rs` · `selection.rs`

## The idea

Opening an IMAP connection is slow (TCP, TLS, login, setup), and servers
limit how many one account may hold. So connections are kept and reused.
Which one a job gets matters too: a connection already in the right folder
skips a SELECT.

`checkout(Purpose)` asks for one of two things: a connection for a mailbox,
or any signed-in connection (LIST, STATUS). The pool never opens connections
itself. A `Connector` does that, and the account supervisor (8.6.5) provides
it, so the pool knows nothing about accounts or passwords.

## The rules

```rust,ignore
{{#include ../../../../crates/mrv-imap/src/connection/pool_state.rs:choose}}
```

This is `nsImapIncomingServer::GetImapConnection`:

1. A free connection already in the mailbox wins.
2. If a busy connection is in that mailbox, wait for it, rather than
   selecting the same mailbox twice.
3. Under the limit, a mailbox job opens a new connection even when a free
   one exists, because reusing it would push its own mailbox out.
4. Otherwise take a free connection, preferring one with no mailbox.
5. Otherwise wait in line. Waiters are served in order: a connection that
   comes back goes straight to the first one that may use it.

When more than one connection is allowed, the INBOX connection is kept for
INBOX. Phase 10 uses it for IDLE.

## Leases

```rust,ignore
{{#include ../../../../crates/mrv-imap/src/connection/pool.rs:checkout}}
```

A `PooledConn` is a lease. It derefs to the `ImapConnection`, and dropping
it gives the connection back. A connection that timed out, broke, or got a
reply out of step is never given back. The pool forgets it and lets the next
waiter open a fresh one.

## Limits

- **How many:** `imap.max_connections`. Unset or 0 means 5, a negative
  value means 1, as `GetMaximumConnectionsNumber` does. Gmail gets 10, below
  Google's limit of about 15 per account, which the user's other clients
  share.
- **How long a free connection lives:** 29 minutes, Thunderbird's
  `ConnectionTimeOut`, just under the 30 minutes a server may wait.
- **A check before reuse:** a connection free for over 5 minutes gets a
  `NOOP` first. If that fails, it's dropped and another is used. This is an
  mrvmail addition; a NAT router may have cut the connection silently.

## Try it

```bash
cargo nextest run -p mrv-imap pool
```
