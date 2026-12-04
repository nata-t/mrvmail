# Reference inventory (Phase 2.1.1)

A working table for sub-phase 2.1. `catalog.md` (2.1.4) replaces it.

Screenshots: 16. Figma links: 51. Rows: 67.

## Screenshots

| # | File | Bytes | Pixels | What it shows |
|---|---|---|---|---|
| S01 | `23c9bd19-af33-4e56-9769-9d97d0c1b292.webp` | 8012 | 782×420 | Light. Sign-in screen: language picker, paper-plane mark, welcome heading, five provider buttons (Google, Apple, Microsoft, passkey, SSO), email field with helper text, primary Continue button, terms note. Candidates: `onboarding-welcome`, `account-connect`. |
| S02 | `Notion-Mail-on-the-iOS-AppStore.webp` | 131244 | 2246×1497 | Light. Four App Store marketing cards with mobile screens and stamp-style illustrations. Mobile only; label pill colors (Work, Important, Banking, News). Tone reference (U18). |
| S03 | `Notion-command-bar.jpg` | 48758 | 2000×1061 | Dark. Command palette over the inbox: search input, group labels, items with icons and shortcut hints, selected item, footer key hints. Likely a 2x capture. Candidates: `command-palette`, `kbd-hint`, `sidebar`. |
| S04 | `action-view (1).webp` | 36322 | 792×530 | Byte-identical duplicate of `action-view.webp` (same MD5). Drop in 2.1.3. |
| S05 | `action-view.webp` | 36322 | 792×530 | Light. Sidebar plus an "Action" view: date groups, sender column, subject, label pills, a draft marker, unread dot, and one row in hover state with a checkbox and five hover actions. Candidates: `inbox-list`, `inbox-row`, `row-hover-actions`, `label-pill`, `date-group-header`, `sidebar`. |
| S06 | `composing-email-in-notion-mail.avif` | 31408 | 1298×844 | Dark, inside a browser. Sidebar with colored view icons and counts, empty list, and the compose popup (sender, Add recipient, Cc/Bcc, Subject, body, Send split button, toolbar icons). Watermark and a third-party overlay. Candidates: `composer-full`, `send-button-menu`, `sidebar`. |
| S07 | `images (1).jpeg` | 35905 | 375×817 | Dark. iOS App Store listing: app icon, store chrome, two marketing cards. Mobile only. Tone reference (U18). |
| S08 | `images.jpeg` | 36494 | 733×418 | Light, macOS window on a wallpaper. Split view: list with date groups and unread dots, reader with subject, attachment count, label pills, message, attachment tiles, inline reply composer. Low resolution. Candidates: `reader-split`, `thread-view`, `message-card`, `composer-inline`, `attachment-chip`. |
| S09 | `images.png` | 29462 | 600×333 | Light. All Mail list with snippets and label pills; sidebar with an upsell card; a small dark "download" toast. Low resolution. Candidates: `inbox-list`, `inbox-row`, `toast`. |
| S10 | `interface.jpg` | 54629 | 1600×900 | Light, annotated marketing image (yellow outlines and labels). Inbox with top bar, a hover row and an AI summary hover card. Layout only; the yellow tint is annotation, not app color. Candidates: `app-frame`, `list-header`, `ai-summary`. |
| S11 | `notion-calendar.jpg` | 39144 | 1600×900 | Light, marketing composite. Composer window with a slash menu (Basic blocks, Snippets) and an availability calendar popover. Candidates: `composer-full`, `composer-toolbar`, `snippets-picker`, `calendar-week`. |
| S12 | `notion-mail-03-filter.png` | 199179 | 1999×972 | Light. Single-sender view: sidebar with selected item, list header icons, date group headers with dividers, unread dots, one label pill per row. Scale above 1x. Candidates: `inbox-list`, `inbox-row`, `date-group-header`, `list-header`, `sidebar-item`. |
| S13 | `notion-mail-09-side-view.png` | 816109 | 1999×1315 | Light. Split view: sidebar with nested view items, list grouped Unread/Read with a selected row and Load more, reader toolbar (collapse, up/down, Auto label similar, actions), subject, label pill, sender and date header, HTML body. Candidates: `reader-split`, `thread-view`, `message-header`, `row-selected`, `sidebar-item`. |
| S14 | `notion-mail-promotions.avif` | 70465 | 1650×931 | Dark. Promotions view: sidebar with colored view icons and counts, selected item, list with unread dots, bold unread and muted read rows, date groups, a "download" toast. Watermark. Candidates: `sidebar`, `sidebar-item`, `inbox-list`, `inbox-row`, `toast`. |
| S15 | `replaced-notion-mail-with-outlook-1.avif` | 59086 | 1650×796 | Dark, macOS window. Labels view grouped by label (Starred, [Gmail]/Important): subject plus snippet, label pill, attachment icon, Load more; part of it blurred. Candidates: `inbox-row`, `date-group-header`, `list-header`. |
| S16 | `replaced-notion-mail-with-outlook-3.avif` | 55741 | 1300×844 | Dark, cropped. "New view" dropdown in the sidebar: group labels (Build your own, Suggested), items with icons and muted inline text. Candidates: `dropdown-menu`, `views-list`. |

## Figma links

Frame sizes are read in 2.1.2.

| # | Label | File · node | What it shows |
|---|---|---|---|
| F01 | Homepage | `SMhKvO` · `2:23323` | Introduces Notion’s connected workspace for wikis, docs, and projects, with templates and community highlights. |
| F02 | Wikis | `SMhKvO` · `2:28233` | Showcases tools for centralizing company knowledge, keeping documentation current, and connecting teams. |
| F03 | Mobile Apps | `SMhKvO` · `2:29574` | Promotes Notion for iOS and Android with flexible content blocks, task management, and cross-device collaboration. |
| F04 | Enterprise | `SMhKvO` · `2:29089` | Presents enterprise collaboration features, advanced security controls, and dedicated support for large organizations. |
| F05 | Pricing | `SMhKvO` · `2:27245` | Compares Notion’s subscription plans, included features, and optional AI add-on. |
| F06 | Sign Up | `SMhKvO` · `2:26960` | Provides registration options through Google, Apple, work email, or SAML SSO. |
| F07 | Contact Sales | `SMhKvO` · `2:26722` | Combines a sales inquiry form with enterprise benefits and a customer testimonial. |
| F08 | Personal Use | `SMhKvO` · `2:24934` | Demonstrates personal workflows for taking notes, organizing tasks, writing, tracking goals, and publishing websites. |
| F09 | Notion Ai | `SMhKvO` · `2:29943` | Introduces AI features for summarizing information, improving writing, and brainstorming ideas. |
| F10 | Connection | `SMhKvO` · `2:23892` | Explains how integrations, link previews, and synced databases bring external tools into Notion. |
| F11 | Make Integration | `SMhKvO` · `2:27003` | Details the Make integration for automating workflows between Notion and other apps. |
| F12 | Switch from Evernote | `SMhKvO` · `2:20909` | Encourages switching from Evernote by comparing features, pricing, and migration options. |
| F13 | Careers | `SMhKvO` · `2:20262` | Shares Notion’s mission and company story alongside job openings organized by department and location. |
| F14 | Guides | `SMhKvO` · `2:21723` | Collects educational articles and help resources for learning Notion’s features and workflows. |
| F15 | Thumbnail | `92IsJ3` · `1:711` | Presents a branded preview of the editable Notion website clone. |
| F16 | Notion | `92IsJ3` · `5001:8` | Showcases the complete Notion homepage, including its workspace tools, customer stories, community, and templates. |
| F17 | Note | `92IsJ3` · `5001:1691` | Displays a second branded preview highlighting the editable Notion website clone. |
| F18 | Page 1 | `Ml8zBe` · `1:132` | Displays a Notion-inspired project document with workspace navigation, development phases, and task checklists. |
| F19 | Page 2 | `Ml8zBe` · `1:174` | Shows the project document with an additional sidebar containing page details, sharing information, and team comments. |
| F20 | Cover | `Ml8zBe` · `1:630` | Presents a promotional preview of the Notion-inspired design highlighting its two screens. |
| F21 | Components / Notion Wallpapers | `b8rhGY` · `14366:8` | Contains seven reusable wallpaper components for phone screens and call backgrounds. |
| F22 | Components / Ecommerce Club | `b8rhGY` · `14363:10` | Contains 15 ecommerce illustration components in regular and duotone styles. |
| F23 | Components / Notion Club | `b8rhGY` · `14363:9` | Contains 15 illustration components depicting people, objects, and ideas in regular and duotone styles. |
| F24 | Components / Office Club | `b8rhGY` · `14363:8` | Contains 15 workplace illustration components in regular and duotone styles. |
| F25 | Components / Notion Icons | `b8rhGY` · `14363:11` | Contains 194 reusable icon components with regular and duotone variants. |
| F26 | Catalog / Notion Wallpapers | `b8rhGY` · `14366:74` | Showcases seven ready-to-use wallpapers, including five phone wallpapers and two call backgrounds. |
| F27 | Catalog / Ecommerce Club | `b8rhGY` · `14363:14` | Showcases 15 sample illustrations covering shopping, payments, marketing, and delivery in regular and duotone styles. |
| F28 | Catalog / Notion Club | `b8rhGY` · `14363:13` | Showcases 15 sample illustrations of people, objects, and ideas with regular and duotone versions displayed side by side. |
| F29 | Catalog / Office Club | `b8rhGY` · `14363:12` | Showcases 15 sample workplace illustrations covering collaboration, productivity, and business in regular and duotone styles. |
| F30 | Catalog / Notion Icons | `b8rhGY` · `14363:15` | Organizes 194 sample icons into themed categories with regular and duotone versions. |
| F31 | Full packs / The bundle | `b8rhGY` · `14367:188` | Presents the complete bundle of 1,120 icons and 457 illustrations, totaling 3,154 files, with a purchase link and format details. |
| F32 | Full packs / Ecommerce Club | `b8rhGY` · `14367:105` | Previews the full Ecommerce Club pack of 156 illustrations in two styles through four contact sheets and a purchase link. |
| F33 | Full packs / Notion Club | `b8rhGY` · `14367:73` | Previews the full Notion Club pack of 150 illustrations in two styles through four contact sheets and a purchase link. |
| F34 | Full packs / Office Club | `b8rhGY` · `14367:41` | Previews the full Office Club pack of 151 illustrations in two styles through four contact sheets and a purchase link. |
| F35 | Full packs / Notion Icons | `b8rhGY` · `14367:163` | Previews the full collection of 1,120 icons in regular and duotone styles through 32 contact sheets and a purchase link. |
| F36 | Thumbnail / Notion Icons | `b8rhGY` · `14391:3` | Displays a promotional cover featuring a selection of hand-drawn icons, the 2,240-file count, and the collection’s website address. |
| F37 | Components / Notion Wallpapers | `BcnycV` · `2975:2` | Contains seven reusable wallpaper components for phone screens and call backgrounds. |
| F38 | Components / Notion Icons | `BcnycV` · `2972:5` | Contains 194 reusable icon components in regular and duotone styles. |
| F39 | Components / Ecommerce Club | `BcnycV` · `2972:4` | Contains 15 reusable ecommerce illustration components in regular and duotone styles. |
| F40 | Components / Notion Club | `BcnycV` · `2972:3` | Contains 15 reusable illustration components depicting people, objects, and ideas in regular and duotone styles. |
| F41 | Components / Office Club | `BcnycV` · `2972:2` | Contains 15 reusable workplace illustration components in regular and duotone styles. |
| F42 | Catalog / Notion Wallpapers | `BcnycV` · `2976:53` | Showcases seven wallpapers, including five phone wallpapers and two call backgrounds. |
| F43 | Catalog / Notion Icons | `BcnycV` · `2972:9` | Organizes the 194-icon sample into categories with regular and duotone previews. |
| F44 | Catalog / Ecommerce Club | `BcnycV` · `2972:8` | Showcases 15 ecommerce illustrations covering shopping, payments, marketing, and delivery in both styles. |
| F45 | Catalog / Notion Club | `BcnycV` · `2972:7` | Showcases 15 general-purpose illustrations for Notion pages with side-by-side regular and duotone previews. |
| F46 | Catalog / Office Club | `BcnycV` · `2972:6` | Showcases 15 workplace illustrations covering collaboration, productivity, and office life in both styles. |
| F47 | Full packs / The bundle | `BcnycV` · `2977:182` | Presents the complete bundle of 1,120 icons and 457 illustrations with supported formats and a purchase link. |
| F48 | Full packs / Notion Icons | `BcnycV` · `2977:157` | Previews the full 1,120-icon collection through 32 contact sheets and provides format, compatibility, and purchase information. |
| F49 | Full packs / Ecommerce Club | `BcnycV` · `2977:99` | Previews the full 156-illustration ecommerce collection through four contact sheets and provides purchase information. |
| F50 | Full packs / Notion Club | `BcnycV` · `2977:67` | Previews the full 150-illustration Notion Club collection through four contact sheets and provides purchase information. |
| F51 | Full packs / Office Club | `BcnycV` · `2977:35` | Previews the full 151-illustration workplace collection through four contact sheets and provides purchase information. |
