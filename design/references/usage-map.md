# Reference usage map

This file says which references to use when building each part of mrvmail. The
library (`figma-links.md` plus `screenshots/`) holds far more than Notion Mail:
Notion app pages, Notion-inspired documents, the Notion website, icon sets,
illustration sets and wallpapers. Most of it can be reused somewhere in the app.

**Agents must check this map before building any UI.** Each row lists:

- the surfaces it serves (IDs from `plan/foundations/12-design-surfaces.md`;
  `*` means every surface),
- the library entries to pull from (labels exactly as in `figma-links.md`),
- what to take from them.

Run `python3 .claude/skills/mrvmail/scripts/design.py refs <phase>` to get the
rows for a phase, and `design.py find <words>` to search everything.

When you add references, add or extend rows here. A reference with no row is a
reference nobody will use.

| # | Surfaces | Library entries | What to take |
|---|---|---|---|
| U1 | `*` (every icon in the app) | Components / Notion Icons; Catalog / Notion Icons; Thumbnail / Notion Icons; Full packs / Notion Icons (only if the full pack is licensed) | **The only icon source.** Use the **regular** style for UI chrome (sidebar, toolbars, menus, buttons) and the **duotone** style for empty states, onboarding, feature highlights and settings section headers. Keep the stroke weight, corner style and grid. If an icon is missing, draw it in the same style and note "derived from <icon>". |
| U2 | `empty-state`, `error-state`, `loading-state`, `onboarding-welcome`, `search-results`, `contacts-list`, `ai-summary`, `ai-chat`, `ai-digest` | Components / Notion Club; Catalog / Notion Club; Components / Office Club; Catalog / Office Club; Full packs / Notion Club; Full packs / Office Club (full packs only if licensed) | **Illustrations for every empty, error, success and first-run state.** People and ideas come from Notion Club; work, meetings and productivity from Office Club. Regular or duotone, matching the icon style on that screen. Never use a blank empty state or a generic stock illustration. |
| U3 | `empty-state`, `toast`, `send-button-menu`, `composer-full` | Components / Ecommerce Club; Catalog / Ecommerce Club; Full packs / Ecommerce Club (only if licensed) | Delivery, package and shipping scenes for "sent", "scheduled", "outbox empty" and "delivery receipt"; payment scenes for receipts and invoices. |
| U4 | `app-frame`, `sidebar`, `sidebar-section`, `sidebar-item`, `views-list`, `folder-tree`, `settings-modal` | Page 1; Page 2; Notion; Homepage | The workspace sidebar: width, row height, indentation, hover and selected fills, section headers, the page-tree expand caret, the footer. Product screenshots inside the website pages show the real Notion app chrome. |
| U5 | `thread-view`, `message-card`, `message-header`, `reader-split`, `composer-full`, `label-pill`, `settings-modal` | Page 1; Page 2; Wikis | The document layout: title size and weight, a properties block (use it for From, To, Date and labels), body width and line height, checklists, block spacing and dividers. |
| U6 | `contact-card`, `ai-summary`, `security-indicator`, `message-header`, `invite-card` | Page 2 | The **right sidebar** (page details, sharing, comments) becomes the reader side panel: contact details, thread summary, security details, invitation details. |
| U7 | `onboarding-welcome`, `account-connect`, `oauth-waiting` | Sign Up; Homepage; Personal Use; Notion | The sign-up provider buttons (Google, Apple, work email, SSO) become "Sign in with Google / Microsoft / other". The hero layout and type scale set the welcome screen. Personal Use gives the feature tour cards. |
| U8 | `ai-summary`, `ai-compose`, `ai-chat`, `ai-settings`, `ai-digest`, `auto-label-setup` | Notion Ai; Pricing | AI feature presentation: the summarize, write and brainstorm sections, the AI add-on card, and how the sparkle and accent treatment is applied. |
| U9 | `settings-modal`, `settings-row`, `ai-settings`, `key-manager` | Pricing; Enterprise | Plan cards and comparison tables become option cards (AI provider choice, sync modes) and comparison grids. Enterprise security sections become the Privacy and Security settings pages. |
| U10 | `account-connect`, `rule-editor`, `view-editor`, `calendar-event-editor`, `signature-editor`, `settings-row` | Contact Sales | Form styling: field labels, inputs, selects, helper text, two-column form layout, the submit area. |
| U11 | `security-indicator`, `key-manager`, `key-assistant`, `settings-modal` | Enterprise | Security language and visuals: lock and shield treatments, control lists, trust badges. |
| U12 | `integrations-list`, `account-connect`, `auto-label-setup` | Connection; Make Integration | Integration cards, connection flow steps, logo grids. Use them for plugins (Phase 34) and the account-provider picker. |
| U13 | `import-wizard` | Switch from Evernote | A migration story: comparison, steps, "bring your data". Use it for the Thunderbird import (Phase 29) and mailbox import (Phase 4). |
| U14 | `keyboard-shortcuts-sheet`, `search-results`, `command-palette` | Guides | Article and help lists, category navigation, search-result cards. |
| U15 | `contacts-list`, `search-results`, `date-group-header`, `views-list` | Careers | Lists grouped by department and location become grouped lists (contacts by group, results by folder, date groups). |
| U16 | `snippets-picker`, `onboarding-welcome` | Personal Use; Homepage | Template galleries become the templates and snippets picker, and first-run suggestions. |
| U17 | `onboarding-welcome`, `calendar-week`, `empty-state` | Components / Notion Wallpapers; Catalog / Notion Wallpapers | Backgrounds for onboarding and big empty canvases (an empty calendar week). Use them sparingly, never behind dense UI. |
| U19 | `dropdown-menu`, `context-menu`, `tooltip`, `dialog`, `tab-bar`, `sidebar-account-switcher`, `command-palette`, `list-header`, `inbox-list`, `inbox-row`, `settings-row` | Page 1; Page 2; Notion; Homepage; Wikis | Notion app chrome as it appears in the page designs and in the product shots inside website pages: menus and popovers, tooltips, the workspace switcher, tab and segmented controls, list rows and list headers. Pull exact values with `get_design_context` on the relevant nodes. |
| U20 | `composer-inline`, `composer-recipients`, `composer-toolbar`, `composer-attachments`, `search-bar`, `quick-filters`, `row-hover-actions`, `row-selected`, `attachment-chip` | Page 1; Page 2; Contact Sales | Notion editing patterns: the comment composer in Page 2's side panel becomes the inline reply, the block toolbar and slash menu become the composer toolbar, property chips and mentions become recipient pills and filter chips, file blocks become attachment chips, block hover handles become row hover actions. Inputs follow Contact Sales. |
| U21 | `remote-content-banner`, `junk-banner`, `sync-status`, `notifications-desktop`, `error-state` | Page 2; Enterprise; Wikis | Callout and notice blocks, inline status text and comment badges become banners and status indicators. Use duotone icons from U1 for the banner icon. |
| U22 | `calendar-week`, `calendar-month`, `calendar-event-editor`, `invite-card` | Personal Use; Homepage; Page 1 | Calendar and goal-tracking views in the product shots, and the phase or timeline rhythm of Page 1's project document, become the calendar grids and event cards. |
| U18 | none (tone only) | Thumbnail; Note; Cover; Mobile Apps; Full packs / The bundle | Brand mood, color temperature, how illustrations and icons combine. **Not** for direct use in screens. |

## Rules

- **Reuse first.** For every UI element, look for it in this order:
  1. a design-system component already built;
  2. a matching reference here or in the catalogue;
  3. a close reference you adapt.

  Invent only when all three fail. Then record a `missing-reference` entry in
  `catalog.md` and tell the user.
- **Copy the pattern, not the brand.** Never ship Notion's logo, wordmark,
  product names, marketing copy, customer logos or people's photos. Layout,
  spacing, type, color roles, icons and illustrations are what we take.
- **Licensing.** The icon and illustration packs have paid full versions. Use
  only assets the user has the rights to ship (see decision 0013 and
  `plan/OPEN-QUESTIONS.md`). Until that's answered, they may be used in
  development, and Phase 32's release checklist blocks shipping without it.
