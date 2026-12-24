# Design

No UI has been built yet; the surfaces arrive in 9.7.5, 9.8.4 and 9.9. This
is the design plan they will follow, from `design.py refs 9` and
`design/references/usage-map.md`. The Figma frames are opened when each
step starts (confirmed with the owner on 2026-12-24), so the few remaining
calls on the Figma connector go to the frames that step needs, after
`catalog.md`, `figma-values.md` and the screenshots have been checked.

| Step | Surface | Layout from | Components | Icons (U1) | Illustrations (U2) |
|---|---|---|---|---|---|
| 9.2.5 | `inbox-list` | The existing list; rows arrive in batches | `message-row` as built in Phase 4 | none new | none |
| 9.7.5 | `message-card`, `loading-state`, `error-state` | Page 1 / Page 2 document body (U5) for the body area; the Phase 2 empty state for the unavailable body | shadcn `Skeleton` for loading, the Phase 2 `empty-state` with a button for Retry | duotone cloud-off or download for "not downloaded" | Office Club "offline" or "waiting" drawing; `missing-reference` if none fits |
| 9.8.4 | `settings-row` | Contact Sales form fields (U10), Enterprise security rows (U9) | the account-settings rows and selects from Phase 6 and 8 | regular download, calendar, hard-drive | none |
| 9.9.2 | `sync-status`, `sidebar`, `tooltip` | Notion sidebar footer (U4, Page 1 `fig:Ml8zBe:1:132`), callout blocks for the banner (U21, Wikis), Notion tooltip chrome (U19) | shadcn `Progress`, `Popover`, `Tooltip`; the status dot from Phase 8 | regular refresh, cloud-off, alert-circle, check | none |
| 9.9.3 | `sync-status` | as above | `account-status-dot` moved into the feature | | |

Known gaps, to confirm against the catalogue when the steps start: no
capture shows a sync progress footer or a status popover (Phase 8 already
recorded the status dot as `missing-reference` under `sync-status`), and
there is no `loading-state` or `error-state` screenshot yet.
