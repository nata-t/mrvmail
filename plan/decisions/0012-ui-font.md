# 0012: UI font

- Status: Accepted
- Date: 2026-12-04
- Phase: 2.2

## Context
The type scale in step 2.2.4 needs a bundled font, so rendering is the same on
every Linux distribution and the visual baselines (2.7) stay stable. The
references disagree:

- The Notion page designs in Figma (Page 1, `Ml8zBe:1:132`) define one text
  style, `Text / normal`: Inter, 16px, weight 400, line height 1.5.
- The Notion Mail screenshots use the operating system's font (SF Pro on
  macOS, Segoe UI on Windows). Neither can be bundled in a Linux app.
- No reference defines a monospace font.

## Options
1. **Inter + JetBrains Mono**: Inter is what the Figma designs use and is close
   to SF Pro; both are SIL OFL 1.1 and can be bundled as woff2. Screenshots
   taken on macOS or Windows will differ slightly in glyph shapes.
2. Geist + Geist Mono: OFL 1.1, but diverges from the Figma values, so more
   accepted differences in the pixel pass.
3. The system font: nothing to bundle, but rendering varies by distribution
   (Cantarell, Noto Sans, …) and baselines can't be stable.

## Decision
- **Sans:** Inter, bundled as woff2 in `shared/design-system/fonts/`.
- **Mono:** JetBrains Mono, bundled the same way, for message source, headers
  and code.
- Chosen by the user on 2026-12-04.

## Consequences
- `--font-sans` and `--font-mono` in `tokens/typography.css` name the bundled
  families first, with system fallbacks after them.
- Exact sizes and weights come from Figma where it defines them; sizes measured
  from macOS or Windows screenshots are matched to Inter, and glyph-shape
  differences go under "Accepted differences" in `catalog.md`.
- Both fonts are SIL OFL 1.1: the license files ship next to the font files,
  and the font names stay unchanged (no Reserved Font Name issue when the
  files are unmodified).
