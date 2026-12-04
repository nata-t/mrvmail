# Icons and illustrations

**In one sentence:** every icon in mrvmail comes from the Notion Icons set in
the reference library, cut from one Figma export, and drawn by a single `Icon`
component that follows the text color in both themes.

**Where it lives:** `apps/desktop/src/shared/design-system/icons/` ·
`tools/design-refs/export-icons.mjs` · `tools/design-refs/icon-recipes.mjs` ·
`tools/design-refs/icons-to-ts.mjs` · `plan/decisions/0013-icon-set.md`

## The idea

The library's Notion Icons sample has 194 hand-drawn icons, each in a regular
and a duotone style on a 24px grid. Regular is for UI chrome; duotone, where a
secondary part is drawn at 30% strength, is for empty states, onboarding and
section headers (usage row U1).

**One export, cut locally.** The Figma account allows about 20 calls a month,
so the whole icon section was exported once as a single SVG. Figma keeps its
layer names in the export (`<g id="Notion Icons / inbox">`), and the metadata
gives each icon's position, so `icon-cells.mjs` can cut any icon out with the
right `viewBox`. Black becomes `currentColor`, so an icon takes the color of
the text around it in light and dark.

**Derived icons.** A mail client needs icons the free sample lacks: search,
archive, trash, star, settings, reply and more. Drawing new ones from scratch
would not match the hand-drawn style, so they are **built from the sample's own
strokes**: reply is `share` mirrored, the clock uses the hand-drawn circle of
`chevron-down-circle`, search is the open circle of `power-off` plus the stroke
of `minus`, and the tag is `delete-left` without its ×. Each derived file says
what it came from, and the catalogue lists them as `missing-reference`.

![Every mapped icon, regular then duotone](../images/icon-gallery.png)

## The code

**File:** `tools/design-refs/icon-recipes.mjs`

```js
{{#include ../../../../tools/design-refs/icon-recipes.mjs:recipes}}
```

**What it does:** describes each derived icon as parts. A part either picks
subpaths of a sample icon by their bounding box and moves them with a
transform, or draws a short stroke. `alpha` parts become the 30% layer in the
duotone style.

**Why it's written this way:** the recipes are data, so the icons can be
rebuilt at any time with `pnpm -C tools/design-refs icons`, and a better
source (the full pack) replaces a recipe without touching the app.

**File:** `apps/desktop/src/shared/design-system/icons/icon.tsx`

```tsx
{{#include ../../../../apps/desktop/src/shared/design-system/icons/icon.tsx:icon_component}}
```

**What it does:** draws one icon at a token size (16, 20 or 24px). Without a
`label` it is decorative and hidden from screen readers; with one it is an
image with that name.

**Why it's written this way:** `icon-names.ts` is the one list of names, so a
typo in `<Icon name="…">` fails the type check, and no icon package can sneak
in: lint blocks icon libraries, and `lucide-react` isn't installed.

## A bug the gallery caught

The first version stored one `viewBox` per icon, taken from the regular style.
In the Figma export the duotone drawing sits 48px to the right, so every
duotone icon cut from the sample was drawn outside its box and rendered blank.
The unit tests checked the markup but not where it lands; the Design
Preview's icon gallery made the empty column obvious. Each style now has its
own `viewBox`, and a test checks that each style's first point falls inside it.

## The provenance rule

Every UI `.tsx` in `features/` and `shared/design-system/` starts with a line
like `// design-ref: * | U1 (Components / Notion Icons, …)`, naming the
surfaces it builds and the library entries it came from. Three tools enforce
it: the edit hook while an agent writes the file, `check_work.py` over the
tree, and the `mrv/require-design-ref` lint rule in CI, which accepts a line
of this shape in the first 8 lines:

```js
{{#include ../../../../apps/desktop/eslint-rules/require-design-ref.js:design_ref_format}}
```

Lint also refuses imports from icon packages (`lucide-react`, `react-icons`,
`@heroicons/*` and others), so `<Icon>` stays the only way to draw an icon.

## Illustrations

The 45 Club drawings (Notion, Office and Ecommerce Club) are exported the same
way: one Figma call per set, cut locally. Each drawing sits on a background
card in Figma; the card's position gives the drawing's `viewBox`, and the card
itself is dropped. The drawings use only four colors, and three become tokens:

```js
{{#include ../../../../tools/design-refs/export-illustrations.mjs:color_tokens}}
```

In dark mode the tokens reverse the drawing: a light line on the dark surface.
The colors are set through `style`, because `var()` inside SVG presentation
attributes isn't reliable in every engine.

Screens don't pick drawings directly. They name a **moment**, and one map says
which drawing serves it:

```ts
{{#include ../../../../apps/desktop/src/shared/design-system/illustrations/illustration-uses.ts:illustration_uses}}
```

`<Illustration name="inbox-zero" />` loads its drawing as a separate chunk, so
1.1 MB of drawings never sits in the main bundle.

## Try it

```bash
pnpm -C tools/design-refs icons
pnpm -C tools/design-refs icon-sheet /tmp/icons.png inbox search
```
