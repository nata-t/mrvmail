# Every developer command for mrvmail. `just --list` shows them all.
# Recipes whose tools don't exist yet say which plan step adds them, then exit 0.

set shell := ["bash", "-euo", "pipefail", "-c"]

# Playwright's image for the visual baselines; keep its version equal to
# @playwright/test in apps/desktop/package.json.
playwright_image := "mcr.microsoft.com/playwright:v1.65.2-noble"

# List the recipes
default:
    @just --list

# Install dependencies and missing tools
setup:
    pnpm install
    cargo fetch
    command -v cargo-nextest >/dev/null || cargo install cargo-nextest --locked
    command -v mdbook >/dev/null || cargo install mdbook --locked
    ln -sf ../../tools/scripts/pre-commit.sh .git/hooks/pre-commit

# Run the desktop app in development mode (`MRV_DATA_DIR=./.devdata just dev` keeps data in the repo)
dev:
    # tauri dev runs the app from src-tauri, so make a relative MRV_DATA_DIR absolute here.
    MRV_DATA_DIR="${MRV_DATA_DIR:+$(realpath -m "$MRV_DATA_DIR")}" pnpm -C apps/desktop tauri dev

# Run the React app in the browser with the mock transport
dev-web:
    pnpm -C apps/desktop vite --mode web

# Run every test
test: test-rust test-web

# Run the Rust tests
test-rust:
    cargo nextest run --workspace

# Run the frontend unit tests
test-web:
    pnpm -r test

# Run the Playwright tests in browser mode, then the visual baselines
e2e:
    pnpm -C apps/desktop e2e --project=chromium
    just e2e-visual

# The real Tauri app under WebdriverIO (tauri-driver + WebKitWebDriver); B4's scroll measurement.
# Needs `cargo install tauri-driver` and `sudo apt install webkitgtk-webdriver` (webkit2gtk-driver before Ubuntu 26.04).
e2e-desktop:
    pnpm -C apps/desktop e2e-desktop

# ANCHOR: bench
# The benchmark corpus, imported and timed (B7): 100k messages in one folder by
# default; `just bench-prepare 500000 100 200000` makes the standard one.
bench-prepare messages="100000" folders="1" inbox="100000":
    cargo run -q --release -p mrv-cli -- corpus generate --messages {{messages}} --folders {{folders}} --inbox {{inbox}} --seed 42 --out .devdata/bench/corpus
    rm -rf .devdata/bench/data
    cargo run -q --release -p mrv-bench -- import --corpus .devdata/bench/corpus --data .devdata/bench/data

# B1 and B2: start the release app twice on the prepared corpus, timing process start to first rows.
bench-startup:
    MRV_PERF_RELEASE=1 MRV_PERF_FOLDER={{justfile_directory()}}/.devdata/bench/data MRV_PERF_SPEC=startup pnpm -C apps/desktop e2e-desktop

# B6: open 50 messages of the prepared corpus in the release app, selection to rendered.
bench-open-message:
    MRV_PERF_RELEASE=1 MRV_PERF_FOLDER={{justfile_directory()}}/.devdata/bench/data MRV_PERF_SPEC=open-message pnpm -C apps/desktop e2e-desktop

# Phase 4's learning-site screenshots, in the release app over an imported 100k corpus.
learn-shots-04 folder=".devdata/bench100k":
    MRV_PERF_RELEASE=1 MRV_PERF_FOLDER={{absolute_path(folder)}} MRV_E2E_SPECS=./shots/phase-04.shots.ts pnpm -C apps/desktop e2e-desktop

# Criterion benches (B3, B5, B7) on the prepared corpus, then the report in bench/results/.
bench:
    MRV_BENCH_DATA={{justfile_directory()}}/.devdata/bench/data cargo bench -p mrv-bench
    cargo run -q --release -p mrv-bench -- report
# ANCHOR_END: bench

# Phase 8's folder refresh: 500 folders on the fake server, then 100 on the
# integration Dovecot (`just integration-up` first).
bench-folders:
    cargo run -q --release -p mrv-bench -- folder-refresh --folders 500
    tools/docker/seed-bench-folders.sh
    cargo run -q --release -p mrv-bench -- folder-refresh --dovecot
    tools/docker/seed-bench-folders.sh --remove

# B8 and B9 (Phase 9): the first header sync of a 50k-message Inbox on the local
# Dovecot (`just dovecot-up` first), timed once, then the unchanged QRESYNC syncs.
bench-imap messages="50000":
    tools/docker/load-corpus.sh --messages {{messages}}
    cargo run -q --release -p mrv-bench -- imap-sync
    cargo bench -p mrv-bench --bench imap_sync
    cargo run -q --release -p mrv-bench -- report

# ANCHOR: dovecot
# The local Dovecot answers on 127.0.0.1: IMAPS 10993, submission with STARTTLS 10587.
# Start the local Dovecot (user alice@mrv.test) for the integration profile and the demo
dovecot-up:
    tools/docker/dovecot/make-cert.sh
    docker compose -f tools/docker/dovecot/compose.yml up -d
    for _ in $(seq 60); do (exec 3<>/dev/tcp/127.0.0.1/10993) 2>/dev/null && exit 0; sleep 0.5; done; \
        echo "Dovecot didn't start; see: docker compose -f tools/docker/dovecot/compose.yml logs" >&2; exit 1

# Stop the local Dovecot and drop its mail
dovecot-down:
    docker compose -f tools/docker/dovecot/compose.yml down
# ANCHOR_END: dovecot

# ANCHOR: integration
# Start Dovecot, Stalwart and GreenMail for the `integration` profile and seed their folders
integration-up:
    tools/docker/dovecot/make-cert.sh
    docker compose -f tools/docker/compose.integration.yml up -d
    tools/docker/seed-folders.sh

# Stop the integration servers and drop their mail
integration-down:
    docker compose -f tools/docker/compose.integration.yml down

# The real-server tests (needs `just integration-up`)
test-integration:
    cargo nextest run --profile integration --workspace
# ANCHOR_END: integration

# ANCHOR: e2e_visual
# Run the visual baselines in Playwright's image, so every machine renders the same pixels (`just e2e-visual --update-snapshots` rewrites them)
e2e-visual *args:
    docker run --rm --init --ipc=host --user "$(id -u):$(id -g)" -e HOME=/tmp -e CI \
        -v "$PWD:$PWD" -w "$PWD/apps/desktop" {{playwright_image}} \
        npx playwright test --project=visual {{args}}
# ANCHOR_END: e2e_visual

# Lint Rust, TypeScript and reference screenshot names
lint:
    cargo clippy --workspace --all-targets -- -D warnings
    cargo fmt --all --check
    pnpm -C apps/desktop typecheck
    pnpm -C apps/desktop lint
    pnpm -C apps/desktop format:check
    tools/scripts/check-ref-names.sh

# Enforce the file size limits
sizes:
    cargo run -q -p check-file-sizes

# Regenerate the TypeScript bindings from Rust
bindings:
    cargo run -q -p mrvmail-desktop -- --export-bindings

# Fail if bindings.ts doesn't match the Rust commands (the CI bindings-fresh job)
bindings-fresh: bindings
    git diff --exit-code -- apps/desktop/src/shared/core-client/bindings.ts

# Build every learning site into learn/site/
learn:
    tools/scripts/build-learn.sh

# Build one phase's learning site, for example `just learn-phase 01`
learn-phase phase:
    tools/scripts/build-learn.sh {{phase}}

# Check the plan's structure and Thunderbird paths
check-plan:
    tools/check-plan/check-plan.sh

# Sign in to the real Google (and Microsoft) test accounts in .env.local: you click Allow in the browser
smoke-live:
    cargo nextest run -p mrv-accounts --test smoke_live_oauth --run-ignored only --no-capture
    cargo nextest run -p mrv-sync --test smoke_live_sync --run-ignored only --no-capture

# Show which .env.local variables are set (names only, never values)
check-env:
    tools/scripts/check-env.sh

# Everything CI runs, in the same order as .github/workflows/ci.yml, then the plan
# check (CI has no Thunderbird checkout)
ci: lint sizes test-rust test-web e2e bindings-fresh learn check-plan

[private]
_later recipe step:
    @echo "just {{recipe}}: added in step {{step}}"
