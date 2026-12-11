# Overview

Phase 2 turns the user's reference library into mrvmail's design language:
every color, size and component now traces back to a Notion page, a Notion Mail
capture, a Notion Icon or a Club illustration, and a screen shows all of it.

## What we built

- **A reference catalogue** (`design/references/`): 25 renamed captures, 51
  Figma links, a usage map that gives every surface at least one row, and
  `catalog.md` with measurements and accepted differences per surface.
- **Design tokens** in three layers: primitives sampled from the references,
  light and dark roles built only from those primitives, and the shadcn and
  Tailwind bridges, with density and text-size switches.
- **Inter and JetBrains Mono**, bundled (decision 0012), and **the Notion Icons
  and Club illustrations** behind `<Icon>` and `<Illustration>` (decision 0013).
- **30 customized shadcn primitives** and **9 mail building blocks**, each with
  tests and a preview entry.
- **The Design Preview** (`?view=design-preview`): every token, primitive and
  block in every variant and forced state, a reference overlay with a
  difference mode, and a browser for the whole library.
- **Guard rails:** lint rules against raw design values and UI files without a
  `design-ref` line, and 56 pixel-exact visual baselines run in Playwright's
  Docker image.

## The demo in five steps

1. `just dev-web`, then open <http://localhost:1420/?view=design-preview>: the
   preview opens on **Colors**, each swatch with its value and contrast in
   light and dark side by side.
2. Switch **Theme**, **Density** and **Text** in the toolbar: the whole page
   changes, and **Primitives** shows every button, field, menu and tab with
   hover and focus held on.
3. In **Primitives**, turn on **Overlay**, choose
   `list-header__auto-label__light__01.png`, pick **difference**, and nudge it
   with the arrow keys (Shift for 10px) onto the "Auto label" button: the
   button goes black and only the text glows, where Inter differs from the
   capture's Segoe UI.
4. Open **Library**: every reference with its usage rows; click one to open it
   in the overlay.
5. Change `--radius-md` in `tokens/scale.css` to 8px and run `just e2e-visual`:
   8 visual tests fail and write diff images. Put the value back.

## Screenshots

Colors, with each token's value and contrast:

![The Colors section: swatches with token names, values and contrast ratios in light and dark](images/preview-colors.png)

Type, space, radius and shadow, and motion:

![The Type section with the type scale in Inter](images/preview-type.png)

![The Space section, spacing drawn as bars](images/preview-space.png)

![The Radius and Shadow section, radii as boxes and shadows on cards](images/preview-radius-shadow.png)

![The Motion section, a dot per duration and easing](images/preview-motion.png)

The Notion Icons and the Club illustrations, in both themes:

![The Icons section: the Notion Icons grid](images/preview-icons.png)

![The Illustrations section: each moment's drawing in light and dark](images/preview-illustrations.png)

Primitives in light and dark, with forced hover and focus:

![The Primitives section in light: buttons in every variant, size and state](images/preview-primitives.png)

![The same section in dark](images/preview-primitives-dark.png)

The mail building blocks:

![The Mail blocks section: sender avatars, label pills and more in light and dark](images/preview-mail-blocks.png)

The overlay in difference mode over the "Auto label" button: the fill, border
and icon cancel out to black, and only the glyphs differ:

![Difference mode: the Auto label button black except for its text outline](images/overlay-difference.png)
