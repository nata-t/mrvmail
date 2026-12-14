# Decisions

The decisions this phase rests on (`plan/decisions/` and
`plan/OPEN-QUESTIONS.md`).

| # | Decision |
|---|---|
| 0014 | Tabs reorder with dnd-kit (pointer and keyboard sensors), not HTML5 drag: Tauri's file-drop handler stays on for Phase 13, and Space and the arrow keys move a tab |
| — | Ctrl+K opens the command palette; Thunderbird's quick filter moves to Ctrl+Shift+K (answered before the phase) |

Smaller choices are logged in `plan/PLAN-CHANGES.md`, for example:

- **Pane sizes in pixels.** `ui.panes` holds pixel widths, saved only after
  the user drags a divider, so a window resize never rewrites them.
- **No avatars in the list.** Notion Mail's list has none, and only the sender
  turns bold when unread; the references win over the plan's first draft.
- **The tab title comes from the tab's state.** The mail tab keeps its
  folder's name, and a message tab keeps the row it was opened from.
- **Ctrl+Shift+D toggles the theme.** Ctrl+L and Ctrl+Shift+L are Forward and
  Reply to List in Thunderbird (Phase 14).
- **The theme provider doesn't know about storage.** It reports changes, and
  the app saves them and loads them before the first render, so the design
  preview still works with no core.
- **The preview moved to `preview.html`.** The visual tests open a dev-only
  page, so the app shell can change without touching the 19 design-system
  baselines.
