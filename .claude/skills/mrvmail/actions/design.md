# design [surface | find <words> | refresh]: work with the reference library

The specs are `plan/foundations/07-design-language.md` (read "Design-first
rules") and `design/references/usage-map.md`. Surface IDs are in
`plan/foundations/12-design-surfaces.md`.

The library is big and broad: Notion pages, website pages, Notion Icons, Club
illustrations, wallpapers and screenshots. The job is to make the app **use it
heavily**, so nothing looks invented.

## Without a surface (or `refresh`): audit and grow the library

1. Run `python3 .claude/skills/mrvmail/scripts/design.py build`, then
   `design.py coverage`.
2. **New Figma links.** For every entry in `design/references/library.md` with
   no usage row (shown as "—"):
   - look at it with the Figma tools (`design.py figma <label>`, then
     `get_screenshot`);
   - decide which surfaces it can serve, beyond the obvious ones;
   - add it to a row in `usage-map.md`, or add a new row `U<n>` with surfaces
     and "what to take".
3. **New screenshots.** For every `unsorted-screenshot`:
   - view the image and give it a surface and a state;
   - `git mv` it to `<surface>__<state>__<theme>__<nn>.<ext>`;
   - record the original name in `catalog.md`.
4. Rebuild with `design.py build`. Report:
   - surfaces with no usage row;
   - surfaces with no screenshot, as a short "please capture" list for the user;
   - entries still unused.

## With a surface ID: build or fix it from the library

1. **Gather.** Run `design.py find <surface>` and read every usage-map row that
   lists the surface, plus the U1 icons row and the U2/U3 illustration rows if
   the surface can be empty or fail. Open:
   - the screenshots;
   - the Figma frames. Use `get_screenshot` to see them, `get_design_context` for
     exact layout and styles, and `get_variable_defs` for colors and typography.
2. **Pick sources.** Choose 1–3 concrete references for:
   - the layout,
   - the components inside it,
   - the icons,
   - the illustration, if any.

   Write them down. They go in the file's `// design-ref:` line and in the
   catalogue section.
3. **Measure.** Use `tools/design-refs/sample.mjs` / `measure` (from Phase 2.2.1)
   on screenshots. Figma values win over screenshot values.
4. **Map to tokens.** Every value must be an existing token. If it isn't:
   - add one (light and dark) in `shared/design-system/tokens/`, with a comment
     naming the reference;
   - add it to `tokens.ts`;
   - add a preview entry.
5. **Assets.**
   - Icons: export only the needed Notion Icons through `download_assets` into
     `shared/design-system/icons/svg/`, then regenerate the icon set.
   - Illustrations: add them to `shared/design-system/illustrations/` and map
     them in `illustration-uses.ts`.
   - Add a row to `design/references/asset-licenses.md` for each new pack.
6. **Build** from the design-system components and the customized shadcn
   primitives only. The file starts with
   `// design-ref: <surfaces> | <usage rows / library ids>`.
7. **Compare and lock.**
   - Use the Design Preview overlay in difference mode against the reference, and
     fix every difference over 1px.
   - Record accepted differences in `catalog.md`.
   - Add or update the Playwright visual test in both themes.
8. **Second opinion.** If the `unslop` or `impeccable` skills are available, run
   them on the result. Apply only advice that doesn't contradict the references.

## With `find <words>`

Run `design.py find <words>` and show the matching entries, usage rows and
catalogue lines. Suggest how they could be used for what the user asked.

## Rules

- shadcn/ui is required. Never add a second component library or an icon
  package.
- Reuse a design-system component first, then a reference, then an adapted
  reference. Invent only as a last resort, and record it as `missing-reference`.
- Copy the patterns, never the Notion brand: no logo, wordmark, names, copy or
  photos.
- Ship assets only with the rights in decision 0013.
- Light and dark always ship together. Respect density, font scale and reduced
  motion.

## Output

- references used (library ids and usage rows);
- tokens and assets added;
- files changed;
- the overlay result;
- catalogue and usage-map updates;
- the "please capture" list for the user.
