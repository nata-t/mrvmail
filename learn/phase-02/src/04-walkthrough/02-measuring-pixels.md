# Measuring pixels

**In one sentence:** two small commands read colors and distances straight
from a reference image, so token values come from the references and not from
guesses.

**Where it lives:** `tools/design-refs/sample.mjs` ·
`tools/design-refs/pixels.mjs` · `tools/design-refs/pixels.test.mjs`

## The idea

Figma gives exact values for the frames it holds. The Notion Mail screenshots
have no Figma file, so their values are read from the pixels:

```bash
pnpm -C tools/design-refs sample  <file> <x> <y>           [--scale s] [--box b]
pnpm -C tools/design-refs measure <file> <x1> <y1> <x2> <y2> [--scale s]
```

Coordinates are always the file's own pixels, the numbers an image viewer
shows under the cursor. Two options deal with how the capture was made:

- **`--scale`** is the capture's density. A retina Mac capture is 2: a 32px row
  covers 64 file pixels. `measure` divides by the scale, so it always answers
  in 1x pixels, the unit tokens use. `sample` also prints the 1x position.
- **`--box`** averages a b×b square. JPEG and AVIF compression make
  neighbouring pixels differ by a few steps; averaging gives the color the
  designer meant.

`sharp` (libvips) reads every format in the library: PNG, JPEG, WebP and AVIF.

## The code

**File:** `tools/design-refs/pixels.mjs`

```js
{{#include ../../../../tools/design-refs/pixels.mjs:parse_args}}
```

**What it does:** separates the file and coordinates from the options, wherever
the options appear, and rejects a wrong count or a bad option early.

**Why it's written this way:** the arithmetic (parsing, averaging, hex
conversion, distance) lives in `pixels.mjs` with no image reading at all, so
`pixels.test.mjs` tests it on a 3×2 image written by hand. `sample.mjs` only
adds `sharp` and printing.

## Checking the tool against Figma

Page 2 was exported from Figma at exactly 1x, and its true values are known
(`design/references/figma-values.md`). The tool must reproduce them:

```text
$ pnpm -C tools/design-refs sample  …/app-frame__notion-page-2__light__01.png 5 500
#f6f6f6                       sidebar background, Figma says #f6f6f6
$ pnpm -C tools/design-refs sample  …/app-frame__notion-page-2__light__01.png 60 300
#e9e9e9                       selected row, Figma says #e9e9e9
$ pnpm -C tools/design-refs measure …/app-frame__notion-page-2__light__01.png 100 296 100 328
dx 0  dy 32  distance 32  (1x px)   row height, Figma says 32
```

## An `inbox-row` measurement

The Windows capture `inbox-list__default__light__01.png` has no stated scale,
and guessing one is easy to get wrong. A first guess assumed the command
palette capture was exactly 2x, which made this capture 1.5x and rows 32px
tall. Text gave a better anchor: the sidebar labels are 14px in Figma, Inter's
capital letters are about 0.7 of the font size, and in this capture they are 12
file pixels tall. 12 / (14 × 0.7) ≈ 1.25, Windows' 125% setting.

With that scale, the distance between two unread dots is the row pitch:

```text
$ pnpm -C tools/design-refs measure …/inbox-list__default__light__01.png 375 441 375 489 --scale 1.25
dx 0  dy 38.4  distance 38.4  (1x px)
```

So a Notion Mail inbox row is about 39px tall, which becomes `--row-height` in
step 2.2.5. The lesson: derive a capture's scale from something whose true size
is known, and check it against a second feature.

## Try it

```bash
pnpm -C tools/design-refs test
pnpm -C tools/design-refs sample design/references/screenshots/command-palette__open__dark__01.jpg 1000 1040 --scale 2 --box 5
```
