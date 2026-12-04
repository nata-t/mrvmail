# How these sites work

**In one sentence:** each phase site is an mdBook that pulls its code straight
from the source, so the snippets can't drift from the code.

**Where it lives:** `learn/` · `tools/scripts/build-learn.sh` ·
`tools/scripts/check-learn-anchors.sh`

## The idea

mdBook (decision 0005) turns Markdown into static HTML that opens from a folder,
with no server. Its `#include` directive, given a file and an anchor name, copies the region
between `ANCHOR: name` and `ANCHOR_END: name` from a source file into the page
at build time.

- `learn/theme/` is shared by every site. It adds the "All phases" link, the
  File / What / Why styling, and `tsx` highlighting.
- `learn/hub/` is the parent site, built into `learn/site/`. Each phase builds
  into `learn/site/phase-NN/`.
- `check-learn-anchors.sh` runs before every build. mdBook would quietly render
  an empty block for a missing anchor; the script fails instead.

## The code

**File:** `learn/phase-01/book.toml`

```toml
{{#include ../../book.toml}}
```

**What it does:** names the book and points it at the shared theme.

**Why it's written this way:** one theme for every site keeps them alike, and
an mdBook upgrade means re-applying a few marked changes in one place.

## Try it

```bash
just learn
xdg-open learn/site/index.html
```
