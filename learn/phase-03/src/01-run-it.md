# Run it

The desktop app, over the real core for settings and the demo mailbox for mail:

```bash
just dev
```

Browser mode, with no Rust: the same UI over `MockTransport`, which keeps
settings in `localStorage` so a reload behaves like a restart:

```bash
just dev-web
```

Then open <http://localhost:1420/>.

Before the first render the app loads the saved theme, so the window never
flashes the default one:

```ts
{{#include ../../../apps/desktop/src/app/theme-setting.ts:load_theme}}
```

The app registers every tab type and every command once, at start-up:

```ts
{{#include ../../../apps/desktop/src/app/tab-types.ts:register_tab_types}}
```

Things to try:

| Do | See |
|---|---|
| Enter, double-click, Ctrl+Enter or Ctrl+click on a row | A message tab, in front or behind |
| Middle-click a tab, then Ctrl+Shift+T | It closes, then comes back where it was |
| Space on a focused tab, arrows, Space | The tab moves; it never goes before the first mail tab |
| F8 | The reader hides and returns |
| Ctrl+K | The palette: commands, folders, settings pages, open tabs |
| `?` | Every shortcut, grouped |
| Ctrl+, | Settings; Appearance changes are saved at once |
| Ctrl+Shift+D | Light and dark |
| Palette → "Open Design Preview" (dev builds) | Phase 2's preview, now a tab |

The end-to-end tests drive the same steps in browser mode:

```bash
just e2e
```
