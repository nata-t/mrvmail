# Reference catalogue

Built in Phase 2.1. It has a coverage table, the Figma sources, the renamed
screenshots, and one section per surface (under "Surfaces") in the format from
`plan/foundations/07-design-language.md`. Exact Figma values are in
`figma-values.md`; measured screenshot values are added in step 2.2.2.

**Pixel pass (2.6.5, 2026-12-11).** Every surface with a built component has
its "Accepted differences" filled in. The overlays were made as each part was
built (2.4 and 2.5); since then two things changed, and both are accepted here:
- Light muted text is `#706f6c`, darker than the `#92928f` sampled (decision
  0029), on every surface that uses `--text-muted`.
- Hover styles did not apply before `c517ca3` (the `hover` variant compiled to
  an invalid rule). No capture shows a hovered button, toggle or tab, so their
  hover fills (`--surface-hover`, `--accent-hover`) stay derived; resting
  states, which the overlays compared, are unchanged.

## Coverage

✅ means at least one screenshot or Figma export shows the surface in that theme, directly or as part of a larger capture. Tone-only images (the two App Store captures) don't count. "States" lists the states named in files made for that surface.

| Surface | Phase | Light | Dark | States |
|---|---|---|---|---|
| `app-frame` | 3 | ✅ | ❌ | annotated, notion-page-2 |
| `sidebar` | 3 | ✅ | ✅ | default |
| `sidebar-account-switcher` | 12 | ✅ | ❌ | — |
| `sidebar-section` | 3 | ✅ | ❌ | default |
| `sidebar-item` | 3 | ✅ | ✅ | default, hover-row, selected |
| `tab-bar` | 3 | ❌ | ❌ | — |
| `command-palette` | 3 | ❌ | ✅ | open |
| `keyboard-shortcuts-sheet` | 3 | ❌ | ❌ | — |
| `toast` | 11 | ✅ | ✅ | — |
| `context-menu` | 11 | ❌ | ❌ | — |
| `dropdown-menu` | 3 | ❌ | ✅ | open |
| `tooltip` | 2 | ❌ | ❌ | — |
| `dialog` | 2 | ❌ | ❌ | — |
| `empty-state` | 3 | ❌ | ❌ | — |
| `loading-state` | 3 | ❌ | ❌ | — |
| `error-state` | 3 | ❌ | ❌ | — |
| `inbox-list` | 3 | ✅ | ✅ | default, grouped, hover-row, snippets |
| `inbox-row` | 3 | ✅ | ✅ | — |
| `row-hover-actions` | 11 | ✅ | ❌ | — |
| `row-selected` | 11 | ✅ | ❌ | — |
| `list-header` | 3 | ✅ | ✅ | — |
| `date-group-header` | 4 | ✅ | ✅ | — |
| `thread-view` | 5 | ✅ | ❌ | document |
| `message-card` | 5 | ✅ | ❌ | — |
| `message-header` | 5 | ✅ | ❌ | reader-open |
| `remote-content-banner` | 5 | ✅ | ❌ | feature-cards, card-with-pill |
| `attachment-chip` | 5 | ✅ | ❌ | embed-cards |
| `reader-split` | 3 | ✅ | ❌ | default, selected |
| `label-pill` | 12 | ✅ | ✅ | — |
| `views-list` | 12 | ❌ | ✅ | — |
| `view-editor` | 12 | ❌ | ❌ | — |
| `folder-tree` | 8 | ❌ | ❌ | — |
| `sync-status` | 9 | ❌ | ❌ | — |
| `junk-banner` | 17 | ❌ | ❌ | — |
| `composer-full` | 13 | ✅ | ✅ | popup |
| `composer-inline` | 14 | ✅ | ❌ | comment-input |
| `composer-recipients` | 13 | ❌ | ✅ | — |
| `composer-toolbar` | 13 | ✅ | ✅ | slash-menu |
| `composer-attachments` | 13 | ❌ | ❌ | — |
| `send-button-menu` | 14 | ✅ | ✅ | — |
| `snippets-picker` | 14 | ✅ | ❌ | — |
| `signature-editor` | 14 | ❌ | ❌ | — |
| `search-bar` | 15 | ❌ | ❌ | — |
| `search-results` | 15 | ❌ | ❌ | — |
| `quick-filters` | 15 | ❌ | ❌ | — |
| `rule-editor` | 16 | ❌ | ❌ | — |
| `auto-label-setup` | 16 | ❌ | ❌ | — |
| `onboarding-welcome` | 6 | ✅ | ❌ | sign-in |
| `account-connect` | 6 | ✅ | ❌ | — |
| `oauth-waiting` | 7 | ❌ | ❌ | — |
| `settings-modal` | 3 | ❌ | ❌ | — |
| `settings-row` | 6 | ✅ | ❌ | — |
| `notifications-desktop` | 10 | ❌ | ❌ | — |
| `import-wizard` | 4 | ❌ | ❌ | — |
| `integrations-list` | 34 | ❌ | ❌ | — |
| `security-indicator` | 25 | ❌ | ❌ | — |
| `key-manager` | 25 | ❌ | ❌ | — |
| `key-assistant` | 25 | ❌ | ❌ | — |
| `contact-card` | 22 | ✅ | ❌ | side-panel |
| `contacts-list` | 22 | ❌ | ❌ | — |
| `invite-card` | 23 | ❌ | ❌ | — |
| `calendar-week` | 24 | ✅ | ❌ | — |
| `calendar-month` | 24 | ❌ | ❌ | — |
| `calendar-event-editor` | 24 | ❌ | ❌ | — |
| `ai-summary` | 36 | ✅ | ❌ | — |
| `ai-digest` | 36 | ❌ | ❌ | — |
| `ai-compose` | 37 | ❌ | ❌ | — |
| `ai-chat` | 39 | ❌ | ❌ | — |
| `ai-settings` | 35 | ❌ | ❌ | — |

## Missing references

Reported to the user on 2026-12-04 (step 2.1.6). Each gap is marked
`missing-reference` in its section below. The number is the phase that first
builds the surface. The user chose to continue and add captures later.

- **No reference at all (35):** `dialog` (2), `tooltip` (2), `empty-state` (3), `error-state` (3), `keyboard-shortcuts-sheet` (3), `loading-state` (3), `settings-modal` (3), `tab-bar` (3), `import-wizard` (4), `oauth-waiting` (7), `folder-tree` (8), `sync-status` (9), `notifications-desktop` (10), `context-menu` (11), `view-editor` (12), `composer-attachments` (13), `signature-editor` (14), `quick-filters` (15), `search-bar` (15), `search-results` (15), `auto-label-setup` (16), `rule-editor` (16), `junk-banner` (17), `contacts-list` (22), `invite-card` (23), `calendar-event-editor` (24), `calendar-month` (24), `key-assistant` (25), `key-manager` (25), `security-indicator` (25), `integrations-list` (34), `ai-settings` (35), `ai-digest` (36), `ai-compose` (37), `ai-chat` (39).
- **Light only, dark missing (18):** `app-frame` (3), `reader-split` (3), `sidebar-section` (3), `attachment-chip` (5), `message-card` (5), `message-header` (5), `thread-view` (5), `account-connect` (6), `onboarding-welcome` (6), `settings-row` (6), `row-hover-actions` (11), `row-selected` (11), `sidebar-account-switcher` (12), `composer-inline` (14), `snippets-picker` (14), `contact-card` (22), `calendar-week` (24), `ai-summary` (36).
- **Dark only, light missing (4):** `command-palette` (3), `dropdown-menu` (3), `views-list` (12), `composer-recipients` (13).
- **Most wanted (needed by Phases 2–3):** `tab-bar`, `keyboard-shortcuts-sheet`, `tooltip`, `dialog`, `empty-state`, `loading-state`, `error-state`, `settings-modal`, `command-palette`, `dropdown-menu`, plus a dark
  `sidebar-section`, and clear captures of `toast` and `message-card`.

## Color measurements

Sampled in step 2.2.2 with `pnpm -C tools/design-refs sample … --box 3` and a
histogram of each region. Equal colors are grouped; each surface section cites
the groups. Text in the Windows captures (`inbox-list__default__light__01`,
`reader-split__selected__light__01`) has ClearType color fringes, so text
values come from large text or the macOS captures. Figma values (exact) are in
`figma-values.md` and win where both exist.

**Text is primary ink at lower strengths.** Light muted text `#92928f` is
primary `#22201c` at about 50% on white; `#a9a8a6` is about 40%. The tokens in
2.2.3 can model text as one ink at several strengths.

The sampled `#92928f` is 3.1:1 on white, below AA for small text, so the
`--text-muted` token is `#706f6c` (decision 0029). Muted text darker than the
references is an accepted difference on every surface.

### Light

| Group | Value | Where it was sampled |
|---|---|---|
| L-base | `#ffffff` | list, reader, composer, menus, sign-in page |
| L-sidebar | `#f6f6f4` | Notion Mail sidebar (Figma page sidebar: `#f6f6f6`) |
| L-hover | `#f6f6f6` (menus `#f5f5f5`) | hovered list row; selected slash-menu item (Figma hover row `#f7f7f5`) |
| L-selected-row | `#f1f1f1` | selected list row (reader-split) |
| L-selected-nav | `#e9e9e8` | selected sidebar item (Figma `#e9e9e9`) |
| L-text-primary | `#22201c` | reader title, unread sender; headings on sign-in `#000000`; Figma page text `#000000` |
| L-text-secondary | `#464541` | read subject; sidebar labels on macOS `#494949`–`#555555`; Figma sidebar label `#5b5b5b` |
| L-text-muted | `#92928f` | reader date, "To me"; slash-menu group label `#747474`; Figma section header `#7c7c7c` |
| L-text-faint | `#a9a8a6` | "Add label"; slash-menu description `#a4a4a4`; composer placeholder `#b4b4b4` |
| L-divider | `#f5f5f4` | list date-group divider, reader header divider (Figma panel border `rgba(0,0,0,0.08)`, input border `rgba(0,0,0,0.1)`) |
| L-accent | `#2383e2` | sign-in Continue button, composer Send button |
| L-unread | `#4380da` | unread dot, list-header icons (Windows capture) |
| L-check | `#2eaadc` | checked checkbox (Figma Page 1) |
| L-pill-neutral | `#f0f0ee` / text `#615f5c` | sender pill |
| L-pill-blue | `#d5e1ea` / text `#455866` | "Action Required" |
| L-pill-yellow | `#fbecca` / text `#6d6042` | "Notion Support" |
| L-pill-pink | `#f6e2eb` / text `#7e6874` | "Networking" |
| L-pill-green | `#ddebdb` / text `#2f4336` | "Updates [Gmail]" |

### Dark

| Group | Value | Where it was sampled |
|---|---|---|
| D-base | `#191919` | list background |
| D-sidebar | `#202020` | sidebar |
| D-raised | `#252525` | command palette, dropdown menu, composer popup |
| D-hover | `#313131` | selected command, selected menu item |
| D-selected-nav | `#2d2d2d` | selected sidebar item |
| D-backdrop | `#0b0b0b` | app behind the command palette (about 55% black over `#191919`) |
| D-divider | `#303030` | command palette footer line |
| D-text-primary | `#e6e6e6` | command items, unread sender `#ebe9ec` |
| D-text-subject | `#d2d2d2` | unread subject, menu items `#cecece` |
| D-text-secondary | `#a5a5a5` | palette group labels, composer body `#a8a8a8` |
| D-text-muted | `#8d8d8d` | read sender `#898989`, menu group label, inline muted text `#929292`, snippet `#878586` |
| D-text-faint | `#757575` | shortcut hints; list dates `#666666` |
| D-placeholder | `#5f5f5f` | palette input, composer "Add recipient" |
| D-accent | `#2387e6` | composer Send button; unread dot `#2a8fe3` |
| D-pill-yellow | `#534c33` / text `#e4dcc9` | "Akiflow" label |

### Not in any reference

- **Focus ring:** no capture shows keyboard focus (`missing-reference`).
  2.2.3 uses the accent `#2383e2` at 50% (`--focus-ring`).
- **Danger, warning, success:** no reference shows them yet
  (`missing-reference`). 2.2.3 takes them from the colored view icons in the
  sidebar: red `#d17468` (dark `#ce5c5d`), golden `#c19447`, green `#75987e`.
- **Dark selected list row, dark input border, light backdrop:** not captured
  (`missing-reference`). 2.2.3 uses the dark selected nav `#2d2d2d`, the dark
  placeholder gray `#5f5f5f`, and the dark backdrop (black at 55%).
- **Dividers** (found in 2.2.3): light list divider `#f5f5f4`, dark `#212121`.
- **Motion** (2.2.5): the references are still images, so `--duration-fast`
  100ms, `--duration-normal` 150ms, `--duration-slow` 250ms, `--ease-standard`
  and `--ease-out` are derived, and all durations drop to 0 under
  `prefers-reduced-motion`.
- **Z-index** (2.2.5): no reference shows stacking; the `--z-*` order is derived.
- **Density and font scale** (2.2.6): Notion has neither, so only `normal` is
  measured. `compact` (rows 32, sidebar rows 26, spacing 4/6/10/12) and
  `relaxed` (rows 48, sidebar rows 34, spacing 10/14/20) are derived, as are the
  font scale steps 0.875, 1.125 and 1.25.
- **Radius for dialogs**: no dialog captured yet; 2.4.3 uses the command palette's `--radius-lg` 14. A `--radius-xl` is added only if a captured dialog differs.
- **Icons** (2.2.7): 18 icons the app needs are not in the Notion Icons
  sample (`missing-reference`): `archive`, `trash`, `label`, `reply`, `star`, `attachment`, `snooze`, `mail`, `search`, `settings`, `filter`, `refresh`, `chevron-down`, `chevron-up`, `chevron-left`, `chevron-right`, `eye`, `lock`.
  They are derived from sample strokes (`tools/design-refs/icon-recipes.mjs`);
  the full pack would replace them.
- **Illustrations in dark** (2.2.7a): the Club drawings are light-only. Dark
  reverses them (ink `#e6e6e6` on `#191919`, tone `#5f5f5f`); derived. Sizes
  `--illustration-sm/md/lg` (160, 240, 320 wide) are derived too.

## Figma sources

Every link in `figma-links.md`, with what was read and where the result is.
Exact values are in `figma-values.md`.

**Figma budget.** The account is on Starter plans, which allow about 20 Figma
MCP calls a month (`whoami` is free). Calls go to the highest-value frames
first; the rest are read in the phase that builds their surfaces. Nine calls
were used on 2026-12-04.

| # | Label | Node | Status |
|---|---|---|---|
| F01 | Homepage | `fig:SMhKvO:2:23323` | Website page. Not read yet (Figma budget, see below). Read when its surfaces are built: `get_variable_defs` returned no variables (2026-12-04); product shots for `sidebar`, `onboarding-welcome` (Phases 3, 6). |
| F02 | Wikis | `fig:SMhKvO:2:28233` | Read 2026-12-16 with one `get_screenshot` (1440×12477, saved at 0.48× as `figma-export/wikis-page.png`). Crops in `screenshots/`: embed and bookmark cards (`attachment-chip`), feature cards (`remote-content-banner`). Values in `figma-values.md` § Wikis. |
| F03 | Mobile Apps | `fig:SMhKvO:2:29574` | Website page. Not read yet (Figma budget, see below). Read when its surfaces are built: tone only (U18). |
| F04 | Enterprise | `fig:SMhKvO:2:29089` | Website page. Not read yet (Figma budget, see below). Read when its surfaces are built: security pages for `settings-modal`, `key-manager` (Phases 25, 28). |
| F05 | Pricing | `fig:SMhKvO:2:27245` | Website page. Not read yet (Figma budget, see below). Read when its surfaces are built: option cards for `settings-row`, `ai-settings` (Phases 28, 35). |
| F06 | Sign Up | `fig:SMhKvO:2:26960` | Website page. Not read yet (Figma budget, see below). Read when its surfaces are built: provider buttons for `account-connect` (Phase 6). |
| F07 | Contact Sales | `fig:SMhKvO:2:26722` | Website page. Screenshot read 2026-12-22 (`figma-export/contact-sales-page.png`, 993×1600 of 1440×2321): label-above fields, two fields per row, selects with a chevron, a left-aligned primary button under a small notice; left column has a bold heading, subtitle and a warm-gray card of check-marked rows split by dividers. Used by `account-connect` (manual config, config found). |
| F08 | Personal Use | `fig:SMhKvO:2:24934` | Website page. Not read yet (Figma budget, see below). Read when its surfaces are built: feature tour and template cards for `onboarding-welcome`, `snippets-picker` (Phases 6, 14). |
| F09 | Notion Ai | `fig:SMhKvO:2:29943` | Website page. Not read yet (Figma budget, see below). Read when its surfaces are built: AI sections for `ai-*` surfaces (Phases 35–39). |
| F10 | Connection | `fig:SMhKvO:2:23892` | Website page. Not read yet (Figma budget, see below). Read when its surfaces are built: integration cards for `integrations-list` (Phase 34). |
| F11 | Make Integration | `fig:SMhKvO:2:27003` | Website page. Not read yet (Figma budget, see below). Read when its surfaces are built: connection steps for `integrations-list` (Phase 34). |
| F12 | Switch from Evernote | `fig:SMhKvO:2:20909` | **Read** 2026-12-14 (`get_screenshot`, `get_metadata`, `get_design_context` on card `2:21104`): option cards and heading for `import-wizard` (4.7.5). Values in `figma-values.md`; structure in `figma-export/switch-from-evernote.metadata.xml`. |
| F13 | Careers | `fig:SMhKvO:2:20262` | Website page. Not read yet (Figma budget, see below). Read when its surfaces are built: grouped lists for `contacts-list`, `date-group-header` (Phases 4, 22). |
| F14 | Guides | `fig:SMhKvO:2:21723` | Website page. Not read yet (Figma budget, see below). Read when its surfaces are built: help lists for `keyboard-shortcuts-sheet`, `command-palette` (Phase 3). |
| F15 | Thumbnail | `fig:92IsJ3:1:711` | Cover. Not read: tone only (U18). |
| F16 | Notion | `fig:92IsJ3:5001:8` | Full homepage clone. Not read yet; same use as Homepage. |
| F17 | Note | `fig:92IsJ3:5001:1691` | Cover. Not read: tone only (U18). |
| F18 | Page 1 | `fig:Ml8zBe:1:132` | **Read** with `get_design_context`: all values in `figma-values.md` (sidebar, top bar, document). Not exported: Page 2 contains the same frame. |
| F19 | Page 2 | `fig:Ml8zBe:1:174` | **Read** with `get_design_context` and **exported** at 1x: `screenshots/app-frame__notion-page-2__light__01.png`, plus 8 surface crops (see below). Values in `figma-values.md`. |
| F20 | Cover | `fig:Ml8zBe:1:630` | Cover. Not read: tone only (U18). |
| F21 | Components / Notion Wallpapers | `fig:b8rhGY:14366:8` | Not read yet: wallpapers (U17) are first used by `onboarding-welcome` (Phase 6). |
| F22 | Components / Ecommerce Club | `fig:b8rhGY:14363:10` | **Read** with `get_metadata`: 15 drawings, 600×500 (two are 800×500), regular and duotone. Names and node IDs in `figma-export/club-illustrations.json`. |
| F23 | Components / Notion Club | `fig:b8rhGY:14363:9` | **Read** with `get_metadata`: 15 drawings, 600×500 (two are 800×500), regular and duotone. Names and node IDs in `figma-export/club-illustrations.json`. |
| F24 | Components / Office Club | `fig:b8rhGY:14363:8` | **Read** with `get_metadata`: 15 drawings, 600×500 (two are 800×500), regular and duotone. Names and node IDs in `figma-export/club-illustrations.json`. |
| F25 | Components / Notion Icons | `fig:b8rhGY:14363:11` | **Read** with `get_metadata`: 194 icons, each a 24×24 regular and duotone symbol. Names and node IDs in `figma-export/notion-icons.json`. |
| F26 | Catalog / Notion Wallpapers | `fig:b8rhGY:14366:74` | Not read: shows the same drawings as the Components frame. |
| F27 | Catalog / Ecommerce Club | `fig:b8rhGY:14363:14` | Not read: shows the same drawings as the Components frame. |
| F28 | Catalog / Notion Club | `fig:b8rhGY:14363:13` | Not read: shows the same drawings as the Components frame. |
| F29 | Catalog / Office Club | `fig:b8rhGY:14363:12` | Not read: shows the same drawings as the Components frame. |
| F30 | Catalog / Notion Icons | `fig:b8rhGY:14363:15` | Not read yet. Screenshot needed for the 2.2.7 gallery comparison. |
| F31 | Full packs / The bundle | `fig:b8rhGY:14367:188` | Pack preview (contact sheets and a purchase link). Not read: no usable vectors in the file. |
| F32 | Full packs / Ecommerce Club | `fig:b8rhGY:14367:105` | Pack preview (contact sheets and a purchase link). Not read: no usable vectors in the file. |
| F33 | Full packs / Notion Club | `fig:b8rhGY:14367:73` | Pack preview (contact sheets and a purchase link). Not read: no usable vectors in the file. |
| F34 | Full packs / Office Club | `fig:b8rhGY:14367:41` | Pack preview (contact sheets and a purchase link). Not read: no usable vectors in the file. |
| F35 | Full packs / Notion Icons | `fig:b8rhGY:14367:163` | Pack preview (contact sheets and a purchase link). Not read: no usable vectors in the file. |
| F36 | Thumbnail / Notion Icons | `fig:b8rhGY:14391:3` | Not read: shows the same drawings as the Components frame. |
| F37 | Components / Notion Wallpapers | `fig:BcnycV:2975:2` | Second copy of the asset file (same labels and counts as `b8rhGY`). Not read; the `b8rhGY` copy is used. |
| F38 | Components / Notion Icons | `fig:BcnycV:2972:5` | Second copy of the asset file (same labels and counts as `b8rhGY`). Not read; the `b8rhGY` copy is used. |
| F39 | Components / Ecommerce Club | `fig:BcnycV:2972:4` | Second copy of the asset file (same labels and counts as `b8rhGY`). Not read; the `b8rhGY` copy is used. |
| F40 | Components / Notion Club | `fig:BcnycV:2972:3` | Second copy of the asset file (same labels and counts as `b8rhGY`). Not read; the `b8rhGY` copy is used. |
| F41 | Components / Office Club | `fig:BcnycV:2972:2` | Second copy of the asset file (same labels and counts as `b8rhGY`). Not read; the `b8rhGY` copy is used. |
| F42 | Catalog / Notion Wallpapers | `fig:BcnycV:2976:53` | Second copy of the asset file (same labels and counts as `b8rhGY`). Not read; the `b8rhGY` copy is used. |
| F43 | Catalog / Notion Icons | `fig:BcnycV:2972:9` | Second copy of the asset file (same labels and counts as `b8rhGY`). Not read; the `b8rhGY` copy is used. |
| F44 | Catalog / Ecommerce Club | `fig:BcnycV:2972:8` | Second copy of the asset file (same labels and counts as `b8rhGY`). Not read; the `b8rhGY` copy is used. |
| F45 | Catalog / Notion Club | `fig:BcnycV:2972:7` | Second copy of the asset file (same labels and counts as `b8rhGY`). Not read; the `b8rhGY` copy is used. |
| F46 | Catalog / Office Club | `fig:BcnycV:2972:6` | Second copy of the asset file (same labels and counts as `b8rhGY`). Not read; the `b8rhGY` copy is used. |
| F47 | Full packs / The bundle | `fig:BcnycV:2977:182` | Second copy of the asset file (same labels and counts as `b8rhGY`). Not read; the `b8rhGY` copy is used. |
| F48 | Full packs / Notion Icons | `fig:BcnycV:2977:157` | Second copy of the asset file (same labels and counts as `b8rhGY`). Not read; the `b8rhGY` copy is used. |
| F49 | Full packs / Ecommerce Club | `fig:BcnycV:2977:99` | Second copy of the asset file (same labels and counts as `b8rhGY`). Not read; the `b8rhGY` copy is used. |
| F50 | Full packs / Notion Club | `fig:BcnycV:2977:67` | Second copy of the asset file (same labels and counts as `b8rhGY`). Not read; the `b8rhGY` copy is used. |
| F51 | Full packs / Office Club | `fig:BcnycV:2977:35` | Second copy of the asset file (same labels and counts as `b8rhGY`). Not read; the `b8rhGY` copy is used. |

### Surface crops from Page 2

Cut at 1x from `app-frame__notion-page-2__light__01.png` (1512×982), so they
line up pixel for pixel with the Figma values.

| File | Crop (x, y, w, h) | Frame part |
|---|---|---|
| `sidebar__default__light__01.png` | 0, 0, 256, 982 | Left sidebar (1:956) |
| `sidebar-item__default__light__01.png` | 0, 68, 256, 40 | "Search" row (1:968) |
| `sidebar-item__selected__light__01.png` | 0, 288, 256, 48 | Selected "Designs" row (1:996) |
| `sidebar-item__hover-row__light__01.png` | 0, 520, 256, 40 | "Travel plans 2025" row, `#f7f7f5` (1:1026) |
| `sidebar-section__default__light__01.png` | 0, 228, 256, 32 | "Favourites" header (1:989) |
| `contact-card__side-panel__light__01.png` | 1156, 0, 356, 982 | Right panel (1:176) |
| `thread-view__document__light__01.png` | 256, 0, 900, 982 | Document column (1:229) |
| `composer-inline__comment-input__light__01.png` | 1156, 880, 356, 102 | Comment input (1:225) |

## Renamed screenshots

Step 2.1.3 renamed every collected screenshot. A file is named after the
surface it shows best; the last column lists the other surfaces it also serves.
`action-view (1).webp` was a byte-identical copy of `action-view.webp` and was
removed.

| File | Original name | Also serves |
|---|---|---|
| `onboarding-welcome__sign-in__light__01.webp` | `23c9bd19-af33-4e56-9769-9d97d0c1b292.webp` | `account-connect`, `settings-row` (input, primary button) |
| `inbox-list__hover-row__light__01.webp` | `action-view.webp` | `inbox-row`, `row-hover-actions`, `label-pill`, `date-group-header`, `sidebar` |
| `composer-full__popup__dark__01.avif` | `composing-email-in-notion-mail.avif` | `send-button-menu`, `composer-recipients`, `composer-toolbar`, `sidebar` |
| `views-list__mobile-marketing__light__01.jpeg` | `images (1).jpeg` | tone only (U18); mobile |
| `reader-split__default__light__01.jpeg` | `images.jpeg` | `thread-view`, `message-card`, `composer-inline`, `attachment-chip`, `label-pill` |
| `inbox-list__snippets__light__01.png` | `images.png` | `inbox-row`, `toast`, `label-pill` |
| `app-frame__annotated__light__01.jpg` | `interface.jpg` | `list-header`, `ai-summary`; layout only (yellow annotation) |
| `composer-toolbar__slash-menu__light__01.jpg` | `notion-calendar.jpg` | `composer-full`, `snippets-picker`, `calendar-week`, `send-button-menu` |
| `command-palette__open__dark__01.jpg` | `Notion-command-bar.jpg` | `kbd-hint`, `sidebar` |
| `inbox-list__default__light__01.png` | `notion-mail-03-filter.png` | `inbox-row`, `date-group-header`, `list-header`, `sidebar-item`, `label-pill` |
| `reader-split__selected__light__01.png` | `notion-mail-09-side-view.png` | `thread-view`, `message-header`, `row-selected`, `sidebar-item`, `list-header` |
| `label-pill__mobile-marketing__light__01.webp` | `Notion-Mail-on-the-iOS-AppStore.webp` | tone only (U18); mobile |
| `inbox-list__default__dark__01.avif` | `notion-mail-promotions.avif` | `inbox-row`, `sidebar`, `sidebar-item`, `toast` |
| `inbox-list__grouped__dark__01.avif` | `replaced-notion-mail-with-outlook-1.avif` | `inbox-row`, `date-group-header`, `list-header`, `label-pill` |
| `dropdown-menu__open__dark__01.avif` | `replaced-notion-mail-with-outlook-3.avif` | `views-list`, `sidebar` |

No reference needed a new surface: the two App Store images are tone
references, named after the closest surface they show.

# Surfaces

## app-frame

Overall window: title bar area, outer padding, pane arrangement. First used in Phase 3.

References:
- `screenshots/app-frame__annotated__light__01.jpg`
- `screenshots/app-frame__notion-page-2__light__01.png`
- Figma: Homepage (`fig:SMhKvO:2:23323`, U4,U7,U16,U19,U22); Notion (`fig:92IsJ3:5001:8`, U4,U7,U19); Page 1 (`fig:Ml8zBe:1:132`, U4,U5,U19,U20,U22); Page 2 (`fig:Ml8zBe:1:174`, U4,U5,U6,U19,U20,U21)

Measurements (at 1x):
- Colors: L-base, L-sidebar, L-divider; D-base, D-sidebar.
- Figma: `figma-values.md` § Top bar.
- Layer (2.2.5): content at `--z-base` (derived).

Tokens used: filled in 2.2.

Accepted differences:
- `Card` (2.6.5): no capture shows a card in the window itself, so it takes the sidebar notice card in `inbox-list__snippets__light__01`, as `Alert` does: `--surface-raised`, 1px `--border-subtle`, `--radius-md` 9, padding 12 (`sm`) or 16, a medium title and `--text-muted` description. Measured in Chrome: the `sm` card and the alert agree on radius, edge, fill, padding and title weight. The footer's top line is `--border-subtle` with no fill (shadcn's tinted footer has no reference). The window layout itself is checked when it is built (Phase 3).
- Title-bar strip (3.2.1, `features/app-shell/`): no capture shows an in-app title bar or tabs (Notion Mail has neither, and the window keeps its system decorations). The strip that holds the tab bar is derived from Page 2's chrome: `--sidebar` fill and a 1px `--border-subtle` bottom edge against the `--background` canvas. Its height comes from the tab bar (3.5.3).

Missing states: dark theme (`missing-reference`)

## sidebar

Left sidebar: account switcher, Inbox, Views, folders/labels, footer. First used in Phase 3.

References:
- `screenshots/sidebar__views-and-mail__light__02.png`: Notion Mail sidebar large: account row with compose icon, Search, "Views" (+) with colored view icons, "Mail" group (All mail, Sent, Drafts, Spam), Settings; grouped inbox with label-pill group headings beside it.
- `screenshots/sidebar__default__light__01.png`
- `screenshots/app-frame__notion-page-2__light__01.png` (shows this surface too)
- `screenshots/command-palette__open__dark__01.jpg` (shows this surface too)
- `screenshots/composer-full__popup__dark__01.avif` (shows this surface too)
- `screenshots/dropdown-menu__open__dark__01.avif` (shows this surface too)
- `screenshots/inbox-list__default__dark__01.avif` (shows this surface too)
- `screenshots/inbox-list__hover-row__light__01.webp` (shows this surface too)
- Figma: Homepage (`fig:SMhKvO:2:23323`, U4,U7,U16,U19,U22); Notion (`fig:92IsJ3:5001:8`, U4,U7,U19); Page 1 (`fig:Ml8zBe:1:132`, U4,U5,U19,U20,U22); Page 2 (`fig:Ml8zBe:1:174`, U4,U5,U6,U19,U20,U21)

Measurements (at 1x):
- Colors: L-sidebar, L-selected-nav, L-text-secondary, L-text-muted (section labels); D-sidebar, D-selected-nav, D-text-muted (labels `#8c8c8e`, counts `#909090`, section `#767676`).
- Figma: `figma-values.md` § Left sidebar.
- Size (2.2.5): `--sidebar-width` 244 (Notion Mail, 305 file px at 1.25; Figma page 256); padding `--space-2` 8 sides and `--space-4` 16 top and bottom; groups `--space-6` 24 apart; border `--border-width` 1px (Figma).

Tokens used: filled in 2.2.

Accepted differences (3.3, pixel pass at 1x against `sidebar__default__light__01` and the 3.7.6 baseline `app-shell-mail-light`):
- Matches: label text starts at x 57 in both, icons at x 24–26, a section header sits 32 above its first row (32.5 in the capture), the fill is `#f6f6f4` against `#f6f6f6` and the selected row `#e9e9e8` against `#e9e9e9` (the warm tint is the token's, from Notion Mail).
- Width 244, not the Figma page's 256: Notion Mail's sidebar is the closer reference (2.2.5).
- Row pitch 32 against the page's 36 (see `sidebar-item`).
- No search, home or footer rows: the sidebar holds accounts and folders until Search (Phase 17) and Settings move in.
- (6.6.8, `features/sidebar/accounts-section/`) The bottom of the sidebar holds an "Accounts" section (one `sidebar-item` row per mail account, `user` icon) and an "Add account" row (`plus`), pinned to the bottom like the capture's Settings, Help and Trash rows.

Missing states: none known

## sidebar-account-switcher

The account and workspace menu at the top of the sidebar. First used in Phase 12.

References:
- `screenshots/app-frame__notion-page-2__light__01.png` (shows this surface too)
- Figma: Homepage (`fig:SMhKvO:2:23323`, U4,U7,U16,U19,U22); Wikis (`fig:SMhKvO:2:28233`, U5,U19,U21); Notion (`fig:92IsJ3:5001:8`, U4,U7,U19); Page 1 (`fig:Ml8zBe:1:132`, U4,U5,U19,U20,U22); Page 2 (`fig:Ml8zBe:1:174`, U4,U5,U6,U19,U20,U21)

Measurements (at 1x):
- Colors: L-sidebar, L-text-primary; Figma tile `#000000` with white letter.
- Figma: `figma-values.md` § Left sidebar.

Tokens used: filled in 2.2.

Accepted differences:
- `Avatar` (2.4.6): the account avatar is a circle ≈ 21 at 1.25 (`reader-split__selected__light__01`); sizes `sm` 20, `md` 24 (Figma Page 2 comment avatar, which is a radius-4 square: `shape="square"`), `lg` 32 (derived). Initials sit on `--pill-neutral` (derived).

Missing states: dark theme (`missing-reference`)

## sidebar-section

Collapsible group header in the sidebar. First used in Phase 3.

References:
- `screenshots/sidebar-section__default__light__01.png`
- `screenshots/app-frame__notion-page-2__light__01.png` (shows this surface too)
- Figma: Homepage (`fig:SMhKvO:2:23323`, U4,U7,U16,U19,U22); Notion (`fig:92IsJ3:5001:8`, U4,U7,U19); Page 1 (`fig:Ml8zBe:1:132`, U4,U5,U19,U20,U22); Page 2 (`fig:Ml8zBe:1:174`, U4,U5,U6,U19,U20,U21)

Measurements (at 1x):
- Colors: L-sidebar, L-text-muted (Figma `#7c7c7c`); D-text-muted `#767676`.
- Figma: `figma-values.md` § Left sidebar.
- Size (2.2.5): header to chevron `--space-1` 4; header to rows `--space-2` 8 (Figma).

Tokens used: filled in 2.2.

Accepted differences (3.3.1, `features/sidebar/`, pixel pass at 1x against `sidebar-section__default__light__01`):
- Matches: the label starts at x 24–25, `text-xs` at 568 in `--text-muted`, the 16px chevron 4 after it, and the first row 32 below (32.5 in the capture).
- One section per account, named after the account, in place of Notion's Favourites, Team and Personal. A collapsed section turns its chevron to point right, as the capture's "Team" does.

Missing states: dark theme (`missing-reference`)

## sidebar-item

One row in the sidebar (icon, label, count, hover, selected). First used in Phase 3.

References:
- `screenshots/sidebar-item__default__light__01.png`
- `screenshots/sidebar-item__hover-row__light__01.png`
- `screenshots/sidebar-item__selected__light__01.png`
- `screenshots/app-frame__notion-page-2__light__01.png` (shows this surface too)
- `screenshots/inbox-list__default__dark__01.avif` (shows this surface too)
- `screenshots/inbox-list__default__light__01.png` (shows this surface too)
- `screenshots/reader-split__selected__light__01.png` (shows this surface too)
- Figma: Homepage (`fig:SMhKvO:2:23323`, U4,U7,U16,U19,U22); Notion (`fig:92IsJ3:5001:8`, U4,U7,U19); Page 1 (`fig:Ml8zBe:1:132`, U4,U5,U19,U20,U22); Page 2 (`fig:Ml8zBe:1:174`, U4,U5,U6,U19,U20,U21)

Measurements (at 1x):
- Colors: rest L-sidebar / D-sidebar; hover L-hover (Figma `#f7f7f5`); selected L-selected-nav / D-selected-nav; label L-text-secondary / D-text-muted; count L-text-muted / D-text-muted.
- Notion Mail (Windows capture, scale ≈ 1.25): item 38 file px → ≈ 30 tall, pitch 41 → ≈ 33. The scale comes from text: 14px labels (Figma) have a 12 file px cap height. Corrected in 2.2.4: the 2.2.2 estimate assumed the palette capture was exactly 2x; it is ≈ 1.71 (a downscaled retina capture). Figma page: row 32, 4 apart.
- Type: label `--text-sm` (14px) at `--font-weight-label` (542), tracking `--tracking-label`; section header `--text-xs` (12px) at 568 (Figma).
- Icons (2.2.7): `--icon-md` 20 in rows, `--icon-sm` 16 for section chevrons and panel properties, `--icon-lg` 24 for the switcher tile and the Notion Icons grid (Figma).
- Figma: `figma-values.md` § Left sidebar.
- Size (2.2.5): `--sidebar-row-height` 30 (Notion Mail); `--row-height-compact` 32 (Figma row); gap `--space-0_5` 2 (Notion Mail pitch 33 − 30) or `--space-1` 4 (Figma); inset `--space-1_5` 6 (Notion Mail 5.6); padding `--space-4` 16; icon gap `--space-3` 12; radius `--radius-sm` 4 (Figma and Notion Mail ≈ 3.9), `--radius-md` 9 (Figma Page 1 rows, 9.01).

Tokens used: filled in 2.2.

Accepted differences:
- Counts (2.5.3, `mail/count-badge/`): digits as tall as the label's capitals in both captures, so the label's `--text-sm` in `--text-muted` (dark sampled `#909090`, token `#8d8d8d`); "99+" over 99. The accent bubble is derived.

Missing states: none known

Accepted differences (3.3.2, `features/folder-tree/folder-row/`):
- Rows take Notion Mail's rhythm (30 tall, 2 apart, `--sidebar-row-height`) rather than the Figma page's (32, 4 apart), because the mail sidebar is the closer reference.
- Subfolders indent 12 a level (the icon gap); no capture shows a nested folder.
- A folder with subfolders shows the 16px caret in place of its icon on hover, like Notion's page tree (U4). Derived: no capture shows it.
- Special-folder icons follow the Notion Mail sidebar (Inbox, Sent, Drafts, Spam, Trash). Templates (`file`), Archives (`archive`), Virtual (`views`) and Outbox (`upload`) are derived.

Accepted differences (7.5.3, `features/sidebar/accounts-section/`):
- An account whose sign-in stopped working ends its row with U1 `warning` in `--danger`, where the references put counts; no capture shows a warning row (`missing-reference` for this state).

## tab-bar

The tab strip (our addition; follow the closest Notion tab and segmented styles). First used in Phase 3.

References:
- Figma: Homepage (`fig:SMhKvO:2:23323`, U4,U7,U16,U19,U22); Wikis (`fig:SMhKvO:2:28233`, U5,U19,U21); Notion (`fig:92IsJ3:5001:8`, U4,U7,U19); Page 1 (`fig:Ml8zBe:1:132`, U4,U5,U19,U20,U22); Page 2 (`fig:Ml8zBe:1:174`, U4,U5,U6,U19,U20,U21)
- `missing-reference`: no screenshot shows this surface yet.

Measurements (at 1x):
- Colors: no reference yet; built from the shared groups (L-base, L-text-primary, D-raised, …) until captured.

Tokens used: filled in 2.2.

Accepted differences:
- `Tabs` (2.4.6) reuse the segmented control (`toggle.tsx`, U19): muted labels, hover fill, `--surface-selected-nav` on the active tab, `sm` size. The tab strip itself is built and checked in Phase 3.

Missing states: all (`missing-reference`)
- Tab strip (3.5.3, `features/tabs/tab-bar/`): tabs are the segmented control's `md` size (32 tall, padding 12, `text-sm` medium, muted, `--surface-hover` on hover, `--surface-selected-nav` when active, radius 4) with a 16px icon and an xs close button shown on hover and on the active tab; widths from Thunderbird (`--tab-min-width` 100, `--tab-max-width` 250); 4 apart, padding 8 at the sides and 6 above and below, on the title-bar strip. A dragged tab lifts with `--shadow-control`. All derived (`missing-reference`).

## command-palette

⌘K / Ctrl+K palette: input, groups, items, shortcuts. First used in Phase 3.

References:
- `screenshots/command-palette__open__dark__01.jpg`
- Figma: Homepage (`fig:SMhKvO:2:23323`, U4,U7,U16,U19,U22); Wikis (`fig:SMhKvO:2:28233`, U5,U19,U21); Guides (`fig:SMhKvO:2:21723`, U14); Notion (`fig:92IsJ3:5001:8`, U4,U7,U19); Page 1 (`fig:Ml8zBe:1:132`, U4,U5,U19,U20,U22); Page 2 (`fig:Ml8zBe:1:174`, U4,U5,U6,U19,U20,U21)

Measurements (at 1x):
- Colors: D-raised, D-hover (selected), D-backdrop, D-divider, D-text-primary, D-text-secondary (groups), D-text-faint (shortcuts), D-placeholder.
- Scale ≈ 1.71 (sidebar pitch 56 file px vs 33 at 1x). Items `--text-sm` (cap 18 file px → 14.9px), group labels `--text-xs` (cap 14 → 11.6px).
- Built (2.4.4): panel `--command-palette-width` 740, list `--command-list-max-height` 450; input row 48 (ref 49), search icon `--icon-sm`, placeholder `text-base` (cap 21 → 12.3 → 16.9px); items inset 8 (`p-2`), padding 10, icon to label 8, height `--menu-item-height` 36; headings `text-xs` `--text-secondary`, area 28 for the first group and 40 between groups (`pt-5`); shortcuts `text-xs` `--text-faint` (cap 15 → 8.8 → 12.1px); footer 35 (ref 34), `text-xs` muted. Lines `#303030` → `--border-subtle`. Measured in Chrome: every edge within 1px.
- Size (2.2.5): panel ≈ 740 × 534, radius `--radius-lg` 14 (diagonal method); items ≈ 36 tall with radius ≈ 3 (`--radius-sm`). Dark edge `--shadow-popover` (1px `#2d2d2d` around `#252525`). Layers `--z-backdrop`, `--z-dialog`.

Tokens used: filled in 2.2.

Accepted differences:
- Shortcut text (2.5.3, `mail/kbd-hint/`): `text-xs` `--text-faint`, no key caps, chords as "Ctrl A" and sequences as "G then T". The capture mixes "Control+F", "Control E" and "⌘ A"; we write one form.
- Panel top 56 (`top-14`) from the window top; the capture's 44 includes a macOS title bar we don't have.
- Panel height follows the content (the capture fills 534 because its list scrolls).
- Footer hints use the text arrows ↑↓ and ↵: the Notion Icons have no arrow keys.
- Items `text-sm` 14 against ≈ 14.9 measured (the type scale has no 15).

Missing states: light theme (`missing-reference`)
- In the app (3.6.5, `features/command-palette/`): groups are the command groups (Tabs, Layout, Messages, Compose, Search, View, Developer), then "Go to folder" and "Open tabs"; each item has its group's Notion icon (commands have none of their own: derived), its title and its first key as `KbdHint` on the right; footer "↑↓ Select", "↵ Run". Checked in Chrome in both themes against the capture.

## keyboard-shortcuts-sheet

The shortcut help overlay. First used in Phase 3.

References:
- Figma: Guides (`fig:SMhKvO:2:21723`, U14)
- `missing-reference`: no screenshot shows this surface yet.

Measurements (at 1x):
- Colors: no reference yet; built from the shared groups (L-base, L-text-primary, D-raised, …) until captured.

Tokens used: filled in 2.2.

Accepted differences:
- Sheet (3.6.6, `features/shortcuts-sheet/`): the dialog at the palette's width (`--command-palette-width` 740), the list scrolling within `--command-list-max-height`; two columns of groups with the palette's muted 12px headings, rows at `--menu-item-height` with the title in 14px and every key as `KbdHint`, joined by a faint "or". Derived from the palette and the Guides help lists (U14); `missing-reference`.

Missing states: all (`missing-reference`)

## toast

Toasts, including undo toasts. First used in Phase 11.

References:
- `screenshots/inbox-list__default__dark__01.avif` (shows this surface too)
- `screenshots/inbox-list__snippets__light__01.png` (shows this surface too)
- Figma: Components / Ecommerce Club (`fig:b8rhGY:14363:10`, U3); Catalog / Ecommerce Club (`fig:b8rhGY:14363:14`, U3)

Measurements (at 1x):
- Colors: small dark toast on both themes: about `#191919` with light text (low-resolution captures).
- Layer (2.2.5): `--z-toast` (derived).
- Size (2.4.5, `inbox-list__default__dark__01` at ≈ 1.09): pill 167 × 27 file px → ≈ 153 × 25, fully round, fill `#000`, text ≈ 12px medium, side padding ≈ 14, ≈ 22 from the right and 24 from the bottom. Built (`sonner.tsx`): `--surface-inverse`, `--text-on-inverse`, `text-xs` medium, `min-h-6`, `px-3.5`, `--radius-full`, offset `--space-6`. Measured in Chrome: 24 tall, 24 from the bottom and right, `#000`, 12 / 500.

Tokens used: filled in 2.2.

Accepted differences:
- 24 from the right against ≈ 22 (one offset token for both edges).
- The undo action (underlined, semi-bold) and the two-line pill with a description are derived; the captured pill has neither.
- Status icons (check, info, warning, error) are derived; the captured pill has none.

Missing states: none known
- "Account removed" (6.7.4), "Server settings saved", "Identity saved", "Password changed" (6.7.3): the plain pill, no action.

## context-menu

Right-click menus. First used in Phase 11.

References:
- Figma: Homepage (`fig:SMhKvO:2:23323`, U4,U7,U16,U19,U22); Wikis (`fig:SMhKvO:2:28233`, U5,U19,U21); Notion (`fig:92IsJ3:5001:8`, U4,U7,U19); Page 1 (`fig:Ml8zBe:1:132`, U4,U5,U19,U20,U22); Page 2 (`fig:Ml8zBe:1:174`, U4,U5,U6,U19,U20,U21)
- `missing-reference`: no screenshot shows this surface yet.

Measurements (at 1x):
- Colors: no reference yet; built from the shared groups (L-base, L-text-primary, D-raised, …) until captured.
- Layer (2.2.5): `--z-dropdown` (derived).
- Built (2.4.4) with the dropdown-menu classes (`menu-classes.ts`); layer `--z-popover`.

Tokens used: filled in 2.2.

Accepted differences:
- Whole look taken from `dropdown-menu` (no capture); the overlay check does not apply. Recheck when a right-click menu is captured.

Missing states: all (`missing-reference`)

## dropdown-menu

Menus from buttons. First used in Phase 3.

References:
- `screenshots/dropdown-menu__open__dark__01.avif`
- Figma: Homepage (`fig:SMhKvO:2:23323`, U4,U7,U16,U19,U22); Wikis (`fig:SMhKvO:2:28233`, U5,U19,U21); Notion (`fig:92IsJ3:5001:8`, U4,U7,U19); Page 1 (`fig:Ml8zBe:1:132`, U4,U5,U19,U20,U22); Page 2 (`fig:Ml8zBe:1:174`, U4,U5,U6,U19,U20,U21)

Measurements (at 1x):
- Colors: D-raised, D-hover, D-text-subject (items), D-text-muted (group labels, inline text); light: L-base menu with L-hover (slash menu).
- Edge (2.2.5): 1px lighter edge on dark (`--shadow-popover`); layer `--z-dropdown`.
- Size (2.4.4, scale ≈ 1.36 from the sidebar pitch 45 vs 33): item pitch ≈ 37 → `--menu-item-height` 36; panel inset ≈ 5 → `p-1.5`; item padding ≈ 9 → `px-2`; icon ≈ 15.4 → `--icon-sm`; icon to label ≈ 12.5 → `gap-3`; group label row ≈ 26 (`text-xs`, `py-1`). Items `text-sm` (cap ≈ 10.3). Built: `menu-classes.ts`, shared with select and context menus.

Tokens used: filled in 2.2.

Accepted differences:
- Layer `--z-popover` instead of `--z-dropdown`: menus are portaled and must open over dialogs.
- Panel radius `--radius-md` 9: the capture's corner is too soft to measure (≈ 7–9).
- No separator in the capture; ours is 1px `--border-subtle` (the palette's line color), 4 above and below.

Missing states: light theme (`missing-reference`)
- Sort menu (3.4.3, `features/message-list/list-header/`): the 2.4 menu unchanged, with radio dots where the capture has icons. Pixel pass in dark (Chrome): item pitch 36 against 50.5 ÷ 1.36 ≈ 37, panel fill `#252525` in both, group label `text-xs` muted like "Build your own".

## tooltip

Tooltips with shortcut hints. First used in Phase 2.

References:
- Figma: Homepage (`fig:SMhKvO:2:23323`, U4,U7,U16,U19,U22); Wikis (`fig:SMhKvO:2:28233`, U5,U19,U21); Notion (`fig:92IsJ3:5001:8`, U4,U7,U19); Page 1 (`fig:Ml8zBe:1:132`, U4,U5,U19,U20,U22); Page 2 (`fig:Ml8zBe:1:174`, U4,U5,U6,U19,U20,U21)
- `missing-reference`: no screenshot shows this surface yet.

Measurements (at 1x):
- Colors: no reference yet; built from the shared groups (L-base, L-text-primary, D-raised, …) until captured.
- Layer (2.2.5): `--z-tooltip` (derived).
- Built (2.4.3) from the small dark "download" toasts (`inbox-list__snippets__light__01`, `inbox-list__default__dark__01`): `--surface-inverse` (#191919 light, #000 dark) with `--text-on-inverse`, `text-xs` medium, `--radius-sm`, padding 4 / 8, 6 from the trigger. The shortcut hint sits after the label in `--text-faint`. Dark adds the 1px `--shadow-popover` edge.

Tokens used: filled in 2.2.

Accepted differences:
- Whole look derived (no capture); the overlay check does not apply. Recheck when a tooltip is captured.

Missing states: all (`missing-reference`)
- In the app (3.6.7): an icon button given a `commandId` shows the command's first key after its label; no Phase 3 button has a bound command yet, so only labels show. Measured in Chrome on "Sort and view": 26 tall, 7 below its trigger. Still derived.

## dialog

Modal dialogs. First used in Phase 2.

References:
- Figma: Homepage (`fig:SMhKvO:2:23323`, U4,U7,U16,U19,U22); Wikis (`fig:SMhKvO:2:28233`, U5,U19,U21); Notion (`fig:92IsJ3:5001:8`, U4,U7,U19); Page 1 (`fig:Ml8zBe:1:132`, U4,U5,U19,U20,U22); Page 2 (`fig:Ml8zBe:1:174`, U4,U5,U6,U19,U20,U21)
- `missing-reference`: no screenshot shows this surface yet.

Measurements (at 1x):
- Colors: no reference yet; built from the shared groups (L-base, L-text-primary, D-raised, …) until captured.
- Layer (2.2.5): `--z-dialog` over `--z-backdrop`; `--z-popover` for menus inside it (derived).
- Built (2.4.3) from the command palette panel (`command-palette__open__dark__01`): `--surface-raised`, `--radius-lg` 14, backdrop `--surface-backdrop` (black 55%); shadow `--shadow-dialog` (the composer window's in light, a 1px edge in dark). Padding 24, gap 16, close button top-right (ghost icon button). Alert dialogs share the panel, 448 wide; dialogs 512.

Tokens used: filled in 2.2.

Accepted differences:
- Panel size, padding and title style derived (no capture); the overlay check does not apply. Recheck when a dialog is captured.

Missing states: all (`missing-reference`)
- Remove account (6.7.4, `account-settings/remove-dialog/`): the 448 alert-dialog panel with the question as its title, a muted paragraph, the "Also remove the saved password" checkbox (checked) with its 14px label, then Cancel and a `danger` **Remove account**; a failure shows in `--danger` above the buttons. Derived; screenshot `learn/phase-06/src/images/remove-account*.png`.

## empty-state

Inbox zero and empty folders or views. First used in Phase 3.

References:
- Figma: Components / Notion Wallpapers (`fig:b8rhGY:14366:8`, U17); Components / Ecommerce Club (`fig:b8rhGY:14363:10`, U3); Components / Notion Club (`fig:b8rhGY:14363:9`, U2); Components / Office Club (`fig:b8rhGY:14363:8`, U2); Catalog / Notion Wallpapers (`fig:b8rhGY:14366:74`, U17); Catalog / Ecommerce Club (`fig:b8rhGY:14363:14`, U3); …
- `missing-reference`: no screenshot shows this surface yet.

Measurements (at 1x):
- Colors: no reference yet; built from the shared groups (L-base, L-text-primary, D-raised, …) until captured.

Tokens used: filled in 2.2.

Accepted differences:
- `EmptyState` (2.5.4, `mail/empty-state/`): no capture shows one; the layout is derived from Page 1's document blocks (U5): the drawing (`--illustration-md` 240 in a pane, `--illustration-sm` 160 inline), a `text-base` semibold title, `text-sm` `--text-muted` body, then the action, centered, 16 apart in a pane and 12 inline. The drawing always comes from `illustration-uses.ts` unless replaced; it is never blank. Default moment `inbox-zero`.
- Some Club drawings sit small inside their catalog cell (`research-panel` for no search results); the cells are kept as exported so every drawing has the same box.

Missing states: all (`missing-reference`)
- No message selected (3.4.5): the pane size with Notion Club "reviewing" (new moment `no-message-selected`), "No message selected" and a one-line hint.
- Not downloaded yet (8.8.3, `message-list.tsx`): a synced folder with no local messages shows the pane size with the `importing` drawing, "Messages for this folder haven't been downloaded yet" and the server's count, instead of "Nothing here".

## loading-state

Skeletons and spinners. First used in Phase 3.

References:
- Figma: Components / Notion Club (`fig:b8rhGY:14363:9`, U2); Components / Office Club (`fig:b8rhGY:14363:8`, U2); Catalog / Notion Club (`fig:b8rhGY:14363:13`, U2); Catalog / Office Club (`fig:b8rhGY:14363:12`, U2)
- `missing-reference`: no screenshot shows this surface yet.

Measurements (at 1x):
- Colors: no reference yet; built from the shared groups (L-base, L-text-primary, D-raised, …) until captured.

Tokens used: filled in 2.2.

Accepted differences:
- `ListSkeleton` (2.5.4, `mail/list-skeleton/`): rows `--row-height` (40) with the inbox-row layout of `inbox-list__default__light__01` (dot slot, sender, subject of varying width, date) as still blocks; a busy `role="status"` region. Measured in Chrome: rows 40 tall.
- Skeletons (2.4.5) are still `--surface-hover` blocks with `--radius-sm`: no capture, and pulsing effects are outside the reference look. Progress is a 4px `--surface-hover` track with a `--accent` fill (derived).

Missing states: all (`missing-reference`)
- Body loading (9.7.5, `reader/body-state/body-loading.tsx`): the body column shows document-body line skeletons (U5, Page 1 `fig:Ml8zBe:1:132`, body column widths from `figma-values.md` § Document body) with the `Skeleton` primitive, announced as "Downloading the message" while the body is fetched from the server and "Loading the message" otherwise. Derived: no capture shows a loading body.
- Folder rows (3.3.5, `list-skeleton` `shape="folder"`): the sidebar loads with rows at `--sidebar-row-height`, 2 apart, each a 20px icon block 12 from one name bar, inside the sidebar's padding. Derived from `sidebar-item`; no capture shows a loading sidebar.

## error-state

Inline and full-pane errors. First used in Phase 3.

References:
- Figma: Wikis (`fig:SMhKvO:2:28233`, U5,U19,U21); Enterprise (`fig:SMhKvO:2:29089`, U9,U11,U21); Page 2 (`fig:Ml8zBe:1:174`, U4,U5,U6,U19,U20,U21); Components / Notion Club (`fig:b8rhGY:14363:9`, U2); Components / Office Club (`fig:b8rhGY:14363:8`, U2); Catalog / Notion Club (`fig:b8rhGY:14363:13`, U2); …
- `missing-reference`: no screenshot shows this surface yet.

Measurements (at 1x):
- Colors: no reference yet; built from the shared groups (L-base, L-text-primary, D-raised, …) until captured.

Tokens used: filled in 2.2.

Accepted differences:
- `ErrorState` (2.5.4, `mail/error-state/`): no capture shows one; the layout is derived from Page 1's document blocks (U5): the drawing (`--illustration-md` 240 in a pane, `--illustration-sm` 160 inline), a `text-base` semibold title, `text-sm` `--text-muted` body, then the action, centered, 16 apart in a pane and 12 inline. The drawing always comes from `illustration-uses.ts` unless replaced; it is never blank. Default moment `sync-error`; announced (`role="alert"`); `onRetry` adds a "Try again" secondary button.
- Inline errors use `Alert` (2.4.5), built from the sidebar notice card in `inbox-list__snippets__light__01` (raised card, subtle edge, `--radius-md`, padding 12, medium title, muted text, link, round 20px close button). The capture is ≈ 0.37 scale, so the sizes are approximate. The danger variant (error icon and title in `--danger`) is derived.

Missing states: all (`missing-reference`)
- In the sidebar (3.3.5, `folder-tree-status.tsx`): the inline size (160 drawing, sync-error) with "Folders didn't load", the error's message and "Try again", inside the sidebar's padding. Derived: no capture shows a failing sidebar.
- In the body column (9.7.5, `reader/body-state/body-unavailable.tsx`): `ErrorState` at the inline size with the U2 `offline` drawing (Notion Club "no answer"), "This message isn't downloaded yet / Connect to read it." offline, "This message couldn't be downloaded" after a refused fetch, and **Retry**. Derived: no capture shows an undownloaded message.

## inbox-list

The message list: rows, density, dividers, date groups. First used in Phase 3.

References:
- `screenshots/inbox-list__default__dark__01.avif`
- `screenshots/inbox-list__default__light__01.png`
- `screenshots/inbox-list__grouped__dark__01.avif`
- `screenshots/inbox-list__hover-row__light__01.webp`
- `screenshots/inbox-list__snippets__light__01.png`
- Figma: Homepage (`fig:SMhKvO:2:23323`, U4,U7,U16,U19,U22); Wikis (`fig:SMhKvO:2:28233`, U5,U19,U21); Notion (`fig:92IsJ3:5001:8`, U4,U7,U19); Page 1 (`fig:Ml8zBe:1:132`, U4,U5,U19,U20,U22); Page 2 (`fig:Ml8zBe:1:174`, U4,U5,U6,U19,U20,U21)

Measurements (at 1x):
- Colors: L-base, L-divider, L-hover, L-selected-row; D-base.

Tokens used: filled in 2.2.

Accepted differences (3.4, pixel pass against `inbox-list__default__light__01`, scale ≈ 1.25):
- Row pitch 40 against 49 ÷ 1.25 ≈ 39.
- The list sits in a column of the three-pane split, so its gutters are 16 rather than the full-width list's ≈ 56, and the subject column narrows; Notion Mail's full-width list has room for a label column we leave out until labels exist (Phase 9).
- No date-group headers ("Last 7 days", "March"): grouping is a view option that arrives with live views (Phase 4, `date-group-header`).
- The header shows the folder name and its count where Notion Mail shows the view's icon and name.

Missing states: none known

## inbox-row

One row: avatar, sender, subject, snippet, labels, time, unread state. First used in Phase 3.

References:
- `screenshots/inbox-list__default__dark__01.avif` (shows this surface too)
- `screenshots/inbox-list__default__light__01.png` (shows this surface too)
- `screenshots/inbox-list__grouped__dark__01.avif` (shows this surface too)
- `screenshots/inbox-list__hover-row__light__01.webp` (shows this surface too)
- `screenshots/inbox-list__snippets__light__01.png` (shows this surface too)
- Figma: Homepage (`fig:SMhKvO:2:23323`, U4,U7,U16,U19,U22); Wikis (`fig:SMhKvO:2:28233`, U5,U19,U21); Notion (`fig:92IsJ3:5001:8`, U4,U7,U19); Page 1 (`fig:Ml8zBe:1:132`, U4,U5,U19,U20,U22); Page 2 (`fig:Ml8zBe:1:174`, U4,U5,U6,U19,U20,U21)

Measurements (at 1x):
- Colors: unread sender L-text-primary / D-text-primary; subject L-text-primary / D-text-subject; read L-text-secondary / D-text-muted; date L-text-muted / D-text-faint; unread dot L-unread / D-accent; snippet L-text-muted / D-text-muted.
- Row pitch ≈ 39 (49 file px in `inbox-list__default__light__01.png` at scale ≈ 1.25; unread dots at y 441, 489, 538). Corrected in 2.2.4: the 2.2.2 estimate used scale 1.5.
- Type: sender, subject and date are one size; the sidebar label in the same capture has the same cap height (12 file px), so 14px (Figma sidebar label) → `--text-sm`. Unread sender bold, read sender regular.
- Size (2.2.5): `--row-height` 40 (≈ 39.2 measured; accepted difference < 1px); unread dot `--radius-full`.

Tokens used: filled in 2.2.

Accepted differences:
- Unread dot (2.5.3, `mail/unread-dot/`): 8 file px at 1.25 → 6px, `--unread`; measured in Chrome 6 × 6 `#4380da` (dark `#2383e2` against `#2a8fe3` sampled through AVIF). As a toggle it is a 16px button labelled "Mark as read" / "Mark as unread", like Thunderbird's read-status cell (derived: no capture shows the dot being clicked).
- Sender avatars (2.5.1, `mail/sender-avatar/`): no capture shows one (Notion Mail rows have none). Built from the account avatar circle and the tag palette (`tags.css`): initials in `--tag-<hue>-text` on `--tag-<hue>`, the hue hashed from the address (FNV-1a), sizes 16 / 20 / 24. Recheck if a capture with avatars is added.

Missing states: none known
- Row (3.4.2, `features/message-list/row/`): one line as in the capture: unread dot, sender column `--list-sender-width` 256 (subject 268 after the sender at 1.25), capped at 2/5 of the list so it narrows in split view; subject in primary text with the snippet in `--text-muted`; attachment icon; date right in `--text-muted`. Only the sender turns bold when unread, as in the capture. No sender avatar: no capture shows one in the list.
- Lead-in 44 (padding 16, 16px dot slot, gap 12) against the capture's ≈ 58: Notion keeps room for a hover checkbox, which arrives with multi-select (Phase 11). It also matches `list-skeleton`, so rows don't jump when they load.
- Selected and hover fills (`--surface-selected`, `--surface-hover`) with radius 4 against ≈ 5 measured; rows sit 12 in from the pane edge.
- A collapsed thread shows its message count after the sender in `--text-muted` (derived: no capture shows threads).

## row-hover-actions

Action buttons shown when hovering a row. First used in Phase 11.

References:
- `screenshots/inbox-list__hover-row__light__01.webp` (shows this surface too)
- Figma: Contact Sales (`fig:SMhKvO:2:26722`, U10,U20); Page 1 (`fig:Ml8zBe:1:132`, U4,U5,U19,U20,U22); Page 2 (`fig:Ml8zBe:1:174`, U4,U5,U6,U19,U20,U21)

Measurements (at 1x):
- Colors: row L-hover; icons L-text-faint (`#b1b1b1`).

Tokens used: filled in 2.2.

- `IconButton` (2.5.5, `mail/icon-button/`): the reader toolbar in `reader-split__selected__light__01` has ≈ 14px glyphs on a 41 file px pitch (≈ 33 at 1x), so 28px ghost buttons with `--icon-sm` icons, 4 apart; measured in Chrome: 28 wide, pitch 32. The label names the button and fills a tooltip, with the shortcut as a `KbdHint`; toggles are announced as pressed and take `--surface-selected-nav` (derived).

Accepted differences (2.4.1, ghost icon buttons): icons `--text-muted` (`#706f6c` since decision 0029; `#8f8f8c` measured) in 28px squares; the hover tray around them comes with the row in Phase 11.

Missing states: dark theme (`missing-reference`)

## row-selected

Selected and multi-selected rows, plus the bulk action bar. First used in Phase 11.

References:
- `screenshots/reader-split__selected__light__01.png` (shows this surface too)
- Figma: Contact Sales (`fig:SMhKvO:2:26722`, U10,U20); Page 1 (`fig:Ml8zBe:1:132`, U4,U5,U19,U20,U22); Page 2 (`fig:Ml8zBe:1:174`, U4,U5,U6,U19,U20,U21)

Measurements (at 1x):
- Colors: L-selected-row.

Tokens used: filled in 2.2.

Accepted differences: none yet.

Missing states: dark theme (`missing-reference`)

## list-header

The bar above the list: view title, filters, sort/group menu. First used in Phase 3.

References:
- `screenshots/list-header__auto-label__light__01.png` (derived: the "Auto label" button cut from `inbox-list__default__light__01.png` and scaled by 0.8 to 1x)
- `screenshots/app-frame__annotated__light__01.jpg` (shows this surface too)
- `screenshots/app-frame__notion-page-2__light__01.png` (shows this surface too)
- `screenshots/inbox-list__default__light__01.png` (shows this surface too)
- `screenshots/inbox-list__grouped__dark__01.avif` (shows this surface too)
- `screenshots/reader-split__selected__light__01.png` (shows this surface too)
- Figma: Homepage (`fig:SMhKvO:2:23323`, U4,U7,U16,U19,U22); Wikis (`fig:SMhKvO:2:28233`, U5,U19,U21); Notion (`fig:92IsJ3:5001:8`, U4,U7,U19); Page 1 (`fig:Ml8zBe:1:132`, U4,U5,U19,U20,U22); Page 2 (`fig:Ml8zBe:1:174`, U4,U5,U6,U19,U20,U21)

Measurements (at 1x):
- Colors: L-base; title L-text-primary; icons L-unread; "Auto label" button L-base with L-divider border.
- "Auto label" button (2.4.1): ≈ 98 × 31, radius ≈ 6, 1px border `#eeedec`–`#f3f3f2`, soft shadow fading over ≈ 5px, padding 12 / 10, icon–label gap ≈ 8, label ≈ #656565 at ≈ 12.8px, icon `#8f8f8c`.
- Figma: `figma-values.md` § Top bar.
- Size (2.2.5): padding `--space-4` 16; arrow icons `--space-2` 8 apart; right group `--space-3` 12 apart (Figma top bar). Sticky layer `--z-sticky`.

Tokens used: filled in 2.2.

Accepted differences (2.4.1, secondary button vs `list-header__auto-label__light__01.png` in difference mode): height 32 vs 31.2, radius 6 vs 5.8, padding 12 and gap 8 match within 1px. Width 116 vs 98 and right padding 12.8 vs 10.4: the label is 14px Inter (as Figma's 14px "Share") where the Windows capture renders ≈ 12.8px Segoe UI, so glyphs and text width differ. The AI sparkle icon is not in the Notion Icons sample (`missing-reference`); the preview uses `label`.

Missing states: none known
- Header (3.4.3, `features/message-list/list-header/`): Figma top bar height (padding 16 sides, 12 above and below a 28px icon button → 52); folder name 14px / 542 `--text-primary`, then the count in `--text-muted` (derived: the capture shows no count). The sort menu sits behind one icon button (`list`) on the right, where the capture has its sort and filter icons; its groups (column, direction, threading) are the dropdown-menu radio groups. The capture's "Auto label" button and filter icon come with their features (Phases 16, 15).

## date-group-header

"Today", "Yesterday", "Last week" group headers. First used in Phase 4.

References:
- `screenshots/inbox-list__default__light__01.png` (shows this surface too)
- `screenshots/inbox-list__grouped__dark__01.avif` (shows this surface too)
- `screenshots/inbox-list__hover-row__light__01.webp` (shows this surface too)
- Figma: Careers (`fig:SMhKvO:2:20262`, U15)

Measurements (at 1x):
- Colors: L-text-primary (dark `#c1bfc2`); divider L-divider.
- Built (4.8.4, `features/message-list/row/date-group-header.tsx`) from `inbox-list__grouped__dark__01` ("Starred", "[Gmail]/Important"): the heading in `--text-muted` at the sender column, a `--divider` line under it, more space above than below. It keeps the list's `--row-height`, text at the bottom, so every row stays the same height for the virtual list.

Tokens used: `--row-height`, `--text-muted`, `--divider`, `text-sm`.

Accepted differences: the count after the label (`--text-muted`, as the list header's) isn't in the capture; Thunderbird's group headers show it. The capture's extra space above a group is only the row's own height here, since rows must all be one height.

Missing states: none known
- Thread rows (4.8.4, `row/thread-toggle.tsx`): `missing-reference`. Notion Mail shows a thread's count ("EmakiCMS 2") but no open/close control; a ghost `xs` IconButton with the U1 chevrons follows the count, as Thunderbird's twisty sits by the thread. Messages in an open thread are set in by `ps-5`. A capture of any mail client's open thread would settle it.

## thread-view

Opened thread: subject header, message cards, collapse/expand. First used in Phase 5.

References:
- `screenshots/thread-view__document__light__01.png`
- `screenshots/app-frame__notion-page-2__light__01.png` (shows this surface too)
- `screenshots/reader-split__default__light__01.jpeg` (shows this surface too)
- `screenshots/reader-split__selected__light__01.png` (shows this surface too)
- Figma: Wikis (`fig:SMhKvO:2:28233`, U5,U19,U21); Page 1 (`fig:Ml8zBe:1:132`, U4,U5,U19,U20,U22); Page 2 (`fig:Ml8zBe:1:174`, U4,U5,U6,U19,U20,U21)

Measurements (at 1x):
- Colors: L-base; title L-text-primary; meta L-text-muted; divider L-divider.
- Type: reader subject ≈ 1.67× the row text (cap 20 vs 12 file px) → `--text-xl` (24px, Figma heading 24); document title `--text-2xl` (Figma 32 bold); body `--text-base` 16 / 1.5 (Figma Text / normal).
- Figma: `figma-values.md` § Document body.
- Size (2.2.5): top padding `--space-20` 80; block gap `--space-14` 56 (Figma 54, accepted difference 2px until 2.6.5); heading to content `--space-6` 24; checklist rows `--space-2` 8; checkbox gap `--space-2_5` 10; nested indent `--space-10` 40; quote bar `--border-width-thick` 3 (Figma).

Tokens used: filled in 2.2.

Phase 5 body frame (5.3.6): the body renders in a sandboxed `mrv://` frame with `reader_style.rs` (token colors, 16 / 1.5, Page 1's 3 px quote bar, muted signature). `missing-reference`: the frame can't load the app's bundled Inter, so bodies fall back to the system sans until fonts are served through `mrv://`.

- Conversation view (5.7.2–5.7.4, `features/reader/thread-view/`): the root's subject once as the `--text-xl` heading over a divider, then the cards oldest first. Unread, newest and picked cards start open; more than three closed read cards in a row fold into a muted "N older messages" row with a `chevron-down`, like Page 1's "Load more" row. The picked card scrolls to the top once its body has its height.

- Quote stubs (5.9, inside the message frame, styled by `reader_style.rs`): each folded quoted message is one row on `--surface-sunken` behind a 1px `--border-subtle`, radius 6, 8×12 padding, 14px: initials in a 20px `--surface-hover` circle, the name in `--text-primary` medium, the date and first words muted, then an outlined `--border-strong` pill "+N earlier" like the remote-content banner's count pill, and a drawn chevron (the frame can't load the U1 icons). Pattern: Page 2's comment entries (`contact-card__side-panel__light__01`). An open layer keeps its stub as its header, with the chevron turned up.

Accepted differences: none yet.

Missing states: dark theme (`missing-reference`)
- Reader header (3.4.5, `features/reader/`): subject `--text-xl` semibold (Figma heading 24; the capture's Segoe UI reads lighter), a `--divider` line, then sender and "To …" in 14px with the date right in `--text-muted`, as in `reader-split__selected__light__01`. Side padding `--space-14` 56 against ≈ 70 measured (no 70 on the scale); the body is a skeleton until Phase 5.

## message-card

One message inside a thread: header, body, attachments. First used in Phase 5.

References:
- `screenshots/reader-split__default__light__01.jpeg` (shows this surface too)
- Figma: Wikis (`fig:SMhKvO:2:28233`, U5,U19,U21); Page 1 (`fig:Ml8zBe:1:132`, U4,U5,U19,U20,U22); Page 2 (`fig:Ml8zBe:1:174`, U4,U5,U6,U19,U20,U21)

Measurements (at 1x):
- Colors: L-base, L-text-primary, L-text-muted.
- Figma: `figma-values.md` § Document body.

Tokens used: filled in 2.2.

- Built in 5.7.3 (`features/reader/message-card/`): closed, one 14px row at `--space-14` sides: `sm` avatar, sender in a 160px column (semibold when unread, medium when read), snippet muted and truncated, date muted right; hover `--surface-hover`. Open: the message header without the subject (the thread shows it once), the remote-content banner, the body frame and the attachment list; a `chevron-up` "Collapse message" icon button sits next to the details button. Cards are divided by `--divider` rules, as Notion Mail separates the reply card in `reader-split__default__light__01`.

Accepted differences: Notion Mail draws a reply being written as a bordered card; read messages here are plain divided sections, since a bordered card per message would box the body frame twice.

Missing states: dark theme (`missing-reference`)

## message-header

Sender, recipients, date, details popover. First used in Phase 5.

References:
- `screenshots/message-header__reader-open__light__01.png`: Notion Mail's reader (2026-12-16 capture). Subject 28–30 bold with emoji, label pills under it, then sender name (Medium) over "To <address>" (muted), date right-aligned muted; the HTML body sits below in its own frame. Also shows `reader-split` (list and reader side by side) and the reader toolbar.
- `screenshots/reader-split__selected__light__01.png` (shows this surface too)
- Figma: Wikis (`fig:SMhKvO:2:28233`, U5,U19,U21); Page 1 (`fig:Ml8zBe:1:132`, U4,U5,U19,U20,U22); Page 2 (`fig:Ml8zBe:1:174`, U4,U5,U6,U19,U20,U21)

Measurements (at 1x):
- Colors: sender L-text-primary; "To me" and date L-text-muted.
- Figma: `figma-values.md` § Right panel.

Tokens used: filled in 2.2.

Accepted differences:
- Header pane (5.4.2, `features/reader/message-header/`): the Notion Mail reader layout (subject over label pills, divider, sender name over a muted "To …", date right). The 24px sender avatar left of the name is taken from Page 2's comment header (U6), not the reader capture, which shows none. The recipients line summarizes To and Cc as "To me, Ana +3".
- Details popover (5.4.3): Page 2's property rows (label column muted, value column primary, 14 medium) in the popover surface; "Copy" is a ghost text button because the icon set has no copy glyph (`missing-reference`); "Show all headers" is a settings-row switch.
- Sender avatars (2.5.1, `mail/sender-avatar/`): no capture shows one (Notion Mail rows have none). Built from the account avatar circle and the tag palette (`tags.css`): initials in `--tag-<hue>-text` on `--tag-<hue>`, the hue hashed from the address (FNV-1a), sizes 16 / 20 / 24.

Missing states: dark theme (`missing-reference`)

## remote-content-banner

"Images blocked" style banner. First used in Phase 5.

References:
- `screenshots/remote-content-banner__feature-cards__light__01.png`: Wikis' security feature cards, the banner's pattern (accent icon, bold title, muted text, inline link).
- `screenshots/remote-content-banner__card-with-pill__light__01.png`: a card with an outlined pill ("Coming Spring 2023"), the pattern for the blocked-count badge.
- Figma: Wikis (`fig:SMhKvO:2:28233`, U5,U19,U21); Enterprise (`fig:SMhKvO:2:29089`, U9,U11,U21); Page 2 (`fig:Ml8zBe:1:174`, U4,U5,U6,U19,U20,U21)

Measurements (at 1x, from the 0.48× page screenshot; see `figma-values.md` § Wikis):
- Card: fill `#f6f5f4` (warm gray, close to L-sunken), no border, radius about 8, padding about 32 at the website's scale; in the reader it shrinks to the document's 16 padding and a single row.
- Icon 16–20 in the accent above or before the title; title Inter SemiBold 14, text Regular 14 muted, link underlined.

Tokens used: filled in 2.2.

Accepted differences:
- The website cards are tall feature tiles; the banner keeps their surface, icon and type but lays them out as one row with "Show once" and a menu at the end (derived; Notion has no remote-content notice).
- Built in 5.5.5 (`features/reader/remote-content-banner/`): `--surface-sunken` fill (stone-50, within a shade of the card's #f6f5f4), duotone `lock` icon in `--danger` (U21), semibold title with the outlined count pill, muted explanation; the menu lists "Always for <sender>", "Always for @<domain>" and the blocked hosts.

Missing states: menu open, after "Show once", dark theme (`missing-reference`)

## attachment-chip

Attachment tiles and chips, plus the preview. First used in Phase 5.

References:
- `screenshots/attachment-chip__embed-cards__light__01.png`: the document inside Wikis ("How to send email campaigns") with two embed cards (thumbnail over a footer: app icon, bold title, muted meta line) and a bookmark row (icon, title, muted URL, in a bordered box).
- `screenshots/reader-split__default__light__01.jpeg` (shows this surface too)
- Figma: Contact Sales (`fig:SMhKvO:2:26722`, U10,U20); Page 1 (`fig:Ml8zBe:1:132`, U4,U5,U19,U20,U22); Page 2 (`fig:Ml8zBe:1:174`, U4,U5,U6,U19,U20,U21)

Measurements (at 1x, from the 0.48× page screenshot; see `figma-values.md` § Wikis):
- Image attachment: the embed card. Thumbnail area on `#f6f5f4`, then a footer row: 20px icon, name Inter Medium 14 primary, size Regular 12 muted; 1px `rgba(0,0,0,0.1)` border, radius 4.
- File attachment: the bookmark row. White, 1px `rgba(0,0,0,0.1)` border, radius 4, padding about 8×12; 20px U1 file icon by MIME type, name over size.
- Colors: L-base with L-text-muted.

Tokens used: filled in 2.2.

- Built in 5.6.4 (`features/reader/attachment-list/`): images as the embed card (`h-32` thumbnail on `--surface-sunken`, `object-cover`), other files as the bookmark row, both `w-56` with `--border-subtle` and `rounded-sm`; name Medium 14 truncated, size 12 muted; the U1 icon by MIME type (`file-text`, `spreadsheet`, `archive`, `video`, `audio`, `code`, `calendar`, `contact-card`, `mail`, `file`; six added to the icon set from the Notion Icons sample). A `more` button appears on hover or focus with Open, Save as… and Save all. The list's heading row is the U1 `attachment` icon, "2 attachments · 1.4 MB" in muted 14, and a ghost "Save all".

Accepted differences: the footer icon is a U1 type icon in muted ink, not a colored app logo (Notion shows the source app's logo; a mail attachment has none). Dark theme comes from the tokens.

Missing states: dark theme (`missing-reference`)

## reader-split

Split view (list and reader side by side) and full view. First used in Phase 3.

References:
- `screenshots/message-header__reader-open__light__01.png` (reader open beside the list, toolbar with up/down, auto-label, snooze, label, archive, trash, more)
- `screenshots/reader-split__default__light__01.jpeg`
- `screenshots/reader-split__selected__light__01.png`
- Figma: Wikis (`fig:SMhKvO:2:28233`, U5,U19,U21); Page 1 (`fig:Ml8zBe:1:132`, U4,U5,U19,U20,U22); Page 2 (`fig:Ml8zBe:1:174`, U4,U5,U6,U19,U20,U21)

Measurements (at 1x):
- Colors: L-base both panes, L-selected-row in the list, L-divider between header and body.
- Split and lines (2.4.6, `reader-split__selected__light__01` at 1.25): the split is a 1px line ≈ `#ededed` (black 8% on white → `--border-subtle`, `ResizableHandle`) with a soft shadow ≈ 8px into the list (255 → 248); the reader header divider is `#f5f5f5` (`--divider`, `Separator`). Measured in Chrome: handle 1px `--border-subtle`, divider `#f5f5f4`; dragging moves the split.
- Size (2.2.5): list 550 and reader 805 at a 1600 window (split line at file x 993, scale 1.25). Minimums are derived: `--list-min-width` 360, `--reader-min-width` 480.

Tokens used: filled in 2.2.

Accepted differences:
- The reader's soft shadow onto the list belongs to the reader pane and is built with it (Phase 3); the handle is the line only.
- Reader shadow (3.2.2, `features/three-pane/`): `--shadow-pane-edge`, an inset shadow on the list's right edge drawn above the rows (`::after`), since gradients are off-limits. Measured in Chrome at 1280, outwards from the line: 246, 248, 250, 251, 253, 253, 254 against the capture's 248, 250, 251, 252, 253, 253 (≤ 2 levels darker next to the line). Dark has no capture, so the token is transparent there and the 1px line carries the split.
- Resizing the window (3.2.2): the sidebar and the list keep their pixel width and the reader takes the difference (`groupResizeBehavior="preserve-pixel-size"`), as Thunderbird's message pane is `resize-with-window`. Default split 40 / 60 (the capture's 550 / 805).
- The handle turns `--border-strong` on hover and `--accent` while dragged or focused (derived: the capture is still).
- Scrollbars (`ScrollArea`, 2.4.6) are derived: no capture shows one. A 6px round `--scrollbar-thumb` thumb inside `--scrollbar-size` 10, floating over the content and shown on hover or scroll.

- Side panel (5.8.3, `features/reader/side-panel/`): U6, Page 2's right sidebar (`app-frame__notion-page-2__light__01`, `contact-card__side-panel__light__01`). `--sidebar` surface behind the same 1px `ResizableHandle`, 356 px by default (the capture's width at 1x), resizable down to 240 with the reader keeping 360; a muted 12px title ("Details") with a close button; rows of a muted `sm` U1 icon, a muted 14 label in a 96 px column and the 14 value, as "Page overview" lays them out. The reader's panel buttons sit in a toolbar row at its top right, as Page 2's header keeps its actions; the open panel's button shows pressed. The open panel and its width persist in `ui.reader.panel`.

Missing states: dark theme (`missing-reference`)

## label-pill

Labels and tags as pills. First used in Phase 12.

References:
- `screenshots/label-pill__mobile-marketing__light__01.webp` (tone only, mobile; not counted in coverage)
- `screenshots/inbox-list__default__light__01.png` (shows this surface too)
- `screenshots/inbox-list__grouped__dark__01.avif` (shows this surface too)
- `screenshots/inbox-list__hover-row__light__01.webp` (shows this surface too)
- `screenshots/inbox-list__snippets__light__01.png` (shows this surface too)
- `screenshots/reader-split__default__light__01.jpeg` (shows this surface too)
- Figma: Wikis (`fig:SMhKvO:2:28233`, U5,U19,U21); Page 1 (`fig:Ml8zBe:1:132`, U4,U5,U19,U20,U22); Page 2 (`fig:Ml8zBe:1:174`, U4,U5,U6,U19,U20,U21)

Measurements (at 1x):
- Colors: L-pill-neutral, L-pill-blue, L-pill-yellow, L-pill-pink, L-pill-green; D-pill-yellow.
- Tag palette (2.5.1, `tags.css`): one fill and text pair per hue (gray, brown, orange, yellow, green, blue, pink, red) per theme. Measured: light gray, yellow, green, blue, pink and dark yellow; the rest derived at the same lightness. A test keeps every pair at 4.5:1 or more (the contrast idea of Thunderbird's `TagUtils.isColorContrastEnough`).
- Built (2.5.2, `mail/label-pill/`): `sm` for rows (`inbox-list__default__light__01` at 1.25: 120 × 24 file px → ≈ 96 × 19, cap 11 → 12px text, padding ≈ 6–8) and `md` for the reader header (`reader-split__selected__light__01`: 140 × 26 → ≈ 112 × 21, 14px text); padding `--space-1_5`, radius `--radius-xs`. Measured in Chrome with the same text: `sm` "Erica Schneider" 101 × 20, `md` "Updates [Gmail]" 119 × 21, colors exact.
- Tokens (2.4.5): `--pill-neutral` / `--pill-neutral-text` (L-pill-neutral; dark derived), used by `Badge` `neutral`. The colored pills come in 2.5.2.
- Size (2.2.5): height ≈ 20 and padding ≈ 6 (`--space-1_5`), from `reader-split__selected__light__01.png` at 1.25; radius `--radius-xs` 3 (≈ 2–3 measured).

Tokens used: filled in 2.2.

Accepted differences:
- Light pink text `#715a67` against `#7e6874` measured: the measured pair is 4.1:1, below AA.
- Pills are 5–7px wider for the same text: Inter (decision 0012) is wider than the Segoe UI of the Windows captures. Heights are within 1px.
- The remove button (a 12px close icon, 60% until hovered or focused) and custom colors (black or white text by contrast, as Thunderbird) are derived: no capture shows them.

Missing states: none known

## views-list

Views in the sidebar. First used in Phase 12.

References:
- `screenshots/views-list__mobile-marketing__light__01.jpeg` (tone only, mobile; not counted in coverage)
- `screenshots/dropdown-menu__open__dark__01.avif` (shows this surface too)
- Figma: Homepage (`fig:SMhKvO:2:23323`, U4,U7,U16,U19,U22); Careers (`fig:SMhKvO:2:20262`, U15); Notion (`fig:92IsJ3:5001:8`, U4,U7,U19); Page 1 (`fig:Ml8zBe:1:132`, U4,U5,U19,U20,U22); Page 2 (`fig:Ml8zBe:1:174`, U4,U5,U6,U19,U20,U21)

Measurements (at 1x):
- Colors: D-raised menu (New view), D-text-subject, D-text-muted.

Tokens used: filled in 2.2.

Accepted differences: none yet.

Missing states: light theme (`missing-reference`)

## view-editor

Creating and editing a View: filters, grouping, icon, name. First used in Phase 12.

References:
- Figma: Contact Sales (`fig:SMhKvO:2:26722`, U10,U20)
- `missing-reference`: no screenshot shows this surface yet.

Measurements (at 1x):
- Colors: no reference yet; built from the shared groups (L-base, L-text-primary, D-raised, …) until captured.

Tokens used: filled in 2.2.

Accepted differences (2.4.2): select, radio and switch are derived (see settings-row); no view-editor capture yet (`missing-reference`).

Missing states: all (`missing-reference`)

## folder-tree

Nested folders and labels with expand/collapse. First used in Phase 8.

References:
- Figma: Homepage (`fig:SMhKvO:2:23323`, U4,U7,U16,U19,U22); Notion (`fig:92IsJ3:5001:8`, U4,U7,U19); Page 1 (`fig:Ml8zBe:1:132`, U4,U5,U19,U20,U22); Page 2 (`fig:Ml8zBe:1:174`, U4,U5,U6,U19,U20,U21)
- `missing-reference`: no screenshot shows this surface yet.

Measurements (at 1x):
- Colors: no reference yet; built from the shared groups (L-base, L-text-primary, D-raised, …) until captured.

Tokens used: filled in 2.2.

Accepted differences: none yet.

- Phase 4 (4.6.7): the tree shows real folders. "Local Folders" is an account root that always exists (as in Thunderbird), and imported Thunderbird folders keep their tree, with Inbox, Sent and Trash given their special icons and order. The look is Phase 3's sidebar rows unchanged; no new reference was needed.
- Phase 8 (8.8.2, 8.8.3, `features/folder-tree/`): one tree per IMAP account from its `folders` rows, in the server's order (`compareFolders`). Page 1's page tree (U4) gives the nesting: children indented one level, the caret on hover, folding remembered. New since Phase 4: a `\Noselect` level (Gmail's `[Gmail]`) is dimmed (`--text-muted`) and `aria-disabled`, and only folds; unsubscribed folders are hidden unless the account menu shows them; role icons from U1 for inbox, drafts, sent, archive, junk, trash and all-mail.
- Phase 8 (8.8.4, `sidebar/accounts-section/account-menu.tsx`): the account's **⋯** opens the 2.4 menu with **Refresh folders** and a checkbox item **Show unsubscribed folders** (`dropdown-menu__open__dark__01`); the button shows on hover and while the menu is open.

Missing states: all (`missing-reference`)

## sync-status

Sync indicator and per-account status. First used in Phase 8 (the account
status dot, 8.8.5); the full indicator in Phase 9.

References:
- Figma: Wikis (`fig:SMhKvO:2:28233`, U5,U19,U21); Enterprise (`fig:SMhKvO:2:29089`, U9,U11,U21); Page 2 (`fig:Ml8zBe:1:174`, U4,U5,U6,U19,U20,U21)
- `missing-reference`: no screenshot shows this surface yet. The 8.8.5 dot
  (`accounts-section/account-status-dot.tsx`) is derived: an 8px circle in
  the colored view-icon colors of `sidebar-item__default__light__01`
  (`--success`, `--danger`, `--warning`, `--text-muted`), at the row's end.
  **To capture:** Notion Mail's account or sync status indicator, if it has
  one, light and dark.

Measurements (at 1x):
- Colors: no reference yet; built from the shared groups (L-base, L-text-primary, D-raised, …) until captured.

Tokens used: filled in 2.2.

Accepted differences:
- Its building blocks (2.4.5) are derived: `Progress`, `Badge` (count and accent) and `Alert`. The indicator itself is checked when sync status is built (Phase 9).
- Built in 9.9.2–9.9.3 (`features/sync-status/`): the footer row is one more sidebar footer row from Page 1 (`fig:Ml8zBe:1:132`, U4: 32px row, 20px icon, 14px `--text-secondary` label, pinned at the bottom), with a 4px `Progress` under the label while syncing and the last sync time or error in a `tooltip`. The icon says the state with U1 icons (`check`, `refresh`, `warning`, `info`). The popover is a raised `--radius-md` card listing each account as a row (status icon, address, **Sync now** secondary button, then state and last sync in 12px muted), derived from the account rows of the sidebar's Accounts section; no capture shows a status popover.

- Connection state (10.3.6, `connection-state/connection-state.tsx`): one more line in each account block of the popover, built like the block's other lines (20px U1 icon, Regular 14 `--text-secondary`), toned with the sidebar view-icon colors (`--success` Live, `--warning` Offline and Reconnecting, `--danger` Needs sign-in and Can't connect), with a ghost **Retry now** or **Sign in again** button. Derived, no Figma call: it reuses this surface's existing derivation.

Missing states: all (`missing-reference`)

## junk-banner

"This message may be junk" banner with Not junk action. First used in Phase 17.

References:
- `screenshots/remote-content-banner__feature-cards__light__01.png`: Wikis' security feature cards, the banner's pattern (accent icon, bold title, muted text, inline link).
- `screenshots/remote-content-banner__card-with-pill__light__01.png`: a card with an outlined pill ("Coming Spring 2023"), the pattern for the blocked-count badge.
- Figma: Wikis (`fig:SMhKvO:2:28233`, U5,U19,U21); Enterprise (`fig:SMhKvO:2:29089`, U9,U11,U21); Page 2 (`fig:Ml8zBe:1:174`, U4,U5,U6,U19,U20,U21)

Measurements (at 1x, from the 0.48× page screenshot; see `figma-values.md` § Wikis):
- Card: fill `#f6f5f4` (warm gray, close to L-sunken), no border, radius about 8, padding about 32 at the website's scale; in the reader it shrinks to the document's 16 padding and a single row.
- Icon 16–20 in the accent above or before the title; title Inter SemiBold 14, text Regular 14 muted, link underlined.

Tokens used: filled in 2.2.

Accepted differences:
- The website cards are tall feature tiles; the banner keeps their surface, icon and type but lays them out as one row with "Show once" and a menu at the end (derived; Notion has no remote-content notice).
- Built in 5.5.5 (`features/reader/remote-content-banner/`): `--surface-sunken` fill (stone-50, within a shade of the card's #f6f5f4), duotone `lock` icon in `--danger` (U21), semibold title with the outlined count pill, muted explanation; the menu lists "Always for <sender>", "Always for @<domain>" and the blocked hosts.

Missing states: menu open, after "Show once", dark theme (`missing-reference`)

## composer-full

Full composer (tab or window). First used in Phase 13.

References:
- `screenshots/composer-full__slash-menu-schedule__light__01.png`: popup composer (From, Add recipient, Cc/Bcc, Subject), the slash menu ("Basic blocks", "Snippets" groups), the Send split button and the bottom toolbar; beside it the scheduling card (`calendar-week`).
- `screenshots/composer-full__popup__dark__01.avif`
- `screenshots/composer-toolbar__slash-menu__light__01.jpg` (shows this surface too)
- Figma: Wikis (`fig:SMhKvO:2:28233`, U5,U19,U21); Page 1 (`fig:Ml8zBe:1:132`, U4,U5,U19,U20,U22); Page 2 (`fig:Ml8zBe:1:174`, U4,U5,U6,U19,U20,U21); Components / Ecommerce Club (`fig:b8rhGY:14363:10`, U3); Catalog / Ecommerce Club (`fig:b8rhGY:14363:14`, U3)

Measurements (at 1x):
- Colors: light L-base, L-text-faint placeholders, L-accent Send; dark D-raised, D-placeholder, D-text-secondary body, D-accent Send.
- Type: body and fields use the row size, `--text-sm`; placeholders `--text-placeholder`. Font sizes not measured precisely (marketing composite, unknown scale).
- Figma: `figma-values.md` § Document body.
- Shadow (2.2.5): window ≈ 27% black near the edge, fading over ≈ 45px → `--shadow-dialog` `0 16px 48px` black 20%; dark: 1px edge.

Tokens used: filled in 2.2.

Accepted differences: none yet.

Missing states: none known

## composer-inline

Inline reply composer inside a thread. First used in Phase 14.

References:
- `screenshots/composer-inline__comment-input__light__01.png`
- `screenshots/reader-split__default__light__01.jpeg` (shows this surface too)
- Figma: Contact Sales (`fig:SMhKvO:2:26722`, U10,U20); Page 1 (`fig:Ml8zBe:1:132`, U4,U5,U19,U20,U22); Page 2 (`fig:Ml8zBe:1:174`, U4,U5,U6,U19,U20,U21)

Measurements (at 1x):
- Colors: Figma input `#ffffff`, border `rgba(0,0,0,0.1)`, placeholder `#000000` at 30%.
- Figma: `figma-values.md` § Right panel.
- Size (2.2.5): outer padding `--space-6` 24 × `--space-4` 16; box padding 16 × `--space-3` 12; radius `--radius-sm` 4 (Figma).

Tokens used: filled in 2.2.

Accepted differences: none yet.

Missing states: dark theme (`missing-reference`)

## composer-recipients

To/Cc/Bcc fields with pills and autocomplete. First used in Phase 13.

References:
- `screenshots/composer-full__popup__dark__01.avif` (shows this surface too)
- Figma: Contact Sales (`fig:SMhKvO:2:26722`, U10,U20); Page 1 (`fig:Ml8zBe:1:132`, U4,U5,U19,U20,U22); Page 2 (`fig:Ml8zBe:1:174`, U4,U5,U6,U19,U20,U21)

Measurements (at 1x):
- Colors: D-placeholder ("Add recipient"), D-text-faint (Cc/Bcc).

Tokens used: filled in 2.2.

Accepted differences: none yet.

Missing states: light theme (`missing-reference`)

## composer-toolbar

Formatting toolbar and slash-command menu. First used in Phase 13.

References:
- `screenshots/composer-toolbar__slash-menu__light__01.jpg`
- `screenshots/composer-full__popup__dark__01.avif` (shows this surface too)
- Figma: Contact Sales (`fig:SMhKvO:2:26722`, U10,U20); Page 1 (`fig:Ml8zBe:1:132`, U4,U5,U19,U20,U22); Page 2 (`fig:Ml8zBe:1:174`, U4,U5,U6,U19,U20,U21)

Measurements (at 1x):
- Colors: L-base menu, L-hover selected item, L-text-muted group labels, L-text-faint descriptions.
- Shadow (2.2.5): slash menu ≈ 11% black under the edge, fading over ≈ 40px → `--shadow-popover` `0 8px 32px` black 12%.

Tokens used: filled in 2.2.

- `IconButton` (2.5.5, `mail/icon-button/`): toolbars use the same 28px ghost icon buttons with tooltips (see `row-hover-actions`).

Accepted differences (2.4.1, primary button): Send is 28 tall with a 4px radius; the marketing capture's scale is unknown, so only its proportions (87 × 28, tight corners) were compared. Hover (`--accent-hover`), focus ring and the danger variant are derived (`missing-reference`).

Missing states: none known

## composer-attachments

Attachment area in the composer. First used in Phase 13.

References:
- Figma: Contact Sales (`fig:SMhKvO:2:26722`, U10,U20); Page 1 (`fig:Ml8zBe:1:132`, U4,U5,U19,U20,U22); Page 2 (`fig:Ml8zBe:1:174`, U4,U5,U6,U19,U20,U21)
- `missing-reference`: no screenshot shows this surface yet.

Measurements (at 1x):
- Colors: no reference yet; built from the shared groups (L-base, L-text-primary, D-raised, …) until captured.

Tokens used: filled in 2.2.

Accepted differences: none yet.

Missing states: all (`missing-reference`)

## send-button-menu

Send button with the schedule and undo menu. First used in Phase 14.

References:
- `screenshots/composer-full__popup__dark__01.avif` (shows this surface too)
- `screenshots/composer-toolbar__slash-menu__light__01.jpg` (shows this surface too)
- Figma: Components / Ecommerce Club (`fig:b8rhGY:14363:10`, U3); Catalog / Ecommerce Club (`fig:b8rhGY:14363:14`, U3)

Measurements (at 1x):
- Colors: L-accent / D-accent button with white text.

Tokens used: filled in 2.2.

Accepted differences: none yet.

Missing states: none known

## snippets-picker

Templates and snippets picker. First used in Phase 14.

References:
- `screenshots/composer-toolbar__slash-menu__light__01.jpg` (shows this surface too)
- Figma: Homepage (`fig:SMhKvO:2:23323`, U4,U7,U16,U19,U22); Personal Use (`fig:SMhKvO:2:24934`, U7,U16,U22)

Measurements (at 1x):
- Colors: L-base menu, L-hover, L-text-muted, L-text-faint.

Tokens used: filled in 2.2.

Accepted differences: none yet.

Missing states: dark theme (`missing-reference`)

## signature-editor

Signature settings. First used in Phase 14.

References:
- Figma: Contact Sales (`fig:SMhKvO:2:26722`, U10,U20)
- `missing-reference`: no screenshot shows this surface yet.

Measurements (at 1x):
- Colors: no reference yet; built from the shared groups (L-base, L-text-primary, D-raised, …) until captured.

Tokens used: filled in 2.2.

Accepted differences: none yet.

Missing states: all (`missing-reference`)

## search-bar

Search input with operator chips. First used in Phase 15.

References:
- Figma: Contact Sales (`fig:SMhKvO:2:26722`, U10,U20); Page 1 (`fig:Ml8zBe:1:132`, U4,U5,U19,U20,U22); Page 2 (`fig:Ml8zBe:1:174`, U4,U5,U6,U19,U20,U21)
- `missing-reference`: no screenshot shows this surface yet.

Measurements (at 1x):
- Colors: no reference yet; built from the shared groups (L-base, L-text-primary, D-raised, …) until captured.

Tokens used: filled in 2.2.

Accepted differences (2.4.2): the search field uses the shared input look until Phase 15 builds the search bar with operator chips; no search-bar capture yet (`missing-reference`).

Missing states: all (`missing-reference`)

## search-results

Search results list and empty results. First used in Phase 15.

References:
- Figma: Careers (`fig:SMhKvO:2:20262`, U15); Guides (`fig:SMhKvO:2:21723`, U14); Components / Notion Club (`fig:b8rhGY:14363:9`, U2); Components / Office Club (`fig:b8rhGY:14363:8`, U2); Catalog / Notion Club (`fig:b8rhGY:14363:13`, U2); Catalog / Office Club (`fig:b8rhGY:14363:12`, U2)
- `missing-reference`: no screenshot shows this surface yet.

Measurements (at 1x):
- Colors: no reference yet; built from the shared groups (L-base, L-text-primary, D-raised, …) until captured.

Tokens used: filled in 2.2.

Accepted differences: none yet.

Missing states: all (`missing-reference`)

## quick-filters

Filter chips above the list. First used in Phase 15.

References:
- Figma: Contact Sales (`fig:SMhKvO:2:26722`, U10,U20); Page 1 (`fig:Ml8zBe:1:132`, U4,U5,U19,U20,U22); Page 2 (`fig:Ml8zBe:1:174`, U4,U5,U6,U19,U20,U21)
- `missing-reference`: no screenshot shows this surface yet.

Measurements (at 1x):
- Colors: no reference yet; built from the shared groups (L-base, L-text-primary, D-raised, …) until captured.

Tokens used: filled in 2.2.

Accepted differences: none yet.

Missing states: all (`missing-reference`)

## rule-editor

Filter and rule editor. First used in Phase 16.

References:
- Figma: Contact Sales (`fig:SMhKvO:2:26722`, U10,U20)
- `missing-reference`: no screenshot shows this surface yet.

Measurements (at 1x):
- Colors: no reference yet; built from the shared groups (L-base, L-text-primary, D-raised, …) until captured.

Tokens used: filled in 2.2.

Accepted differences: none yet.

Missing states: all (`missing-reference`)

## auto-label-setup

Notion Mail's auto-label setup (shape reference for rules and AI labels). First used in Phase 16.

References:
- Figma: Pricing (`fig:SMhKvO:2:27245`, U8,U9); Notion Ai (`fig:SMhKvO:2:29943`, U8); Connection (`fig:SMhKvO:2:23892`, U12); Make Integration (`fig:SMhKvO:2:27003`, U12)
- `missing-reference`: no screenshot shows this surface yet.

Measurements (at 1x):
- Colors: no reference yet; built from the shared groups (L-base, L-text-primary, D-raised, …) until captured.

Tokens used: filled in 2.2.

Accepted differences: none yet.

Missing states: all (`missing-reference`)

## onboarding-welcome

First-run welcome screen. First used in Phase 6.

References:
- `screenshots/onboarding-welcome__sign-in__light__01.webp`
- Figma: Homepage (`fig:SMhKvO:2:23323`, U4,U7,U16,U19,U22); Sign Up (`fig:SMhKvO:2:26960`, U7); Personal Use (`fig:SMhKvO:2:24934`, U7,U16,U22); Notion (`fig:92IsJ3:5001:8`, U4,U7,U19); Components / Notion Wallpapers (`fig:b8rhGY:14366:8`, U17); Components / Notion Club (`fig:b8rhGY:14363:9`, U2); …

Measurements (at 1x):
- Colors: L-base, L-text-primary heading (`#000000`), L-text-faint subtitle (`#afafad`), L-accent button.
- Column ≈ 165 wide at ≈ 0.5 in the capture: `--onboarding-width` 330 (6.6.3).

Tokens used: `--surface-base` page, `--onboarding-width` column, `text-xl` bold `--text-primary` heading over a `text-xl` semibold `--text-faint` subtitle, `primary` and `secondary` buttons full width 10 apart, `text-xs` `--text-faint` notice, `--illustration-sm` drawing.

Accepted differences (6.6.3, `features/account-setup/welcome/welcome-screen.tsx`, `setup-column.tsx`):
- The Office Club "growing" drawing (U2 `first-run`, 160 wide) replaces Notion's paper-plane mark: the logo is Notion's.
- No "Continue with …" provider buttons until OAuth (Phase 7.5.1); the two choices are "Add email account" (accent, as "Continue") and "Use local folders only" (the bordered provider-button style).
- No email field on the welcome itself: it is the next screen (`account-connect`), as in Thunderbird's Account Hub.
- Buttons stay at the design system's 32 (`md`) where the capture's are ≈ 36.
- The column sits in the middle of the window (the capture has it in the upper half under a top bar we don't have).

Missing states: dark theme (`missing-reference`): built from the dark tokens.

## account-connect

Add/connect account flow screens. First used in Phase 6.

References:
- `screenshots/onboarding-welcome__sign-in__light__01.webp` (shows this surface too)
- Figma: Homepage (`fig:SMhKvO:2:23323`, U4,U7,U16,U19,U22); Sign Up (`fig:SMhKvO:2:26960`, U7); Contact Sales (`fig:SMhKvO:2:26722`, U10,U20); Personal Use (`fig:SMhKvO:2:24934`, U7,U16,U22); Connection (`fig:SMhKvO:2:23892`, U12); Make Integration (`fig:SMhKvO:2:27003`, U12); …

Measurements (at 1x):
- Colors: provider buttons L-base (`#fffdfc`) with L-divider border, L-text-secondary label.
- Contact Sales (`figma-export/contact-sales-page.png`, 993 px for the 1440 page): form column 303 → `--form-width` 440; labels ≈ 11 file px above 34 px fields; card on a warm gray with hairline dividers.

Tokens used: `--onboarding-width` (sign-in column) and `--form-width` (Contact Sales column); `text-xl` bold heading over a `text-xl` semibold `--text-faint` subtitle; `Label` (`text-xs` `--text-muted`) above 32 px `Input`s and `Select`s; `text-xs` `--text-faint` helper text; the card is `--surface-sunken`, `--radius-md`, `--border-subtle` dividers; security as `Badge` pills, "Not encrypted" as the new `danger` pill (`--tag-red` / `--tag-red-text`); errors as the danger `Alert`; skeleton blocks on `--surface-selected-nav` inside the card.

Accepted differences (6.6.4–6.6.8, `features/account-setup/`):
- References used: the sign-in screen for the email, password and success steps (one 330 column, full-width accent button); the Contact Sales page for the looking-up, found and manual screens (440 column, left-aligned buttons, the check-marked card).
- No legal notice line, since nothing is sent to us.
- (7.5.1b, `config-found/provider-button.tsx`) "Sign in with Google / Microsoft" is the capture's outlined provider button (secondary, full width, icon at the left, label centred), shown on the found card instead of Continue. It lives there, not on the welcome screen: the provider is known only once the address is looked up (Thunderbird's Account Hub also asks for the address first). The capture's Google and Microsoft marks aren't in the library (Notion Icons only). Accepted difference: the owner supplied the official marks (`design/references/brand/`, reference only, never shipped) and chose them redrawn in the library's line style, one colour following the text like every other icon: derived icons `provider-google` (an open arc with its bar) and `provider-microsoft` (four outlined tiles), recipes in `tools/design-refs/icon-recipes.mjs`. Release risk (Phase 32): Google's sign-in branding guidelines and its OAuth verification may ask for the official multicolour G; revisit there.
- The heading/subtitle pair stays at `text-xl` (24) where the capture's is ≈ 24–25; the address on the success screen may wrap.
- The Contact Sales page puts the card and the form side by side; the add-account flow shows one at a time in a single column, since each step has one of them.
- Hostname and Port share a row (port 96 wide), and Security and Authentication share a row, as First and Last name do in the reference.
- The looking-up state shows the card's shape as still skeleton blocks and a status line instead of a progress bar (no measurable progress; no pulse, `loading-state`).
- "Couldn't find settings" uses the shared `ErrorState` (U2 `sync-error`, inline size) before the manual form.
- Every step after the email has a ghost "Back" button above the heading (`previousStep`); the references have none (they are single pages).
- The certificate prompt is the design system's dialog (no capture: `dialog` is `missing-reference`).

Missing states: dark theme (`missing-reference`): built from the dark tokens, checked in the 6.6.10 screenshots (`learn/phase-06/src/images/*-dark.png`).

## oauth-waiting

"Continue in your browser" waiting state. First used in Phase 7.

References:
- Figma: Homepage (`fig:SMhKvO:2:23323`, U4,U7,U16,U19,U22); Sign Up (`fig:SMhKvO:2:26960`, U7); Personal Use (`fig:SMhKvO:2:24934`, U7,U16,U22); Notion (`fig:92IsJ3:5001:8`, U4,U7,U19)
- `missing-reference`: no screenshot shows this surface yet.

Measurements (at 1x):
- Colors: no reference yet; built from the shared groups (L-base, L-text-primary, D-raised, …) until captured.

Tokens used: filled in 2.2.

Accepted differences (7.5.1b, `oauth-waiting/oauth-waiting.tsx`):
- Built from the sign-in capture's column (drawing, 24px heading over a faint subtitle, full-width buttons 10px apart); the drawing is U2 `browser-sign-in` (Office Club *on-the-laptop*).
- "Open the browser again" is a secondary button, disabled for the core's 3 s cooldown; Cancel is ghost. Errors are the danger `Alert` of the password step.
- No progress indicator while waiting (nothing measurable, no pulse: `loading-state`); "Checking the sign-in…" replaces the subtitle once the browser came back.

Missing states: all (`missing-reference`)

## settings-modal

Settings layout: navigation and content area. First used in Phase 3.

References:
- Figma: Enterprise (`fig:SMhKvO:2:29089`, U9,U11,U21); Pricing (`fig:SMhKvO:2:27245`, U8,U9)
- `missing-reference`: no screenshot shows this surface yet.

Measurements (at 1x):
- Colors: no reference yet; built from the shared groups (L-base, L-text-primary, D-raised, …) until captured.

Tokens used: filled in 2.2.

Accepted differences:
- The 2.4.3 dialog and side panel and the 2.4.6 tabs are its building blocks; the layout itself is checked when settings are built (Phase 3).

Missing states: all (`missing-reference`)
- Settings tab (3.7.1, `features/settings/`): a tab, not a modal. The page list is the sidebar (`--sidebar-width`, `--sidebar` fill, 1px `--border-subtle` edge, rows as `sidebar-item`: 30 tall, 20px Notion icon 12 from a 14px / 542 label, selected `--surface-selected-nav`); the page is a Notion document (U5): column `--document-width` 640 (Figma Page 2), top padding 80, title `text-2xl` bold, then the page's rows. Pages filled later show the empty state with "first-run" and the phase that fills them. All derived (`missing-reference`).
- Accounts page (6.7.3, `features/account-settings/`): the list of mail accounts as rows with **Edit**, or one account: a ghost "All accounts" back button, the address as a 20px semibold title, Thunderbird's four account pages as `tabs.tsx` segmented tabs (Server, Identity, Outgoing server, Copies & folders), each a run of 16px semibold sections over settings rows, 24 apart; then "Password and removal". Derived (`missing-reference`); screenshots `learn/phase-06/src/images/account-settings*.png`.

## settings-row

One setting: label, description, control. First used in Phase 6.

References:
- `screenshots/onboarding-welcome__sign-in__light__01.webp` (shows this surface too)
- Figma: Enterprise (`fig:SMhKvO:2:29089`, U9,U11,U21); Pricing (`fig:SMhKvO:2:27245`, U8,U9); Contact Sales (`fig:SMhKvO:2:26722`, U10,U20)

Measurements (at 1x):
- Colors: input L-base with L-divider border, label and helper L-text-faint.

Tokens used: filled in 2.2.

Accepted differences (2.4.2, form controls): checkbox matches the Figma Page 1 checkbox exactly (18 × 18, radius 4, 1px ink border, checked `#2eaadc`) except the check glyph, which is the hand-drawn Notion Icons `check` instead of Figma's vector tick. Inputs match the Figma comment input (radius 4, 1px border at 10% black, 14px text) at the buttons' 32px height, as in the sign-in form; the placeholder uses `--text-placeholder` (`#a9a8a6`) where Figma's 30% black gives ≈ `#b3b3b3`. Radio, switch and the select menu are derived (`missing-reference`): radio from the checkbox, switch on the accent, the select menu from the dropdown and slash-menu references.

Accepted differences (3.7.2–3.7.3, `features/settings/settings-page/settings-row.tsx`, `appearance/`):
- No capture shows a settings screen (`missing-reference`). Rows follow the Contact Sales form (U10): a 14px `--text-primary` label over a 12px `--text-muted` description, the control on the right, a `--divider` line between rows, in the 640 document column (U5).
- Appearance choices are the segmented control (`ToggleGroup`, `sm`), the list header's and tab bar's style, rather than radio buttons or a select: three or four short choices fit on one line.

Missing states: dark theme (`missing-reference`)
- Account settings (6.7.3): text fields and selects 224 wide (`w-56`) on the right of their row, a field's error under it in 12px `--danger`; switches and selects save as they change, server and identity rows save with a primary **Save** (and a ghost **Undo changes**) at the section's end; folder pickers show the folder in a disabled select until Phase 8.8.6. The row's last divider is dropped per group, so a section ends without a line.

Accepted differences (7.5.2–7.5.3, `account-settings/server-page/sign-in-section.tsx`):
- A "Sign-in" section on the server page: "Browser sign-in / Sign in again", "Test connection" and "App password / Use an app password instead", each a settings row with a secondary button, as "Change password"; a failed test is the danger text line under its row.

Accepted differences (9.8.4, `account-settings/offline-page/`):
- The Offline page is `am-offline.xhtml`'s groups as two U5 document sections, "Offline use" and "Disk space": a 16px semibold title over settings rows (a switch for keeping messages on this computer, selects for the age and size limits), each with a 12px muted helper line, as the Contact Sales form (U10). Derived: no capture shows an offline or storage settings page.

## notifications-desktop

Desktop notification content (OS-styled; text and layout only). First used in Phase 10.

References:
- `screenshots/remote-content-banner__feature-cards__light__01.png`: Wikis' security feature cards, the banner's pattern (accent icon, bold title, muted text, inline link).
- `screenshots/remote-content-banner__card-with-pill__light__01.png`: a card with an outlined pill ("Coming Spring 2023"), the pattern for the blocked-count badge.
- Figma: Wikis (`fig:SMhKvO:2:28233`, U5,U19,U21); Enterprise (`fig:SMhKvO:2:29089`, U9,U11,U21); Page 2 (`fig:Ml8zBe:1:174`, U4,U5,U6,U19,U20,U21)

Measurements (at 1x, from the 0.48× page screenshot; see `figma-values.md` § Wikis):
- Card: fill `#f6f5f4` (warm gray, close to L-sunken), no border, radius about 8, padding about 32 at the website's scale; in the reader it shrinks to the document's 16 padding and a single row.
- Icon 16–20 in the accent above or before the title; title Inter SemiBold 14, text Regular 14 muted, link underlined.

Tokens used: filled in 2.2.

Accepted differences:
- The website cards are tall feature tiles; the banner keeps their surface, icon and type but lays them out as one row with "Show once" and a menu at the end (derived; Notion has no remote-content notice).
- Built in 5.5.5 (`features/reader/remote-content-banner/`): `--surface-sunken` fill (stone-50, within a shade of the card's #f6f5f4), duotone `lock` icon in `--danger` (U21), semibold title with the outlined count pill, muted explanation; the menu lists "Always for <sender>", "Always for @<domain>" and the blocked hosts.

- Built in 10.4.4 (`crates/mrv-core/src/notify/notice_text.rs`): the OS draws the bubble, so only words and order are ours, from Thunderbird's `_getAlertTitle`/`_getAlertBody`: title "Work: 1 new message", then "subject from sender", a blank line and the preview cut after 40 characters with "…"; the app icon `mail-unread`, category `email.arrived` (decision 0031). The banner notes above are this surface's in-app cousin, not the notification.

- Settings (10.4.7, `features/settings/notifications/`): built like the Privacy page, a heading and one explanatory line over `settings-row` rows with a `Switch` each, then an Accounts list with "Notify for this account".

Missing states: menu open, after "Show once", dark theme (`missing-reference`)

## import-wizard

Import flows (mailbox import, Thunderbird profile import). First used in Phase 4.

References:
- Figma: Switch from Evernote (`fig:SMhKvO:2:20909`, U13): **read** 2026-12-14; values in `figma-values.md`.
- `missing-reference`: no screenshot shows this surface yet.

Measurements (at 1x):
- Option cards from the "Pricing, side-by-side" cards (`2:21104`): 1px 10% edge, radius 6, padding 16, icon above a bold title and a description. Two columns.
- Heading with a short muted line under it, from "Import from Evernote, instantly" (`2:21042`).
- The page leads with a Club drawing above the heading; the running import does the same.

Tokens used (4.7.5, `features/import/`): the `Card` primitive's classes (`rounded-md` 6, `border-border-subtle`, `bg-surface-raised`, padding 16) per source card, `border-check` on the chosen one; the dialog at `--command-palette-width`; `Progress`; drawing `importing` (Office Club "project-development") at `--illustration-md`.

Accepted differences:
- The card is one surface (`--surface-raised`), not Evernote's white header over a warm body: the warm `#f9f5f1` belongs to the marketing page, not the app's palette.
- Title 14 semibold and description 12 muted instead of 24 bold and 16: four cards fit in a dialog, not two on a page.
- A U1 icon in place of the product logo, and a radio in the corner so the choice reads as one of four.

Missing states: a screenshot of any real import flow (`missing-reference`).

## integrations-list

Plugins and integrations list and connect flow. First used in Phase 34.

References:
- Figma: Connection (`fig:SMhKvO:2:23892`, U12); Make Integration (`fig:SMhKvO:2:27003`, U12)
- `missing-reference`: no screenshot shows this surface yet.

Measurements (at 1x):
- Colors: no reference yet; built from the shared groups (L-base, L-text-primary, D-raised, …) until captured.

Tokens used: filled in 2.2.

Accepted differences: none yet.

Missing states: all (`missing-reference`)

## security-indicator

Lock/seal badges and detail popover in the message header and composer. First used in Phase 25.

References:
- Figma: Enterprise (`fig:SMhKvO:2:29089`, U9,U11,U21); Page 2 (`fig:Ml8zBe:1:174`, U4,U5,U6,U19,U20,U21)
- `missing-reference`: no screenshot shows this surface yet.

Measurements (at 1x):
- Colors: no reference yet; built from the shared groups (L-base, L-text-primary, D-raised, …) until captured.
- Figma: `figma-values.md` § Right panel.

Tokens used: filled in 2.2.

Accepted differences: none yet.

Missing states: all (`missing-reference`)

## key-manager

OpenPGP keys, collected keys and S/MIME certificates manager. First used in Phase 25.

References:
- Figma: Enterprise (`fig:SMhKvO:2:29089`, U9,U11,U21); Pricing (`fig:SMhKvO:2:27245`, U8,U9)
- `missing-reference`: no screenshot shows this surface yet.

Measurements (at 1x):
- Colors: no reference yet; built from the shared groups (L-base, L-text-primary, D-raised, …) until captured.

Tokens used: filled in 2.2.

Accepted differences: none yet.

Missing states: all (`missing-reference`)

## key-assistant

Composer helper that resolves missing recipient keys. First used in Phase 25.

References:
- Figma: Enterprise (`fig:SMhKvO:2:29089`, U9,U11,U21)
- `missing-reference`: no screenshot shows this surface yet.

Measurements (at 1x):
- Colors: no reference yet; built from the shared groups (L-base, L-text-primary, D-raised, …) until captured.

Tokens used: filled in 2.2.

Accepted differences: none yet.

Missing states: all (`missing-reference`)

## contact-card

Contact hover card and detail view. First used in Phase 22.

References:
- `screenshots/contact-card__side-panel__light__01.png`
- `screenshots/app-frame__notion-page-2__light__01.png` (shows this surface too)
- Figma: Page 2 (`fig:Ml8zBe:1:174`, U4,U5,U6,U19,U20,U21)

Measurements (at 1x):
- Colors: Figma panel `#f6f6f6`, labels `#7c7c7c`, values `#000000`, comments `#5b5b5b`.
- Figma: `figma-values.md` § Right panel.
- Side panel (2.4.3, `sheet.tsx`): `--side-panel-width` 356, `--surface-sunken`, 1px `--border-subtle` on the inner edge, padding 16 / 24, sections 32 apart. Overlay on `contact-card__side-panel__light__01`: the left edge and border column match (0px gap; border 226 vs 227).
- Type check (2.2.4 / 2.6.2): the Design Preview's Type section rebuilds the panel's first block from tokens (`TypeSpecimen`). Compared with this crop at 1x in Chrome: the five rows start at y 59, 96, 133, 170, 207 (ref 59, 96, 132, 170, 207); title, label and value columns at x 17, 41, 179 (ref 17, 41, 179); "Created by" spans 41–112 in both. Sizes 12/568 and 14/500 with Figma's auto line height (`--leading-auto`) match within 1px. Colors differ: the Figma page uses `#7c7c7c` / `#000000`, the app uses the Notion Mail roles.
- Size (2.2.5): sections `--space-8` 32 apart; property rows `--space-5` 20 apart; columns `--space-2_5` 10 apart; comment padding `--space-4` 16; side padding 16 and `--space-6` 24 (Figma); border `--border-width` 1px.

Tokens used: filled in 2.2.

Accepted differences:
- Fill `#f6f6f4` (`--surface-sunken`, the Notion Mail sidebar stone) against Figma's neutral `#f6f6f6`: one fill for both side surfaces.
- The sheet adds a backdrop and a close button; the reference panel is docked. A docked panel is built with `contact-card` in Phase 22.
- Panel content (page properties, comments) differs from the preview's demo text.

Missing states: dark theme (`missing-reference`)

## contacts-list

Contacts tab list. First used in Phase 22.

References:
- Figma: Careers (`fig:SMhKvO:2:20262`, U15); Components / Notion Club (`fig:b8rhGY:14363:9`, U2); Components / Office Club (`fig:b8rhGY:14363:8`, U2); Catalog / Notion Club (`fig:b8rhGY:14363:13`, U2); Catalog / Office Club (`fig:b8rhGY:14363:12`, U2)
- `missing-reference`: no screenshot shows this surface yet.

Measurements (at 1x):
- Colors: no reference yet; built from the shared groups (L-base, L-text-primary, D-raised, …) until captured.

Tokens used: filled in 2.2.

Accepted differences: none yet.

Missing states: all (`missing-reference`)

## invite-card

Calendar invitation card in a message. First used in Phase 23.

References:
- Figma: Homepage (`fig:SMhKvO:2:23323`, U4,U7,U16,U19,U22); Personal Use (`fig:SMhKvO:2:24934`, U7,U16,U22); Page 1 (`fig:Ml8zBe:1:132`, U4,U5,U19,U20,U22); Page 2 (`fig:Ml8zBe:1:174`, U4,U5,U6,U19,U20,U21)
- `missing-reference`: no screenshot shows this surface yet.

Measurements (at 1x):
- Colors: no reference yet; built from the shared groups (L-base, L-text-primary, D-raised, …) until captured.

Tokens used: filled in 2.2.

Accepted differences: none yet.

Missing states: all (`missing-reference`)

## calendar-week

Calendar week view (Notion Calendar references). First used in Phase 24.

References:
- `screenshots/composer-toolbar__slash-menu__light__01.jpg` (shows this surface too)
- Figma: Homepage (`fig:SMhKvO:2:23323`, U4,U7,U16,U19,U22); Personal Use (`fig:SMhKvO:2:24934`, U7,U16,U22); Page 1 (`fig:Ml8zBe:1:132`, U4,U5,U19,U20,U22); Components / Notion Wallpapers (`fig:b8rhGY:14366:8`, U17); Catalog / Notion Wallpapers (`fig:b8rhGY:14366:74`, U17)

Measurements (at 1x):
- Colors: L-base, L-accent availability blocks, L-text-muted hours.

Tokens used: filled in 2.2.

Accepted differences: none yet.

Missing states: dark theme (`missing-reference`)

## calendar-month

Calendar month grid. First used in Phase 24.

References:
- Figma: Homepage (`fig:SMhKvO:2:23323`, U4,U7,U16,U19,U22); Personal Use (`fig:SMhKvO:2:24934`, U7,U16,U22); Page 1 (`fig:Ml8zBe:1:132`, U4,U5,U19,U20,U22)
- `missing-reference`: no screenshot shows this surface yet.

Measurements (at 1x):
- Colors: no reference yet; built from the shared groups (L-base, L-text-primary, D-raised, …) until captured.

Tokens used: filled in 2.2.

Accepted differences: none yet.

Missing states: all (`missing-reference`)

## calendar-event-editor

Event editor. First used in Phase 24.

References:
- Figma: Homepage (`fig:SMhKvO:2:23323`, U4,U7,U16,U19,U22); Contact Sales (`fig:SMhKvO:2:26722`, U10,U20); Personal Use (`fig:SMhKvO:2:24934`, U7,U16,U22); Page 1 (`fig:Ml8zBe:1:132`, U4,U5,U19,U20,U22)
- `missing-reference`: no screenshot shows this surface yet.

Measurements (at 1x):
- Colors: no reference yet; built from the shared groups (L-base, L-text-primary, D-raised, …) until captured.

Tokens used: filled in 2.2.

Accepted differences: none yet.

Missing states: all (`missing-reference`)

## ai-summary

Summary block on a thread. First used in Phase 36.

References:
- `screenshots/app-frame__annotated__light__01.jpg` (shows this surface too)
- Figma: Pricing (`fig:SMhKvO:2:27245`, U8,U9); Notion Ai (`fig:SMhKvO:2:29943`, U8); Page 2 (`fig:Ml8zBe:1:174`, U4,U5,U6,U19,U20,U21); Components / Notion Club (`fig:b8rhGY:14363:9`, U2); Components / Office Club (`fig:b8rhGY:14363:8`, U2); Catalog / Notion Club (`fig:b8rhGY:14363:13`, U2); …

Measurements (at 1x):
- Colors: hover card shown under yellow annotation only; no reliable colors.
- Figma: `figma-values.md` § Right panel.

Tokens used: filled in 2.2.

Accepted differences: none yet.

Missing states: dark theme (`missing-reference`)

## ai-digest

Daily digest view/tab. First used in Phase 36.

References:
- Figma: Pricing (`fig:SMhKvO:2:27245`, U8,U9); Notion Ai (`fig:SMhKvO:2:29943`, U8); Components / Notion Club (`fig:b8rhGY:14363:9`, U2); Components / Office Club (`fig:b8rhGY:14363:8`, U2); Catalog / Notion Club (`fig:b8rhGY:14363:13`, U2); Catalog / Office Club (`fig:b8rhGY:14363:12`, U2)
- `missing-reference`: no screenshot shows this surface yet.

Measurements (at 1x):
- Colors: no reference yet; built from the shared groups (L-base, L-text-primary, D-raised, …) until captured.

Tokens used: filled in 2.2.

Accepted differences: none yet.

Missing states: all (`missing-reference`)

## ai-compose

AI writing menu and inline suggestions in the composer. First used in Phase 37.

References:
- Figma: Pricing (`fig:SMhKvO:2:27245`, U8,U9); Notion Ai (`fig:SMhKvO:2:29943`, U8)
- `missing-reference`: no screenshot shows this surface yet.

Measurements (at 1x):
- Colors: no reference yet; built from the shared groups (L-base, L-text-primary, D-raised, …) until captured.

Tokens used: filled in 2.2.

Accepted differences: none yet.

Missing states: all (`missing-reference`)

## ai-chat

Chat panel. First used in Phase 39.

References:
- Figma: Pricing (`fig:SMhKvO:2:27245`, U8,U9); Notion Ai (`fig:SMhKvO:2:29943`, U8); Components / Notion Club (`fig:b8rhGY:14363:9`, U2); Components / Office Club (`fig:b8rhGY:14363:8`, U2); Catalog / Notion Club (`fig:b8rhGY:14363:13`, U2); Catalog / Office Club (`fig:b8rhGY:14363:12`, U2)
- `missing-reference`: no screenshot shows this surface yet.

Measurements (at 1x):
- Colors: no reference yet; built from the shared groups (L-base, L-text-primary, D-raised, …) until captured.

Tokens used: filled in 2.2.

Accepted differences: none yet.

Missing states: all (`missing-reference`)

## ai-settings

AI and privacy settings. First used in Phase 35.

References:
- Figma: Enterprise (`fig:SMhKvO:2:29089`, U9,U11,U21); Pricing (`fig:SMhKvO:2:27245`, U8,U9); Notion Ai (`fig:SMhKvO:2:29943`, U8)
- `missing-reference`: no screenshot shows this surface yet.

Measurements (at 1x):
- Colors: no reference yet; built from the shared groups (L-base, L-text-primary, D-raised, …) until captured.

Tokens used: filled in 2.2.

Accepted differences: none yet.

Missing states: all (`missing-reference`)
