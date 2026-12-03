# Design surfaces (Notion Mail reference names)

These IDs are how every UI step in the plan refers to the design references.
Two files map each ID to real references:

- **`design/references/usage-map.md`** (curated): which library entries serve
  this surface (icons, illustrations, Notion pages, website pages) and what to
  take from them.
- **`design/references/catalog.md`** (Phase 2.1 onward): the screenshots and
  Figma frames captured for this surface, with measurements and accepted
  differences.

`design.py refs <phase>` prints both for every surface in a phase. A surface
can draw on several library entries, and one entry can serve many surfaces.

If you need a surface that isn't listed, add it here and in the catalogue, then
log it in [`PLAN-CHANGES.md`](../PLAN-CHANGES.md).

## Shell and navigation

| ID | What it is | First used |
|---|---|---|
| `app-frame` | Overall window: title bar area, outer padding, pane arrangement | 3 |
| `sidebar` | Left sidebar: account switcher, Inbox, Views, folders/labels, footer | 3 |
| `sidebar-account-switcher` | The account and workspace menu at the top of the sidebar | 12 |
| `sidebar-section` | Collapsible group header in the sidebar | 3 |
| `sidebar-item` | One row in the sidebar (icon, label, count, hover, selected) | 3 |
| `tab-bar` | The tab strip (our addition; follow the closest Notion tab and segmented styles) | 3 |
| `command-palette` | ⌘K / Ctrl+K palette: input, groups, items, shortcuts | 3 |
| `keyboard-shortcuts-sheet` | The shortcut help overlay | 3 |
| `toast` | Toasts, including undo toasts | 11 |
| `context-menu` | Right-click menus | 11 |
| `dropdown-menu` | Menus from buttons | 3 |
| `tooltip` | Tooltips with shortcut hints | 2 |
| `dialog` | Modal dialogs | 2 |
| `empty-state` | Inbox zero and empty folders or views | 3 |
| `loading-state` | Skeletons and spinners | 3 |
| `error-state` | Inline and full-pane errors | 3 |

## Mail

| ID | What it is | First used |
|---|---|---|
| `inbox-list` | The message list: rows, density, dividers, date groups | 3 |
| `inbox-row` | One row: avatar, sender, subject, snippet, labels, time, unread state | 3 |
| `row-hover-actions` | Action buttons shown when hovering a row | 11 |
| `row-selected` | Selected and multi-selected rows, plus the bulk action bar | 11 |
| `list-header` | The bar above the list: view title, filters, sort/group menu | 3 |
| `date-group-header` | "Today", "Yesterday", "Last week" group headers | 4 |
| `thread-view` | Opened thread: subject header, message cards, collapse/expand | 5 |
| `message-card` | One message inside a thread: header, body, attachments | 5 |
| `message-header` | Sender, recipients, date, details popover | 5 |
| `remote-content-banner` | "Images blocked" style banner | 5 |
| `attachment-chip` | Attachment tiles and chips, plus the preview | 5 |
| `reader-split` | Split view (list and reader side by side) and full view | 3 |
| `label-pill` | Labels and tags as pills | 12 |
| `views-list` | Views in the sidebar | 12 |
| `view-editor` | Creating and editing a View: filters, grouping, icon, name | 12 |
| `folder-tree` | Nested folders and labels with expand/collapse | 8 |
| `sync-status` | Sync indicator and per-account status | 9 |
| `junk-banner` | "This message may be junk" banner with Not junk action | 17 |

## Compose

| ID | What it is | First used |
|---|---|---|
| `composer-full` | Full composer (tab or window) | 13 |
| `composer-inline` | Inline reply composer inside a thread | 14 |
| `composer-recipients` | To/Cc/Bcc fields with pills and autocomplete | 13 |
| `composer-toolbar` | Formatting toolbar and slash-command menu | 13 |
| `composer-attachments` | Attachment area in the composer | 13 |
| `send-button-menu` | Send button with the schedule and undo menu | 14 |
| `snippets-picker` | Templates and snippets picker | 14 |
| `signature-editor` | Signature settings | 14 |

## Search and organize

| ID | What it is | First used |
|---|---|---|
| `search-bar` | Search input with operator chips | 15 |
| `search-results` | Search results list and empty results | 15 |
| `quick-filters` | Filter chips above the list | 15 |
| `rule-editor` | Filter and rule editor | 16 |
| `auto-label-setup` | Notion Mail's auto-label setup (shape reference for rules and AI labels) | 16 |

## Accounts and settings

| ID | What it is | First used |
|---|---|---|
| `onboarding-welcome` | First-run welcome screen | 6 |
| `account-connect` | Add/connect account flow screens | 6 |
| `oauth-waiting` | "Continue in your browser" waiting state | 7 |
| `settings-modal` | Settings layout: navigation and content area | 3 |
| `settings-row` | One setting: label, description, control | 6 |
| `notifications-desktop` | Desktop notification content (OS-styled; text and layout only) | 10 |
| `import-wizard` | Import flows (mailbox import, Thunderbird profile import) | 4 |
| `integrations-list` | Plugins and integrations list and connect flow | 34 |

## Security

| ID | What it is | First used |
|---|---|---|
| `security-indicator` | Lock/seal badges and detail popover in the message header and composer | 25 |
| `key-manager` | OpenPGP keys, collected keys and S/MIME certificates manager | 25 |
| `key-assistant` | Composer helper that resolves missing recipient keys | 25 |

## People, calendar, AI

| ID | What it is | First used |
|---|---|---|
| `contact-card` | Contact hover card and detail view | 22 |
| `contacts-list` | Contacts tab list | 22 |
| `invite-card` | Calendar invitation card in a message | 23 |
| `calendar-week` | Calendar week view (Notion Calendar references) | 24 |
| `calendar-month` | Calendar month grid | 24 |
| `calendar-event-editor` | Event editor | 24 |
| `ai-summary` | Summary block on a thread | 36 |
| `ai-digest` | Daily digest view/tab | 36 |
| `ai-compose` | AI writing menu and inline suggestions in the composer | 37 |
| `ai-chat` | Chat panel | 39 |
| `ai-settings` | AI and privacy settings | 35 |
