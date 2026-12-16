# Exact values from Figma (Phase 2.1.2)

Read with `get_design_context` on 2026-12-04. These values beat anything
measured from screenshots. `catalog.md` (2.1.4) cites them per surface.

Font: every text node is **Inter** (decision 0012). The one shared style is
`Text / normal`: Inter Regular 16px, line height 1.5, letter spacing 0.

## Page 1 (`fig:Ml8zBe:1:132`) and Page 2 (`fig:Ml8zBe:1:174`)

Frame 1512×982. Page 2 is Page 1 plus a right panel; the shared parts are
identical unless noted.

### Left sidebar (`Sidebar 13`, nodes 1:850 / 1:956) → `sidebar`, `sidebar-section`, `sidebar-item`, `sidebar-account-switcher`

| Property | Value |
|---|---|
| Width | 256 (240 rows + 8 padding each side) |
| Background | `#f6f6f6` |
| Right border | 1px `rgba(0,0,0,0.08)` |
| Vertical padding | 16 top and bottom; footer group pinned to the bottom (`justify-between`) |
| Gap between groups | 24 |
| Row | height 32, padding-x 16, icon–label gap 12, rows 4 apart |
| Row radius | 9.01 on Page 1, 4 on Page 2 (the selected row is 4 on both) → use 4 |
| Row icon | 20×20 glyph; emoji page icons sit in a 24-wide box, 20px, `py 3` |
| Row label | Inter 14px, weight 542 (variable Medium), letter spacing −0.0476px, color `#5b5b5b` |
| Selected row | background `#e9e9e9`, label `#000000`, padding-right 8, trailing 20px "more" icon |
| Hover row (assumed) | background `#f7f7f5` (rows "Travel plans" … "Goals", radius 9.01) |
| Section header | Inter 12px, weight 568 (variable SemiBold), color `#7c7c7c`, padding-x 16, gap 4 to a 16px chevron; 8 above its rows |
| Account switcher | 24×24 black tile, radius 4, letter Inter Medium 20px white, tracking −0.4px; name 14px/542 `#000000`; 16px chevron, gap 4; tile–name gap 12 |
| Footer group | Settings, Help & support, Trash; rows 8 apart |

### Top bar (nodes 1:135 / 1:230) → `list-header`, `app-frame`

| Property | Value |
|---|---|
| Padding | 16 all sides |
| Back/forward icons | 20×20, gap 8 |
| Breadcrumb | 20px page icon + Inter 14px/542 `#000000`, gap 8; 16 after the arrows |
| Right group | "Share" 14px/542 `#000000`, star 20 (`#FFCC00`), more 16–20; gap 12 |

### Document body (nodes 1:154 / 1:250) → `thread-view`, `message-card`, `composer-full`

| Property | Value |
|---|---|
| Column width | 800 (Page 1), 640 (Page 2, with right panel) |
| Padding | top 80, sides 10, bottom 10 |
| Gap between blocks | 54 |
| Page icon | emoji 64px |
| Title | Inter Bold 32px, line height 1 (100%), `#000000` |
| Body | Inter Regular 16px / 1.5, `#000000`; bold runs Inter Bold |
| Heading 2 | Inter SemiBold 24px, line height 1 |
| Heading → content gap | 24 |
| Checklist | rows 8 apart; box 18×18, radius 4, 1px `#000000` border on `#ffffff`; gap 10 to text; nested indent 40 |
| Checked box | fill `#2eaadc`, white check icon inset 27.78% / 16.67%; text opacity 0.5, line-through |
| Link text | underline, `text-underline-position: from-font` |
| Quote | 3px `#000000` bar, gap 9, Inter Regular 19px / 1.3 |

### Right panel (`Sidebar 14`, node 1:176, Page 2 only) → `contact-card`, `ai-summary`, `security-indicator`, `message-header`

| Property | Value |
|---|---|
| Width | 356 |
| Background | `#f6f6f6`, left border 1px `rgba(0,0,0,0.08)` |
| Padding | top 16; section padding left 16, right 24 |
| Gap between sections | 32, with a full-width divider between them |
| Section title | Inter 12px/568 `#7c7c7c` ("Page overview", "Comments") |
| Property rows | 20 apart; label column: 16px icon + Inter Medium 14px `#7c7c7c`, gap 8; value column Inter Medium 14px `#000000`; columns 10 apart, equal width |
| Comment | padding 16, gap 8; header: 24×24 avatar radius 4, name Inter Medium 14px `#000000`, time Inter Medium 14px `#7c7c7c`, gap 8; text Inter Medium 14px / 1.5 `#5b5b5b` |
| Avatar fills | `#f7c5bf`, `#d1fff4`, `#ffa576` (behind portrait images) |
| Comment input | padding 24×16 around; box `#ffffff`, 1px `rgba(0,0,0,0.1)` border, radius 4, padding 16×12; placeholder Inter Medium 14px / 1.5, `#000000` at opacity 0.3; 20px send icon |

### Icons in these pages

They are Notion's own app glyphs (filled, gray), not the Notion Icons pack (U1).
They are saved for reference only in `figma-export/page-1-2/` (22 SVGs:
search, home, inbox, bell, settings, help, trash, back, forward, star, more,
chevrons, check, person, calendar, pencil, document, share, send). The app
draws icons from U1 only.

## Switch from Evernote (`fig:SMhKvO:2:20909`), option card `2:21104`

Read on 2026-12-14 with `get_screenshot` (page), `get_metadata` (page; saved
as `figma-export/switch-from-evernote.metadata.xml`) and `get_design_context`
(one card). Used by `import-wizard` (4.7.5).

| Property | Value |
|---|---|
| Card | 300 wide, two cards 20 apart (`2:21066`, 620 wide); 1px `#0000001a` edge, radius 6, clipped |
| Card header | background `#fffefc`, bottom edge 1px `#0000001a`, padding 16 (12 above the icon) |
| Icon | 36×40 product logo above the title (we use a U1 icon) |
| Title | Inter Bold 24 / 30, tracking −0.4, `#050505`, 6 below the icon |
| Description | Inter Regular 16 / 23, `#050505` |
| Card body | background `#f9f5f1`, padding 16; a big figure (Bold 36 / 40) over a muted line (Regular 12 / 17, `#00000099`) |
| List row | 24 tall, 3 apart; 14px check icon, text 20 from the left, Regular 16 / 23 |
| Section heading | "Import from Evernote, instantly": 44 tall heading, a 23-tall muted line 7 below (`2:21042`, `2:21043`) |

## Wikis (`fig:SMhKvO:2:28233`)

Read on 2026-12-16 with one `get_screenshot` (1440×12477 page, returned at
693×6000, so measurements below are from a 0.48× image and approximate). Saved
as `figma-export/wikis-page.png`; crops in `screenshots/`.

| Pattern | Where (0.48× y) | Values |
|---|---|---|
| Feature card | 3585–3782 (security grid) | fill `#f6f5f4`, no border, radius about 8; accent icon 16–20 (`#eb5a47`-like red) above a SemiBold 14 title and Regular 14 muted text; inline link underlined → `remote-content-banner` |
| Card with pill | 2045–2250 ("Verification") | outlined pill: 1px `#000000` border, full radius, Regular 11 text → blocked-count badge |
| Embed card | 2500–2650 (email campaigns doc) | thumbnail on `#f6f5f4`; footer row with 20px app icon, bold 12–14 title, muted 12 meta line; 1px light border, radius about 4 → image `attachment-chip` |
| Bookmark row | 2690–2720 | white, 1px light border, radius about 4; icon, title, muted URL → file `attachment-chip` |
| Platform buttons | 5530–5545 ("Mac", "Windows") | white, 1px light border, radius 4, 12–14 label with a 14 icon → small secondary buttons |

## Palette seen so far (light)

| Hex | Role in the references |
|---|---|
| `#ffffff` | page and input surface |
| `#f6f6f6` | sidebar and panel surface |
| `#f7f7f5` | hover row (assumed) |
| `#e9e9e9` | selected row |
| `#000000` | primary text, checkbox border, quote bar |
| `#5b5b5b` | secondary text (sidebar labels, comment text) |
| `#7c7c7c` | muted text (section headers, timestamps, property labels) |
| `rgba(0,0,0,0.08)` | panel borders |
| `rgba(0,0,0,0.1)` | input border |
| `#2eaadc` | checked checkbox (accent) |
| `#ffcc00` | favourite star |
| `#f6f5f4` | Wikis card and embed-thumbnail surface (warm) |
