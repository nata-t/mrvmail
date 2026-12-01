# Learning sites

Every phase produces a small static website that explains how that phase was
built, using real code from the repository. A parent **hub** site links all
of them.

## Requirements

- **Plain static files.** You open `learn/site/index.html` from a folder, with no
  server.
- **One topic per page**, short sections, a sidebar, and previous/next links.
- **Code snippets are pulled from the real source at build time**, so they can't
  drift from the code. Each snippet shows its file path and a short explanation of
  what it does and why.
- **Every phase site uses the same layout and section names.**
- **Building the site is part of every phase's done criteria.**

## Tooling: mdBook

- `mdbook` makes static HTML with relative links, a sidebar, previous/next
  navigation and offline search, and it works from `file://`.
- `{{#include path:anchor}}` pulls an exact region of a source file into a page.
- **Shared theme**: `learn/theme/`.
  - `index.hbs` adds an "All phases" link back to the hub on every page.
  - `custom.css` holds a few styles for the "File / What / Why" blocks.
  - `highlight.js` is a custom build that adds TypeScript, TSX, Rust, SQL, TOML,
    Bash, JSON and CSS.
- **Build**: `just learn` runs `tools/scripts/build-learn.sh`. It does two things:
  1. builds `learn/hub` into `learn/site/`,
  2. builds each `learn/phase-NN` into `learn/site/phase-NN/`.
- `tools/scripts/check-learn-anchors.sh` fails the build if a page includes an
  anchor that doesn't exist in the source. mdBook would otherwise render an
  empty block.

## Marking code for the site

In source files, wrap the region with mdBook anchors:

```rust
// ANCHOR: open_database
pub fn open_database(path: &Path) -> Result<Connection, StoreError> {
    …
}
// ANCHOR_END: open_database
```

```tsx
// ANCHOR: message_row
export function MessageRow({ row }: MessageRowProps) { … }
// ANCHOR_END: message_row
```

- Anchor names are `snake_case` and unique within a file.
- Anchors are the only comments that may exist only for the learning site.
- Keep anchored regions short, under about 30 lines. If you need more, the code
  should be split anyway.

## Phase site layout (the same in every phase)

```
learn/phase-NN/
├── book.toml                    title = "Phase NN — <phase name>", theme = "../theme"
└── src/
    ├── SUMMARY.md
    ├── 00-overview.md           What we built, screenshots, the demo in 5 steps
    ├── 01-run-it.md             Commands to run it; manual checks to try
    ├── 02-architecture.md       How this phase's pieces fit (one diagram + short text)
    ├── 03-thunderbird.md        Files studied in TB/, what we copied, simplified, skipped
    ├── 04-walkthrough/          One page per topic (the bulk of the site)
    │   ├── 01-<topic>.md
    │   ├── 02-<topic>.md
    │   └── …
    ├── 05-data-model.md         Tables/columns/types added or changed (or "No changes")
    ├── 06-design.md             Surfaces built, references used, accepted differences (or "No UI changes")
    ├── 07-tests.md              What is tested where, how to run, one example test explained
    ├── 08-decisions.md          Decisions made in this phase, with links to plan/decisions/
    ├── 09-glossary.md           Terms introduced in this phase
    ├── 10-next.md               What the next phase builds on top of this
    └── images/                  Screenshots taken during the post-phase demo
```

**`SUMMARY.md` template**

```md
# Summary

[Overview](00-overview.md)
[Run it](01-run-it.md)
[Architecture](02-architecture.md)
[Thunderbird inspiration](03-thunderbird.md)

# Walkthrough

- [<Topic 1>](04-walkthrough/01-<topic>.md)
- [<Topic 2>](04-walkthrough/02-<topic>.md)

# Reference

- [Data model](05-data-model.md)
- [Design](06-design.md)
- [Tests](07-tests.md)
- [Decisions](08-decisions.md)
- [Glossary](09-glossary.md)
- [What's next](10-next.md)
```

## Walkthrough page template

Each walkthrough page covers **one topic**, such as "Opening the database",
"The writer actor" or "Parsing VANISHED". Aim for 300–800 words. Use this
shape:

````md
# <Topic>

**In one sentence:** <what this piece does>.

**Where it lives:** `crates/mrv-store/src/writer/` · `crates/mrv-store/src/db/open.rs`

## The idea
<2–4 short paragraphs, plain words. Link the Thunderbird file it's based on.>

## The code

**File:** `crates/mrv-store/src/db/open.rs`

```rust
{{#include ../../../../crates/mrv-store/src/db/open.rs:open_database}}
```

**What it does:** <1–3 sentences>.
**Why it's written this way:** <1–3 sentences: the trade-off or the TB lesson>.

<repeat File / code / What / Why blocks as needed>

## Try it
<a command or a click path that shows this piece working>
````

## The hub (`learn/hub/`)

```
learn/hub/src/
├── SUMMARY.md
├── index.md                 What mrvmail is; how to read these sites
├── phases.md                Table of all phases: number, name, status, link (phase-NN/index.html)
├── architecture.md          The big picture (copied from plan/foundations/02-architecture.md, updated)
├── how-to-run.md            Setup and main commands
└── glossary.md              All glossary terms merged (each phase adds its terms)
```

- Links from the hub to a phase use relative HTML paths:
  `[Phase 4 — Local store](phase-04/index.html)`.
- Each phase's post-phase checklist includes "add the phase row to
  `learn/hub/src/phases.md` and merge its glossary terms into the hub glossary".
