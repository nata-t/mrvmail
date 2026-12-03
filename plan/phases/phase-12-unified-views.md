# Phase 12: Multiple accounts, unified inbox and Views

> Part C: Accounts and sync · Previous: [Phase 11](phase-11-actions-offline.md) · Next: [Phase 13](phase-13-composer-send.md)

## Goal and visible result

**Goal:** Make several accounts feel like one mailbox. Add an account switcher
and sidebar sections, a unified inbox and smart folders across accounts, and
Notion Mail–style **Views**: saved queries over any folders with filters,
grouping and sorting, kept fast by a `view_hits` cache.

**Visible result:**

1. Run `just dev` with two or more accounts. The account switcher at the top of
   the sidebar offers "All accounts" and each account. With "All accounts", the
   **Unified Inbox** lists mail from every account, each row with its account's
   color dot.
2. Click **New view**, pick "Unread from GitHub in the last 7 days", group by
   sender, and save. The view appears in the sidebar with its unread count, and
   new matching mail shows up in it live.
3. In any list, open the sort menu and choose "Group by date": "Today",
   "Yesterday", "Last 7 days" headers appear, with counts, and can be collapsed.

## Pre-phase checklist

- [ ] Phase 11 is marked done in `plan/README.md`.
- [ ] Phase 4.6 live views exist: `ViewFilter::from_spec` (SQL clause plus `matches`), the in-memory key list with `GroupHeader` keys, and `date_group` in `live_view/date_group.rs`. Phase 4.8 renders `date-group-header` rows.
- [ ] Phase 11.2.1 `ActionTarget::View` exists, so actions work on any view.
- [ ] **User action:** at least two accounts are added for the manual checks (any two IMAP accounts; Phase 6/7).
- [ ] Read every file in "Thunderbird reference files" below.
- [ ] Open every design surface listed in "Notion Mail design reference" in `design/references/catalog.md`.
- [ ] **Design-first:** run `python3 .claude/skills/mrvmail/scripts/design.py refs 12` and open every Figma frame (Figma tools; `design.py figma <label>` gives fileKey/nodeId) and screenshot it lists. Build from those references, never from memory (rules §6).

## Thunderbird reference files

| Path | What to study | Copy / Simplify / Skip |
|---|---|---|
| `TB/mail/modules/SmartMailboxUtils.sys.mjs` | `folderTypes` (Inbox, Drafts, Templates, Sent, Archives, Junk, Trash; Outbox commented out), `getSmartFolder` (each account's folder with the flag plus all its non-special descendants) | **Copy** the folder selection. **Skip** the fake "smart mailboxes" server and virtual-folder files |
| `TB/mailnews/base/src/VirtualFolderWrapper.sys.mjs` | `createNewVirtualFolder`, `searchFolders`, `searchString`, `onlineSearch` | **Copy** the concept (a saved query over a set of folders). **Skip** storing it as a folder and the online search flag |
| `TB/mail/modules/SearchSpec.sys.mjs` | View terms, virtual-folder terms and user terms ANDed together; `_groupifyTerms` and `_flattenGroupifyTerms` keep OR groups intact | **Copy** the layering: view query AND quick filter AND search |
| `TB/mailnews/db/panorama/src/LiveViewFilters.h` | `SingleFolderFilter`, `MultiFolderFilter`, `VirtualFolderFilter`, `MessageFlagsFilter` (`UnreadMessagesFilter`, `FlaggedMessagesFilter`), `TaggedMessagesFilter`, `DateRangeFilter`; each has `mSQLClause`, `mSQLParams` and `Matches()` | **Copy** the pairing of a SQL clause with an in-memory matcher |
| `TB/mailnews/db/panorama/src/LiveView.cpp` | `CountMessages` and `CountUnreadMessages` for `GROUPED_BY_SORT` (distinct group keys) | **Copy** the group counting |
| `TB/mailnews/db/panorama/src/SearchFolderHits.cpp` | `SearchFolderHitsCache` (`AddHitsForFolder`, `RemoveHitForFolder`, `RemoveAllHitsForFolder`) | **Copy** as `view_hits` |
| `TB/mailnews/db/panorama/content/LiveViewDataAdapter.mjs` | The grouped adapter (`GROUPED_BY_SORT`): header rows, collapsed groups | **Copy** the row model |
| `TB/mailnews/base/src/nsMsgGroupView.cpp` | `GetAgeBucketValue`, `HashHdr` (group keys per sort type: author, recipient, tags, account, priority, status, attachments, flagged) | **Simplify**: a fixed set of group fields, keyed in Rust |
| `TB/mail/modules/DBViewWrapper.sys.mjs` | How sort, threading and grouping are remembered per folder | **Copy** per-folder persistence |
| `TB/mail/base/content/about3Pane.js` | `folderPane` modes ("all", "smart", "unread", "favorite") | **Simplify**: sidebar sections instead of modes |

**Thunderbird tests to port:**

- `TB/mailnews/db/panorama/test/xpcshell/test_liveViewSQL.js` `testVirtualFolder` (Phase 4.6.1 ported the other clauses) → `crates/mrv-mailbox/src/views/compile_sql_tests.rs`
- `TB/mailnews/db/panorama/test/xpcshell/test_searchFolderHitCache.js` → `crates/mrv-mailbox/tests/test_view_hits.rs`
- `TB/mailnews/db/panorama/test/xpcshell/test_liveViewGroupedDataAdapter.js` (date and subject, both directions, flag changes moving rows between groups) → `crates/mrv-mailbox/tests/test_grouped_view.rs`
- `TB/mail/test/browser/folder-tree-modes/browser_smartFolders.js` (smart Inbox includes non-special subfolders) → `crates/mrv-mailbox/src/smart_folders/smart_folder_ids_tests.rs`
- `TB/mail/base/test/browser/browser_groupedBySortPersistence.js` → `apps/desktop/e2e/sort-group-persistence.spec.ts`

## Notion Mail design reference

| Surface | Used in steps | Notes |
|---|---|---|
| `sidebar-account-switcher` | 12.1.3 | Closed, open, account color dots, unread per account |
| `sidebar`, `sidebar-section`, `sidebar-item` | 12.1.2, 12.2.4, 12.4.1 | Collapsible sections, counts, selected state |
| `dropdown-menu` | 12.1.3, 12.4.4, 12.5.4 | Switcher menu, "Save as view", sort and group menu |
| `inbox-row` | 12.1.4, 12.2.5 | Account color dot in unified lists |
| `views-list` | 12.4.1 | Icons, counts, drag reorder |
| `view-editor` | 12.4.2, 12.4.3 | Name, icon, scope, conditions, grouping, live count |
| `context-menu`, `dialog` | 12.4.1 | Edit, duplicate, delete with confirmation |
| `list-header` | 12.4.4, 12.5.4 | View title, sort and group button |
| `date-group-header`, `inbox-list` | 12.5.3, 12.5.4 | Group headers with counts, collapsed state |
| `empty-state` | 12.4.5 | A view with no matches |
| `label-pill` | 12.4.2 | Tag values inside condition rows |

**Library entries** (from `design/references/usage-map.md`; `design.py refs 12` lists the exact Figma entries):
every icon comes from **U1** icons (Notion Icons); this phase also builds from **U2** illustrations (Notion Club, Office Club); **U3** delivery and payment illustrations (Ecommerce Club); **U4** sidebar chrome (Page 1, Page 2, Notion, Homepage); **U5** document layout (Page 1, Page 2, Wikis); **U10** forms (Contact Sales); **U15** grouped lists (Careers); **U17** wallpapers (Notion Wallpapers).
Each UI file records the entries it used in its `// design-ref:` line.

## Data model changes

`crates/mrv-store/migrations/1201_views.sql` (the tables from 06-data-model, plus
one index for hit maintenance):

```sql
CREATE TABLE views (id INTEGER PRIMARY KEY, name TEXT NOT NULL, icon TEXT,
  query TEXT NOT NULL,                                 -- JSON ViewQuery (folders, filters, search)
  sort TEXT NOT NULL, group_by TEXT, sort_order INTEGER NOT NULL DEFAULT 0);
CREATE TABLE view_hits (view_id INTEGER REFERENCES views(id) ON DELETE CASCADE,   -- like Panorama search_folder_hits
  message_id INTEGER REFERENCES messages(id) ON DELETE CASCADE, PRIMARY KEY(view_id, message_id));
CREATE INDEX view_hits_message ON view_hits(message_id);
```

- `query` holds a versioned `ViewQuery`:
  `{"version":1,"scope":{"kind":"folders","ids":[3,9],"include_subfolders":true},"match":"all","conditions":[{"field":"unread","value":true},{"field":"from","op":"contains","value":"github"},{"field":"date","relative_days":7}]}`.
  Scope kinds are `all_accounts`, `accounts`, `folders` and `smart`.
- `sort` holds `{"column":"date","direction":"desc","threaded":false}`.
  `group_by` is one of `date`, `sender`, `account`, `tag`, `flagged`, `unread`,
  `attachment`, or NULL.
- Per-folder sort and grouping go in `folder_properties` (`view.sort`,
  `view.group_by`). The sidebar's account filter and collapsed sections go in
  `settings` (`ui.sidebar.account_filter`, `ui.sidebar.collapsed`).
- Date buckets stay in Rust (`live_view/date_group.rs`, Phase 4.6.3); nothing
  about grouping is stored except the choices above.

## Sub-phases and steps

### 12.1 Account switcher and sidebar sections

**Outcome:** The sidebar shows one section per account, a unified section and a
Views section, filtered by the account switcher.

- [ ] **12.1.1 Summarize accounts.** Add `AccountService::summaries() -> Vec<AccountSummary>`
  in `crates/mrv-accounts/src/summary.rs` (`id`, `display_name`, `email`,
  `color`, `kind`, `inbox_unread`, `connection`), plus `reorder(ids)` and
  `set_color(id, color_token)`. Tauri commands in
  `src-tauri/src/features/accounts/commands.rs`. **Check:**
  `cargo nextest run -p mrv-accounts summary`.
- [ ] **12.1.2 Build the sections.** In the Phase 3.3 sidebar feature
  (`features/sidebar/`), add `sections/sidebar-sections.logic.ts` with
  `buildSections(accounts, filter, views) -> SidebarSection[]`: "All accounts"
  (only when there are 2+ accounts and the filter is "all"), "Views", then one
  section per account holding its Phase 8.8 folder tree. Collapsed sections are
  saved in `ui.sidebar.collapsed`. **Design refs:** `sidebar`, `sidebar-section`.
  **Check:** `sidebar-sections.logic.test.ts`.
- [ ] **12.1.3 Add the account switcher.** `features/sidebar/account-switcher/account-switcher.tsx`:
  a dropdown with "All accounts" and each account (color dot, name, unread
  count), then "Add account" (Phase 6 flow) and "Manage accounts" (settings).
  The choice is saved in `ui.sidebar.account_filter`. The palette gets
  "Switch to account: <name>" commands; there is no default key because Alt+1…9
  already select tabs (Phase 3.6.2). **Design refs:** `sidebar-account-switcher`,
  `dropdown-menu`. **Check:** `account-switcher.test.tsx`.
- [ ] **12.1.4 Show the account on rows.** When a list spans several accounts,
  `inbox-row` shows the account color dot, and the row tooltip names the
  account. Add `account_id` and `account_color` to the Phase 4 `MessageRow`.
  **Design refs:** `inbox-row`. **Check:** `message-row.test.tsx`.
- [ ] **12.1.5 Commit.** `feat(sidebar): account switcher and sidebar sections`.

### 12.2 Unified inbox and smart folders

**Outcome:** Unified Inbox, Drafts, Sent, Archives, Junk and Trash across accounts,
opening as fast as a single folder.

- [ ] **12.2.1 Pick the folders.** `crates/mrv-mailbox/src/smart_folders/smart_folder_ids.rs`:
  `fn smart_folder_ids(folders: &[FolderSummary], kind: SmartKind) -> Vec<FolderId>`
  returns, for every account, folders with the matching flag plus all their
  descendants that carry no special-use flag (`getSmartFolder`).
  `SmartKind::{Inbox, Drafts, Templates, Sent, Archives, Junk, Trash}`. Port the
  `browser_smartFolders.js` scenario. **Check:**
  `cargo nextest run -p mrv-mailbox smart_folder_ids`.
- [ ] **12.2.2 Extend the live view spec.** In `crates/mrv-types/src/views/view_spec.rs`
  (Phase 3.1.4) add `ViewSpec::Smart(SmartKind)`, `ViewSpec::Query(ViewQuery)` and
  `ViewSpec::Saved(ViewId)`, and give `ViewFilter::from_spec` in
  `crates/mrv-mailbox/src/live_view/filter.rs` the new arms. Smart and multi-folder scopes compile to
  `m.id IN (SELECT message_id FROM message_locations WHERE folder_id IN (…))`
  (`MultiFolderFilter`), which also removes duplicates when a message has
  several locations. Recompute smart folder IDs on `FoldersChanged`. **Check:**
  `insta` snapshot of the generated SQL.
- [ ] **12.2.3 Check the query plan and B3.** `crates/mrv-mailbox/tests/unified_query_plan.rs`
  runs `EXPLAIN QUERY PLAN` and asserts the `message_locations` primary key and
  `messages_date` are used. Add `crates/mrv-bench/src/scenarios/unified_inbox_open.rs`
  (5 accounts × 40,000 Inbox messages). **Check:** first window ≤ 100 ms (B3).
- [ ] **12.2.4 Put unified folders in the sidebar.** The "All accounts" section
  shows Unified Inbox and, collapsed under "More", All Drafts, Sent, Archives,
  Junk and Trash. Counts come from `MailboxService::smart_counts()` (sums of
  folder counts). Opening a unified folder calls `clear_new` for each member
  folder (Phase 10.4.2). **Design refs:** `sidebar-item`, `sidebar-section`.
  **Check:** `apps/desktop/e2e/unified-inbox.spec.ts` with a two-account fixture.
- [ ] **12.2.5 Route actions per account.** Confirm that Phase 11
  `resolve_targets` splits a unified selection by account, and add a test that
  archiving rows from two accounts queues one move per account into each
  account's own Archive folder. **Check:**
  `crates/mrv-sync/tests/unified_archive.rs`.
- [ ] **12.2.6 Commit.** `feat(mailbox): unified inbox and smart folders`.

### 12.3 Views model (saved queries)

**Outcome:** Views are stored, compiled to SQL, matched in memory, and backed by
an always-current `view_hits` table.

- [ ] **12.3.1 Add the migration and repository.** `1201_views.sql` (DDL above)
  and `crates/mrv-store/src/repos/views/views_repo.rs` with `insert`, `update`, `delete`,
  `list`, `reorder`. **Check:** `cargo nextest run -p mrv-store views`.
- [ ] **12.3.2 Define `ViewQuery`.** `crates/mrv-types/src/views/view_query.rs` (so the
  bindings carry it):
  `ViewQuery { version, scope: ViewScope, match_mode: MatchMode, conditions: Vec<ViewCondition> }`
  with `ViewCondition::{Unread(bool), Flagged(bool), Tagged { key, wanted }, DateRange { from, to }, RelativeDays(u32), From(TextMatch), To(TextMatch), Subject(TextMatch), HasAttachment(bool)}`
  and `validate()` in `crates/mrv-mailbox/src/views/validate.rs`. Write `plan/decisions/0034-view-query-model.md`. **Check:**
  serde round-trip and validation tests.
- [ ] **12.3.3 Compile to SQL.** `crates/mrv-mailbox/src/views/compile_sql.rs`:
  `fn compile(query: &ViewQuery, now: i64) -> SqlFilter { clause, params }`, with
  one small function per condition in `views/conditions/` (unread →
  `flags & 1 = 0`; flagged → `flags & 4 = 4`; tagged → `EXISTS` over
  `message_tags` and `tags.key`; text → `LIKE ? ESCAPE '\'`; dates →
  `date BETWEEN ? AND ?`). Conditions join with AND or OR by match mode; the
  result is ANDed with the scope, and later with quick filters (15.7) and search,
  as in `SearchSpec`. Port the `test_liveViewSQL.js` cases. **Check:**
  `cargo nextest run -p mrv-mailbox compile_sql`.
- [ ] **12.3.4 Match in memory.** `crates/mrv-mailbox/src/views/matches.rs`:
  `fn matches(query: &ViewQuery, meta: &MessageMeta, now: i64) -> bool`, the
  `Matches()` twin of each SQL clause, using the Phase 4.6.1 `MessageMeta`. **Check:** `crates/mrv-mailbox/tests/prop_view_matches.rs`:
  for random messages and queries, `matches` agrees with the SQL result.
- [ ] **12.3.5 Maintain `view_hits`.** `crates/mrv-mailbox/src/views/hits.rs`:
  `rebuild_hits(tx, view)` runs `INSERT INTO view_hits SELECT ?, id FROM messages WHERE <compiled>`
  as the `mrv-jobs` job `views.rebuild_hits` on create and edit.
  `update_hits_for(tx, message_ids)` runs on `MessagesIngested` and on every
  Phase 11 local apply: it evaluates `matches` for each saved view and inserts
  or deletes hits. Views with relative dates are rebuilt by a job at local
  midnight. Port `test_searchFolderHitCache.js`. **Check:**
  `cargo nextest run -p mrv-mailbox test_view_hits`.
- [ ] **12.3.6 Serve saved views.** `ViewSpec::Saved(id)` compiles to
  `m.id IN (SELECT message_id FROM view_hits WHERE view_id = ?)`. Add
  `ViewService` (`list`, `create`, `update`, `delete`, `reorder`,
  `preview_count(query)`), `CoreEvent::ViewsChanged`, view counts in
  `FolderCountsChanged`, and Tauri commands in
  `src-tauri/src/features/views/commands.rs`. **Check:**
  `crates/mrv-mailbox/tests/saved_view_live.rs`: a new matching message appears
  in the open view.
- [ ] **12.3.7 Commit.** `feat(views): saved queries with view_hits cache`.

### 12.4 Views editor UI

**Outcome:** Users create, edit, reorder and delete Views from the sidebar.

- [ ] **12.4.1 List views in the sidebar.** Create `features/views/` in the
  standard feature layout. `views-list/views-list.tsx` shows icon, name and
  unread count, reorders by drag (the drag library chosen for tabs in Phase 3.5)
  and has a context menu: Edit, Duplicate, Delete (with a confirmation dialog).
  **Design refs:** `views-list`, `sidebar-item`, `context-menu`, `dialog`.
  **Check:** `views-list.test.tsx`.
- [ ] **12.4.2 Build the editor.** `features/views/view-editor/view-editor.tsx`
  with `name-icon/`, `scope-picker/` (accounts and folders, with "include
  subfolders"), `condition-row/condition-row.tsx` (field, operator, value; tag
  values as pills), a match all/any toggle, the 12.5 sort and group controls, and
  a live count from `preview_count`, debounced 200 ms. `view-editor.logic.ts`
  holds `toViewQuery(form)` and `fromViewQuery(query)`. Keep each component under
  60 lines by splitting rows into sub-parts. **Design refs:** `view-editor`,
  `label-pill`. **Check:** `view-editor.logic.test.ts` (round trip) and
  `view-editor.test.tsx`.
- [ ] **12.4.3 Offer starting points.** `features/views/view-templates.ts`: Unread,
  Starred, Has attachments, Last 7 days, From a person. "New view" opens the
  editor pre-filled. **Design refs:** `view-editor`, `dropdown-menu`. **Check:**
  component test.
- [ ] **12.4.4 Save the current list as a view.** The `list-header` menu gets
  "Save as view", which opens the editor with the current folder as scope.
  **Design refs:** `list-header`, `dropdown-menu`. **Check:** component test.
- [ ] **12.4.5 Empty views.** A view with no matches shows an `empty-state` with
  "Edit view". **Design refs:** `empty-state`. **Check:**
  `apps/desktop/e2e/views.spec.ts` (create, see rows, edit, delete).
- [ ] **12.4.6 Commit.** `feat(views): views list and editor`.

### 12.5 Group-by and sort options

**Outcome:** Any list can be sorted and grouped, with group headers and counts,
remembered per folder and per view.

- [ ] **12.5.1 Add sort columns.** Extend `SortColumn` in
  `crates/mrv-types/src/views/view_options.rs` with `Received`, `Size` and
  `Account`, and add their ORDER BY terms to `live_view/order_query.rs` (Phase
  4.6.2), still ending with `id` so windows are stable. **Check:** insta
  snapshots of the new SQL.
- [ ] **12.5.2 Group by a field, not only by the sort.** Phase 4 groups by the
  sort column (`GROUPED_BY_SORT`). Add `ViewOptions.group_by: Option<GroupField>`
  with `GroupField::{Date, Sender, Account, Tag, Flagged, Unread, Attachment}`.
  `crates/mrv-mailbox/src/live_view/group_key.rs`:
  `fn group_key(field, meta: &MessageMeta, now) -> GroupKey` (dates use the
  Phase 4.6.3 `date_group`; tag uses the first tag by `tags.sort_order`, as in
  `nsMsgGroupView::HashHdr`). The field's column becomes the first ORDER BY term,
  so groups are contiguous and the existing header-key insertion works.
  **Check:** unit tests per field.
- [ ] **12.5.3 Count and collapse groups.** Add `total` and `unread` to
  `GroupHeaderRow` (if Phase 4 did not), computed while building the key list
  (`CountMessages`/`CountUnreadMessages` for `GROUPED_BY_SORT`). Add
  `set_group_collapsed(handle, key, collapsed)`: a collapsed group keeps its
  header key and drops its message keys. Port
  `test_liveViewGroupedDataAdapter.js` (date and subject in both directions; a
  flag change moves a row between unread groups). **Check:**
  `cargo nextest run -p mrv-mailbox test_grouped_view`.
- [ ] **12.5.4 Add the sort and group menu.** `features/message-list/list-header/sort-group-menu.tsx`:
  sort column, direction, threaded and group-by field. Settings save per folder
  (`folder_properties` `view.sort`, `view.group_by`) or per saved view. Generalize
  the Phase 4.8.4 date header into `features/message-list/group-header/group-header.tsx`
  with a collapse toggle and counts. **Design refs:** `list-header`,
  `dropdown-menu`, `date-group-header`, `inbox-list`. **Check:**
  `apps/desktop/e2e/sort-group-persistence.spec.ts`.
- [ ] **12.5.5 Measure B5.** Add a `mrv-bench` scenario that switches sort and
  grouping on the 200,000-message Inbox and on the unified Inbox. **Check:**
  ≤ 300 ms (B5), recorded in `bench/baseline.json`.
- [ ] **12.5.6 Commit.** `feat(message-list): sort and group-by options`.

## Learning site pages

Site: `learn/phase-12/`. Walkthrough topics (one page each):

1. `04-walkthrough/01-sidebar-sections-and-switcher.md`: `buildSections`, the account switcher and persisted sidebar state.
2. `04-walkthrough/02-smart-folders.md`: `smart_folder_ids`, the multi-folder clause, and the query-plan test, compared with `SmartMailboxUtils.sys.mjs`.
3. `04-walkthrough/03-the-view-query.md`: `ViewQuery`, versioning, and the layering taken from `SearchSpec.sys.mjs`.
4. `04-walkthrough/04-compiling-views-to-sql.md`: `compile` and the per-condition functions, compared with `LiveViewFilters.h`.
5. `04-walkthrough/05-matches-and-the-property-test.md`: `matches` and why it must agree with SQL.
6. `04-walkthrough/06-view-hits.md`: `rebuild_hits`, `update_hits_for`, midnight rebuilds, compared with `SearchFolderHitsCache`.
7. `04-walkthrough/07-the-views-editor.md`: `view-editor.tsx`, `toViewQuery` and live counts.
8. `04-walkthrough/08-grouping-by-field.md`: `GroupField`, `group_key`, header counts and collapsed groups, compared with `nsMsgGroupView.cpp`.

## How to test

**Automated**

| Test | Location | Covers |
|---|---|---|
| Sidebar sections | `features/sidebar/sections/sidebar-sections.logic.test.ts` | Sections per filter |
| Account switcher | `features/sidebar/account-switcher/account-switcher.test.tsx` | Choice saved, shortcuts |
| Smart folders | `crates/mrv-mailbox/src/smart_folders/smart_folder_ids_tests.rs` | Port: subfolders included, special ones excluded |
| Unified query plan | `crates/mrv-mailbox/tests/unified_query_plan.rs` | Index use |
| Unified archive | `crates/mrv-sync/tests/unified_archive.rs` | One move per account |
| SQL compile | `crates/mrv-mailbox/src/views/compile_sql_tests.rs` | Port of `testVirtualFolder`, every condition |
| Matcher vs SQL | `crates/mrv-mailbox/tests/prop_view_matches.rs` | Same answers |
| View hits | `crates/mrv-mailbox/tests/test_view_hits.rs` | Port of `test_searchFolderHitCache.js`, incremental updates |
| Saved view live | `crates/mrv-mailbox/tests/saved_view_live.rs` | New mail appears in the view |
| Group keys | `crates/mrv-mailbox/src/live_view/group_key.rs` | Key per field and date bucket |
| Grouped window | `crates/mrv-mailbox/tests/test_grouped_view.rs` | Port of grouped adapter tests |
| Editor logic | `features/views/view-editor/view-editor.logic.test.ts` | Form ↔ query round trip |
| E2E | `apps/desktop/e2e/unified-inbox.spec.ts`, `views.spec.ts`, `sort-group-persistence.spec.ts` | User flows |
| Benchmarks | `crates/mrv-bench/src/scenarios/unified_inbox_open.rs` and the sort/group scenario | B3, B5 |

Command: `just test` (plus `just e2e` and `cargo run -p mrv-bench -- unified-inbox-open sort-group`)

**Manual checks**

1. Open the account switcher → "All accounts" and each account with a color dot and unread count.
2. Choose "All accounts" and click Unified Inbox → rows from both accounts, newest first, each with its account dot.
3. Choose one account → only that account's folders and mail show; restart the app → the same account is still chosen.
4. Archive two rows from different accounts in the Unified Inbox → each goes to its own account's Archive folder.
5. Click New view → Unread, add "From contains github", "Last 7 days", group by sender, save → the view lists matching mail with sender headers and an unread count in the sidebar.
6. Send yourself a matching email → it appears in the open view and the count goes up.
7. Mark it read → it leaves the view at once (it no longer matches).
8. In the Inbox choose Group by date → Today, Yesterday and Last 7 days headers with counts; collapse "Yesterday", switch folders and back → still collapsed and still grouped.
9. Drag a view above another, restart → the order is kept.

## Done criteria

- [ ] The visible result works as described, checked by hand.
- [ ] Every step above is ticked.
- [ ] `just ci` passes (lint, sizes, tests, bindings fresh).
- [ ] B3: the unified Inbox over 200,000 messages opens its first window in ≤ 100 ms.
- [ ] B5: changing sort or grouping in a 200,000-message list takes ≤ 300 ms.
- [ ] `view_hits` stays equal to a full rebuild after random ingest, flag and move sequences (property test).
- [ ] Decision 0034 is recorded.
- [ ] The learning site `learn/phase-12/` builds with `just learn-phase 12`, all 8 walkthrough pages exist, and all includes resolve.
- [ ] The hub lists this phase.

## Post-phase checklist

- [ ] Remove dead code, debug logging and stray `TODO`s (each remaining TODO names a future step).
- [ ] Record any decisions in `plan/decisions/` and any plan changes in `plan/PLAN-CHANGES.md`.
- [ ] Update `design/references/catalog.md` (accepted differences, missing references).
- [ ] Design provenance audit: every UI `.tsx` added in this phase starts with a `// design-ref:` line naming real surfaces and library entries, `check_work.py` passes, and no screen was invented where the library had a reference.
- [ ] Take demo screenshots (switcher, unified inbox, view editor, grouped list) into `learn/phase-12/src/images/` and fill `00-overview.md`.
- [ ] Build the learning site (`just learn`), add the phase row to `learn/hub/src/phases.md`, and merge the glossary.
- [ ] Mark the phase done in `plan/README.md`.
- [ ] Commit: `docs(plan): complete phase 12`.
- [ ] Demo the visible result to the user. List what was built, anything skipped and why, and any open questions.
