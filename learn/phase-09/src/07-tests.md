# Tests

| What | Where | Run |
|---|---|---|
| UID sets: parse and print, set laws against `BTreeSet`, both chunkings | `crates/mrv-types/src/uid_set/uid_set_tests.rs`, `crates/mrv-types/tests/prop_uid_set.rs` | `cargo nextest run -p mrv-types uid_set` |
| Sync state and the UID view of locations | `crates/mrv-store/src/repos/sync_state/sync_state_tests.rs` | `cargo nextest run -p mrv-store sync_state` |
| Strategy table | `crates/mrv-sync/src/folder_sync/strategy.rs` | `cargo nextest run -p mrv-sync strategy` |
| Header fetch against the fake server; unsolicited replies | `crates/mrv-imap/src/messages/fetch_headers_tests.rs` | `cargo nextest run -p mrv-imap fetch_headers` |
| Flag mapping | `crates/mrv-imap/src/messages/flags.rs` | `cargo nextest run -p mrv-imap flags` |
| Header to ingest row; attachment rules over `BODYSTRUCTURE` | `crates/mrv-sync/src/folder_sync/header_mapping_tests.rs` | `cargo nextest run -p mrv-sync header_mapping` |
| `AdjustChunkSize` table | `crates/mrv-sync/src/folder_sync/adaptive_size.rs` | `cargo nextest run -p mrv-sync adaptive_size` |
| 5,000 headers newest first; resume after a cut | `crates/mrv-sync/src/folder_sync/initial_sync_tests.rs` | `cargo nextest run -p mrv-sync initial_sync` |
| Snippets from previews; the job | `crates/mrv-sync/src/folder_sync/snippets_tests.rs` | `cargo nextest run -p mrv-sync snippets` |
| Convergence under random mutations, four profiles, with and without a dropped connection | `crates/mrv-sync/tests/prop_sync_converges.rs` | `PROPTEST_CASES=1000 cargo nextest run -p mrv-sync --test prop_sync_converges` |
| Thunderbird's scenarios, one file each | `crates/mrv-sync/tests/tb_*.rs` | `cargo nextest run -p mrv-sync --test 'tb_*'` |
| Flags, expunges and an append on the real Dovecot | `crates/mrv-sync/tests/real_message_sync.rs` | `cargo nextest run --profile integration -p mrv-sync real_message_sync` |
| Gmail: folder list and the newest 500 Inbox headers | `crates/mrv-sync/tests/smoke_live_sync.rs` | `just smoke-live` |

## One test explained

`an_interrupted_sync_resumes_where_it_stopped` wraps the real IMAP backend
in one that returns a connection-reset error on the second header batch.
The first run fails after 500 of 1,200 messages, and the test checks that
exactly those 500, the newest UIDs, were committed and that the sync state
holds the UIDVALIDITY but no `last_sync_at`. The second run, with the plain
backend, reports 700 fetched and leaves 1,200 rows: the difference between
`UID SEARCH ALL` and `known_uids` is the whole resume logic.
