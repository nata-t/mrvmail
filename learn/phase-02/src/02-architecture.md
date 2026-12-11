# Architecture

Phase 2 adds no Rust. It fills `shared/design-system/`, the one place every
feature takes its look from, and a dev-only feature that shows it.

```text
design/references/          the library: captures, Figma links, usage map, catalogue
  manifest.json, library.json   generated indexes the preview reads
tools/design-refs/          sampler, icon and illustration exporters, manifest builder

apps/desktop/src/shared/design-system/
  tokens/        primitives.css → semantic.light.css / semantic.dark.css
                 scale.css, typography.css, density.css, tags.css
                 shadcn-bridge.css → tailwind-theme.css (@theme inline)
                 tokens.ts (typed names, checked against the CSS)
  theme.css      imports the layers; dark, hover and focus-visible variants
  theme/         ThemeProvider: data-theme, data-density, data-font-scale on <html>
  fonts/         Inter, JetBrains Mono (woff2, OFL)
  icons/         <Icon name>: the Notion Icons, typed names
  illustrations/ <Illustration name>: Club drawings by moment, loaded lazily
  primitives/    30 shadcn components, restyled from the references
  mail/          SenderAvatar, LabelPill, UnreadDot, CountBadge, KbdHint,
                 EmptyState, ErrorState, ListSkeleton, IconButton
  index.ts       the only way in

apps/desktop/src/features/design-preview/   (dev only, ?view=design-preview)
  tokens-*/, icons, illustrations, primitives/, mail-blocks/   one folder per section
  overlay/       reference picker, side-by-side / onion / difference, nudging
  library/       every library entry, opens in the overlay
```

**Values flow one way.** A color is sampled once into `primitives.css`, given a
meaning in the light and dark role files, exposed to shadcn through the bridge
and to Tailwind through `@theme inline`. Components only ever name roles
(`bg-surface-hover`, `text-text-muted`), so switching `data-theme` on any
container switches everything inside it. That is how the preview shows light
and dark side by side.

**Nothing reaches past `index.ts`.** Features import the design system only
through it, and the lint boundaries enforce that. The preview is a feature like
any other: it gets no special access.

**References never ship.** The captures are Notion's screens. The preview
reaches them through a dev-server plugin (`/__refs/`), never through an import,
so they can't end up in a build.
