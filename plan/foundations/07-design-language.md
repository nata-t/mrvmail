# Design language

mrvmail's look comes from a collection of **Notion Mail** screenshots and Figma
files. The user gathers these. They aren't designs made for mrvmail; they are
references we copy pixel for pixel into our own design language, built on
**shadcn/ui**, which is required.

## The reference folder

```
design/references/
├── screenshots/          PNG/JPG/WebP files the user collects
├── figma-links.md        one Figma link per line, with a short label
└── catalog.md            built in phase 2.1, kept up to date by every UI step
```

**Screenshot naming.** Agents rename files when cataloguing them.

`<surface-id>__<state>__<theme>__<nn>.png`, for example
`inbox-list__hover-row__light__01.png`.

- `surface-id` comes from [12-design-surfaces.md](12-design-surfaces.md).
- `state` is one of: `default`, `hover-row`, `selected`, `empty`, `loading`,
  `error`, `open`, `focused`, `disabled`, or a short custom state.
- `theme` is `light` or `dark`.

The original file name goes in the catalogue so nothing is lost.

**`catalog.md` has one section per surface:**

```md
## inbox-list
References:
- screenshots/inbox-list__default__light__01.png  (orig: "Screen Shot 2026-12-03 at 10.11.png")
- figma: <link> → frame "Inbox / Default"
Measurements (at 1x):
- row height 36px · avatar 20px · sender 13px/500 · snippet 13px/400 muted · time 12px
- row padding-x 12px · gap 8px · hover bg token `--surface-hover`
Tokens used: --text-primary, --text-muted, --surface-hover, --radius-sm
Accepted differences: none
Missing states: dark theme
```

## How references become the design system

1. **Catalogue** (Phase 2.1). Sort every screenshot and Figma link by surface.
   Mark which states and themes are missing.
2. **Extract.** Measure the screenshots at 1x; if a capture is 2x, divide by 2.
   - Pick colors with a color picker.
   - Measure font sizes, weights, line heights and letter spacing, padding, gaps,
     radii, border widths, shadows, icon sizes and animation timing.
   - Prefer exact values from Figma ("Inspect") over screenshots when both exist.
3. **Tokenize.** Every value becomes a token in
   `apps/desktop/src/shared/design-system/tokens/`.
   - Primitive tokens hold raw values: `--gray-50 … --gray-950`, `--blue-500`,
     `--space-1 …`.
   - Semantic tokens name a role: `--surface-base`, `--surface-hover`,
     `--text-muted`, `--border-subtle`, `--accent`.
   - Component tokens are used only where needed: `--row-height`,
     `--sidebar-width`.

   This mirrors Thunderbird's own layering:
   `TB/mail/themes/shared/mail/colors.css` holds the palette,
   `TB/mail/themes/shared/mail/variables.css` the semantic layer, and
   `TB/mail/themes/linux/mail/variables.css` the per-OS overrides.
4. **Map to shadcn.** shadcn reads CSS variables such as `--background`,
   `--foreground`, `--primary`, `--muted`, `--accent`, `--border`, `--ring` and
   `--radius`. Those are set from our semantic tokens in
   `tokens/shadcn-bridge.css`, so shadcn primitives pick up the Notion look
   without each one being edited by hand.
5. **Customize the primitives.** After `pnpm dlx shadcn add <component>`, edit
   the generated file in `shared/design-system/primitives/` to match the
   reference exactly: sizes, padding, radius, focus ring, transitions and
   variants. Each customized primitive gets a preview entry and a visual test.
6. **Verify.** Use the Design Preview overlay (Phase 2.6) to lay the reference
   screenshot over the live component, then fix every difference over 1px. Lock
   in the result with a visual regression baseline (Phase 2.7).

## Design-system folder

```
apps/desktop/src/shared/design-system/
├── index.ts                      public exports (components, cn(), tokens types)
├── tokens/
│   ├── primitives.css            raw palette, spacing scale, radii, shadows, durations
│   ├── semantic.light.css        role tokens for light theme
│   ├── semantic.dark.css         role tokens for dark theme
│   ├── shadcn-bridge.css         maps role tokens → shadcn variables
│   ├── typography.css            font faces, type scale classes
│   └── tokens.ts                 typed token names (for the preview + tests)
├── fonts/                        bundled font files (no CDN, works offline)
├── icons/                        icon set wrapper (one Icon component, named icons)
├── primitives/                   shadcn CLI output, then customized (button.tsx, dialog.tsx …)
├── mail/                         mail-specific building blocks used by 2+ features
│   ├── avatar-stack/  label-pill/  unread-dot/  kbd-hint/  …
└── theme/
    ├── theme-provider.tsx        light/dark/system, density, font scale
    └── use-theme.ts
```

`components.json` (the shadcn config) points `ui` at
`@/shared/design-system/primitives` and `utils` at
`@/shared/design-system/cn`.

## Rules

- **Feature code never uses raw values.** No hex colors, no pixel sizes outside
  the scale, no font names. Lint blocks hex colors and arbitrary Tailwind values
  like `w-[37px]` in `features/`.
- **Light and dark from the start.** Every semantic token has both values, and
  every preview entry shows both themes.
- **Density and font size are scale tokens**, not one-off overrides. This is the
  same idea as Thunderbird's `TB/mail/modules/UIDensity.sys.mjs` and
  `UIFontSize.sys.mjs`.
- **Motion** comes from duration and easing tokens, and respects
  `prefers-reduced-motion`.
- **Icons** come from one icon set, chosen in Phase 2.2 to match the
  references, and always go through the `Icon` component.
- **Fonts** are chosen in Phase 2.2 from the references and bundled locally.
- **Every new component or variant** gets a Design Preview entry before a feature
  uses it.
- **Every UI step in every phase** names the surfaces it builds, for example
  "**Design refs:** `inbox-list`, `row-hover-actions`". The agent opens those
  catalogue entries before writing code.
