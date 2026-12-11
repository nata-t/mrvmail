# Visual regression

**In one sentence:** every section of the Design Preview is photographed in
light and dark, and any later change to a token or a component that moves even
one pixel fails a test until the new picture is accepted on purpose.

**Where it lives:** `apps/desktop/e2e/visual/design-preview.spec.ts` ·
`apps/desktop/e2e/visual/__screenshots__/` · `apps/desktop/playwright.config.ts`
· `justfile` (`e2e-visual`)

## The idea

The unit tests check that components render and behave; they can't see that a
radius went from 9 to 8 or a gray got lighter. A screenshot can. Playwright's
`toHaveScreenshot()` compares a fresh screenshot with a stored one (the
baseline) and fails when they differ. Here they must not differ at all:
`maxDiffPixels: 0`.

The Design Preview is the right thing to photograph: it already shows every
token, primitive and mail block, in every variant and forced state (2.6.3), on
one screen per section.

## The code

**File:** `apps/desktop/e2e/visual/design-preview.spec.ts`

```ts
{{#include ../../../../apps/desktop/e2e/visual/design-preview.spec.ts:visual_test}}
```

**What it does:** for each color scheme and each section, it opens the section,
waits until fonts, images and illustrations have loaded, then scrolls the
section's pane one window at a time and compares each window with its baseline.

**Why it's written this way:**

- **The theme comes from the emulated color scheme.** The preview's theme
  defaults to "system", so `colorScheme: "dark"` switches it without clicking
  the toolbar. A click would leave the pointer over a button, and now that hover
  works (2.6.3), that button would be photographed in its hover state.
- **One window at a time.** The sections scroll inside a pane, and an element
  screenshot taller than the window is stitched together from several captures.
  The overlay tests found that stitched shots don't even match themselves.
  Scrolling by the pane's height and taking a 1280×800 window shot avoids that.
- **The Library is left out.** Its thumbnails come from a gitignored cache, so
  it looks different on every machine.
- **No color tolerance either.** `maxDiffPixels: 0` only counts pixels whose
  color moved by more than `threshold`, which is 0.2 by default. Changing
  `--radius-md` from 9 to 8px only shifts the anti-aliased corners a little, and
  at 0.2 all 19 tests still passed. With `threshold: 0` the same change fails 8
  of them, in both themes.
- **Animations are off.** `animations: "disabled"` cancels the Motion section's
  endless Web Animations, so each dot is shot at its starting point.

## Same pixels on every machine

A pixel-exact baseline is only useful if every machine draws the same pixels.
Fonts are bundled (decision 0012), but the browser build and the system's font
rendering still differ between a developer's Ubuntu and CI's `ubuntu-latest`.
So the visual tests always run inside Playwright's own Docker image, which
holds one browser build and one set of system libraries:

```just
{{#include ../../../../justfile:e2e_visual}}
```

The repository is mounted at the same path inside the container, so the
pnpm symlinks in `node_modules` still resolve, and the tests run as your user,
so the baselines they write are yours. The image's tag must match the
`@playwright/test` version in `package.json`.

## Try it

```bash
just e2e-visual
```

To accept an intended change, rewrite the baselines and review them in the diff
before committing:

```bash
just e2e-visual --update-snapshots
```

When a test fails, `apps/desktop/test-results/` holds the expected, actual and
diff images for each window that changed. In CI the `web-tests` job uploads them
as the `visual-diffs` artifact, next to the full traces.
