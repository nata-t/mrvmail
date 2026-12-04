# 0002: Toolchain versions

- Status: Accepted
- Date: 2026-12-03
- Phase: 1.1

## Context
04-tooling-and-ci says to use the current stable release of each tool when
Phase 1 starts, and to pin it. Pins live in `rust-toolchain.toml`,
`package.json` (`packageManager`, `engines`), `.nvmrc` and the lockfiles.

## Options
1. Pin exact versions and bump them on purpose, in a commit that updates this
   record.
2. Float on `stable` and `lts`: always current, but builds change under us
   without a commit.

## Decision
Pin exact versions, as of 2026-12-03:

| Tool | Version | Pinned in |
|---|---|---|
| Rust | 1.100.1, edition 2024, resolver 3 | `rust-toolchain.toml`, `Cargo.toml` (`rust-version = "1.100"`) |
| Node | 26.14.0 (LTS "Lithium") | `.nvmrc`, `package.json` `engines` |
| pnpm | 12.26.0 | `package.json` `packageManager` |
| just | 1.59.0 | (developer tool, not pinned) |
| mdBook | 0.5.4 | decision 0005 |
| cargo-nextest | 0.9.152 | (developer tool, not pinned) |
| tauri-cli | 2.13.0 | `apps/desktop` dependencies (1.2.1) |
| ESLint | 9.39 (not 10: `eslint-plugin-jsx-a11y` 6.10 supports up to 9) | `apps/desktop/package.json` |
| Playwright | 1.65 (locally on the installed Google Chrome) | `apps/desktop/package.json` |

Library versions are pinned by `Cargo.lock` and `pnpm-lock.yaml`.

## Consequences
- `rustup` installs the pinned toolchain automatically inside the repo.
- Bumping a version is a deliberate commit that also updates this table.
- Revisit at the start of each part of the roadmap, or when a dependency needs
  something newer.
