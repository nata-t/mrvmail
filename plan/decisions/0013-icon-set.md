# 0013: Icon set, illustrations and shipping rights

- Status: Accepted
- Date: 2026-12-03
- Phase: 2.2

## Context
The UI is assembled from the user's reference library
(`design/references/usage-map.md`). Its icon and illustration entries are the
Notion Icons set (U1, 194 icons, regular and duotone) and the Notion Club,
Office Club and Ecommerce Club illustration packs (U2, U3). The Figma community
files hold samples, and the full packs are sold separately. Shipping the assets
needs the right to redistribute them inside the app.

## Options
1. Notion Icons and the Club illustrations, exported from Figma: they match the
   references exactly. They need shipping rights.
2. An open icon package (Lucide, Phosphor): free to ship, but not from the
   library, so the result looks invented.

## Decision
- **Icons:** Notion Icons only, exported as SVG through the design-system
  `<Icon>` (step 2.2.7). No other icon package.
- **Illustrations:** Notion Club, Office Club and Ecommerce Club, used for every
  empty, error, success and first-run state.
- **Rights:** on 2026-12-03 the user stated that they hold full rights to these
  packs and may use and ship them freely in mrvmail. **Shipping rights: yes.**

## Consequences
- Development and release can use the packs. The Phase 32 design asset gate
  (`tools/release/check-design-assets.py`) reads "Shipping rights: yes" here.
- Every exported pack still needs its row in `design/references/asset-licenses.md`.
- The rights cover the icon and illustration packs only. Notion's logo,
  wordmark, product names and marketing copy still never ship.
- Step 2.2.7 adds the list of exported icons and their names to this record.
