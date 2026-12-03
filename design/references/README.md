# Design references: the library every screen is built from

This folder is the **reference library**:

- Notion and Notion-inspired app pages and documents;
- Notion website pages;
- the Notion Icons set;
- the Notion/Office/Ecommerce Club illustrations;
- wallpapers and screenshots.

Most of it wasn't made for an email client. Agents still **mine it for
everything they build**: icons, illustrations, layouts, forms, cards, settings,
onboarding and empty states. That is how the app avoids looking invented.

| File | Who edits it | What it is |
|---|---|---|
| `figma-links.md` | you | One Figma link per line: `- <label>: <url>: <description>` |
| `screenshots/` | you (agents rename them) | Any screenshots. Phase 2.1 renames them to `<surface>__<state>__<theme>__<nn>.png` |
| `usage-map.md` | agents and you | **Which references serve which app surfaces, and what to take from them** (rows U1, U2, …) |
| `library.json`, `library.md` | generated | The searchable index. Rebuild with `python3 .claude/skills/mrvmail/scripts/design.py build` |
| `catalog.md` | agents (Phase 2.1 onward) | Per surface: captured references, measurements, accepted differences, missing states |
| `asset-licenses.md` | agents and you | Every exported icon or illustration pack, its source and license status. The release is blocked without it |

## When you add references

1. Add links to `figma-links.md` or files to `screenshots/`, with any names.
2. Run `python3 .claude/skills/mrvmail/scripts/design.py build`, or ask an agent
   to run `/mrvmail design`. The agent catalogues them, renames the screenshots
   and adds usage-map rows, so the new references get used.

## How agents use it

- `design.py refs <phase>`: the references for each surface in a phase.
  Agents run it before any UI work.
- `design.py find <words>`: search everything.
- `design.py figma <label>`: the `fileKey` and `nodeId` for the Figma tools
  (exact values and SVG exports).
- `design.py coverage`: surfaces that still have no reference.

The rules are in `plan/foundations/07-design-language.md` ("Design-first
rules"). A hook checks every UI file agents write for a `// design-ref:` line,
library icons and the absence of invented visual habits.
