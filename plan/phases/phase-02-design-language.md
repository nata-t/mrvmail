# Phase 2: Design language and component preview

> Part A: Foundations · Previous: [Phase 1](phase-01-bootstrap.md) · Next: [Phase 3](phase-03-app-shell.md)

## Goal and visible result

**Goal:** Turn the user's reference library into mrvmail's own design
language. The library is in `design/references/`: Notion app pages, Notion
website pages, Notion Icons, Notion/Office/Ecommerce Club illustrations,
wallpapers and screenshots. The design language has:

- tokens for color, type, spacing, radius, shadow and motion, in light and dark;
- customized **shadcn/ui** primitives;
- the **Notion Icons** set as the app's only icons;
- the library **illustrations** as the app's empty, error and first-run art;
- mail-specific building blocks.

The result should match the references pixel for pixel.

**Visible result:** Open the app and switch to the **Design Preview** screen. A
dev-only button and `?view=design-preview` both open it; it becomes a tab type
in Phase 3. It shows:

- every token, with its name and value in both themes,
- the type scale, spacing, radii, shadows and motion,
- every customized shadcn component in every variant and state,
- the mail building blocks,
- an **icon gallery** and an **illustration gallery** taken from the library,
- a **library browser** listing every reference entry and the usage-map row it
  serves.

A **reference overlay** lays any catalogued screenshot over a live component,
using side-by-side, onion-skin or difference mode. In difference mode, matching
pixels turn black.

## Pre-phase checklist

- [x] Phase 1 is marked done in `plan/README.md`.
- [x] **User decision:** the rights to ship the Notion Icons and Club illustration packs (decision 0013, `OPEN-QUESTIONS.md`). Development can go ahead without it; shipping can't (Phase 32).
- [x] Run `python3 .claude/skills/mrvmail/scripts/design.py build` and `design.py coverage`, and read `design/references/usage-map.md` in full.
- [x] **User action:** screenshots are in `design/references/screenshots/` and links are in `design/references/figma-links.md`. At minimum these surfaces need a reference (light, and dark if available): `sidebar`, `sidebar-item`, `inbox-list`, `inbox-row`, `list-header`, `thread-view`, `message-card`, `composer-full`, `command-palette`, `settings-modal`, `dialog`, `dropdown-menu`, `tooltip`, `toast`, `empty-state`. If any are missing, list them for the user before starting 2.2. *(2026-12-04: listed; the user chose to continue and add captures later.)*
- [x] **User action (if Figma links are private):** connect the Figma integration so frames can be read and exported. If it isn't connected, work from screenshots only and note this in the catalogue.
- [x] **User decision (made during 2.2.4):** which font to use. If the font in the references is proprietary or can't be bundled, pick the closest open font and get the user's OK. *(Decided early, 2026-12-04: Inter + JetBrains Mono, decision 0012.)*
- [x] Read [07-design-language.md](../foundations/07-design-language.md) and [12-design-surfaces.md](../foundations/12-design-surfaces.md).
- [x] Read every file in "Thunderbird reference files" below.

## Thunderbird reference files

| Path | What to study | Copy / Simplify / Skip |
|---|---|---|
| `TB/mail/themes/shared/mail/colors.css` | How the raw palette is named and organized | **Copy** the layering idea (palette, then semantic) only, not the colors |
| `TB/mail/themes/shared/mail/variables.css` | Semantic variables built on the palette, and light/dark switching | **Copy** the naming approach |
| `TB/mail/themes/linux/mail/variables.css` | OS-specific overrides on top of the shared variables | **Simplify**: one override file only if Linux needs one |
| `TB/mail/themes/shared/mail/spacings.css` | Spacing scale | **Copy** the idea of a fixed scale |
| `TB/mail/themes/shared/mail/shadows.css` | Shadow tokens | **Copy** the idea |
| `TB/mail/themes/shared/mail/tagColors.css` | How tag colors stay readable in both themes | **Copy** the approach for `label-pill` |
| `TB/mail/themes/ThemeVariableMap.sys.mjs` | Mapping theme variables for add-on themes | **Skip** for now; revisit in phase 34 |
| `TB/mail/modules/UIDensity.sys.mjs` | Compact, normal and touch density | **Copy**: density becomes a token scale |
| `TB/mail/modules/UIFontSize.sys.mjs` | Global font-size scaling | **Copy**: font scale becomes a token |
| `TB/mail/components/storybook/` | How Thunderbird previews components (stories such as `colors`, `icons`, `layout`) | **Simplify**: an in-app Design Preview instead of Storybook |

**Thunderbird tests to port:** None.

## Notion Mail design reference

| Surface | Used in steps | Notes |
|---|---|---|
| All surfaces in [12-design-surfaces.md](../foundations/12-design-surfaces.md) | 2.1.x | Catalogue everything the user collected |
| `tooltip`, `dialog`, `dropdown-menu`, `context-menu`, `toast` | 2.4.3–2.4.5 | Overlay primitives |
| `sidebar-item`, `inbox-row`, `list-header` | 2.2.x, 2.5.x | Main sources for the type, spacing and color tokens |
| `command-palette` | 2.4.4 | Command primitive |
| `settings-row` | 2.4.2 | Form controls (switch, select, input) |
| `label-pill`, `empty-state`, `loading-state` | 2.5.x | Mail building blocks |

## Data model changes

None.

## Sub-phases and steps

### 2.1 Reference catalogue

**Outcome:** `design/references/catalog.md` maps every reference to a surface
ID, with states, themes and gaps listed.

- [x] **2.1.1 Take inventory of the references.**
  - List every file in `design/references/screenshots/` and every link in
    `figma-links.md` into a temporary table: file or link, size, and a short
    description of what it shows.
  - Open every screenshot to view it.

  **Check:** the count in the table equals the number of files and links.
- [x] **2.1.2 Read the Figma frames.**
  - For each Figma link, use the Figma integration to list frames. If it isn't
    available, ask the user to export the frames as PNG.
  - Export each relevant frame as a 1x PNG into `screenshots/` using the naming
    convention.
  - Record the frame name and node ID in the catalogue.
  - Collect exact values (colors, fonts, spacing, radii) from Figma's design
    context. These values beat anything measured from screenshots.
  - **Budget:** the account allows about 20 Figma MCP calls a month (Starter
    plans). Read the highest-value frames first, crop surfaces locally from one
    export, and record every unread link with the phase that will read it.

  **Check:** every Figma link has at least one catalogue entry, or a note saying
  why it doesn't.
- [x] **2.1.3 Sort and rename.**
  - Give each screenshot a surface ID and state from 12-design-surfaces.md.
  - Rename it to `<surface-id>__<state>__<theme>__<nn>.<ext>` with `git mv`.
  - Note the original name in the catalogue.
  - If a reference fits no surface, add a new surface to 12-design-surfaces.md
    and log it in `PLAN-CHANGES.md`.

  **Check:** no file in `screenshots/` breaks the naming pattern
  (`tools/scripts/check-ref-names.sh`, written in this step).
- [x] **2.1.4 Write `catalog.md`.**
  - One section per surface, in the format from 07-design-language: references,
    measurements (empty for now), tokens used, accepted differences, missing
    states.
  - Add a **coverage table** at the top: surface × (light, dark) × key states,
    marked ✅ or ❌.

  **Check:** `just check-plan` (extended in this step) confirms that every
  surface ID in the catalogue exists.
- [x] **2.1.4a Grow the usage map.**
  - For every Figma entry in `library.md` with no usage row, open it
    (`get_screenshot`), decide which surfaces it can serve, and add it to an
    existing row in `design/references/usage-map.md` or a new one (U19, …).
  - Re-run `design.py build`. Entries left without a row must be cover or
    pack-preview kinds only.

  **Check:** `design.py coverage` lists no surface without a usage row, except
  ones the user has been told about.
  *(2026-12-04: all 51 Figma entries already had a usage row, so nothing needed
  opening.)*
- [x] **2.1.5 Build the reference manifest.**
  - `tools/design-refs/build-manifest.mjs` reads `catalog.md` and writes
    `design/references/manifest.json`: `{ surface, state, theme, file, figma? }[]`.
  - The Design Preview overlay uses this file.

  **Check:** the manifest lists every renamed file.
- [x] **2.1.6 Report coverage to the user.** List the missing surfaces and states
  in the phase notes, and continue with what exists.

  **Check:** the user has seen the coverage list (in the step summary or chat),
  and `catalog.md` marks each gap `missing-reference`.
- [x] **2.1.7 Commit.** `docs(design): catalogue notion mail references`.

### 2.2 Design tokens

**Outcome:** Every visual value lives in token files, with light and dark
versions, and each value can be traced back to a reference.

- [x] **2.2.1 Build a pixel sampler.**
  - `tools/design-refs/sample.mjs` uses `sharp`.
  - `pnpm -C tools/design-refs sample <file> <x> <y> [--scale 2]` prints the hex
    color at that point.
  - `measure <file> <x1> <y1> <x2> <y2>` prints the distance in 1x pixels.

  **Check:** sampling a known white pixel prints `#ffffff`.
- [x] **2.2.2 Extract colors.**
  - For each surface in the coverage table, sample the backgrounds, text (primary,
    secondary, muted), borders, hover and selected fills, accents, the unread
    indicator, and the focus ring. Do it in both themes.
  - Write them into each catalogue section under "Measurements".
  - Group equal colors together.

  **Check:** every catalogue section has color measurements.
  **Design refs:** all catalogued surfaces.
- [x] **2.2.3 Write the color tokens.**
  - `apps/desktop/src/shared/design-system/tokens/primitives.css` holds raw color
    scales named by hue (`--gray-0 … --gray-1000`, `--blue-*`, `--red-*`, …),
    built from the sampled values.
  - `semantic.light.css` and `semantic.dark.css` hold role tokens such as
    `--surface-base`, `--surface-raised`, `--surface-sunken`, `--surface-hover`,
    `--surface-selected`, `--text-primary`, `--text-secondary`, `--text-muted`,
    `--text-inverted`, `--border-subtle`, `--border-strong`, `--accent`,
    `--accent-text`, `--danger`, `--warning`, `--success`, `--focus-ring` and
    `--unread`.
  - Each role token gets a comment naming the catalogue surface it came from.

  **Check:** the token test in 2.2.8 passes.
- [x] **2.2.4 Choose the font and write typography tokens.**
  - Identify the font family or families from Figma, or from screenshot glyph
    shapes.
  - The font is decided: Inter, with JetBrains Mono for monospace (decision
    `plan/decisions/0012-ui-font.md`, 2026-12-04). Ship each font's OFL
    license file next to it.
  - Put the font files in `shared/design-system/fonts/` (woff2 only).
  - In `tokens/typography.css`, write `@font-face` rules and the type scale as
    tokens: `--font-sans`, `--font-mono`, `--text-xs … --text-2xl` (size and line
    height), weights, and letter spacing.
  - Measure sizes from `inbox-row`, `sidebar-item`, `thread-view` and
    `composer-full`.

  **Check:** the Design Preview text matches the reference text in onion-skin
  mode (2.6).
  *(2026-12-04: fonts and type tokens landed; tick after the onion-skin check
  in 2.6.4.)* *(2026-12-04: checked in 2.6.2 with the Type section's specimen
  of Figma Page 2's side panel against `contact-card__side-panel__light__01`
  at 1x: every text line within 1px; see catalog.md § contact-card.)*
- [x] **2.2.5 Write the spacing, radius, border, shadow, z-index and motion
  tokens.**
  - Measure padding and gaps with `measure` across surfaces, and fit them to a
    scale (`--space-0_5 … --space-12`).
  - Radii: `--radius-xs … --radius-xl` and `--radius-full`.
  - Border widths.
  - Shadows (`--shadow-popover`, `--shadow-dialog`) from the overlay references.
  - Z-index layers.
  - Durations and easings from Figma prototypes, or Notion-like defaults,
    including a `prefers-reduced-motion` override.
  - Component tokens: `--row-height-compact`, `--row-height`, `--sidebar-width`,
    `--list-min-width`, `--reader-min-width`.

  **Check:** every value is listed under the measurements of at least one catalogue
  section.
- [x] **2.2.6 Add density and font scale.**
  - `[data-density="compact|normal|relaxed"]` changes the `--row-height-*` and
    spacing tokens.
  - `[data-font-scale]` multiplies the type scale.

  This copies the idea of `TB/mail/modules/UIDensity.sys.mjs` and
  `UIFontSize.sys.mjs`.

  **Check:** switching the attribute in devtools changes row heights.
- [x] **2.2.7 Export the Notion Icons and add the `Icon` component.**
  - The icon set is **Notion Icons** (usage row U1), not an icon package. Add the
    exported icon list to `plan/decisions/0013-icon-set.md` (written
    2026-12-03, shipping rights: yes).
  - With the Figma tools (`design.py figma "Components / Notion Icons"`), list
    the icon components, then export each icon the app needs as SVG in both the
    regular and duotone styles, using `download_assets`. Save them to
    `shared/design-system/icons/svg/<name>.<style>.svg`.
  - `tools/design-refs/icons-to-ts.mjs` turns the SVGs into
    `icons/icon-set.generated.ts`. Strokes and fills use `currentColor` and
    tokens.
  - `shared/design-system/icons/icon.tsx` exposes
    `<Icon name="inbox" style="regular|duotone" size="sm|md|lg"/>`.
  - `icons/icon-names.ts` maps our names (inbox, archive, star, …) to the set's
    names.
  - Add a row per exported pack to `design/references/asset-licenses.md`:
    source Figma entry, pack, license status (from decision 0013) and the date
    exported.
  - The free sample (194 icons) lacks common mail icons: search, archive,
    star, trash, settings, tag, paperclip, clock, reply, forward, envelope,
    eye, lock, filter, refresh, download and plain chevrons. **User action
    (answered 2026-12-04):** draw them as derived icons from sample strokes;
    full-pack SVGs, if added later, go in a notion-icons-full folder next to
    the other Figma exports and replace them.
  - Batch `download_assets` calls (Figma budget, 2.1.2).
  - If the set lacks an icon:
    1. look in the full pack if it's licensed;
    2. otherwise draw one on the same grid and stroke, and name it
       `<name>.derived.svg` with a source note.

  **Check:** the preview icon gallery shows every mapped icon in both styles
  next to the Figma catalog frame, at the same weight. `lucide-react` isn't
  installed (`pnpm why lucide-react` prints nothing).
  *(2026-12-04: icons, recipes and the `Icon` component landed; tick after the
  gallery comparison in 2.6.4a.)*
- [x] **2.2.7a Export the illustrations and add the `Illustration` component.**
  - From Components / Notion Club, Office Club and Ecommerce Club (usage rows
    U2, U3), export every illustration as SVG in both styles to
    `shared/design-system/illustrations/svg/<set>/<name>.<style>.svg`.
  - `illustrations/illustration.tsx` exposes
    `<Illustration name="inbox-zero" style="regular|duotone" size="sm|md|lg"/>`,
    with tokenized colors in duotone so both themes work.
  - `illustrations/illustration-uses.ts` maps app moments to illustrations:
    inbox zero, no search results, offline, sync error, send success, scheduled,
    first run, no contacts, empty calendar, AI thinking.
  - Add each illustration set to `design/references/asset-licenses.md`.

  **Check:** the preview illustration gallery shows each mapping in both themes.
  `illustration-uses.ts` covers every moment listed.
  *(2026-12-04: all 45 drawings exported, `Illustration` and the moment map
  landed, and the moment test passes; tick after the gallery check in 2.6.4a.)*
- [x] **2.2.8 Add the typed token list and its test.**
  - `tokens/tokens.ts` exports token name arrays by group.
  - `tokens/tokens.test.ts` parses the CSS files and checks two things: every
    listed token is defined in both light and dark, and no CSS token is missing
    from the list.

  **Check:** `just test-web`.
- [x] **2.2.9 Commit.** `feat(design-system): add tokens extracted from references`.
  *(2.2.4, 2.2.7 and 2.2.7a stay open until their checks run in 2.6.4 and
  2.6.4a.)*

### 2.3 shadcn setup and theming

**Outcome:** shadcn components pick up our tokens automatically, and the theme,
density and font scale can be switched.

- [x] **2.3.1 Write `tokens/shadcn-bridge.css`.** It maps shadcn's variables
  (`--background`, `--foreground`, `--card`, `--popover`, `--primary`,
  `--secondary`, `--muted`, `--accent`, `--destructive`, `--border`, `--input`,
  `--ring`, `--radius`, and the sidebar variables) to our semantic tokens.

  **Check:** the default shadcn `Button` already shows our accent color.
- [x] **2.3.2 Expose tokens as Tailwind utilities.** Use Tailwind's theme
  configuration (`@theme` in CSS for v4, or `tailwind.config` for older
  versions). Map colors, spacing, radii, font sizes, shadows and durations to
  our tokens, and remove Tailwind's default palette so raw colors can't be used.

  **Check:** `bg-blue-500` no longer compiles to a color; `bg-surface-hover` does.
- [x] **2.3.3 Add the theme provider.**
  - `shared/design-system/theme/theme-provider.tsx` sets `data-theme` (light,
    dark or system, following `prefers-color-scheme`), `data-density` and
    `data-font-scale` on `<html>`.
  - `use-theme.ts` exposes them.
  - The setting is saved through core `settings` later. For now keep it in
    memory and add `TODO(phase-3.7.3)`.

  **Check:** a component test switches the theme and sees the attribute change.
- [x] **2.3.4 Add the lint rule against raw design values.**
  - `apps/desktop/eslint-rules/no-raw-design-values.js` flags hex, `rgb()` and
    `hsl()` literals, and Tailwind arbitrary values (`-[`), in `src/features/**`.
  - Register it in `eslint.config.js`.

  **Check:** a temporary `className="w-[37px]"` in a feature fails lint.
- [x] **2.3.4a Add the provenance and icon lint rules.**
  - `apps/desktop/eslint-rules/require-design-ref.js` requires a
    `// design-ref: <surfaces> | <usage rows / library ids>` line in the first 8
    lines of every `.tsx` under `src/features/` and `src/shared/design-system/`,
    except tests, fixtures and `index.tsx`.
  - Add `no-restricted-imports` for `lucide-react`, `react-icons`,
    `@radix-ui/react-icons`, `@heroicons/*`, `@tabler/icons-react` and
    `@phosphor-icons/*`.
  - Retro-fit the design-ref line to every component made so far.

  **Check:** a temporary component without the line, or importing
  `lucide-react`, fails lint. `python3 .claude/skills/mrvmail/scripts/check_work.py`
  passes.
- [x] **2.3.5 Commit.** `feat(design-system): bridge tokens to shadcn and add theming`.

### 2.4 Customizing the primitives

**Outcome:** Every shadcn primitive the app needs is added and edited to match
the references, with a preview entry for each.

**Order (changed 2026-12-04):** steps 2.6.1, 2.6.4 and 2.6.4a run before
2.4.1, because every 2.4 check needs a preview entry and the overlay, and
2.2.4, 2.2.7 and 2.2.7a wait on them too. The rest of 2.6 follows 2.5 as
written.

Steps 2.4.1 to 2.4.6 each follow the same five-part routine:

1. `pnpm dlx shadcn@latest add <list>`.
2. Open the cited references.
3. Edit the generated files in `shared/design-system/primitives/` until the
   overlay matches: size, padding, radius, font, colors, hover, active, focus and
   disabled states, and transitions.
4. Add the variants the references show.
5. Add a preview entry (2.6) and export the component from
   `shared/design-system/index.ts`.

- [x] **2.4.1 Buttons and toggles:** `button`, `toggle`, `toggle-group`.
  - Variants: primary, secondary, ghost, subtle, danger, icon-only. Sizes: xs, sm, md.

  **Design refs:** `list-header`, `composer-toolbar`, `dialog`, `row-hover-actions`.

  **Check:** the overlay in difference mode shows no gap larger than 1px for each component (or the gap is recorded under Accepted differences), the preview entry renders, and `just test-web` passes.
- [x] **2.4.2 Form controls:** `input`, `textarea`, `label`, `checkbox`, `switch`,
  `radio-group`, `select`.

  **Design refs:** `settings-row`, `search-bar`, `view-editor`.

  **Check:** the overlay in difference mode shows no gap larger than 1px for each component (or the gap is recorded under Accepted differences), the preview entry renders, and `just test-web` passes.
- [x] **2.4.3 Overlays:** `dialog`, `alert-dialog`, `sheet`, `popover`, `hover-card`,
  `tooltip`. Tooltips support a shortcut hint slot.

  **Design refs:** `dialog`, `tooltip`, `contact-card`, `settings-modal`.

  **Check:** the overlay in difference mode shows no gap larger than 1px for each component (or the gap is recorded under Accepted differences), the preview entry renders, and `just test-web` passes.
- [x] **2.4.4 Menus and the command palette:** `dropdown-menu`, `context-menu`,
  `command`. Items have an icon, a label and a shortcut, and there are
  separators and group labels.

  **Design refs:** `dropdown-menu`, `context-menu`, `command-palette`.

  **Check:** the overlay in difference mode shows no gap larger than 1px for each component (or the gap is recorded under Accepted differences), the preview entry renders, and `just test-web` passes.
- [x] **2.4.5 Feedback:** `sonner` (toasts, including an undo-action variant),
  `skeleton`, `badge`, `progress`, `alert`.

  **Design refs:** `toast`, `loading-state`, `error-state`, `sync-status`.

  **Check:** the overlay in difference mode shows no gap larger than 1px for each component (or the gap is recorded under Accepted differences), the preview entry renders, and `just test-web` passes.
- [x] **2.4.6 Layout:** `scroll-area` (thin overlay scrollbars as in the
  references), `separator`, `resizable`, `tabs`, `avatar`.

  **Design refs:** `app-frame`, `sidebar`, `reader-split`, `settings-modal`.

  **Check:** the overlay in difference mode shows no gap larger than 1px for each component (or the gap is recorded under Accepted differences), the preview entry renders, and `just test-web` passes.
- [x] **2.4.7 Write a component test for each customized primitive**, next to it
  in `primitives/<name>.test.tsx`. Cover keyboard behavior and roles: focus ring
  visible, Escape closes overlays, arrow keys move in menus.

  **Check:** `just test-web`.
- [x] **2.4.8 Commit.** One commit per step above, for example
  `feat(design-system): customize menus and command palette`.

### 2.5 Mail-specific components

**Outcome:** Small, reusable building blocks that appear in many screens, built
once in `shared/design-system/mail/`. Each block has its own folder: component,
test and preview entry.

- [x] **2.5.1 `sender-avatar/`**: initials and a color derived from the email
  hash (palette tokens only); optional image. Sizes: xs, sm, md. The test
  checks that the same email always gets the same color.

  **Design refs:** `inbox-row`, `message-header`.

  **Check:** the block's test passes (`just test-web`), its preview entry shows every variant in both themes, and the overlay matches the reference.
- [x] **2.5.2 `label-pill/`**: `label-pill.tsx` exports `LabelPill`, a colored label pill readable in both themes.
  Copy the contrast approach of `TB/mail/themes/shared/mail/tagColors.css`.
  Variants: default, removable.

  **Design refs:** `label-pill`, `inbox-row`.

  **Check:** the block's test passes (`just test-web`), its preview entry shows every variant in both themes, and the overlay matches the reference.
- [x] **2.5.3 `unread-dot/`, `count-badge/`, `kbd-hint/`**.

  **Design refs:** `sidebar-item`, `inbox-row`, `command-palette`, `tooltip`.

  **Check:** the block's test passes (`just test-web`), its preview entry shows every variant in both themes, and the overlay matches the reference.
- [x] **2.5.4 `empty-state/`, `error-state/`, `list-skeleton/`**: an
  `<Illustration>` slot (default from `illustration-uses.ts`, never blank),
  plus title, body and action slots. Skeleton rows are the height of
  `--row-height`.

  **Design refs:** `empty-state`, `error-state`, `loading-state`.

  **Check:** the block's test passes (`just test-web`), its preview entry shows every variant in both themes, and the overlay matches the reference.
- [x] **2.5.5 `icon-button/`**: a ghost icon button with a tooltip and shortcut
  hint, used in toolbars and hover actions.

  **Design refs:** `row-hover-actions`, `composer-toolbar`.

  **Check:** the block's test passes (`just test-web`), its preview entry shows every variant in both themes, and the overlay matches the reference.
- [x] **2.5.6 Commit.** `feat(design-system): add mail building blocks`.

### 2.6 Design Preview screen and reference overlay

**Outcome:** A dev-only screen that shows the whole design system and can
compare any part of it with the references.

- [x] **2.6.1 Create `features/design-preview/`** in the standard feature layout.
  - Use one sub-folder per section: `tokens-colors/`, `tokens-type/`,
    `tokens-space/`, `tokens-radius-shadow/`, `tokens-motion/`, `icons/`,
    `primitives/`, `mail-blocks/`.
  - `design-preview.tsx` has a section nav on the left and the content on the
    right.
  - Show it when `import.meta.env.DEV` is true and the URL has
    `?view=design-preview`. A small dev-only button in `app/app.tsx` opens it.

  **Check:** `just dev-web` with `?view=design-preview` shows the nav.
  *(2026-12-04: section sub-folders are created as each section is filled in,
  not as empty stubs; a nav entry names the step that fills it.)*
- [x] **2.6.2 Token sections.**
  - Color swatches show the token name, resolved value and contrast ratio
    against `--surface-base`, in both themes side by side (render each theme in
    its own `data-theme` container).
  - The type scale shows sample text.
  - Spacing is drawn as bars, radii as boxes, and shadows on cards.
  - Motion shows animated dots using each duration and easing.

  **Check:** each section renders and has a component test.
- [x] **2.6.3 Primitive and mail-block sections.** For each component, show
  every variant and state: hover and focus forced through `data-state` or a
  `.force-hover` class used only in the preview.

  **Check:** visual inspection, plus a test that each component appears.
  *(2026-12-11: `preview-inventory.test.tsx` fails when a file in `primitives/`
  or a mail block has no entry. Checking the forced states found that the
  `hover` variant from 2.4.1 compiled to an invalid `@media` rule, so no hover
  style worked; `theme.css` now uses the block form. `Card` was added to the
  preview still in its shadcn look; it is matched in 2.6.5.)*
- [x] **2.6.4 Build the reference overlay**, `design-preview/overlay/`.
  - Choose a reference from `manifest.json`, filtered by surface. In dev, serve
    `design/references` through Vite `server.fs.allow` and an alias `@refs`.
  - Three modes:
    - **side-by-side**;
    - **onion skin**, with an opacity slider;
    - **difference**, which uses `mix-blend-mode: difference`, so identical pixels
      turn black.
  - Add a 1px grid toggle, zoom (1x/2x/4x), and nudge offsets with the arrow keys.
  - Save the offset for each reference in `localStorage`.

  **Check:** overlaying a screenshot of the preview itself in difference mode
  gives a fully black area.
- [x] **2.6.4a Add the library browser** (`design-preview/library/`).
  - It reads `design/references/library.json` and lists every entry by kind,
    with its usage rows and surfaces.
  - It shows a thumbnail: screenshots directly, and Figma entries through a
    cached `get_screenshot` export saved to `design/references/cache/<id>.png`
    (gitignored).
  - Clicking an entry opens it in the overlay.
  - Add icon and illustration galleries as sections.

  **Check:** the browser lists all entries from `library.json`, and filtering by
  surface shows the same entries as `design.py refs 2`.
  *(2026-12-04: Figma thumbnails come from the frames already exported in 2.1
  and 2.2, or `cache/<id>.png` when present, to save Figma calls; pack
  previews are left out of the surface filter, as in `design.py`.)*
- [x] **2.6.5 Run a pixel pass.**
  - For each catalogued surface that has a matching component, overlay the
    reference and fix every difference larger than 1px.
  - Record each remaining accepted difference, and why, in the catalogue.

  **Check:** the catalogue's "Accepted differences" is filled in, or "none", for
  every surface built.
  *(2026-12-11: the overlays made while building 2.4 and 2.5 stand; this pass
  matched `Card`, the one part still in its shadcn look, to the sidebar notice
  card, and recorded the 0029 muted color and the hover fix in the catalogue.)*
- [x] **2.6.6 Commit.** `feat(design-preview): add preview screen and reference overlay`.

### 2.7 Visual regression baseline

**Outcome:** Any accidental visual change to the design system fails a test.

- [x] **2.7.1 Add Playwright visual tests.**
  - `apps/desktop/e2e/visual/design-preview.spec.ts` opens each preview section
    in light and dark, then runs `toHaveScreenshot()` with `maxDiffPixels: 0`.
  - Fonts are bundled, so rendering is stable.
  - Run in a fixed viewport (1280×800) with animations off.

  **Check:** `just e2e` creates baselines, and a second run passes.
  *(2026-12-11: the visual tests run in Playwright's Docker image
  (`just e2e-visual`, chosen by the user), so local and CI screenshots come
  from one browser build and one font stack. Each section is shot one window at
  a time down its scrolling pane (56 baselines). The Library is left out: its
  thumbnails come from a gitignored cache.)*
- [x] **2.7.2 Add baselines to CI** in the `web-tests` job. On failure, upload
  the diff images.

  **Check:** changing one token makes the test fail locally. Revert the change.
  *(2026-12-11: `--radius-md` 9 → 8px first passed all 19 tests: Playwright's
  default per-pixel `threshold` of 0.2 hid the anti-aliasing change. With
  `threshold: 0` it fails 8; reverted, two runs pass. CI pulls the image after
  checking its tag against `@playwright/test`, and uploads `visual-diffs`.)*
- [x] **2.7.3 Commit.** `test(design-system): add visual regression baselines`.

## Learning site pages

Site: `learn/phase-02/`. Walkthrough topics:

1. `04-walkthrough/01-from-screenshots-to-catalogue.md`: the naming convention, `catalog.md` and the manifest.
2. `04-walkthrough/02-measuring-pixels.md`: the `sample` and `measure` tools, with an example measurement for `inbox-row`.
3. `04-walkthrough/03-token-layers.md`: primitive, semantic and component tokens, compared with Thunderbird's `colors.css` → `variables.css`.
4. `04-walkthrough/04-typography-and-fonts.md`: the font decision, `@font-face` and the type scale.
5. `04-walkthrough/05-the-shadcn-bridge.md`: how shadcn variables map to our tokens; the Tailwind theme.
6. `04-walkthrough/06-customizing-a-primitive.md`: one primitive (dropdown menu) before and after, with the diff explained.
7. `04-walkthrough/07-mail-building-blocks.md`: `sender-avatar`, `label-pill` and the color hashing.
8. `04-walkthrough/08-the-reference-overlay.md`: the three overlay modes and why difference mode works.
9. `04-walkthrough/09-visual-regression.md`: Playwright screenshots and keeping baselines stable.
10. `04-walkthrough/10-the-reference-library.md`: `figma-links.md`, `usage-map.md`, `design.py build/refs/find/figma`, the library browser, and how a screen is assembled from library entries (worked example: the inbox empty state from U1 + U2).
11. `04-walkthrough/11-icons-and-illustrations.md`: exporting Notion Icons and Club illustrations from Figma, the `Icon` and `Illustration` components, and the `design-ref` provenance rule.

## How to test

**Automated**

| Test | Location | Covers |
|---|---|---|
| Token completeness | `src/shared/design-system/tokens/tokens.test.ts` | Every token in both themes; no unlisted tokens |
| Primitive behavior | `src/shared/design-system/primitives/*.test.tsx` | Roles, keyboard, focus ring |
| Mail blocks | `src/shared/design-system/mail/*/*.test.tsx` | Rendering, avatar color hashing is deterministic |
| Raw-value lint | `apps/desktop/eslint-rules/no-raw-design-values.test.js` | Flags hex values and arbitrary Tailwind values in features |
| Preview sections | `src/features/design-preview/**/*.test.tsx` | Each section renders |
| Visual baselines | `apps/desktop/e2e/visual/design-preview.spec.ts` | Pixel-exact design system in both themes |
| Reference names | `tools/scripts/check-ref-names.sh` | Naming convention |

Command: `just test-web && just e2e`

**Manual checks**

1. Open `?view=design-preview` → the section nav shows Colors, Type, Space, Radius & Shadow, Motion, Icons, Primitives, Mail blocks.
2. Colors → each swatch shows its name, value and contrast, in light and dark side by side.
3. Overlay → in Primitives, choose `list-header__auto-label__light__01`, use difference mode, and nudge it onto the "Auto label" button → black except the label's glyphs (Inter against Segoe UI), which the catalogue lists under `list-header`. *(Changed 2026-12-11: no `inbox-row` capture exists, and the row itself is built in Phase 3.)*
4. Switch the theme to dark → every component changes, and none shows a light-only color.
5. Switch density to compact → row heights shrink to `--row-height-compact`.
6. Hover and focus each primitive with the keyboard → the focus ring matches the `--focus-ring` reference.
7. Open `design/references/catalog.md` → the coverage table is complete, and the missing items were listed for the user.

## Done criteria

- [x] The visible result works as described, checked by hand.
- [x] Every step above is ticked.
- [x] `just ci` passes, including the visual baselines.
- [x] Every catalogued surface that has a component has been through the pixel pass (2.6.5) with its accepted differences recorded.
- [x] Decisions 0012 (font) and 0013 (icon set and license status) are recorded.
- [x] Every icon in the app comes from the Notion Icons export, every empty or error state has a library illustration, and every UI `.tsx` has a `design-ref` line (lint and `check_work.py` pass).
- [x] `design/references/usage-map.md` gives every surface at least one row.
- [x] No hex or arbitrary values exist in `src/features/` (lint rule active).
- [x] The learning site `learn/phase-02/` builds with `just learn-phase 02`, all 11 walkthrough pages exist, and all includes resolve.
- [x] The hub lists Phase 2.

## Post-phase checklist

- [x] Remove unused shadcn files and icons that aren't in `icon-names.ts`.
- [x] Record decisions and plan changes, including any new surfaces added to 12-design-surfaces.md.
- [x] Update `design/references/catalog.md`: measurements, accepted differences, and the missing-references list.
- [x] Take screenshots of each preview section, plus one overlay in difference mode, into `learn/phase-02/src/images/`, and fill `00-overview.md`.
- [x] Build the learning site, add the Phase 2 row to the hub, and merge the glossary.
- [x] Mark Phase 2 done in `plan/README.md`.
- [x] Commit: `docs(plan): complete phase 2`.
- [x] Demo to the user: the preview, an overlay comparison, the theme and density switches, and the list of missing references they could add.
