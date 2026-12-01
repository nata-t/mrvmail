# design [surface]: work with the design references

The spec is `plan/foundations/07-design-language.md`. Surface IDs are in
`plan/foundations/12-design-surfaces.md`.

## Without a surface: audit the design folder

1. List `design/references/screenshots/` and `figma-links.md`.
   - Find files that break the naming rule `<surface>__<state>__<theme>__<nn>.<ext>`.
   - Find new files that aren't in `catalog.md`.
2. If `catalog.md` exists, refresh its coverage table. List every surface used
   by the current and next phases that lacks a reference, or a dark or state
   variant.
3. Catalogue any new files. View each image, give it a surface and state, rename
   it with `git mv`, record the original name, and update `manifest.json` if
   Phase 2.1.5 has built it.
4. Report the missing references to the user, as a short list of what to capture.

## With a surface ID

1. Open the catalogue section and every screenshot for that surface, plus any
   Figma frames (through the Figma integration if it's connected).
2. **Measure.** Use `tools/design-refs/sample.mjs` / `measure` (from Phase 2.2.1)
   for colors, sizes, spacing, radii and type. Figma values win over screenshot
   values.
3. **Map to tokens.** Each value must be an existing token. If it isn't:
   - add one in `apps/desktop/src/shared/design-system/tokens/` (in both
     themes), with a comment naming the surface;
   - add it to `tokens.ts`;
   - add a preview entry.
4. **Build or fix the component** from the customized shadcn primitives in
   `shared/design-system/primitives/` and the blocks in `shared/design-system/mail/`.
   Feature code never uses raw values.
5. **Compare.** Use the Design Preview overlay (difference mode) against the
   reference, and fix every difference over 1px. Record any accepted
   differences, with reasons, in the catalogue.
6. **Lock it.** Add or update the Playwright visual test (`toHaveScreenshot`) in
   both themes.

## Rules

- shadcn/ui is required. Never add a second component library.
- Fonts and icons are bundled locally, following decisions 0012 and 0013.
- Light and dark always ship together. Respect density, font scale and reduced
  motion.

## Output

The coverage gaps, the tokens added, the files changed, the overlay result, and
the catalogue updates.
