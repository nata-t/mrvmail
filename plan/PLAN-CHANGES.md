# Plan change log

Every change to the plan after it was first written gets one line here, newest
first: date, what changed, and why. Rules are in
[01-rules-for-agents.md §9](foundations/01-rules-for-agents.md#9-changing-the-plan).

| Date | Change | Why |
|---|---|---|
| 2026-12-04 | 1.5: `just bindings-fresh` recipe; `.config/nextest.toml` `ci` profile writes JUnit; `check-plan` runs in `just ci` but not in GitHub CI | One command per CI job; JUnit upload needs a profile; CI has no `../thunderbird-desktop` |
| 2026-12-04 | 1.4: ESLint pinned to 9 (jsx-a11y); `.tsx` files get the 100-line component limit; boundaries use the v7 `boundaries/dependencies` rule plus a `test-support` element (`src/test/`); `check-file-sizes` doesn't treat `#` as a comment; Playwright uses the installed Chrome locally | Plugin compatibility; ESLint can't tell components from helpers; the old rules are deprecated and tests may not import `app/`; `#` starts attributes in Rust; avoids a browser download |
| 2026-12-03 | 1.3.6: the tauri-specta builder lives in `src-tauri/src/bindings.rs` with `ErrorHandlingMode::Result` (typed `CommandError`); 1.3.7: Vitest config pulled forward from 1.4.6, TanStack Query retries off app-wide, the core also gains `optimize()` (run on app exit) and the logs folder is private (0700); `just dev` makes a relative `MRV_DATA_DIR` absolute | Tests ship with the step; local calls don't benefit from retries; Panorama optimizes on shutdown; `tauri dev` runs the app from `src-tauri` |
| 2026-12-03 | 1.2.4 names the shadcn init command (`-t vite -b radix -p nova`) and removes the preset's `lucide-react` and Geist font; the template's `greet` command and opener plugin are removed in 1.2.2 | The CLI prompts for a preset; icons must come from Notion Icons and the font from decision 0012; the opener capability widened the webview's access |
| 2026-12-03 | 1.1.3: workspace starts with `members = []` and each step adds its member (1.2.1, 1.3.1, 1.4.4); `rustfmt.toml` drops `imports_granularity` (nightly-only); 1.3 outcome names migration `0101_app_meta.sql` | Cargo rejects member patterns that match no crate; stable rustfmt warns on every run; migration naming |
| 2026-12-03 | 02-architecture: the data folder is `~/.local/share/app.mrvmail.desktop/` | Tauri 2's `app_data_dir` is named after the bundle identifier, not the product name |
| 2026-12-03 | Decisions recorded: 0011 (MPL-2.0), 0013 (Notion Icons and Club illustrations, shipping rights held), app identifier `app.mrvmail.desktop`, Ctrl+K for the palette; steps 1.1.1, 1.2.1 and 2.2.7 name the answers instead of "the user's decision"; matching pre-phase items ticked in phases 1, 2, 3 and 32 | The user answered the Phase 1–3 questions |
| 2026-12-03 | Design-first, library-wide reference use: `usage-map.md` (U1–U18), the generated `library.json/md`, `design.py` (build/find/refs/figma/coverage); rules §6 and 07-design-language rewritten; Notion Icons are the only icon set, Club illustrations used for every empty/error/first-run state; `// design-ref:` provenance line enforced by lint, `check_work.py` and a project edit hook; SessionStart briefing hook; Phase 2 steps 2.1.4a, 2.2.7 (rewritten), 2.2.7a, 2.3.4a, 2.6.4a and 2 learning pages; design-first pre-phase, done and post-phase items in phases 3–39; Phase 32 step 32.5.4a (asset license and brand gate); surfaces `import-wizard`, `integrations-list` | The user's reference library must be used heavily, so the app never looks invented |
| 2026-12-01 | Added git-ignored `COMMANDS.md` (cheat sheet for the `/mrvmail` skill) and a starter `.gitignore`; step 1.1.1 now extends it | Personal usage notes stay out of git |
| 2026-12-01 | Migrations named `PPNN_<name>.sql` (phase + sequence); `settings` table moved to Phase 3 | Parallel phases can't collide; tabs need persistence in Phase 3 |
| 2026-12-01 | Added sub-phases 8.1a, 9.10, 14.8a, 14.8b, 17.6, 22.2a, 27.7, 27.8, 28.6, 29.5a, 36.5, 38.5; 13.8 is tab and window only (inline composer is 14.8b) | Found while writing the phase files |
| 2026-12-01 | `mrv-sync` created in 8.6, and it owns the outbox and send worker; new crates `mrv-compose` (13) and `mrv-plugins` (34); crate layering rewritten in 02-architecture | Protocol crates never touch the store; avoid dependency cycles |
| 2026-12-01 | Message frame: opaque-origin sandbox with one CSP-hashed height script (decision 0010); `mrv://localhost/` form on Linux; `PathGrantId` for user-picked files | Iframe height can't be read cross-origin; tighter file access |
| 2026-12-01 | Surfaces added: `junk-banner`, `calendar-month`, `ai-digest`, `security-indicator`, `key-manager`, `key-assistant` | Needed by Phases 17, 24, 25, 36 |
| 2026-12-01 | B4 measured with WebdriverIO + a rAF sampler (no long-animation-frame API in WebKitGTK); budget B17 added | Harness correction; semantic search budget |
| 2026-12-01 | Calendar tables created in Phase 23 (not 24); every migration indexed in 06-data-model | Accepted invitations need storage |
| 2026-12-01 | Cross-phase names reconciled; steps added: 4.4.4a, 14.4.2a, 16.7.3a, 22.3.1a, 35.4.1a; settings keys made canonical (Phase 6 names, grouped in Phase 28) | Phases were written in parallel |
| 2026-12-01 | Open questions gathered in `OPEN-QUESTIONS.md` | One place for the user's decisions |
| 2026-12-01 | Plan created: foundations 01–13, roadmap, phases 1–39 | Initial plan |
