# Design

The tree is Phase 3's sidebar on real data, from the same references: the
Notion sidebar (Page 1, `fig:Ml8zBe:1:132`, U4) and the captures
`sidebar__default__light__01` and `sidebar-item__*`. Every icon is a Notion
Icon (U1), every drawing a Club illustration (U2).

| Surface | Built from | Notes |
|---|---|---|
| Folder rows (`folder-tree`, `sidebar-item`) | Page 1's page tree: 32px rows, a 20px icon, labels in `--text-secondary`, nested rows indented one level, the caret on hover | A `\Noselect` level is dimmed and `aria-disabled`; the count badge sits at the row's end |
| Role icons | U1: inbox, drafts (pencil), sent (paper plane), archive, junk (exclamation), trash, all-mail, folder | The mapping follows `getFolderIcon` |
| Account section (`sidebar-section`) | The capture's collapsible group header with an actions slot | The **⋯** button shows on hover and when the menu is open |
| Account menu (`dropdown-menu`) | `dropdown-menu__open__dark__01`: a plain menu of labelled rows | Refresh folders; Show unsubscribed folders as a checkbox item |
| Status dot (`sync-status`) | No capture shows one (`missing-reference`); an 8px circle in the colored view-icon colors of the sidebar capture | `--success` online, `--danger` offline, `--warning` needs sign-in, `--text-muted` connecting |
| Not downloaded yet (`empty-state`) | The pane empty state of 2.5.4 with the U2 "importing" drawing | The server's count in the body |
| Folder pickers (`settings-row`) | The settings row with a select on the right, as Contact Sales's form fields (U10) | Lists the account's own tree, indented by depth |

![The empty state for a folder without local messages](images/not-downloaded.png)

![The tree in the dark theme](images/folder-tree-dark.png)

Accepted differences and the missing capture are recorded under
`folder-tree` and `sync-status` in `design/references/catalog.md`.
