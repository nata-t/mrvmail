# Design

The phase's surfaces were built from the reference library at each UI step,
with the Figma frames opened when the step started (confirmed with the
owner on 2026-12-24) after `catalog.md`, `figma-values.md` and the
screenshots had been checked. Every file names what it used in its
`// design-ref:` line; `catalog.md` records the derived parts.

| Step | Surface | Built from | File |
|---|---|---|---|
| 9.2.5 | `inbox-list` | the Phase 4 list; rows arrive in batches as the ingest commits them | `features/message-list/` (unchanged) |
| 9.7.5 | `loading-state`, `message-card` | the document-body line skeleton of Page 1 (U5) with the `Skeleton` primitive, in the body column | `reader/body-state/body-loading.tsx` |
| 9.7.5 | `error-state`, `message-card` | the shared `ErrorState` at its inline size with the U2 "offline" drawing (Notion Club) and **Retry** | `reader/body-state/body-unavailable.tsx` |
| 9.8.4 | `settings-row`, `settings-modal` | `am-offline.xhtml`'s groups as two document sections (U5) of settings rows; the Contact Sales form (U10) for label, control and helper line | `account-settings/offline-page/` |
| 9.9.2 | `sync-status`, `sidebar`, `tooltip` | one more Page 1 sidebar footer row (U4): 32px row, 20px icon, 14px label, pinned at the bottom; `Progress` under the label; the last sync or error in a `Tooltip`; U1 `check`, `refresh`, `warning`, `info` | `sync-status/sync-status.tsx` |
| 9.9.3 | `sync-status` | a raised popover listing each account as a row with its state, last sync and **Sync now** | `sync-status/status-popover.tsx`, `account-status-dot.tsx` |

![The footer row and its popover](images/sync-popover.png)

![Dark theme](images/sync-popover-dark.png)

## Missing references

Notion Mail has no capture of a sync indicator, a status popover, a loading
or undownloaded body, or an offline settings page, so those parts are
derived from the nearest references and recorded as `missing-reference` in
`catalog.md` under `sync-status`, `loading-state`, `error-state` and
`settings-row`. To capture, if Notion Mail shows them: its sync or offline
indicator and whatever it shows while a message body loads, light and dark.
