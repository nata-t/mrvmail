# Decisions

The decisions this phase rests on (`plan/decisions/`). 0013 was recorded while
Phase 1 was set up; 0012 and 0029 were made during this phase.

| # | Decision |
|---|---|
| 0012 | UI font: Inter, with JetBrains Mono for monospace, both bundled |
| 0013 | Notion Icons as the only icon set, the Club illustrations for every empty, error and first-run state, with shipping rights held |
| 0029 | Light muted text darkened from the sampled `#92928f` to `#706f6c` for WCAG AA |

Smaller choices are logged in `plan/PLAN-CHANGES.md`, for example:

- **The preview came first.** The preview shell, the overlay and the library
  browser were built before the primitives, so every primitive could be
  checked against its reference as it was restyled.
- **Few Figma calls.** The Figma account allows about 20 calls a month, so the
  icons and illustrations were each cut from one exported section, and the
  library's thumbnails reuse those exports.
- **No `--accent` clash.** shadcn's `--accent` means a hover fill; ours is the
  brand blue. The bridge leaves ours alone and points Tailwind's accent color
  at `--surface-hover`.
- **References served, never imported.** A dev-only Vite plugin serves
  `design/references/` at `/__refs/`, so Notion's screens can't reach a build.
- **Visual tests run in Docker,** in Playwright's own image, so local and CI
  screenshots come from the same browser and fonts, with a per-pixel
  threshold of 0.
