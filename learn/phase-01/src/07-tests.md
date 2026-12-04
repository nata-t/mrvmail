# Tests

| What | Where | Covers |
|---|---|---|
| ID serialization | `crates/mrv-types/src/ids.rs` | IDs serialize as plain numbers |
| Pragmas | `crates/mrv-store/src/db/open.rs` | WAL and the other pragmas; WAL refused is an error |
| Migrations | `crates/mrv-store/src/db/migrate.rs` | Valid, idempotent, version 1 |
| Creation metadata | `crates/mrv-store/src/db/meta.rs` | Written once, never overwritten |
| Store | `crates/mrv-store/src/store_tests.rs` | Open, reopen, file size |
| Core opens | `crates/mrv-core/tests/open_core.rs` | Data folder created with mode 0700; `info()` values |
| Events, config, logging | `crates/mrv-core/src/` | Bus fan-out, `MRV_DATA_DIR`, daily log file |
| `mrv info` text | `crates/mrv-cli/src/commands/info.rs` | Sizes and alignment |
| Line counting | `tools/check-file-sizes/src/count_tests.rs` | Blank and comment lines skipped, attributes counted |
| Status card | `apps/desktop/src/features/app-status/app-status.test.tsx` | The four values; the error state |
| Size formatting | `apps/desktop/src/features/app-status/app-status.logic.test.ts` | Bytes, KB, MB |
| E2E | `apps/desktop/e2e/app-status.spec.ts` | Browser mode shows the card |

That is 34 Rust tests, 5 Vitest tests and 1 Playwright test.

```bash
just test   # Rust and Vitest
just e2e    # Playwright
```

## One test explained

```rust
{{#include ../../../crates/mrv-store/src/store_tests.rs}}
```

`reopening_is_idempotent` closes the store, then opens it again with a
*different* core version. The schema stays at 1 and `core_version_at_create`
keeps the first version: the metadata really is written only once.
