# Phase 31: Accessibility and languages

> Part J: Quality, performance and release · Previous: [Phase 30](phase-30-performance.md) · Next: [Phase 32](phase-32-packaging-release.md)

## Goal and visible result

**Goal:** Make every surface usable by keyboard and screen reader, meet WCAG 2.2
AA contrast in both themes, move every user-visible string into Fluent
catalogs (UI and Rust), and ship a second language plus a right-to-left
language.

**Visible result:**

1. Unplug the mouse. Start the app, read a message, reply, search, open
   settings and switch accounts using only the keyboard. Focus is always
   visible, F6 moves between panes, and nothing traps focus.
2. Turn on Orca (Super+Alt+S). Arrow through the folder tree and message list:
   Orca reads the folder name and unread count, then each row as "sender,
   subject, date, unread", and announces "row 3 of 200,000".
3. Settings → General → Language → the second language. The whole UI,
   including desktop notifications and error toasts, switches without a
   restart.
4. Switch to Arabic (or Hebrew). The layout mirrors: sidebar on the right,
   reader on the left, icons with direction flip, and dates and counts use
   that locale's numbers and plural forms.

## Pre-phase checklist

- [ ] Phase 30 is marked done in `plan/README.md`.
- [ ] **User decision:** the second language (a left-to-right language the user can review, for example German or Amharic) and the right-to-left language (Arabic or Hebrew). Agents may draft the translations; the user reviews them or names a reviewer.
- [ ] **User decision (made in 31.4.1):** the i18n framework, decision 0071.
- [ ] Orca is installed (`orca`), and `at-spi2-core` is running in the session. WebKitGTK exposes the webview to AT-SPI; check with `accerciser` that the app's tree is visible.
- [ ] The Phase 2 Design Preview shows a contrast ratio for each color token (2.6.2).
- [ ] Read every file in "Thunderbird reference files" below.
- [ ] Open every design surface listed in "Notion Mail design reference" in `design/references/catalog.md`.
- [ ] **Design-first:** run `python3 .claude/skills/mrvmail/scripts/design.py refs 31` and open every Figma frame (Figma tools; `design.py figma <label>` gives fileKey/nodeId) and screenshot it lists. Build from those references, never from memory (rules §6).

## Thunderbird reference files

| Path | What to study | Copy / Simplify / Skip |
|---|---|---|
| `TB/mail/base/content/widgets/listbox/tree-listbox-mixin.mjs` | `role` must be `tree` or `listbox`; `treeitem`/`option` rows; `group` for child lists; `aria-activedescendant` on the container; `aria-expanded`, `aria-selected`; Home/End/PageUp/PageDown; ArrowLeft/Right swapped when `isRTL`; `reducedMotionMedia` skips the expand animation | **Copy** the roles, keys and RTL swap for the folder tree. **Simplify**: we use roving `tabindex` instead of `aria-activedescendant` (decided in 31.2.1) |
| `TB/mail/base/content/widgets/tree-view.mjs` | `TreeViewTableBody` sets `role="treegrid"` and `aria-multiselectable`; rows get `gridcell` children; `_setRowAriaAttributes` sets `ariaRowIndex`, `ariaLevel`, `ariaSetSize`, `ariaPosInSet` for virtual rows; the header uses a roving tabindex toolbar (`updateRovingTab`) | **Copy** the treegrid model for threaded lists and the row index attributes for virtual rows |
| `TB/mail/base/content/about3Pane.xhtml` | Folder tree `role="tree"` with `aria-multiselectable`; the message pane region with `aria-live="off"` | **Copy** the landmark choices |
| `TB/mail/base/test/browser/browser_paneFocus.js` | F6 / Shift+F6 cycling between folder pane, list, message pane and toolbar | **Copy** the pane cycle and port the test |
| `TB/mail/base/test/browser/widgets/browser_treeListbox.js` | Keyboard expectations for the tree: arrows, Home/End, expand and collapse, selection events | **Copy** as test scenarios |
| `TB/mail/base/test/browser/widgets/browser_treeView.js` | Keyboard and selection behavior of the virtual list | **Copy** as test scenarios |
| `TB/mail/locales/en-US/messenger/about3Pane.ftl` | Fluent in practice: `.title`/`.aria-label` attributes on IDs, `{ $count -> [one] … *[other] … }` plurals, comments documenting variables | **Copy** the style and the "Variables:" comment convention |
| `TB/mail/locales/en-US/messenger/treeView.ftl` | Accessible names for icon-only cells (`.alt`, `.title`, `.aria-label`) | **Copy** the rule: every icon-only control has a localized name |
| `TB/mail/locales/l10n.toml` | How Thunderbird lists locale paths for its l10n tooling | **Skip** the tooling; we only need one folder per locale under `shared/i18n/locales/` |
| `TB/mailnews/base/src/nsMsgDBView.cpp` | `FetchDate`: time only for today, weekday plus time within the last 7 days, short date otherwise | **Copy** the three-tier rule in `format-message-date.logic.ts` |
| `TB/mailnews/mailnews.js` | `mail.ui.display.dateformat.default`, `.thisweek`, `.today` | **Copy** the defaults as settings |

**Thunderbird tests to port:** `TB/mail/base/test/browser/browser_paneFocus.js` (F6 pane cycle), `TB/mail/base/test/browser/widgets/browser_treeListbox.js` (tree keys), `TB/mail/base/test/browser/widgets/browser_treeView.js` (list keys and selection).

## Notion Mail design reference

| Surface | Used in steps | Notes |
|---|---|---|
| All surfaces in [12-design-surfaces.md](../foundations/12-design-surfaces.md) | 31.1.2, 31.3.2, 31.5.4 | Audit pass over every built surface, in light and dark, LTR and RTL |
| `sidebar`, `sidebar-item`, `folder-tree` | 31.1.4, 31.2.2 | Tree roles and keys |
| `inbox-list`, `inbox-row`, `row-selected` | 31.1.4, 31.2.3 | Grid roles, row announcement |
| `tab-bar` | 31.2.4 | `tablist` and `tab` roles |
| `thread-view`, `message-card` | 31.2.5 | Reader iframe title and headings |
| `tooltip`, `dropdown-menu`, `context-menu`, `dialog`, `command-palette` | 31.1.3 | Focus return and Escape |
| `settings-row` | 31.5.2 | Language selector |
| `toast` | 31.2.6 | Live region announcements |

**Library entries** (from `design/references/usage-map.md`; `design.py refs 31` lists the exact Figma entries):
every icon comes from **U1** icons (Notion Icons); this phase also builds from **U3** delivery and payment illustrations (Ecommerce Club); **U4** sidebar chrome (Page 1, Page 2, Notion, Homepage); **U5** document layout (Page 1, Page 2, Wikis); **U6** right side panel (Page 2); **U9** option cards and security settings (Pricing, Enterprise); **U10** forms (Contact Sales); **U11** security visuals (Enterprise); **U14** help lists (Guides).
Each UI file records the entries it used in its `// design-ref:` line.

## Data model changes

None. New settings keys go in the typed settings schema (Phase 28.1, app scope, in its `general` and `appearance` groups):
`general.locale` (`"system"` or a BCP 47 tag, default `"system"`),
`general.date_format.today`, `general.date_format.this_week`, `general.date_format.default`
(defaults from `TB/mailnews/mailnews.js`), and `appearance.reduce_motion`
(`"system" | "on" | "off"`).

## Sub-phases and steps

### 31.1 Keyboard audit

**Outcome:** Every surface works by keyboard: logical focus order, visible
focus, no traps, and roving tabindex in every composite widget.

- [ ] **31.1.1 Write the audit sheet.** `docs/a11y/keyboard-audit.md` (new folder `docs/a11y/`): one row per surface from 12-design-surfaces that exists in the app, with columns "reach by Tab", "focus visible", "Escape behavior", "composite keys", "result", "fix step". Fill it by walking the app with the keyboard only.
  **Check:** every built surface has a row.
- [ ] **31.1.2 Make focus always visible.** In `shared/design-system/tokens/semantic.*.css` confirm `--focus-ring` meets 3:1 against every surface it can sit on. Add one global rule in `shared/design-system/focus.css`: `:focus-visible { outline: 2px solid var(--focus-ring); outline-offset: 2px }`, and remove any `outline: none` in features (lint: `no-restricted-syntax` on the string `outline-none` in `src/features/**`).
  **Design refs:** all surfaces.
  **Check:** the Phase 2.7 visual baselines updated on purpose; lint fails on a temporary `outline-none`.
- [ ] **31.1.3 Fix overlays and focus return.** Every dialog, sheet, popover, menu and the command palette must: move focus inside on open, trap Tab inside while open (Radix does this; confirm), close on Escape, and return focus to the trigger. Add `shared/design-system/primitives/focus-return.test.tsx` covering each overlay primitive.
  **Design refs:** `dialog`, `dropdown-menu`, `context-menu`, `tooltip`, `command-palette`, `settings-modal`.
  **Check:** `just test-web`.
- [ ] **31.1.4 Add roving tabindex to composite widgets.** `shared/keyboard/roving-tabindex/use-roving-tabindex.ts` with `roving-tabindex.logic.ts` (pure: next index for ArrowUp/Down/Left/Right, Home, End, PageUp/PageDown by page size, with an `rtl` flag that swaps Left/Right as in `tree-listbox-mixin.mjs`). Use it in the folder tree, the message list (virtual: the focused row index lives in the list store, not the DOM), the tab bar, toolbars (`composer-toolbar`, `list-header` buttons) and label pills in the composer.
  **Design refs:** `folder-tree`, `inbox-list`, `tab-bar`, `composer-toolbar`, `list-header`.
  **Check:** `roving-tabindex.logic.test.ts` (including RTL) and component tests per widget.
- [ ] **31.1.5 Add pane cycling.** F6 and Shift+F6 cycle: sidebar → list → reader → tab bar, like `browser_paneFocus.js`. Implement in `features/app-shell/pane-focus/` (`pane-focus.logic.ts`, `use-pane-focus.ts`); each pane registers a focus target; the cycle skips hidden panes. Add both keys to the shortcuts sheet (Phase 3.6).
  **Design refs:** `app-frame`, `keyboard-shortcuts-sheet`.
  **Check:** `apps/desktop/e2e/a11y/pane-focus.spec.ts`, ported from `browser_paneFocus.js`.
- [ ] **31.1.6 Port the tree and list keyboard tests.** `apps/desktop/e2e/a11y/folder-tree-keys.spec.ts` from `browser_treeListbox.js` and `message-list-keys.spec.ts` from `browser_treeView.js`: arrows, Home/End, PageUp/Down, Shift+arrows extend the selection, Space toggles, Right expands and Left collapses (swapped in RTL).
  **Check:** `just e2e`.
- [ ] **31.1.7 Commit.** `fix(a11y): keyboard focus, roving tabindex and pane cycling`.

### 31.2 Screen reader audit

**Outcome:** Orca on Linux reads every surface correctly, and automated checks
catch regressions.

- [ ] **31.2.1 Record the widget roles.** Short note `docs/a11y/roles.md`:
  - Message list: `role="grid"` for the flat list, `role="treegrid"` when threaded (as `TreeViewTableBody` does), with `aria-rowcount` set to the total, `aria-rowindex` on each virtual row, `aria-multiselectable="true"`, `aria-selected` on rows, and `aria-level`/`aria-expanded` for thread rows. One `gridcell` per row whose accessible name is "sender, subject, date, state".
  - Folder tree: `role="tree"`, `treeitem`, `group`, `aria-expanded`, unread count in the name ("Inbox, 12 unread").
  - Tabs: `tablist`, `tab` with `aria-selected` and `aria-controls`, `tabpanel`.
  - Reader: the sandboxed iframe gets `title` = "Message: <subject>"; the header pane is a `region` labelled by the subject heading.
  - Roving tabindex, not `aria-activedescendant`: WebKitGTK and Orca handle real focus more reliably. Test that claim in 31.2.7 and revise if wrong.

  **Check:** the note exists and is linked from the learning site.
- [ ] **31.2.2 Apply roles to the folder tree.** `features/folder-tree/` rows render `role="treeitem"` with `aria-level`, `aria-setsize`, `aria-posinset`, `aria-expanded` and `aria-selected`.
  **Design refs:** `folder-tree`, `sidebar-item`.
  **Check:** `folder-tree.a11y.test.tsx` queries by role and name.
- [ ] **31.2.3 Apply roles to the message list.** `features/message-list/message-list.tsx` and `row/message-row.tsx`: `grid`/`treegrid`, `aria-rowcount`, `aria-rowindex = windowOffset + i + 1` (O(1); see the Phase 30 note on `_setRowAriaAttributes`). Add `row/row-accessible-name.logic.ts` that builds the name from `MessageRow` using the i18n `t()` (31.4).
  **Design refs:** `inbox-list`, `inbox-row`, `row-selected`.
  **Check:** `row-accessible-name.logic.test.ts` and `message-list.a11y.test.tsx`.
- [ ] **31.2.4 Apply roles to the tab bar.** `features/tabs/tab-bar/tab-bar.tsx` (3.5.3): `tablist` with `aria-label`, each tab `tab` with `aria-controls` pointing at the tab host panel; close buttons have names ("Close tab: Inbox").
  **Design refs:** `tab-bar`.
  **Check:** `tab-bar.a11y.test.tsx`.
- [ ] **31.2.5 Name the reader frame.** `features/reader/message-frame/message-frame.tsx` (5.3.5) sets `title` from the subject; the conversation view uses `article` per message card with `aria-labelledby` the sender line; attachment chips are buttons with "Open attachment: name, size".
  **Design refs:** `thread-view`, `message-card`, `message-header`, `attachment-chip`.
  **Check:** `message-frame.a11y.test.tsx`.
- [ ] **31.2.6 Announce status changes.** `shared/a11y/live-region.tsx` mounts one polite and one assertive region in `app/providers.tsx`; `useAnnounce()` writes to them. Toasts (undo, sent, errors), sync errors and "N new messages" use it. The message pane region stays `aria-live="off"` as in `about3Pane.xhtml`.
  **Design refs:** `toast`, `sync-status`.
  **Check:** `live-region.test.tsx`.
- [ ] **31.2.7 Run the Orca pass.** Walk the audit sheet with Orca on, write what Orca says for each surface into `docs/a11y/orca-pass.md`, and add a fix step `31.2.7a…` for each problem. Record WebKitGTK and Orca versions.
  **Check:** every row has a result and no open problem.
- [ ] **31.2.8 Add automated checks.** Turn `jsx-a11y` from recommended to strict in `eslint.config.js`. Add `@axe-core/playwright` and `apps/desktop/e2e/a11y/axe.spec.ts`, which opens each main view in browser mode (inbox, reader, composer, search, settings, contacts, calendar), in light and dark, LTR and RTL, and fails on any serious or critical violation.
  **Check:** `just e2e` passes; a temporary unlabeled icon button makes it fail.
- [ ] **31.2.9 Commit.** `fix(a11y): screen reader roles, names and live regions`.

### 31.3 Color contrast and reduced motion

**Outcome:** Every text and UI token pair meets WCAG 2.2 AA in both themes, and
motion respects the user's setting.

- [ ] **31.3.1 Add the contrast test.** `shared/design-system/tokens/contrast.test.ts` reads the semantic CSS files and checks a declared list of pairs in `tokens/contrast-pairs.ts` (text on surface: 4.5:1; large text and UI components such as borders of inputs and the focus ring: 3:1) for light and dark. It reuses the ratio function behind the Design Preview swatches (2.6.2); move it to `tokens/contrast.logic.ts` if it lives in the preview feature.
  **Check:** `just test-web` fails on a temporary low-contrast token.
- [ ] **31.3.2 Fix failing tokens.** Adjust primitives or semantic tokens until every pair passes. Record each changed token, the old and new ratio, and the reference it moves away from under "Accepted differences" in the catalogue.
  **Design refs:** all surfaces.
  **Check:** contrast test passes; visual baselines updated on purpose.
- [ ] **31.3.3 Check label pills and tag colors.** User-chosen tag colors can fail contrast. In `shared/design-system/mail/label-pill/label-pill.logic.ts`, choose the text color by ratio, as `TB/mail/themes/shared/mail/tagColors.css` does with its readable-text approach.
  **Design refs:** `label-pill`.
  **Check:** `label-pill.logic.test.ts` with dark, light and mid colors.
- [ ] **31.3.4 Respect reduced motion.** `theme-provider.tsx` sets `data-reduce-motion` from `appearance.reduce_motion` or `prefers-reduced-motion`. The motion tokens collapse durations to 0 under it. Remove any JS animation not driven by the tokens (tree expand, toast slide, tab drag).
  **Check:** `theme-provider.test.tsx`; with the setting on, `axe.spec.ts` screenshots show no transition classes.
- [ ] **31.3.5 Check text scaling.** At font scale 200% (Phase 2.2.6 `data-font-scale`), no text is clipped and no content needs two-direction scrolling at 1280×800 (WCAG 1.4.4, 1.4.10). Add a visual test per main view at 200%.
  **Check:** `apps/desktop/e2e/visual/font-scale.spec.ts`.
- [ ] **31.3.6 Commit.** `fix(a11y): contrast to wcag 2.2 aa and reduced motion`.

### 31.4 i18n framework and string extraction

**Outcome:** Every user-visible string in TS and Rust comes from a Fluent
catalog, and lint blocks new hard-coded strings.

- [ ] **31.4.1 Decide the framework (decision 0071).** Compare i18next, Fluent (`@fluent/bundle` + `@fluent/react`, and `fluent-bundle` in Rust) and Lingui: plural and gender handling (Arabic has six plural categories), message format readability for translators, one format for UI and Rust, bundle size, TypeScript key checking, and tooling. Thunderbird uses Fluent `.ftl` files (`TB/mail/locales/en-US/messenger/`). Recommended: Fluent, because the same `.ftl` files and rules work in Rust for notifications, and its selectors handle plurals per locale. Write `plan/decisions/0071-i18n-framework.md` and get the user's OK.
  **Check:** decision recorded and accepted.
- [ ] **31.4.2 Build `shared/i18n/`.** (The folder is already reserved in 03-repo-layout.)
  - `locales/en-US/*.ftl`, one file per feature domain (`shell.ftl`, `message-list.ftl`, `reader.ftl`, `composer.ftl`, …), with "Variables:" comments as in `about3Pane.ftl`.
  - `load-bundle.ts`: imports the `.ftl` files for a locale with Vite `?raw` and builds a `FluentBundle` with fallback to `en-US`.
  - `i18n-provider.tsx` (wraps `LocalizationProvider`), `use-t.ts` returning `t(id, args)`, `<Trans id>` for markup.
  - `message-ids.ts` generated by `tools/i18n/gen-ids.mjs` from the en-US files, so `t()` keys are type-checked.
  - Register the provider in `app/providers.tsx`.

  **Check:** `use-t.test.tsx` (plural selection, fallback, missing ID logs once).
- [ ] **31.4.3 Add the hard-coded string lint rule.** `apps/desktop/eslint-rules/no-hardcoded-ui-strings.js`: flags JSX text and string literals in `aria-label`, `title`, `placeholder`, `alt` and toast calls inside `src/features/**` and `src/shared/design-system/**`. Allow an explicit `// i18n-ignore: <reason>` comment. Test file next to it.
  **Check:** `pnpm -C apps/desktop exec vitest run eslint-rules` and the rule reports the current count.
- [ ] **31.4.4 Extract strings feature by feature.** One step per feature folder, numbered `31.4.4a` (app-shell), `b` (tabs), `c` (command-palette), `d` (folder-tree), `e` (message-list), `f` (reader), `g` (account-setup), `h` (composer), `i` (search), `j` (views), `k` (filters), `l` (contacts), `m` (calendar), `n` (crypto UIs), `o` (settings), `p` (anything left). Each: replace literals with `t()`, add IDs to the domain `.ftl`, update fixtures and tests to query by role and localized name.
  **Check:** after the last one, the lint rule reports zero and is set to `error`.
- [ ] **31.4.5 Localize errors.** Each `CoreError` kind in the core-client gets an `l10n_id` (for example `error-auth-failed`) and typed args. `shared/core-client/error-message.ts` maps it through `t()`. No error text crosses IPC as English prose.
  **Check:** `error-message.test.ts` covers every kind (exhaustive switch).
- [ ] **31.4.6 Localize Rust-side strings.** Notifications and the tray tooltip are built in Rust. Add `crates/mrv-core/src/l10n/` (`localizer.rs` with `Localizer::new(locale)` over `fluent-bundle`, `format(id, args)`) and `crates/mrv-core/locales/<locale>/core.ftl` embedded with `include_str!`. The locale comes from `general.locale` or `sys-locale`. Use it in the notification and tray code from Phase 10.
  **Check:** `crates/mrv-core/src/l10n/localizer.rs` tests (plural, fallback); a notification test asserts the German text when the locale is `de`.
- [ ] **31.4.7 Format dates, numbers and lists with Intl.** `shared/format/format-message-date.logic.ts` applies the `nsMsgDBView::FetchDate` rule (today: time only; last 7 days: weekday and time; else short date) through `Intl.DateTimeFormat` with the active locale; `format-count.logic.ts` uses `Intl.NumberFormat`; `format-size.logic.ts` uses `Intl.NumberFormat` with `unit: "kilobyte"…`; `format-list.logic.ts` uses `Intl.ListFormat` for recipients. Replace every ad-hoc formatter (`relative-time.logic.ts` and others) with these.
  **Check:** tests with fixed `now`, in `en-US`, `de`, `ar` (Arabic-Indic digits) and `he`.
- [ ] **31.4.8 Commit.** One commit per extraction step (`refactor(i18n): extract message-list strings`), then `feat(i18n): fluent catalogs, lint rule and intl formatting`.

### 31.5 Second language and RTL

**Outcome:** The app runs fully in the second language and in an RTL language
with a mirrored layout.

- [ ] **31.5.1 Add a pseudo-locale.** `shared/i18n/pseudo.logic.ts` makes `en-XA` (accented, 30% longer) and `ar-XB` (mirrored, RTL) from en-US at load time, like Firefox's pseudo-locales. Dev builds list them in the language menu. Use them to find clipped text and missed strings before real translations exist.
  **Check:** `pseudo.logic.test.ts`; with `en-XA`, no visible text is plain ASCII.
- [ ] **31.5.2 Add the language setting.** Settings → General → Language: "System" plus each shipped locale shown in its own name (`Intl.DisplayNames`). Changing it reloads bundles in place and tells the core (`settings.set("app.locale")`), which reloads its `Localizer`. `<html lang dir>` follow the locale.
  **Design refs:** `settings-row`, `settings-modal`.
  **Check:** `language-setting.test.tsx`; e2e switches language without restart.
- [ ] **31.5.3 Audit CSS for logical properties.** `tools/i18n/check-logical-css.mjs` scans `src/**/*.css` and class names for physical properties and utilities (`margin-left`, `ml-*`, `pl-*`, `left-*`, `text-left`, `border-l`, `rounded-l`) and fails listing each; the fix is the logical form (`ms-*`, `ps-*`, `start-*`, `text-start`, `border-s`, `rounded-s`). Add it to `just lint`. Fix every hit.
  **Check:** `just lint` passes; a temporary `ml-2` fails it.
- [ ] **31.5.4 Mirror the layout.** With `dir="rtl"`: pane order, resizable handles, the tab bar, chevrons and directional icons (`Icon` gets a `mirrorInRtl` flag for arrows, reply, forward and indent; logos and checkmarks do not flip), the virtual list's horizontal scroll, and the composer editor (TipTap direction per paragraph with `dir="auto"`). Message bodies keep their own direction: the sanitized HTML gets `dir="auto"` on the body.
  **Design refs:** `app-frame`, `sidebar`, `inbox-row`, `thread-view`, `composer-full`, `tab-bar`.
  **Check:** `apps/desktop/e2e/visual/rtl.spec.ts` baselines for the main views in `ar-XB`.
- [ ] **31.5.5 Translate the second language.** Copy each `en-US` `.ftl` to `locales/<lang>/`, translate, and run `tools/i18n/check-catalogs.mjs`: every en-US ID exists, no extra IDs, variables match, and each plural selector covers that locale's `Intl.PluralRules` categories. Same for `crates/mrv-core/locales/<lang>/core.ftl`. The user reviews.
  **Check:** `check-catalogs.mjs` passes; user review noted in the phase notes.
- [ ] **31.5.6 Translate the RTL language** the same way, with all six Arabic plural categories (`zero`, `one`, `two`, `few`, `many`, `other`) where counts appear, or Hebrew's (`one`, `two`, `other`).
  **Check:** `check-catalogs.mjs` passes; Orca reads an Arabic row correctly.
- [ ] **31.5.7 Add CI coverage.** `just ci` runs `check-catalogs.mjs` and the axe spec in `ar-XB`. New strings without translations fall back to en-US and are listed by `check-catalogs.mjs --missing` as a warning, not an error, so features can land before translation.
  **Check:** `just ci`.
- [ ] **31.5.8 Commit.** `feat(i18n): add <lang> and <rtl-lang> with mirrored layout`.

## Learning site pages

Site: `learn/phase-31/`. Walkthrough topics:

1. `04-walkthrough/01-roving-tabindex.md`: `roving-tabindex.logic.ts` and the RTL key swap from `tree-listbox-mixin.mjs`; anchor `next_index`.
2. `04-walkthrough/02-pane-cycling.md`: F6 handling and the ported `browser_paneFocus.js` test.
3. `04-walkthrough/03-grid-roles-for-a-virtual-list.md`: `aria-rowcount`/`aria-rowindex` on a 200k-row virtual list; anchors `message_row_aria`, `row_accessible_name`.
4. `04-walkthrough/04-live-regions.md`: `live-region.tsx` and `useAnnounce`.
5. `04-walkthrough/05-contrast-tests.md`: `contrast.logic.ts` and the declared pairs.
6. `04-walkthrough/06-fluent-in-react.md`: `load-bundle.ts`, `use-t.ts`, generated IDs; compared with `about3Pane.ftl`.
7. `04-walkthrough/07-fluent-in-rust.md`: `Localizer` and notifications.
8. `04-walkthrough/08-dates-and-plurals.md`: `format-message-date.logic.ts` vs `nsMsgDBView::FetchDate`, and Arabic plural categories.
9. `04-walkthrough/09-rtl-and-logical-css.md`: the logical-CSS checker, icon mirroring and `dir="auto"` bodies.

## How to test

**Automated**

| Test | Location | Covers |
|---|---|---|
| Roving tabindex | `apps/desktop/src/shared/keyboard/roving-tabindex/roving-tabindex.logic.test.ts` | Keys, paging, RTL swap |
| Pane focus | `apps/desktop/e2e/a11y/pane-focus.spec.ts` | F6 cycle (port of `browser_paneFocus.js`) |
| Tree and list keys | `apps/desktop/e2e/a11y/folder-tree-keys.spec.ts`, `message-list-keys.spec.ts` | Ports of `browser_treeListbox.js`, `browser_treeView.js` |
| Roles and names | `features/**/**.a11y.test.tsx` | grid/treegrid, tree, tablist, frame title |
| Axe | `apps/desktop/e2e/a11y/axe.spec.ts` | No serious violations in light, dark, LTR, RTL |
| Contrast | `apps/desktop/src/shared/design-system/tokens/contrast.test.ts` | WCAG 2.2 AA pairs |
| Hard-coded strings | `apps/desktop/eslint-rules/no-hardcoded-ui-strings.test.js` | Lint rule |
| Fluent UI | `apps/desktop/src/shared/i18n/use-t.test.tsx` | Plurals, fallback |
| Fluent Rust | `crates/mrv-core/src/l10n/localizer.rs` | Plurals, fallback, notification text |
| Intl formatting | `apps/desktop/src/shared/format/*.logic.test.ts` | Dates, counts, sizes, lists per locale |
| Catalog check | `tools/i18n/check-catalogs.mjs` (run in CI) | IDs, variables, plural categories |
| RTL visuals | `apps/desktop/e2e/visual/rtl.spec.ts` | Mirrored layout |

Command: `just test && just e2e`

**Manual checks**

1. Keyboard only: Tab into the app, F6 to the list, arrows to a message, Enter → the reader opens; F6 back; R → reply composer with focus in the body; Escape → back to the list with the same row focused.
2. Orca on, arrow down the list → "Ada Lovelace, Meeting notes, 10:42, unread, row 3 of 200,000".
3. Orca on, arrow in the folder tree → "Inbox, 12 unread, level 1, expanded".
4. Open the command palette and press Escape → focus returns to where it was.
5. Settings → Language → the second language → every visible string changes, a new-mail notification arrives in that language.
6. Settings → Language → Arabic → the sidebar moves to the right, the reply arrow points the other way, dates show Arabic-Indic digits, "3 messages" uses the right plural form.
7. Settings → Reduce motion → On → expanding a folder and showing a toast have no animation.
8. Design Preview → Colors → every swatch shows a ratio of at least 4.5 for text tokens, in both themes.

## Done criteria

- [ ] The visible result works as described, checked by hand.
- [ ] Every step above is ticked.
- [ ] `just ci` passes (lint, sizes, tests, bindings fresh), including the axe spec and `check-catalogs.mjs`.
- [ ] `docs/a11y/keyboard-audit.md` and `docs/a11y/orca-pass.md` have no open rows.
- [ ] Zero serious or critical axe violations in every main view, light and dark, LTR and RTL.
- [ ] All declared token pairs meet WCAG 2.2 AA (4.5:1 text, 3:1 large text and UI).
- [ ] `no-hardcoded-ui-strings` is at `error` with zero violations.
- [ ] Two extra locales ship (one RTL), each with 100% of en-US IDs.
- [ ] Decision 0071 is recorded.
- [ ] Phase 30 budgets still pass (`just bench-report`): roles and i18n must not slow B1, B3 or B4.
- [ ] The learning site `learn/phase-31/` builds with `just learn-phase 31`, every walkthrough page above exists, and all includes resolve.
- [ ] The hub lists this phase.

## Post-phase checklist

- [ ] Remove dead code, debug logging and stray `TODO`s (each remaining TODO names a future step).
- [ ] Record any decisions in `plan/decisions/` and any plan changes in `plan/PLAN-CHANGES.md` (including the new `docs/a11y/` folder).
- [ ] Update `design/references/catalog.md` (contrast changes as accepted differences, RTL notes per surface).
- [ ] Design provenance audit: every UI `.tsx` added in this phase starts with a `// design-ref:` line naming real surfaces and library entries, `check_work.py` passes, and no screen was invented where the library had a reference.
- [ ] Take demo screenshots (English, second language, RTL) into `learn/phase-31/src/images/` and fill `00-overview.md`.
- [ ] Build the learning site (`just learn`), add the phase row to `learn/hub/src/phases.md`, and merge the glossary.
- [ ] Mark the phase done in `plan/README.md`.
- [ ] Commit: `docs(plan): complete phase 31`.
- [ ] Demo the visible result to the user. List what was built, anything skipped and why, and any open questions.
