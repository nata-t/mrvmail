# Tests

| What | Where | Covers |
|---|---|---|
| Settings repository | `crates/mrv-store/src/repos/settings/settings_repo.rs` | Upsert, scopes, missing keys |
| Settings service | `crates/mrv-core/tests/settings.rs` | Key validation, the 256 KiB limit, `SettingChanged` |
| View types | `crates/mrv-types/src/views/*.rs` | JSON shape snapshots |
| Transport contract | `shared/core-client/transport.contract.test.ts` | `MockTransport` keeps the contract the Rust side keeps |
| Invalidation | `shared/core-client/events/*.test.ts(x)` | Each event refetches exactly the queries it should |
| `useSetting` | `shared/core-client/settings/use-setting.test.tsx` | A bad stored value falls back to the default |
| Pane layout | `features/three-pane/*.test.ts(x)` | Modes, F8, sizes saved only after a user drag |
| Folder order | `features/folder-tree/folder-tree.logic.test.ts` | Thunderbird's `testSpecialFolders`, ported |
| Tab logic | `features/tabs/tabs.logic.test.ts` | Thunderbird's `browser_closing.js`, undo, `maxTabs` |
| Session | `features/tabs/session/session.logic.test.ts` | Round trip, unknown tab types, garbage `ui.tabs` |
| Shortcuts | `shared/keyboard/*.test.ts` | Matching, conflicts, typing in text fields |
| Commands | `features/*/*.commands.test.ts` | Every bound command runs and does its job |
| Palette and sheet | `features/command-palette/`, `features/shortcuts-sheet/` | Search, run, focus back on close |
| Theme saved | `app/theme-setting.test.tsx`, `features/settings/appearance/` | Load before render, garbage falls back, every change saved |
| End to end | `e2e/app-shell.spec.ts`, `e2e/tabs.spec.ts`, `e2e/app-status.spec.ts` | The flows above in browser mode |
| Visual | `e2e/visual/app-shell.spec.ts` | The mail and settings tabs in light and dark |

At the end of the phase `just ci` runs 62 Rust tests, 464 Vitest tests in 119
files, 9 browser-mode Playwright tests and 23 visual ones (19 from Phase 2 and
4 new), with zero pixels of tolerance.

```bash
just test         # Rust and Vitest
just e2e          # Playwright: browser mode, then the visual baselines in Docker
```

## One test explained

**File:** `apps/desktop/e2e/app-shell.spec.ts`

```ts
{{#include ../../../apps/desktop/e2e/app-shell.spec.ts:app_shell_e2e}}
```

**What it does:** the first test opens two message tabs next to the mail tab,
moves one with the keyboard, closes it with the middle button, brings it back
with Ctrl+Shift+T, then reloads the page and expects the same three tabs in the
same order. The other two check that Ctrl+K runs a command and that F8 hides
the reader.

**Why it's written this way:** the reorder waits for dnd-kit's screen-reader
announcement before pressing the arrow. dnd-kit measures the tabs just after
the lift, and an arrow pressed before that is lost. That happened once in 15
runs with four workers until the test waited. A person can't press that fast,
so the test waits for the same signal a screen-reader user hears instead of
sleeping.
