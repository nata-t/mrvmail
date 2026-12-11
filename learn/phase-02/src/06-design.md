# Design

Phase 2 builds parts rather than screens: each primitive and block is matched to
the surfaces it will serve, using the references in `design/references/`. The
full record, with measurements, is in `catalog.md`.

| Surface | Built here | Main reference | Notable accepted differences |
|---|---|---|---|
| `list-header` | Button (secondary) | `list-header__auto-label__light__01` | Inter is wider than the capture's Segoe UI (116 vs 98 px for "Auto label") |
| `composer-toolbar` | Button (primary) | Notion Mail marketing capture | Scale unknown, so only proportions were compared |
| `row-hover-actions` | IconButton | `reader-split__selected__light__01` toolbar | Icons use `--text-muted` (darker since decision 0029) |
| `settings-row`, `view-editor`, `search-bar` | Input, Textarea, Checkbox, Radio, Switch, Select | Figma Page 1 checkbox, Page 2 comment input | Radio, switch and the select menu are derived |
| `dropdown-menu`, `context-menu` | DropdownMenu, ContextMenu | `dropdown-menu__open__dark__01` | Menus open above dialogs; context menu copies the dropdown |
| `command-palette` | Command | `command-palette__open__dark__01` | No macOS title bar; one shortcut style |
| `dialog`, `tooltip`, `contact-card` | Dialog, AlertDialog, Sheet, Popover, HoverCard, Tooltip | Palette panel, Figma Page 2 side panel | Dialog and tooltip have no capture |
| `toast`, `sync-status`, `error-state` | Sonner, Alert, Badge, Progress, Skeleton | `inbox-list__default__dark__01` toast, sidebar notice card | Undo action and status icons derived |
| `reader-split`, `tab-bar` | Resizable, ScrollArea, Separator, Tabs | `reader-split__selected__light__01` | Scrollbars and handle states derived |
| `app-frame` | Card | Sidebar notice card in `inbox-list__snippets__light__01` | No card capture in the window itself |
| `inbox-row`, `message-header` | SenderAvatar, UnreadDot | `inbox-list__default__light__01` | Notion Mail rows have no avatars |
| `label-pill` | LabelPill | `inbox-list__default__light__01`, `reader-split__selected__light__01` | Pink text darkened for 4.5:1 contrast |
| `sidebar-item`, `command-palette` | CountBadge, KbdHint | Sidebar counts, palette shortcuts | — |
| `empty-state`, `error-state`, `loading-state` | EmptyState, ErrorState, ListSkeleton | Figma Page 1 document blocks, Club illustrations | No capture shows these states |

Two changes apply to every surface (see the catalogue's pixel-pass note):

- **Muted text is darker** than the `#92928f` sampled from Notion Mail:
  `#706f6c`, so small dates, counts and labels reach WCAG AA (decision 0029).
- **Hover fills are derived.** No capture shows a hovered button, toggle or tab.
  Hover styles only started working in step 2.6.3, when the preview's forced
  states showed that the `hover` variant had compiled to an invalid rule.

## Missing references

These surfaces have parts built but no capture to compare with, and are marked
`missing-reference` in the catalogue. Adding a screenshot of any of them makes
the next pixel pass stricter: `tooltip`, `dialog`, `context-menu`,
`empty-state`, `error-state`, `loading-state`, `tab-bar`, `settings-modal`,
`search-bar`, `view-editor`, a hovered button, and the dark theme of
`app-frame` and `row-hover-actions`. `design.py coverage` prints the full list.
