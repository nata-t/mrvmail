# From screenshots to catalogue

**In one sentence:** every reference image gets a name that says which surface
it shows, and `catalog.md` turns the pile into a per-surface index that tools
can read.

**Where it lives:** `design/references/screenshots/` ·
`design/references/catalog.md` · `tools/scripts/check-ref-names.sh` ·
`tools/design-refs/build-manifest.mjs` · `design/references/manifest.json`

## The idea

The user collected screenshots with names like `images.png` and
`notion-mail-09-side-view.png`. A name like that says nothing about what to
build from it. Sub-phase 2.1 renames each file to

```text
<surface-id>__<state>__<theme>__<nn>.<ext>
inbox-list__hover-row__light__01.webp
```

The surface ID comes from `plan/foundations/12-design-surfaces.md`, so every
image points at a part of the app. Most captures show several surfaces at once:
a full inbox screenshot also shows the sidebar and the rows. The file is named
after the surface it shows best, and the catalogue lists the others.

`catalog.md` has four parts:

1. **Coverage:** one row per surface, with ✅ or ❌ for light and dark. This is
   how you see at a glance what's missing.
2. **Missing references:** the gaps, grouped and reported to the user.
3. **Figma sources:** every Figma link, what was read, and where the result
   went. The Figma account allows about 20 calls a month, so this table also
   records why a link wasn't read yet.
4. **Surfaces:** one section per surface with its references, measurements,
   tokens, accepted differences and missing states.

From Page 2 in Figma we exported **one** frame at 1x and cropped eight surface
references out of it locally (`sidebar-item__selected__light__01.png` and
others). Crops cost no Figma calls, and because they come from a 1x export they
line up with the exact Figma values pixel for pixel.

## The code

**File:** `tools/scripts/check-ref-names.sh`

```bash
{{#include ../../../../tools/scripts/check-ref-names.sh:name_check}}
```

**What it does:** checks each file name against the pattern, then checks that
the surface part is a real surface ID.

**Why it's written this way:** the pattern alone would accept a typo like
`inbox-rows__…`. Checking the ID against the surfaces file catches it. The
script runs in `just lint`, so CI checks every new screenshot.

**File:** `tools/design-refs/build-manifest.mjs`

```js
{{#include ../../../../tools/design-refs/build-manifest.mjs:parse_catalog}}
```

**What it does:** finds each `## <surface>` section under "# Surfaces" and the
screenshot lines in it. A plain line is a reference made for that surface; a
line ending "(shows this surface too)" is a larger capture that also shows it.

**Why it's written this way:** `catalog.md` stays the one place people edit.
The manifest is generated from it, and the build fails if a file on disk is
missing from the catalogue or the catalogue names a file that doesn't exist.
The Design Preview overlay (2.6.4) reads `manifest.json`.

## Try it

```bash
tools/scripts/check-ref-names.sh
pnpm -C tools/design-refs manifest
```

Rename one screenshot to `inbox-rows__default__light__01.png` and run the first
command again: it reports an unknown surface.
