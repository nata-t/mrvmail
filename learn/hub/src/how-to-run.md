# How to run it

You need Rust (rustup), Node with pnpm, `just` and the Tauri system libraries
(WebKitGTK 4.1 and friends). The exact versions are pinned in the repository.

```bash
just setup          # dependencies, mdBook, cargo-nextest, the pre-commit hook
just dev            # the desktop app
just dev-web        # the UI in a browser, with sample data
just test           # Rust and web tests
just ci             # everything CI runs
just learn          # build these sites into learn/site/
```

Keep development data inside the repository instead of your home folder:

```bash
MRV_DATA_DIR=./.devdata just dev
```

The core also runs on its own:

```bash
cargo run -p mrv-cli -- info --data-dir .devdata
```
