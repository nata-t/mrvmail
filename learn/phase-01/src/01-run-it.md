# Run it

## Once

```bash
just setup
```

It installs the pnpm packages, fetches Rust crates, installs `mdbook` and
`cargo-nextest` if they are missing, and links the pre-commit hook.

## The app

```bash
MRV_DATA_DIR=./.devdata just dev   # data stays in the repo
just dev                           # data in ~/.local/share/app.mrvmail.desktop
just dev-web                       # the UI in a browser at localhost:1420, sample data
```

## The core alone

```bash
cargo run -p mrv-cli -- info --data-dir .devdata
cargo run -p mrv-cli -- info --data-dir .devdata --json
```

## Checks

```bash
just test        # Rust and web unit tests
just e2e         # Playwright, browser mode
just lint        # clippy, rustfmt, tsc, ESLint, Prettier
just sizes       # file size limits
just ci          # everything CI runs, then the plan check
```

## Things to try

- Open `.devdata/mrvmail.sqlite` with `sqlite3` and run `PRAGMA journal_mode;`
  and `SELECT * FROM app_meta;`.
- Look at `.devdata/logs/`: one log file per day.
- Change a doc comment on the `core_info` command in Rust, then run
  `just bindings-fresh`: it fails until you commit the new `bindings.ts`.
