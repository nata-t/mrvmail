# Run it

The Design Preview is a development tool, so it only opens in a dev build.

```bash
just dev-web
```

Then open <http://localhost:1420/?view=design-preview>, or click
**Design preview** in the bottom-right corner of the app.

The app decides which screen to show once, at start-up:

```tsx
{{#include ../../../apps/desktop/src/preview-main.tsx:preview_route}}
```

In the preview:

- the **sidebar** lists the sections (colors, type, space, radius and shadow,
  motion, icons, primitives, mail blocks); the URL hash (`#icons`) remembers
  the open one;
- the **toolbar** switches the theme (light, dark, system), the density
  (compact, normal, relaxed) and the text size, so every section can be
  checked in each.
