# Data model

Phase 2 changes no tables and adds no migrations: the schema is still at
version 1 from Phase 1.

Its data lives in files instead:

| Data | Where | Made by |
|---|---|---|
| Token values | `apps/desktop/src/shared/design-system/tokens/*.css` | Hand-written from measurements |
| Token names | `tokens/tokens.ts`, `tokens.scale.ts`, `tokens.tags.ts` | Hand-written, checked against the CSS by `tokens.test.ts` |
| Icon set | `icons/icon-set.generated.json`, `icon-set.ts` | `tools/design-refs/icons-to-ts.mjs` |
| Reference manifest | `design/references/manifest.json` | `tools/design-refs/build-manifest.mjs` from `catalog.md` |
| Library index | `design/references/library.json` | `design.py build` |
| Visual baselines | `apps/desktop/e2e/visual/__screenshots__/` | `just e2e-visual --update-snapshots` |

Each manifest entry describes one capture: its `surface`, `state` and `theme`,
the `file` under `design/references/`, and `also`, the other surfaces it shows.
For example, `app-frame__annotated__light__01.jpg` is filed under `app-frame`
and also shows `list-header` and `ai-summary`. The overlay's reference picker
filters on `surface` and `also`.

The theme, density and text size are kept in memory for now. Phase 3 saves
them through the core's `settings` table (`TODO(phase-3.7.3)` in
`theme-provider.tsx`).
