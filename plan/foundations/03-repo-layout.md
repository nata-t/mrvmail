# Repository layout and the feature standard

## Monorepo tree

```
mrvmail/
├── AGENTS.md                 points agents at plan/foundations/01-rules-for-agents.md
├── CLAUDE.md                 one line: "Read AGENTS.md"
├── README.md                 what the project is, how to run it
├── justfile                  every developer command (just dev, just test, just ci …)
├── Cargo.toml                Rust workspace (members = crates/*, apps/desktop/src-tauri)
├── rust-toolchain.toml       pinned stable Rust
├── clippy.toml               size and complexity thresholds
├── rustfmt.toml
├── package.json              pnpm workspace root (scripts call just)
├── pnpm-workspace.yaml       packages: apps/*, learn
├── .editorconfig  .gitignore  .env.example
├── .github/workflows/        ci.yml, release.yml (phase 32)
├── apps/
│   └── desktop/              the Tauri + React app (layout below)
├── crates/                   mrv-core family (see 02-architecture.md)
│   ├── mrv-types/
│   ├── mrv-store/
│   ├── mrv-core/
│   ├── mrv-cli/
│   ├── mrv-testkit/
│   └── …                     added phase by phase
├── design/
│   └── references/
│       ├── screenshots/      collected Notion Mail screenshots (the user adds these)
│       ├── figma-links.md    collected Figma links (the user adds these)
│       └── catalog.md        surface ID → reference files, measurements, notes
├── learn/                    learning sites (see 08-learning-sites.md)
│   ├── hub/                  the parent site
│   ├── phase-01/ … phase-39/ one mdBook per phase
│   ├── theme/                shared mdBook theme (CSS, highlight.js with TS/TSX/Rust/SQL)
│   └── site/                 build output (gitignored), open learn/site/index.html
├── plan/                     this plan
├── bench/                    baseline.json, thunderbird-baseline.json, method notes, reports (results/ gitignored)
├── docs/                     dev/ (oauth-providers.md), security/ (threat-model.md), a11y/, release/
├── packaging/flatpak/        Flatpak manifest (phase 32)
├── packages/plugin-sdk/      TypeScript SDK for plugins (phase 34; add packages/* to pnpm-workspace.yaml)
├── examples/plugins/         sample plugins (phase 34)
├── vendor/                   vendored crates, e.g. ms_graph_tb with its MPL-2.0 notice (phase 21)
├── spikes/                   throwaway library spikes, excluded from the workspace, deleted after the decision
└── tools/
    ├── docker/               Dovecot/Stalwart/GreenMail compose files and seed scripts (phase 6–9)
    ├── check-file-sizes/     Rust bin: enforces line limits (phase 1.4)
    ├── check-plan/           script: phase files have all sections, TB paths exist
    └── scripts/              small shell helpers called from the justfile
```

## Desktop app layout

```
apps/desktop/
├── index.html
├── package.json  vite.config.ts  tsconfig.json  eslint.config.js  components.json
├── src/
│   ├── main.tsx              mounts <App/>; nothing else
│   ├── app/                  app bootstrap only: providers, root layout, tab host
│   │   ├── app.tsx
│   │   ├── providers.tsx     QueryClient, theme, core-client, i18n
│   │   └── index.ts
│   ├── features/             one folder per feature (standard layout below)
│   │   ├── app-shell/
│   │   ├── tabs/
│   │   ├── command-palette/
│   │   ├── design-preview/
│   │   ├── folder-tree/
│   │   ├── message-list/
│   │   ├── reader/
│   │   ├── account-setup/
│   │   ├── composer/
│   │   ├── search/
│   │   ├── views/
│   │   ├── settings/
│   │   └── …                 (also: sidebar, three-pane, shortcuts-sheet, import,
│   │                          account-settings, sync-status, contacts, calendar, …)
│   └── shared/               only truly app-wide code (promoted, never dumped)
│       ├── design-system/    tokens, fonts, icons, customized shadcn primitives
│       ├── core-client/      generated bindings, transports, query-key helpers
│       └── i18n/             string catalogs and the t() helper (phase 31)
└── src-tauri/
    ├── Cargo.toml  tauri.conf.json  capabilities/default.json
    └── src/
        ├── main.rs           builds the Tauri app; nothing else
        ├── core_state.rs     owns the mrv_core::Core instance
        ├── events.rs         forwards CoreEvent → webview
        ├── protocol.rs       mrv:// scheme handler
        └── features/         one folder per feature that needs commands
            ├── app_info/commands.rs
            ├── mailbox/commands.rs
            └── …
```

## The standard feature layout

Every frontend feature uses this shape. Phases refer to it as **"the standard
feature layout"** and never describe it again.

```
features/<feature-name>/              kebab-case, named after the domain
├── index.ts                          the ONLY import surface for other code
├── <feature-name>.tsx                the feature's main component
├── <feature-name>.test.tsx           its test
├── use-<feature-name>.ts             main hook (data + actions)
├── <feature-name>.types.ts           types used inside the feature
├── <feature-name>.css                only if Tailwind classes aren't enough
├── <feature-name>.fixtures.ts        mock data for MockTransport and tests
├── <feature-name>.queries.ts         TanStack Query keys and fetchers
├── <feature-name>.store.ts           Zustand store, if the feature has UI state
└── <sub-part>/                       a sub-part of the feature, same rules inside
    ├── <sub-part>.tsx
    ├── <sub-part>.test.tsx
    ├── use-<sub-part>.ts
    └── <sub-part>.logic.ts           pure functions (no React), unit-tested
```

**File naming**

| Kind | Name | Example |
|---|---|---|
| Component | `<name>.tsx` | `message-row.tsx` |
| Hook | `use-<name>.ts` | `use-message-window.ts` |
| Pure logic | `<name>.logic.ts` | `selection.logic.ts` |
| Types | `<name>.types.ts` | `message-list.types.ts` |
| Test | `<file>.test.ts(x)` next to the file | `selection.logic.test.ts` |
| Styles | `<name>.css` | `reader-frame.css` |
| Fixtures | `<name>.fixtures.ts` | `message-list.fixtures.ts` |
| Query keys and fetchers | `<name>.queries.ts` | `message-list.queries.ts` |
| Store | `<name>.store.ts` | `tabs.store.ts` |

**Example: `features/message-list/`**

```
message-list/
├── index.ts                      export { MessageList } and its public types
├── message-list.tsx
├── message-list.test.tsx
├── message-list.queries.ts
├── message-list.fixtures.ts
├── use-message-window.ts
├── row/
│   ├── message-row.tsx
│   ├── message-row.test.tsx
│   └── row-hover-actions.tsx
├── selection/
│   ├── selection.logic.ts
│   ├── selection.logic.test.ts
│   └── use-selection.ts
└── virtual/
    ├── use-virtual-rows.ts
    └── virtual-rows.logic.ts
```

## The promotion rule in practice

1. `relative-time.logic.ts` is born in `features/message-list/row/`.
2. The reader needs it too. In one commit, move it to the nearest shared
   parent, which here is `src/shared/format/relative-time.logic.ts` because
   `message-list` and `reader` share no closer parent. Update both imports.
3. If two sub-parts of the *same* feature need something, it goes up only to
   that feature's root (`features/message-list/relative-time.logic.ts`), not
   to `shared/`.
4. Never create `shared/` subfolders ahead of time. They appear when
   something is promoted.

Allowed `shared/` subfolders are named by domain: `design-system`,
`core-client`, `i18n`, `format`, `keyboard`, `platform`. Folders like
`shared/utils`, `shared/components`, `shared/hooks` and `shared/lib` are
forbidden by lint.

## Import boundaries (lint-enforced from phase 1.4)

- A file in `features/a/` may import:
  - from inside `features/a/`,
  - from `features/b` (its `index.ts` only),
  - from `shared/*` (their `index.ts` only),
  - from packages in `node_modules`.
- `shared/*` never imports from `features/*`.
- `app/` may import any feature's `index.ts`.
- These rules use `eslint-plugin-boundaries` with element types
  `app`, `feature`, `shared` and a `no-private` rule.

## Rust layout rules

Crates follow the same domain-first idea.

```
crates/mrv-imap/src/
├── lib.rs                 pub use of the public API only
├── error.rs               ImapError (thiserror)
├── connection/            connect.rs, tls.rs, capabilities.rs, pool.rs
├── auth/                  login.rs, xoauth2.rs
├── folders/               list.rs, special_use.rs, namespace.rs
├── messages/              fetch_headers.rs, fetch_body.rs, store_flags.rs
├── qresync/               select_qresync.rs, vanished.rs
└── idle/                  idle_loop.rs
```

- `mod.rs` files only declare modules and re-exports. They hold no logic.
- Tests go in a `#[cfg(test)] mod tests` at the bottom of the file while they
  fit within the size limits. Otherwise they move to `<file>_tests.rs` next to
  it, included with `#[cfg(test)] #[path = "<file>_tests.rs"] mod tests;`.
- Integration tests that need fake servers go in `crates/<crate>/tests/<scenario>.rs`.
- `src-tauri/src/features/<feature>/commands.rs` only:
  - turns arguments into core calls,
  - turns results and errors into serializable types.

  If a command needs more than about 15 lines, the logic belongs in `mrv-core`.
