# Run it

## In the browser, no Rust needed

```bash
just dev-web
```

The mock transport serves two accounts: a Dovecot-shaped one (`Projects` →
`Launch`, `Café`, an `Unsubscribed` folder) and a Gmail-shaped one
(`[Gmail]` with All Mail, Sent Mail, Spam and Trash). Try:

| Do | See |
|---|---|
| Hover **Projects**, click the caret | Launch folds away; reload, it stays folded |
| **⋯** next to an account, **Show unsubscribed folders** | `Unsubscribed` appears |
| Click **Café** | "Messages for this folder haven't been downloaded yet" |
| Click **[Gmail]** | It only folds; the level can't be opened |

![The Gmail tree with its [Gmail] level](images/gmail-tree.png)

## Against real servers

```bash
just integration-up          # Dovecot, Stalwart and GreenMail, seeded
cargo run -q -p mrv-cli -- sync folders <account-id>
just test-integration        # the real-server tests
just integration-down
```

In the desktop app (`just dev`), add an account for `alice@mrv.test` on
`127.0.0.1:10993` (the password is in `tools/docker/dovecot/users`), accept
the self-signed certificate, and the seeded tree appears. Then:

```bash
docker exec mrv-integration-dovecot-1 doveadm mailbox create -s -u alice@mrv.test Projects/2028
```

**Refresh folders** in the account menu shows it under Projects; delete it
and refresh, it goes. Stop the container and the account's dot turns red;
start it and the supervisor reconnects within its backoff.

## The benchmark

```bash
just bench-folders
```

Times a whole refresh of 500 folders on the fake server and 100 on the
integration Dovecot (`tools/docker/seed-bench-folders.sh` creates and
removes them). The numbers are in `bench/baseline.json` under
`folder_refresh`.
