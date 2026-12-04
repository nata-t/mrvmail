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

## Exported icons (2.2.7, 2026-12-04)

Source: `Components / Notion Icons` (`fig:b8rhGY:14363:11`), exported once as
one SVG (`design/references/figma-export/notion-icons-components.svg`) and cut
into single icons by `tools/design-refs/export-icons.mjs`. The mapping lives in
`apps/desktop/src/shared/design-system/icons/icon-names.ts`.

**From the sample (38),** our name (sample name if different): `inbox`, `all-mail` (inboxes), `sent` (paper-plane), `drafts` (pen-line), `spam` (exclamation), `views` (layout-column), `compose` (pencil), `forward` (share), `more` (ellipsis), `close` (x), `check`, `check-double` (double-check), `plus`, `minus`, `arrow-left`, `arrow-right`, `arrow-up`, `arrow-down`, `drag-handle` (grip-vertical), `sidebar`, `side-peek` (side-peek-right), `bell`, `bell-off` (bell-slash), `calendar` (calendar-square), `user`, `users`, `folder`, `link`, `file`, `upload` (file-upload), `print`, `home` (house), `list`, `comment`, `info`, `help` (question), `warning` (exclamation-triangle), `error` (exclamation-diamond).

**Derived (18),** built from sample strokes because the 194-icon sample lacks them (the user chose this over waiting for the full pack, 2026-12-04): `archive` (browser + minus), `trash` (browser + minus), `label` (delete-left + ellipsis), `reply` (share, mirrored), `star` (ranking-star), `attachment` (link stroke style), `snooze` (chevron-down-circle), `mail` (browser + chevron-down-circle), `search` (power-off + minus), `settings` (drawn gear + chevron-down-circle), `filter` (minus), `refresh` (power-off + arrow-left), `chevron-down` (chevron-down-circle), `chevron-up` (chevron-up-circle), `chevron-left` (chevron-left-circle), `chevron-right` (chevron-right-circle), `eye` (chevron-down-circle + drawn outline), `lock` (browser + power-off).
If the full pack is added later, its icons replace these.

## Exported illustrations (2.2.7a, 2026-12-04)

All 45 sample drawings (Notion Club, Office Club, Ecommerce Club, 15 each) in
both styles, one section export per set, cut by
`tools/design-refs/export-illustrations.mjs`. App moments are mapped in
`apps/desktop/src/shared/design-system/illustrations/illustration-uses.ts`.
