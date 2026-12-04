# Token layers

**In one sentence:** colors live in two layers, a raw palette and a set of
roles, so components ask for "muted text" and the theme decides which gray
that is.

**Where it lives:** `apps/desktop/src/shared/design-system/tokens/primitives.css` ·
`semantic.light.css` · `semantic.dark.css` · `tokens.ts` · `tokens.test.ts`

## The idea

Thunderbird splits its theme in the same way. `colors.css` holds a palette
named by hue and step (`--color-gray-10 … -90`), and `variables.css` builds
named roles from it, switching light and dark in one place. mrvmail keeps that
layering, with values from its own references:

| Layer | File | Example |
|---|---|---|
| Primitive | `primitives.css` | `--stone-500: #92928f` |
| Role, light | `semantic.light.css` | `--text-muted: var(--stone-500)` |
| Role, dark | `semantic.dark.css` | `--text-muted: var(--gray-400)` |
| Component | 2.2.5 | `--row-height`, `--sidebar-width` |

Two details came from the measurements in step 2.2.2:

- **Two grays.** Dark surfaces are neutral (`#191919`, `#202020`), but light
  text and the light sidebar are slightly warm (`#22201c`, `#f6f6f4`). So there
  is a neutral `gray` scale and a warm `stone` scale.
- **More roles than planned.** The references show a separate fill for the
  selected sidebar item, a backdrop behind the command palette, hairline list
  dividers, and two faint text levels (hints and placeholders). Each became a
  role.

Every role carries a comment naming the catalogue surface it was sampled from.
Roles no reference shows yet (the focus ring, danger, warning, success) say
"derived" and are listed as `missing-reference` in the catalogue.

## The code

**File:** `apps/desktop/src/shared/design-system/tokens/semantic.light.css`

```css
{{#include ../../../../apps/desktop/src/shared/design-system/tokens/semantic.light.css:semantic_light}}
```

**What it does:** defines every role for the light theme from the palette.
`semantic.dark.css` defines the same names under `[data-theme="dark"]`.

**Why it's written this way:** a component written against roles works in
both themes without knowing either. Changing a theme means editing one file.

**File:** `apps/desktop/src/shared/design-system/tokens/tokens.test.ts`

```ts
{{#include ../../../../apps/desktop/src/shared/design-system/tokens/tokens.test.ts:parse_tokens}}
```

**What it does:** reads the custom properties each file defines and the ones
it reads through `var()`. The tests then check that:

- every listed role is defined in both themes;
- no file defines a token missing from `tokens.ts`;
- roles use only palette tokens, never raw colors.

**Why it's written this way:** a role defined in light but not in dark would
show the light color in dark mode. Vitest replaces CSS imports with empty
stubs, so the test reads the files from disk.

## Density and font scale

Thunderbird's `UIDensity` sets one attribute on the root element, and
`spacings.css` changes its spacing base under `[uidensity="compact"]`; no
component knows which mode is on. mrvmail copies that:

```css
{{#include ../../../../apps/desktop/src/shared/design-system/tokens/density.css:density}}
```

Font size works the same way, as a ratio: every `--text-*` size is
`calc(<size> * var(--font-scale))`, and `[data-font-scale="lg"]` sets the ratio
to 1.125. Thunderbird sets one pixel size instead; a ratio keeps the steps of
the type scale in proportion.

## Who sets the attributes

`ThemeProvider` (`shared/design-system/theme/`) holds three settings (theme,
density and font scale) and writes them onto `<html>`:

```tsx
{{#include ../../../../apps/desktop/src/shared/design-system/theme/theme-provider.tsx:apply_attributes}}
```

The theme setting can be `system`: the provider then listens to the
`prefers-color-scheme` media query and switches the moment the operating
system does, without a reload. Components read and change the settings with
`useTheme()`. For now the settings live in memory; Phase 3 saves them in the
core's settings table.

## Try it

```bash
pnpm -C apps/desktop vitest run src/shared/design-system/tokens
```

Delete `--unread` from `semantic.dark.css` and run it again: the test names
the missing role.
