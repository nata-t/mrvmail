# Tests

| What | Where | Covers |
|---|---|---|
| Token completeness | `shared/design-system/tokens/tokens.test.ts` | Every listed token is defined, in both themes, and nothing defined is unlisted |
| Tag colors | `tokens/tags.test.ts`, `color-math.test.ts` | Every tag pair reaches 4.5:1 in both themes |
| Theme provider | `theme/theme-provider.test.tsx` | `data-theme`, `data-density`, `data-font-scale` follow the settings and the system |
| Icons and illustrations | `icons/icon.test.tsx`, `illustrations/illustration.test.tsx` | Both styles for every icon, sized by tokens; every moment has a drawing, loaded for its moment |
| Primitives | `primitives/<name>.test.tsx` (30 files) | Roles, focus rings, Escape closes overlays, arrow keys in menus |
| Mail blocks | `mail/<block>/<block>.test.tsx` | Initials and hues, contrast, counts over 99, shortcuts, never-blank states |
| Design Preview | `features/design-preview/**` | Each section renders; the inventory test fails if a primitive or block has no entry |
| Overlay | `e2e/overlay.spec.ts` | Difference mode turns a matching image black; a 1px nudge shows up |
| Visual baselines | `e2e/visual/design-preview.spec.ts` | 9 sections × light and dark, 56 windows, zero pixels of tolerance |
| Lint rules | `eslint-rules/*.test.js` | Raw hex, `rgb()` and arbitrary values fail; UI files need `design-ref` |
| Pixel tools | `tools/design-refs/pixels.test.mjs` | Sampling and measuring |

At the end of the phase `just ci` runs 238 Vitest tests in 63 files, 3
browser-mode and 19 visual Playwright tests, the `node --test` suites for the
lint rules and the pixel tools (6 tests), and the 35 Rust tests from Phase 1.

```bash
just test-web     # Vitest and node --test
just e2e          # Playwright: browser mode, then the visual baselines in Docker
```

## One test explained

**File:** `apps/desktop/src/shared/design-system/tokens/tokens.test.ts`

```ts
{{#include ../../../apps/desktop/src/shared/design-system/tokens/tokens.test.ts:color_token_tests}}
```

The color tokens have two layers: `primitives.css` holds raw values sampled
from the references, and the light and dark role files give them meanings. These
four tests keep the layers honest:

- the typed list in `tokens.ts` and the CSS can't drift apart;
- light and dark define exactly the same roles, so a role added to one theme
  and forgotten in the other fails;
- roles may only point at primitives that exist;
- and no raw color can be written straight into a role file, so every value
  still traces back to a measurement.
