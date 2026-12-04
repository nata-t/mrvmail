# 0005: mdBook for learning sites

- Status: Accepted
- Date: 2026-12-03
- Phase: plan (version recorded in 1.6.1)

## Context
Every phase ships a static learning site (08-learning-sites) that opens from a
folder with no server, and pulls real code from the repository so snippets
can't drift.

## Options
1. mdBook: a single Rust binary, relative links that work from `file://`,
   offline search, and `{{#include path:anchor}}` for exact code regions.
2. Docusaurus or VitePress: richer, but they need a Node build and usually a
   server for client-side routing.
3. Hand-written HTML: no tooling, but no includes, so code would drift.

## Decision
mdBook, with a shared theme in `learn/theme/` and a hub in `learn/hub/`.
Version: 0.5.4 (confirmed in step 1.6.1). Sites turn the Rust playground off
(`[output.html.playground] runnable = false`): snippets are excerpts, not
runnable examples.

## Consequences
- Anchors (`// ANCHOR: name`) are the only comments allowed to exist just for
  the sites. `check-learn-anchors.sh` fails the build on a missing anchor.
- The theme overrides `index.hbs`, so mdBook upgrades need a check of the
  theme files.
