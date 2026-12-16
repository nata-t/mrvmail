# Run it

Generate a mailbox to import: 100,000 made-up messages in one mbox, the same
bytes on every machine.

```bash
cargo run -q -p mrv-cli -- corpus generate --messages 100000 --folders 1 --seed 42 --out .devdata/corpus100k
```

Then start the app and import it from the command palette: Ctrl+K, "Import
mail…", "Mbox file", and pick `.devdata/corpus100k/Inbox.mbox`.

```bash
just dev
```

A job imports it in the background with a progress bar; the folder appears in
Local Folders with its counts when it lands.

The same import from a terminal, with a progress bar on stderr:

```bash
cargo run -q -p mrv-cli -- import .devdata/corpus100k/Inbox.mbox --kind mbox
```

```rust,ignore
{{#include ../../../crates/mrv-cli/src/commands/import.rs:import_command}}
```

`--kind` also takes `eml` (one file or a folder of them), `maildir`, and
`tb-local`, a copy of Thunderbird's Local Folders directory with its `.sbd`
subfolders. `MRV_DATA_DIR` points the core at another data folder, so a test
import never touches your everyday one.

The benchmarks run against a separate 500,000-message corpus:

```bash
just bench-prepare 500000 100 200000   # generate and import, timing B7
just bench                             # B3, B5 and B7 through Criterion
just bench-startup                     # B1 and B2 in the release app
just e2e-desktop                       # B4: scrolling in the real window
```
