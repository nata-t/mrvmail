# Thunderbird inspiration

Phase 2 builds no mail features. From Thunderbird it takes the *structure* of
its theme: how colors are layered, how light and dark switch, and how density
and font size become settings. None of Thunderbird's colors are used. Our
values come from the reference library.

## Files studied

| Thunderbird file | What we took | Copy / Simplify / Skip |
|---|---|---|
| `mail/themes/shared/mail/colors.css` | A raw palette named by hue and step (`--color-gray-10 … -90`), then base surface and text roles defined once per theme (`--color-surface-base-light`, `-dark`) | Copy the layering, not the colors |
| `mail/themes/shared/mail/variables.css` | Semantic variables (`--button-*`, `--primary-button-*`) built only from palette tokens; theme switching with `light-dark()` | Copy the naming approach |
| `mail/themes/linux/mail/variables.css` | A short file that only overrides what Linux needs (system header-bar colors) | Simplify: none needed yet |
| `mail/themes/shared/mail/spacings.css` | One base step (`--space-step: 3px`) and a density-aware `--space-base` that is 1×, 2× or 3× the step | Copy the idea of a fixed scale |
| `mail/themes/shared/mail/shadows.css` | Five numbered shadows, turned off in dark mode and high contrast | Copy the idea |
| `mail/themes/shared/mail/tagColors.css` | Empty; `TagUtils.loadTagsIntoCSS` fills it at run time | Copy the contrast check (below) |
| `mail/themes/ThemeVariableMap.sys.mjs` | Mapping add-on theme variables | Skip until Phase 34 |
| `mail/modules/UIDensity.sys.mjs` | Three modes (compact, normal, touch) set as a `uidensity` attribute on the root element | Copy: `data-density` |
| `mail/modules/UIFontSize.sys.mjs` | A global font size clamped to 9–30px, defaulting to the OS size | Copy: `data-font-scale` |
| `mail/components/storybook/` | Stories for colors, icons and layout | Simplify: an in-app Design Preview |

## Layers

Thunderbird keeps three layers. `colors.css` holds the raw palette. The same
file then defines base roles once per theme, and `variables.css` builds
component variables from those roles. mrvmail keeps the same three layers:
`primitives.css`, `semantic.light.css` / `semantic.dark.css`, and component
tokens such as `--row-height`.

## Density and font size

`UIDensity` writes one attribute on `<html>`, and CSS does the rest:
`spacings.css` changes `--space-base` under `[uidensity="compact"]` and
`[uidensity="touch"]`. No component knows which density is active. Our
`[data-density]` works the same way.

`UIFontSize` sets a pixel size on the root element and keeps it between 9 and
30px. We use a multiplier (`data-font-scale`) on the type tokens instead, so
the scale stays in proportion.

## Tag colors

`TagUtils.isColorContrastEnough` checks a tag's color against black. If the
contrast is too low, the selected-row text turns white. `label-pill` (2.5.2)
copies the idea: it picks the text color from the measured contrast instead of
hard-coding one per color.

## Skipped

- Thunderbird turns all shadows off in dark mode. Our references decide this,
  per shadow.
- Add-on themes (`ThemeVariableMap`) wait for the plugin phase.
