# Mail building blocks

**In one sentence:** small pieces that every mail screen repeats (sender
avatars, label pills, badges, empty states) are built once in
`shared/design-system/mail/`, each in its own folder with a test and a preview
entry that shows it in both themes.

**Where it lives:** `apps/desktop/src/shared/design-system/mail/` ·
`apps/desktop/src/shared/design-system/tokens/tags.css`

## The tag palette

Label pills in the captures come in a handful of soft colors: a gray sender
pill, a blue "Action Required", a yellow, a pink and a green one. Sender
avatars need colors too, and the two should look like one family. So both read
from one palette, `tags.css`: a fill and a text color per hue, per theme.

```css
{{#include ../../../../apps/desktop/src/shared/design-system/tokens/tags.css:tag_palette}}
```

**Why it's written this way:**

- **One file for palette and roles.** Everywhere else, raw colors live in
  `primitives.css` and themes only point at them. A tag hue is both a raw color
  and a role, and it has no other use, so splitting it would only add names.
- **Readable by test, not by eye.** Thunderbird lets people pick any tag color
  and then chooses black or white text by contrast
  (`TagUtils.isColorContrastEnough`). Our hues are fixed, so the same idea runs
  as a test: every text color must reach 4.5:1 on its fill. The contrast math
  is in `tokens/color-math.ts`, shared with the label pill, which also needs it
  at run time (below), and with the Design Preview's color swatches.

The test caught one sampled value: the pink pill's text measured `#7e6874`,
only 4.1:1 on its fill. It is darkened to `#715a67` (5.1:1), and the catalogue
records the difference.

## Sender avatars and color hashing

No capture shows sender avatars (Notion Mail's rows have none), so the avatar
is the account avatar's circle filled from the tag palette. The hue comes from
the address:

```ts
{{#include ../../../../apps/desktop/src/shared/design-system/mail/sender-avatar/sender-avatar.logic.ts:hue_for}}
```

- **FNV-1a** is a tiny, fast hash with a good spread: over 4,000 addresses,
  each of the 8 hues gets between 497 and 503.
- **Normalized first.** `Ada@Example.com ` and `ada@example.com` are the same
  sender, so they get the same color. The test checks exactly that.
- **Initials** are the first letters of the first and last words of the
  display name, skipping emoji and punctuation; with no name, the first letter
  of the address.

## Label pills

`LabelPill` takes a palette hue, or a label's own color. Palette pills come in
two sizes measured on the captures: `sm` (12px text, 20 tall) for list rows and
`md` (14px text, 21 tall) for the reader header.

Labels synced from a server can carry any color (Phase 12), so the pill has to
decide its text color at run time. That is where Thunderbird's approach is
copied directly:

```ts
{{#include ../../../../apps/desktop/src/shared/design-system/mail/label-pill/label-pill.logic.ts:readable_text}}
```

- **AAA for black, like Thunderbird.** Black text is used only when it reaches
  7:1; anything less gets white. Mid-tones such as `#808080` (5.3:1 with
  black) get white, which keeps the choice on the side of the stronger fill.
- **Only `#rrggbb` is accepted.** The color goes into an inline style, so
  anything else (a server sending `red; background: url(x)`) falls back to the
  gray pill. The test covers that case.
- **Removable pills** add a small close button named "Remove &lt;label&gt;", so a
  screen reader says which label it removes.

## Try it

Open the Design Preview's **Mail blocks** section: every block shows twice,
in a light and a dark container.

```bash
pnpm -C apps/desktop vitest run src/shared/design-system/mail src/shared/design-system/tokens/tags.test.ts
```
