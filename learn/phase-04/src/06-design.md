# Design

Phase 4 is mostly the core, so it adds little new UI: the import dialog, and
three things in the message list (thread rows, group headings and skeleton
rows while a page loads). Everything else is Phase 3's shell over real data.
The full record is in `design/references/catalog.md`.

| Surface | Built in | Main reference | Notable accepted differences |
|---|---|---|---|
| `import-wizard` | `features/import/` | Figma: Switch from Evernote (option cards) | One card surface, smaller type, a radio per card |
| `date-group-header` | `features/message-list/row/date-group-header.tsx` | `inbox-list__grouped__dark__01` | A count after the label; the same height as a row |
| `inbox-row` (thread rows) | `features/message-list/row/` | `inbox-list__default__light__01` | The open and close toggle has no reference (`missing-reference`) |
| `loading-state` (skeleton rows) | `features/message-list/row/` | Phase 3's loading list | None |
| `folder-tree` | `features/folder-tree/` | Phase 3's tree | Local Folders, as a real account root |

## The import dialog

The one new surface. Its reference is a website
page, Notion's "Switch from Evernote": the side-by-side option cards became
the four source cards, and the page's habit of leading with a drawing became
the picture above the progress bar. The design system's `Card`, `Dialog`,
`Progress` and `ErrorState` did the rest; nothing new was invented. The
differences from the page (one surface instead of a warm body, smaller type)
are listed in `design/references/catalog.md` under `import-wizard`.
