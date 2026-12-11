# What's next

**Phase 3: App shell, tabs and navigation** builds the frame every later phase
plugs into: the three-pane mail layout with a sidebar of demo accounts and
folders, typed tabs that come back after a restart, a shortcut registry, the
command palette and the settings shell.

It is the first phase built from this design system rather than alongside it:

- The sidebar, list and reader use the primitives and mail blocks from this
  phase, and the catalogue's `sidebar`, `inbox-list` and `tab-bar` entries
  are checked with the overlay as each is built.
- `Resizable` becomes the pane dividers and `Command` the real command palette
  (Ctrl+K).
- The theme, density and text size move from memory to the core's `settings`
  table, so they survive a restart (`TODO(phase-3.7.3)`).
- The Design Preview becomes a dev-only tab, opened from the palette, and
  `e2e/visual/app-shell.spec.ts` adds baselines of the shell in light and dark.
