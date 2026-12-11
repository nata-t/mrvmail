# Customizing a primitive

**In one sentence:** a shadcn component arrives as source code with generic
classes, and we rewrite those classes from measurements of a reference
capture until the overlay shows no gap.

**Where it lives:** `apps/desktop/src/shared/design-system/primitives/` ·
`menu-classes.ts`, `dropdown-menu.tsx`, `context-menu.tsx`, `command.tsx`

## The idea

`npx shadcn add dropdown-menu` copies a file into the repo. It is ours from then
on: there is no package to upgrade and no theme object to configure. The
generated file is a good start for behavior (Radix handles focus, keyboard
navigation, typeahead and closing) but its look is shadcn's: lucide icons,
`z-50`, `rounded-lg`, `shadow-md`, items 28 tall.

The dropdown menu shows the whole process in one component.

## 1. Measure the reference

`dropdown-menu__open__dark__01` is a capture of the "New view" menu. The
sidebar rows in it are 45 file pixels apart, and they are 33 apart at 1x, so the
capture's scale is about 1.36. Divide every measurement by it:

| What | File pixels | 1x | Token |
|---|---|---|---|
| Item pitch | 50.5 | 37 | `--menu-item-height` 36 |
| Panel to item inset | 7 | 5 | `p-1.5` (6) |
| Item padding to icon | 12 | 9 | `px-2` (8) |
| Icon width | 21 | 15.4 | `--icon-sm` 16 |
| Icon to label | 17 | 12.5 | `gap-3` (12) |
| Group label row | 36 | 26 | `py-1` + 18 line height |

The command palette capture (scale 1.71) agrees on the item height: 61 file
pixels, so 36 at 1x. Two captures giving the same answer is why
`--menu-item-height` is a measured token, not a guess.

## 2. Share what the menus have in common

Dropdown menus, context menus and select menus are the same panel with the same
rows. So their classes live in one file, and each component imports them:

```ts
{{#include ../../../../apps/desktop/src/shared/design-system/primitives/menu-classes.ts:menu_classes}}
```

**Why it's written this way:**

- **Plain strings, not a component.** Radix has a separate `Item` for each
  menu type (`DropdownMenu.Item`, `ContextMenu.Item`, `Select.Item`). A shared
  string of classes works with all of them.
- **`--z-popover`, not `--z-dropdown`.** Menus render in a portal at the end of
  `<body>`. A menu opened from a dialog would sit under the dialog (layer 110)
  if it used layer 50.
- **Icons are muted, labels are not.** In both captures the icons are gray and
  the label is the primary text color. `[&_svg]:text-text-muted` does that
  without each caller passing a class.
- **Lines use `--border-subtle`.** The palette's lines measure `#303030` in
  dark, which is the border token, not the darker list divider.

## 3. Replace what the rules forbid

The generated file imported `CheckIcon` and `ChevronRightIcon` from lucide.
Notion Icons are the only icon set (rule 5), so the checkbox item uses
`<Icon name="check">` and the submenu trigger `<Icon name="chevron-right">`.
The radio indicator is a 6px dot drawn with a span, since the library has no
dot icon.

## 4. Check it

The preview's "Menus and command palette" entry opens each one. Measured in
Chrome against the captures:

| Part | Reference (1x) | Ours |
|---|---|---|
| Dropdown item height | ≈ 36–37 | 36 |
| Dropdown label row | 26 | 26 |
| Palette width | ≈ 740 | 740 |
| Palette input row | 49 | 48 |
| Palette footer | 34 | 35 |
| First heading area | 28 | 28 |
| Gap between groups | 40 | 40 |

Differences that remain are listed under "Accepted differences" for
`dropdown-menu` and `command-palette` in `design/references/catalog.md`.

## 5. Show every state without a pointer

A hover state only shows while the pointer is over the element, and a focus ring
only while the keyboard has focus. A side-by-side comparison of states needs them
held on. The Design Preview does that with two classes that nothing else uses:

```css
{{#include ../../../../apps/desktop/src/shared/design-system/theme.css:forced_states}}
```

**Why it's written this way:**

- **It redefines Tailwind's own `hover` and `focus-visible`.** Every `hover:`
  class in every primitive now also answers to `.force-hover`, so the preview
  forces a state without each component knowing about it.
- **`hover` needs the block form.** The one-line `@custom-variant name (…);`
  takes a selector only. A media query written there is copied verbatim into
  the CSS as an invalid `@media` condition, and the browser drops every `hover:`
  rule. That bug shipped in 2.4.1 and was caught when the forced states were
  checked in 2.6.3.
- **`.force-hover` sits outside `(hover: hover)`,** so the forced state shows
  even on a touch screen, where real hover styles stay off.
- **Menus are held open with data attributes.** Radix marks the active item
  with `data-highlighted`, so the preview's "states" row builds a panel from the
  same `menu-classes.ts` strings and sets the attribute by hand.

## Try it

```bash
pnpm -C apps/desktop vitest run src/features/design-preview/primitives/menu-entry.test.tsx src/features/design-preview/preview-inventory.test.tsx
```

The tests open the dropdown with the keyboard, toggle a checkbox item, open the
context menu with a right-click, and filter the palette down to one command.
The inventory test fails if a file in `primitives/` or `mail/` has no entry in
the preview, and checks that the forced states are on.
