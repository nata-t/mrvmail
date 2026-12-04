# The reference overlay

**In one sentence:** the Design Preview can lay any reference screenshot over
the live component, so "does it match?" becomes something you can see pixel by
pixel instead of a judgement call.

**Where it lives:** `apps/desktop/src/features/design-preview/overlay/` ·
`apps/desktop/vite.serve-references.ts` · `apps/desktop/e2e/overlay.spec.ts`

## The idea

Turn on **Overlay** in the preview's toolbar, pick a reference (filtered by
surface, from `design/references/manifest.json`) or any local image, and choose
a mode:

- **side-by-side**: the reference next to the live content;
- **onion skin**: the reference on top, with an opacity slider;
- **difference**: the reference on top with `mix-blend-mode: difference`.

Difference mode works because of what the blend computes: each color channel
becomes `|reference − live|`. Where the two images agree, every channel is 0,
which is black. Anything that is off by a pixel, a shade or a size shows up as
a bright outline. A 1px pixel grid, 1x/2x/4x zoom, and arrow-key nudging (Shift
for 10px) help line things up; each reference remembers its offset.

## Keeping references out of the app

The overlay needs the screenshots in development, but they must never ship:
they are Notion's screens. So they aren't imported at all. A small Vite plugin
that only exists in the dev server serves `design/references/` at `/__refs/`:

```ts
{{#include ../../../../apps/desktop/vite.serve-references.ts:resolve_path}}
```

A production build has no such route and no reference files. The path check
keeps requests inside `design/references/`: `..` tricks get a 404.

## The code

**File:** `apps/desktop/src/features/design-preview/overlay/overlay-stage.tsx`

```tsx
{{#include ../../../../apps/desktop/src/features/design-preview/overlay/overlay-stage.tsx:stage}}
```

**What it does:** wraps the live content and draws the reference over it (or
beside it). The image keeps its natural size, so one reference pixel is one CSS
pixel, and the stage is `isolate`d so the blend only mixes these two layers.

**Why it's written this way:** the first version of the check found 1,134
pixels that differed, all at the edges of text. Chrome draws text with
subpixel antialiasing normally but switches to grayscale when something is
blended over it. While the overlay is on, the content now gets its own
compositing layer, so its text is drawn the same way with or without the
reference, and an exact match is truly black.

## Proving it

The end-to-end test takes a screenshot of the stage, loads it back as the
reference, switches to difference mode and counts lit pixels:

```ts
{{#include ../../../../apps/desktop/e2e/overlay.spec.ts:difference_check}}
```

It finds 0. A second test nudges the reference by one pixel and checks that
the difference is no longer black.

## Try it

```bash
just dev-web
```

Open `?view=design-preview`, press **Overlay**, choose
`sidebar__default__light__01.png` and switch to **difference**.
