# Typography and fonts

**In one sentence:** mrvmail bundles Inter and JetBrains Mono, so text renders
the same on every Linux system, and its type scale comes from the Figma pages
and the Notion Mail captures.

**Where it lives:** `apps/desktop/src/shared/design-system/fonts/` ·
`apps/desktop/src/shared/design-system/tokens/typography.css` ·
`plan/decisions/0012-ui-font.md`

## The font decision

The Notion Mail screenshots use the operating system's font: SF Pro on macOS
and Segoe UI on Windows. Neither can ship in a Linux app. The Figma page designs
in the library use **Inter**, an open font (SIL OFL 1.1) close to SF Pro. So the
user chose Inter for the UI and JetBrains Mono for code and raw message source
(decision 0012).

The fonts are **variable** files: one file covers every weight from 100 to 900.
That matters because Figma uses in-between weights: sidebar labels are 542 and
section headers 568, not the usual 500 and 600. Four subsets ship (Latin, Latin
Extended, Cyrillic, Greek), about 250 KB in all; `unicode-range` makes the
browser load only the ones a page needs. The OFL license files sit next to the
fonts, and `design/references/asset-licenses.md` lists both.

## Finding the sizes

Figma gives exact sizes for the page designs: 12px section headers, 14px
sidebar labels, 16px body text, 24px headings, 32px titles. The Notion Mail
captures have no exact scale, but **ratios inside one capture don't depend on
scale**. In the Windows inbox capture, the sidebar label, the sender, the
subject and the date-group header all have the same cap height, so they are one
size: 14px, like the Figma sidebar. The reader title is about 1.67 times taller:
24px, which matches the Figma heading.

## The code

**File:** `apps/desktop/src/shared/design-system/tokens/typography.css`

```css
{{#include ../../../../apps/desktop/src/shared/design-system/tokens/typography.css:type_scale}}
```

**What it does:** names each size with its line height, and says which surface
it was measured on.

**Why it's written this way:** the Figma titles use a line height of 1, which
is fine for one line but crowds a mail subject that wraps, so the two largest
sizes use 1.25. That is a deliberate difference from the reference. Size names
match Tailwind's (`--text-sm`, `--text-xl`), so Tailwind's utilities pick up
these values; sub-phase 2.3 makes that mapping explicit.

## Try it

```bash
pnpm -C apps/desktop vitest run src/shared/design-system/tokens
```

The typography test checks that every token is listed in `tokens.ts` and that
every `@font-face` points at a file in `fonts/`.
