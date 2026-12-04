# The shadcn bridge

**In one sentence:** shadcn/ui components read a fixed set of CSS variables, so
pointing those variables at our role tokens restyles every shadcn primitive at
once.

**Where it lives:** `apps/desktop/src/shared/design-system/tokens/shadcn-bridge.css` ·
`apps/desktop/src/shared/design-system/theme.css`

## The idea

A shadcn component never names a color. The default button, for example, is
`bg-primary text-primary-foreground`, and Tailwind turns `bg-primary` into
`var(--primary)`. shadcn ships its own values for those variables (neutral
oklch grays). The bridge replaces them with our roles:

| shadcn variable | Our role | Value (light / dark) |
|---|---|---|
| `--primary` | `--accent` | `#2383e2` / `#2383e2` |
| `--background` | `--surface-base` | `#ffffff` / `#191919` |
| `--secondary` | `--surface-hover` | `#f6f6f6` / `#313131` |
| `--muted-foreground` | `--text-muted` | `#92928f` / `#8d8d8d` |
| `--ring` | `--focus-ring` | accent at 50% |

So the untouched shadcn `Button` is already Notion blue with white Inter text,
in both themes. Sub-phase 2.4 then edits each primitive's sizes, radii and
states to match the references.

## The code

**File:** `apps/desktop/src/shared/design-system/tokens/shadcn-bridge.css`

```css
{{#include ../../../../apps/desktop/src/shared/design-system/tokens/shadcn-bridge.css:bridge}}
```

**What it does:** defines each shadcn variable from a role token, on the root
and on every element with a `data-theme` attribute.

**Why it's written this way:**

- **Nested themes.** A custom property that reads `var()` is resolved on the
  element that declares it, and children inherit the result. Declared only on
  `:root`, `--background` would stay light inside a `data-theme="dark"` box,
  which the Design Preview uses to show both themes side by side. Declaring
  the bridge on `[data-theme]` too makes each container resolve its own. For
  the same reason, a theme container sets its own text color in `theme.css`;
  otherwise it inherits the outer theme's color from `<body>`.
- **One name clash.** shadcn's `--accent` means "the fill behind a hovered menu
  item"; ours means the blue accent. shadcn only reaches its accent through
  Tailwind utilities (`bg-accent`), so `theme.css` points Tailwind's accent
  color at `--surface-hover`, and `--accent` stays ours.
- **Dark mode.** shadcn's `dark:` variants used a `.dark` class. They now
  follow `[data-theme="dark"]`, the attribute the theme provider sets.

## The Tailwind theme

Tailwind turns class names into CSS from its *theme*. By default the theme has
a full color palette (`bg-blue-500`), its own radii, shadows and type sizes.
`tailwind-theme.css` empties each of those namespaces and refills them from
our tokens:

```css
{{#include ../../../../apps/desktop/src/shared/design-system/tokens/tailwind-theme.css:tailwind_theme}}
```

The result, checked on a real build:

| Class | Compiles to |
|---|---|
| `bg-blue-500` | nothing (no such color) |
| `bg-surface-hover` | `background-color: var(--surface-hover)` |
| `p-4` | `padding: var(--space-4)`, which shrinks in compact density |
| `p-1.5` | `padding: var(--space-1_5)` |
| `rounded-lg` | `border-radius: var(--radius-lg)` |
| `font-label` | `font-weight: var(--font-weight-label)` (542) |

Two choices worth knowing:

- **`@theme inline`.** Without `inline`, Tailwind would declare
  `--color-surface-hover` once on the root, and a nested dark container would
  inherit the light value. Inline, each utility reads the role token itself.
- **Spacing keeps its 4px base.** shadcn's generated classes use steps like
  `h-7` that aren't on our scale. They keep working until sub-phase 2.4
  rewrites the primitives; our own steps point at the density tokens.

## Try it

```bash
pnpm -C apps/desktop vitest run src/shared/design-system/tokens
```

The bridge tests check that every shadcn variable reads one of our tokens and
that `--primary` is our accent.
