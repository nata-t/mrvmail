# Run it

## The app against the local Dovecot

```bash
just dovecot-up
tools/docker/load-corpus.sh --messages 50000
just dev
```

Add the Dovecot account (`alice@mrv.test`, IMAPS 127.0.0.1:10993, the
password in `tools/docker/dovecot/users`) and watch the footer: "Syncing
Inbox — 12,400 of 50,000", rows arriving newest first, "Up to date" in
well under 30 s. Quit during the sync and start again: it continues from the
UIDs it has. Then, from another client or with `doveadm`, mark messages
read, expunge some and append one, and press **Sync now** in the popover.

## From the command line

```bash
cargo run -q -p mrv-cli -- sync folder 1 INBOX --stats
```

prints the strategy the planner chose, what changed and how long it took.

## In the browser

`just dev-web` runs the app on the mock transport; `?sync=offline` and
`?sync=error` start the first account offline or with a folder error, which
is how `e2e/sync-status.spec.ts` and the screenshots on these pages were made.

## Tests and budgets

```bash
cargo nextest run -p mrv-sync -p mrv-imap -p mrv-types
PROPTEST_CASES=1000 cargo nextest run -p mrv-sync --test prop_sync_converges
cargo nextest run --profile integration -p mrv-sync real_message_sync
just bench-imap
just smoke-live
```
