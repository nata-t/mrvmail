# Design

Phase 1 has one small piece of UI: the **Core status** card.

| Surface | References used | What was taken |
|---|---|---|
| `app-frame` | Figma "Page 1" (usage row U4) | The white page canvas and a left-aligned document column, about 700 px wide |

The card itself is shadcn's `Card`, restyled from the references in Phase 2.3.
The font is the system UI font until the font decision (0012) in step 2.2.4.

**No catalogue updates are needed** in this phase: `design/references/catalog.md`
starts in Phase 2.1, and there is no reference-matched UI yet.

The card's error state is a line of text for now. The illustrated
`error-state` surface arrives with the design system.
