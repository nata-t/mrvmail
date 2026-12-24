# Tests

| Test | Location | Covers |
|---|---|---|
| Connect and STARTTLS | `crates/mrv-imap/src/connection/connect_tests.rs` | `test_imapStartTLS.js`, `test_starttlsFailure.js`, `test_imapPreAuthUntaggedIgnored.js` |
| Auth | `crates/mrv-imap/src/auth/login_tests.rs` | Mechanism order, `test_imapPasswordFailure.js`, the CRAM-MD5 quirks |
| Session setup | `crates/mrv-imap/src/connection/session_setup_tests.rs`, `compress_tests.rs` | ENABLE, ID, COMPRESS |
| Pool | `crates/mrv-imap/src/connection/pool_tests.rs` | Reuse rules, limits, idle expiry |
| Namespaces and LIST | `crates/mrv-imap/src/folders/*_tests.rs` | `test_imapNamespaceComma.js`, `test_imapNamespaceRootMailbox.js`, `test_listSubscribed.js`, `test_lsub.js`, modified UTF-7 |
| Special use | `crates/mrv-imap/src/folders/special_use_tests.rs`, `special_names_tests.rs` | Attributes, names, the Trash rule (`test_imapTrashDiscovery.js`) |
| Quirks | `crates/mrv-imap/tests/quirks_*.rs` | CRLF and literal splits, long lines, huge sequence numbers, Zimbra, trailing delimiters, Gmail's INBOX |
| Backend | `crates/mrv-sync/src/imap_backend/imap_backend_tests.rs` | Discovery through the pool, STATUS, `test_mailboxes.js` |
| Reconcile | `crates/mrv-sync/src/folder_sync/reconcile_tests.rs` | `test_reconcile.js`, `test_mailboxes.js`, `test_imapDeleteFolderDotDelimiter.js` |
| Apply and counts | `crates/mrv-sync/src/folder_sync/apply_tests.rs`, `counts_tests.rs`, `refresh_tests.rs` | Parents first, sort order, LIST-STATUS, `test_dontStatNoSelect.js`, `test_imapOutOfStepResponse.js` |
| Supervisor | `crates/mrv-sync/src/supervisor/supervisor_tests.rs`, `crates/mrv-core/tests/sync_service.rs` | States, backoff, a refused login, start and stop with the account list |
| Fake server | `crates/mrv-testkit/src/fake_imap/**/*_tests.rs` | Every command and extension, RFC 7162, profiles, faults |
| Real servers | `crates/mrv-sync/tests/real_folders.rs` | Dovecot, Stalwart and GreenMail (`just integration-up`) |
| Folder tree UI | `apps/desktop/src/features/folder-tree/**/*.test.ts(x)`, `features/sidebar/accounts-section/*.test.tsx` | Nesting, icons, folding, the account menu, the status dot |
| Copies pickers | `apps/desktop/src/features/account-settings/copies-page/copies-page.test.tsx` | Picking a folder by server path |
| E2E | `apps/desktop/e2e/folder-tree.spec.ts` | Fold across a reload, the unsubscribed toggle, the Gmail tree |

```bash
just test
just integration-up && just test-integration
```

The fake server's faults (`Fault::*`) and profiles (`Profile::*`) are the
levers: a test arms a fault or picks a profile and watches the client cope,
as Thunderbird's tests patch `Imapd.sys.mjs` handlers.
