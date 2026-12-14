# Design

Phase 3 is the first phase built *from* the design system rather than beside
it: the sidebar, list, reader, palette and settings use Phase 2's primitives
and mail blocks unchanged, and each surface was measured against its reference
as it was built. The full record is in `design/references/catalog.md`.

| Surface | Built in | Main reference | Notable accepted differences |
|---|---|---|---|
| `app-frame` | `features/app-shell/` | Figma Page 2 chrome | A title-bar strip for the tabs, which Notion Mail doesn't have |
| `reader-split` | `features/three-pane/` | `reader-split__selected__light__01` | Divider hover and drag states derived |
| `sidebar`, `sidebar-section`, `sidebar-item` | `features/sidebar/`, `features/folder-tree/` | `sidebar__default__light__01`, Notion Mail sidebar | Text at x 57 and icons at x 24–26 as in the reference; rows 32 apart (Notion Mail) not 36 (Figma page); subfolders indent 12 |
| `inbox-list`, `inbox-row`, `list-header` | `features/message-list/` | `inbox-list__default__light__01` | No avatars and only the sender bold (as the capture); no date groups until Phase 4 |
| `thread-view` | `features/reader/` | `reader-split__selected__light__01`, Page 1 | Subject and sender only; the body comes in Phase 5 |
| `tab-bar` | `features/tabs/tab-bar/` | Segmented control (U19) | Whole strip derived: no capture has tabs |
| `command-palette` | `features/command-palette/` | `command-palette__open__dark__01` | Groups are our command groups; one shortcut style |
| `keyboard-shortcuts-sheet` | `features/shortcuts-sheet/` | Guides help lists (U14) | Derived from the palette's parts |
| `dropdown-menu`, `tooltip` | List header, icon buttons | `dropdown-menu__open__dark__01` | Radio dots in place of icons; the tooltip has no capture |
| `settings-modal`, `settings-row` | `features/settings/` | Page 1 sidebar rows, Page 2 document, Contact Sales form | A tab, not a modal; choices as segmented controls |
| `empty-state`, `loading-state`, `error-state` | Sidebar, list, reader, settings | Club illustrations (U2) | No capture of any of these states |

## How the checks were done

- **At 1x against Figma exports.** The sidebar and its sections were compared
  with Figma's Notion page at 1x, using the 1280 × 800 visual baseline
  `app-shell-mail-light.png`: label and icon positions, the gap below a section
  header, and the fill and selected colors, all within 2 levels.
- **By proportion against Notion Mail captures.** The Windows captures are at
  ≈ 1.25 and the dark ones at ≈ 1.36–1.71, so pitches and sizes are divided by
  the scale measured from 14px text. List rows come to 40 against 39, menu
  items to 36 against 37.
- **In Chrome in both themes** for everything with no reference, against the
  nearest part that has one.

## Missing references

No capture shows a tab strip, a shortcut sheet, a tooltip, a settings screen,
or the empty, loading and error states. They are marked `missing-reference` in
the catalogue. A screenshot of any of them makes the next pixel pass stricter.
