# Phase 16: Filters and rules

> Part E: Find and organize · Previous: [Phase 15](phase-15-search-indexing.md) · Next: [Phase 17](phase-17-junk.md)

## Goal and visible result

**Goal:** Message filters with Thunderbird's model: filter types (incoming,
manual, after junk classification, after sending, before archiving, periodic),
conditions in the Phase 15 query model, ordered actions, a filter log, and import
of Thunderbird's `msgFilterRules.dat`. Incoming filters run in the sync ingest
path, before new-mail notifications.

**Visible result:**

1. Open Settings → Filters → New filter. Name it "Receipts", condition
   `from:billing@shop.example`, actions "Move to Receipts" and "Add tag Work".
   The editor shows "Matches 12 messages in Inbox".
2. Send yourself a mail from `billing@shop.example`. It never shows in the Inbox
   and no notification fires; it appears in Receipts with the Work pill. The
   filter log lists the hit.
3. Select the Inbox, choose **Run filters now**. A progress toast runs and the
   12 older matches move too.
4. Settings → Filters → **Import from Thunderbird…**, pick a profile's
   `msgFilterRules.dat`. The report reads "Imported 9 filters, 1 disabled:
   target folder missing".
5. Right-click a message → **Create filter from message** opens the editor
   prefilled with the sender.

## Pre-phase checklist

- [ ] Phase 15 is marked done in `plan/README.md`.
- [ ] These names from earlier phases exist; if one differs, fix the steps first (rules §9): `ActionService::perform(ActionRequest)` and `MessageAction` (11.2), `MoveOrigin` (11.1.2), `MessageFlags::NEW` set on new arrivals but not on first sync (10.4.2), the post-ingest stage that runs before `notifiable_messages` (10.4.3; the stage itself is created in 16.4.1), `BodyService::ensure_body` (9.7.3), `fetch_headers` and its fixed field list (9.2.1), `IngestBatch::commit` (4.4.4), templates and the send queue (14.4, 14.7), the settings shell page list (3.7.1), and `mrv_search::query::{Expr, SearchTerm}` (15.3).
- [ ] Write decision 0045 (16.1.1) before any code.
- [ ] **User action (optional):** a Thunderbird profile with a few filters, for manual check 7. A sample file is also built in 16.7.1.
- [ ] Read every file in "Thunderbird reference files" below.
- [ ] Open every design surface listed in "Notion Mail design reference" in `design/references/catalog.md`.
- [ ] **Design-first:** run `python3 .claude/skills/mrvmail/scripts/design.py refs 16` and open every Figma frame (Figma tools; `design.py figma <label>` gives fileKey/nodeId) and screenshot it lists. Build from those references, never from memory (rules §6).

## Thunderbird reference files

| Path | What to study | Copy / Simplify / Skip |
|---|---|---|
| `TB/mailnews/search/public/nsMsgFilterCore.idl` | `nsMsgFilterType` bits (InboxRule 0x01, Manual 0x10, PostPlugin 0x20, PostOutgoing 0x40, Archive 0x80, Periodic 0x100) and `nsMsgFilterAction` values | **Copy** the bit values so imports are a straight copy |
| `TB/mailnews/search/src/nsMsgFilter.cpp` | `GetSortedActionList` (normal actions, then copies, then move/delete, then stop), `ruleActionsTable` strings, `ConvertMoveOrCopyToFolderValue`, `LogRuleHitGeneric` | **Copy** the action order and the strings |
| `TB/mailnews/search/src/nsMsgFilterList.cpp` | `FilterFileAttribTable`, `LoadAttrib`/`LoadValue` (escaped `\"` and `\\`), `LoadTextFilters` (unparseable filters kept and disabled), `ParseCondition` (`AND`/`OR (attr,op,value)`, quoted custom headers, `ALL`), `SaveTextFilters`, `GetArbitraryHeaders`, `DoFiltersNeedMessageBody` | **Copy** the parser and writer; **Skip** the incremental file buffer |
| `TB/mailnews/search/src/nsMsgFilterList.h` | `kFileVersion` 9, `kManualContextVersion` 9, `k60Beta1Version` 7, `k45Version` 6 | **Copy** the version rules |
| `TB/mailnews/search/src/nsMsgFilterService.cpp` | `ApplyFiltersToFolders`, `ApplyFilters`, `nsMsgFilterAfterTheFact::ApplyFilter` (Delete and Move end the action list; same-folder moves skipped; `m_stopFiltering`), `RunNextFilter`, `OnStopCopy` logging | **Copy** the run semantics. **Skip** the URL-listener chaining; we run in a job |
| `TB/mailnews/search/src/nsMsgSearchTerm.cpp` | `MatchString`, `MatchRfc822String`, `GetMatchAllBeforeDeciding`, `MatchDate`, `MatchAge`, `MatchKeyword`, `MatchArbitraryHeader`, `MatchBody` | **Copy** the semantics into the in-memory matcher |
| `TB/mailnews/search/src/PeriodicFilterManager.sys.mjs` | 60 s check timer, `getServerPeriod` (minimum 1 minute), `nextFilterTime`/`lastFilterTime`, skip busy servers, Periodic filters on the Inbox only | **Copy** |
| `TB/mailnews/mailnews.js` | `mail.server.default.periodicFilterRateMinutes` (10), `mail.imap.filter_on_new` | **Copy** the defaults |
| `TB/mailnews/base/src/nsMsgDBFolder.cpp` | `CallFilterPlugins`: incoming rules, then junk classification, then PostPlugin filters | **Copy** the order |
| `TB/mail/base/content/FilterListDialog.js` | `runSelectedFilters`, `moveFilter` (top, up, down, bottom), `viewLog`, `onCopyToNewFilter` | **Copy** the list actions; rebuild the UI |
| `TB/mailnews/search/content/FilterEditor.js` | `initializeFilterTypeSelector` (the "apply when" checkboxes), `saveFilter` validation, `checkActionsReorder` | **Copy** the validation rules |
| `TB/mailnews/search/content/viewLog.js` | The log viewer and its clear action | **Simplify** into a table |

**Thunderbird tests to port:** `TB/mailnews/search/test/unit/test_filterUnusableCondition.js` and `test_filterNoTargetFolder.js` (import and safety); `TB/mailnews/imap/test/unit/test_imapFilterActions.js`, `test_imapFilterActionsPostplugin.js`, `test_filterCustomHeaders.js` and `test_filterNeedsBody.js` (against the fake IMAP server); `TB/mailnews/base/test/unit/test_postPluginFilters.js` (ordering with junk, finished in 17.4); `TB/mailnews/search/test/unit/test_filterCopyFailure.js` (log on failure).

## Notion Mail design reference

| Surface | Used in steps | Notes |
|---|---|---|
| `rule-editor` | 16.6.2–16.6.4 | Conditions and actions rows, match all/any, "apply when", query mode, preview count, validation errors |
| `auto-label-setup` | 16.6.5 | The short "when … then label" form; shape reference |
| `settings-modal`, `settings-row` | 16.6.1 | Filters page and per-account settings |
| `dialog` | 16.6.2, 16.7.4 | Editor and import report |
| `dropdown-menu` | 16.6.3 | Attribute, operator and action pickers |
| `label-pill` | 16.6.3 | Tag values in conditions and actions |
| `context-menu` | 16.6.6 | "Create filter from message", "Run filters" |
| `toast` | 16.5.3 | Run progress and result |
| `empty-state` | 16.6.1, 16.6.7 | No filters; empty log |
| `search-results` | 16.6.6 | "Save as filter" in the results header |

**Library entries** (from `design/references/usage-map.md`; `design.py refs 16` lists the exact Figma entries):
every icon comes from **U1** icons (Notion Icons); this phase also builds from **U2** illustrations (Notion Club, Office Club); **U3** delivery and payment illustrations (Ecommerce Club); **U5** document layout (Page 1, Page 2, Wikis); **U9** option cards and security settings (Pricing, Enterprise); **U10** forms (Contact Sales); **U11** security visuals (Enterprise); **U14** help lists (Guides); **U15** grouped lists (Careers); **U17** wallpapers (Notion Wallpapers).
Each UI file records the entries it used in its `// design-ref:` line.

## Data model changes

`crates/mrv-store/migrations/1601_filters.sql`:

```sql
CREATE TABLE filters (
  id INTEGER PRIMARY KEY,
  account_id INTEGER NOT NULL REFERENCES accounts(id) ON DELETE CASCADE,
  name TEXT NOT NULL, description TEXT,
  enabled INTEGER NOT NULL DEFAULT 1,
  filter_types INTEGER NOT NULL,           -- nsMsgFilterType bits
  sort_order INTEGER NOT NULL,
  condition TEXT NOT NULL,                 -- JSON FilterCondition: {"all":true} or {"expr": mrv_search Expr}
  actions TEXT NOT NULL,                   -- JSON Vec<FilterAction>, in user order
  disabled_reason TEXT,                    -- why an imported filter is off ("target folder missing", ...)
  unparsed TEXT,                           -- original text of a filter we could not read
  origin TEXT NOT NULL DEFAULT 'user',     -- 'user'|'import'|'auto_label'
  created_at INTEGER NOT NULL, updated_at INTEGER NOT NULL);
CREATE INDEX filters_account_order ON filters(account_id, sort_order);
CREATE TABLE filter_log (
  id INTEGER PRIMARY KEY,
  account_id INTEGER NOT NULL REFERENCES accounts(id) ON DELETE CASCADE,
  filter_id INTEGER REFERENCES filters(id) ON DELETE SET NULL,
  filter_name TEXT NOT NULL,
  message_id INTEGER REFERENCES messages(id) ON DELETE SET NULL,
  message_summary TEXT NOT NULL,           -- "sender — subject" when it ran
  run_kind TEXT NOT NULL,                  -- incoming|post_plugin|manual|periodic|outgoing|archive
  action TEXT NOT NULL, outcome TEXT NOT NULL,   -- outcome: ok|failed|skipped
  detail TEXT, created_at INTEGER NOT NULL);
CREATE INDEX filter_log_account_time ON filter_log(account_id, created_at);
```

Settings (no DDL): `account:<id>` keys `filters.logging` (default true),
`filters.periodic_minutes` (default 10, minimum 1) and `filters.last_periodic_at`.
Custom header values needed by filters are stored as `message_properties` rows
named `hdr.<lowercase-name>`.

## Sub-phases and steps

### 16.1 Filter model and storage

**Outcome:** Typed filters stored in SQLite with a repository and a service.

- [ ] **16.1.1 Write decision 0045.** `plan/decisions/0045-filter-storage-and-pipeline.md`: filters live in SQLite as JSON, with `msgFilterRules.dat` as import and export only; conditions reuse the 15.3 AST; the post-ingest order is incoming rules → junk (17) → PostPlugin rules → notifications (`CallFilterPlugins`). Add to 02-architecture's dependency notes that `mrv-filters` depends on `mrv-search` and `mrv-sync`. **Check:** the file exists.
- [ ] **16.1.2 Create `crates/mrv-filters`.** Deps: `mrv-types`, `mrv-store`, `mrv-mailbox`, `mrv-jobs`, `mrv-search`, `mrv-sync`, `thiserror`, `serde_json`. `src/lib.rs`, `src/error.rs` (`FilterError`). Add the migration above. **Check:** `cargo nextest run -p mrv-store migrate`.
- [ ] **16.1.3 Define the model.** `src/model/filter_types.rs`: `bitflags FilterTypes { INBOX_RULE = 0x01, MANUAL = 0x10, POST_PLUGIN = 0x20, POST_OUTGOING = 0x40, ARCHIVE = 0x80, PERIODIC = 0x100 }`. `src/model/action.rs`: `enum FilterAction { MoveToFolder { folder }, CopyToFolder { folder }, AddTag { key }, MarkRead, MarkUnread, MarkFlagged, ChangePriority { priority }, Delete, Forward { to }, ReplyWithTemplate { template }, StopExecution, JunkScore { score }, Unsupported { name, value } }`. `src/model/filter.rs`: `Filter { id, account, name, enabled, types, condition: FilterCondition, actions, disabled_reason }`. All `serde` + `specta::Type`. **Check:** `cargo nextest run -p mrv-filters model` (insta JSON snapshots).
- [ ] **16.1.4 Sort actions.** `src/model/sorted_actions.rs`: `fn sorted_actions(&[FilterAction]) -> Vec<&FilterAction>` exactly as `GetSortedActionList`: normal actions in user order, then copies, then move/delete, then stop. **Check:** `cargo nextest run -p mrv-filters sorted_actions`.
- [ ] **16.1.5 Add the repository.** `crates/mrv-store/src/filters/repo.rs`: `list(account)`, `get(id)`, `insert`, `update`, `delete`, `reorder(account, ids)`, `set_enabled(id, on)`. **Check:** `cargo nextest run -p mrv-store filters`.
- [ ] **16.1.6 Add `FilterService` and commands.** `src/service.rs`: CRUD plus `validate(&Filter) -> Vec<FilterProblem>` (no actions, a move to the source folder, a missing target folder, a reply template that no longer exists, `FilterEditor.js` `saveFilter` rules). Expose `Core::filters()`, emit `CoreEvent::FiltersChanged { account }`, and add `src-tauri/src/features/filters/commands.rs` (`filters_list`, `filters_save`, `filters_delete`, `filters_reorder`, `filters_validate`). Add them to `Transport` and `MockTransport`. **Check:** `just bindings` and `cargo nextest run -p mrv-filters service`.
- [ ] **16.1.7 Commit.** `feat(filters): add filter model and storage`.

### 16.2 Condition matching

**Outcome:** An in-memory matcher with Thunderbird's term semantics that agrees
with the Phase 15 SQL compiler.

- [ ] **16.2.1 Load message facts.** `src/matching/facts.rs`: `MessageFacts { subject, sender, to, cc, date, size, flags, priority, tags, folder_flags, has_attachments, junk_score, headers: HashMap<String, Vec<String>>, body: BodyFacts::{Loaded(String), NotDownloaded} }` and `fn load_facts(conn, ids: &[MessageId]) -> Vec<MessageFacts>` in one query per table. **Check:** `cargo nextest run -p mrv-filters facts`.
- [ ] **16.2.2 Match strings and addresses.** `src/matching/strings.rs`: Contains, DoesntContain, Is, Isnt, IsEmpty, IsntEmpty, BeginsWith, EndsWith; case-insensitive; diacritics ignored only when the needle has none (`MatchString` auto mode; strip marks with `unicode-normalization`); an empty needle never matches for Contains and always matches for DoesntContain. `src/matching/addresses.rs`: per-address name and email, with negative operators requiring all addresses (`GetMatchAllBeforeDeciding`). **Check:** `cargo nextest run -p mrv-filters strings addresses` (cases from `test_searchDiacritics.js`).
- [ ] **16.2.3 Match dates, age, status, tags and headers.** `src/matching/dates.rs` (`Is` = same local day, `IsBefore`, `IsAfter`, `MatchAge` including negative ages), `status.rs` (read, starred, answered, new, junk), `keywords.rs` (`MatchKeyword`: has tag, lacks tag, no tags, any tag), `headers.rs` (`MatchArbitraryHeader`: any occurrence; a missing header is empty). **Check:** `cargo nextest run -p mrv-filters matching`.
- [ ] **16.2.4 Evaluate expressions.** `src/matching/evaluate.rs`: `fn evaluate(cond: &FilterCondition, f: &MessageFacts) -> MatchResult { Yes, No, NeedsBody }`. AND/OR short-circuit, but `NeedsBody` propagates unless the other side already decides the result. **Check:** `cargo nextest run -p mrv-filters evaluate`.
- [ ] **16.2.5 Prove agreement with SQL.** `crates/mrv-filters/tests/prop_matcher_matches_sql.rs`: `proptest` builds random expressions over a 200-message fixture account, runs `evaluate` and the 15.4.1 SQL plan, and asserts the same message sets for header-only terms. **Check:** `cargo nextest run -p mrv-filters --test prop_matcher_matches_sql`.
- [ ] **16.2.6 Fetch the headers filters need.** `src/service/required_headers.rs`: `fn required_headers(account) -> BTreeSet<String>` collects `OtherHeader` names from enabled filters (`GetArbitraryHeaders`). Extend 9.2.1 `fetch_headers` (`crates/mrv-imap/src/messages/fetch_headers.rs`, fixed list already extended in 14.8a.2) with an `extra_fields: &[String]` argument that the folder sync fills from `required_headers`, append them to `BODY.PEEK[HEADER.FIELDS (...)]`, and have `header_mapping.rs` (9.2.3) store the values as `message_properties` `hdr.<name>`. **Check:** port `test_filterCustomHeaders.js` to `crates/mrv-filters/tests/test_filter_custom_headers.rs` (fake IMAP).
- [ ] **16.2.7 Commit.** `feat(filters): match conditions with thunderbird semantics`.

### 16.3 Actions

**Outcome:** Matched filters perform their actions through the Phase 11 action
service and write the filter log.

- [ ] **16.3.1 Map actions to `MessageAction`.** `src/actions/mail_actions.rs`: Move, Copy, AddTag, MarkRead, MarkUnread, MarkFlagged and Delete become `ActionRequest`s for `ActionService::perform`, with a new `MoveOrigin::Filter` and `ActionOptions { undoable: false }` (Thunderbird runs filter actions without undo). Add both to Phase 11's types in `crates/mrv-sync/src/actions/`. A move into the source folder is skipped (`ApplyFilter`). **Check:** `cargo nextest run -p mrv-filters mail_actions`.
- [ ] **16.3.2 Local-only actions.** `src/actions/local.rs`: ChangePriority writes `messages.priority`; JunkScore writes `message_properties` `junkscore` (0 or 100) and `junkscoreorigin = 'filter'` (Thunderbird's names, read by 10.4.3 and 17). **Check:** `cargo nextest run -p mrv-filters local_actions`.
- [ ] **16.3.3 Forward and reply.** `src/actions/mailer.rs`: `trait FilterMailer { async fn forward(&self, msg, to) ; async fn reply_with_template(&self, msg, template) }`, implemented in `crates/mrv-core/src/wiring/filter_mailer.rs` through the Phase 14 compose and outbox services. Never auto-reply (RFC 3834 §2) to a message with `Auto-Submitted` other than `no`, `List-Id`, `Precedence: bulk|list|junk`, an empty `Return-Path`, or a sender that is one of our identities; at most one reply per sender per filter per 24 h (checked in `filter_log`). **Check:** `cargo nextest run -p mrv-filters mailer` with a fake mailer.
- [ ] **16.3.4 Run one filter over a batch.** `src/run/apply_filter.rs`: `fn apply_filter(ctx, filter, hits) -> FilterRunOutcome` runs `sorted_actions` per message; after Delete or Move, no more actions and no later filters for that message (`m_stopFiltering`); StopExecution stops later filters only. `src/run/run_filters.rs`: `fn run_filters(ctx, filters, ids, kind: RunKind) -> RunSummary` loads facts once and walks filters in `sort_order`. **Check:** `cargo nextest run -p mrv-filters run_filters` (order, stop, move-then-tag).
- [ ] **16.3.5 Write the filter log.** `src/log/filter_log.rs`: one row per action per message when `filters.logging` is on, with `outcome = failed` and the error for failed copies or moves (`LogCopyFailure`); a prune job keeps the newest 5,000 rows per account. **Check:** port `test_filterCopyFailure.js` to `crates/mrv-filters/tests/test_filter_copy_failure.rs`.
- [ ] **16.3.6 Commit.** `feat(filters): perform filter actions and log them`.

### 16.4 Running on incoming mail

**Outcome:** New mail passes through incoming rules before anyone is notified.

- [ ] **16.4.1 Add the post-ingest stage.** This is its only definition; Phases 9 and 10 have no hook stage. `crates/mrv-sync/src/ingest/post_ingest.rs`: `#[async_trait] trait PostIngestHook { fn name(&self) -> &'static str; async fn run(&self, batch: &mut PostIngestBatch) -> Result<(), HookError>; }` and `PostIngestStage { hooks: Vec<Arc<dyn PostIngestHook>> }`, run by the folder sync right after new messages are committed and before `notifiable_messages` (10.4.3). `PostIngestBatch { account, folder, new_ids, removed: HashSet<MessageId> }` lets a hook hide moved messages from later hooks. A failing hook is logged and skipped; it never blocks sync. **Check:** `cargo nextest run -p mrv-sync post_ingest`.
- [ ] **16.4.2 Add `IncomingFilterRunner`.** `src/run/incoming.rs`: `IncomingFilterRunner::run(account, new_ids) -> RunSummary` (Phase 20 calls this name) runs enabled `INBOX_RULE` filters on messages that have `MessageFlags::NEW`, are in a folder with the Inbox flag or the folder property `filters.apply_incoming = true`, and were not ingested by a first sync or an import. `IncomingFilterHook` wraps it as the first `PostIngestHook`; core registers it. **Check:** `crates/mrv-filters/tests/incoming.rs`: a first sync runs no filters; an IDLE arrival does.
- [ ] **16.4.3 Wait for bodies when a filter needs them.** `src/run/needs_body.rs`: messages whose result is `NeedsBody` get their bodies through `BodyService::ensure_body(id, Priority::High)` (9.7.3) with a 15 s timeout, then are evaluated again; on timeout the filter is skipped for that message and the log says "body not available" (`DoFiltersNeedMessageBody`). **Check:** port `test_filterNeedsBody.js` to `crates/mrv-filters/tests/test_filter_needs_body.rs`.
- [ ] **16.4.4 Port the IMAP action tests.** `crates/mrv-filters/tests/test_imap_filter_actions.rs` from `test_imapFilterActions.js`: each action on incoming mail against the fake server, including flags reaching the server and the moved message absent from the Inbox before notifications are computed. **Check:** `cargo nextest run -p mrv-filters --test test_imap_filter_actions`.
- [ ] **16.4.5 Add the PostPlugin and PostOutgoing hooks.** `src/run/post_plugin.rs`: `PostPluginFilterHook` runs `POST_PLUGIN` filters and is registered after the junk hook slot (Phase 17 fills that slot). `src/run/post_outgoing.rs` runs `POST_OUTGOING` filters on the Sent copy when the Phase 14 send queue reports it stored. `src/run/archive.rs`: `run_archive_filters(account, ids) -> RunSummary` runs `ARCHIVE` filters; its `RunSummary.moved_or_deleted` tells Phase 18.4 which messages to leave alone (`MessageArchiver.filterBatch`). **Check:** `cargo nextest run -p mrv-filters post_plugin post_outgoing archive`.
- [ ] **16.4.6 Commit.** `feat(filters): run incoming filters before notifications`.

### 16.5 Running by hand and on a schedule

**Outcome:** Users can run filters on a folder or a selection, and periodic
filters run on their own.

- [ ] **16.5.1 Manual runs as a job.** `src/run/manual_job.rs`: `filters.run_manual { account, folder, message_ids?, filter_ids? }` `JobHandler` (`ApplyFiltersToFolders`, `ApplyFilters`): for each `MANUAL` filter in order, find candidates with the 15.4.1 SQL plan inside the folder, confirm with `evaluate`, apply, and report progress per filter. **Check:** `cargo nextest run -p mrv-filters manual_job`.
- [ ] **16.5.2 Periodic runs.** `src/run/periodic_job.rs`: `filters.periodic { account }` runs `PERIODIC` filters on the Inbox, then re-queues itself with `run_after = now + max(1, filters.periodic_minutes)` and saves `filters.last_periodic_at`; it skips a run while the account's sync is busy (`PeriodicFilterManager.notify`). On startup the next time comes from the last run, as in `init()`. **Check:** `cargo nextest run -p mrv-filters periodic_job` with `tokio::time::pause`.
- [ ] **16.5.3 Commands and UI entry points.** Tauri commands `filters_run_on_folder`, `filters_run_on_messages`. The folder context menu and the message context menu get **Run filters**; a toast shows progress from `JobProgress` and ends with "Filters moved 12 messages". **Design refs:** `context-menu`, `toast`. **Check:** `apps/desktop/src/features/filters/run/run-filters.test.tsx`.
- [ ] **16.5.4 Commit.** `feat(filters): run filters manually and periodically`.

### 16.6 Filter editor UI

**Outcome:** A Filters settings page, a rule editor, the quick auto-label form,
and the filter log.

- [ ] **16.6.1 Create `features/filters/`** in the standard feature layout and add a **Filters** page to `settings-pages.ts` (3.7.1). `filter-list/filter-list.tsx`: account picker, rows with enable switch, type badges, drag to reorder (plus Move to top/bottom, `moveFilter`), row menu (Edit, Duplicate, Run now, Delete with confirm). Empty state invites "New filter". **Design refs:** `settings-modal`, `settings-row`, `empty-state`. **Check:** `filter-list.test.tsx`.
- [ ] **16.6.2 Build the editor shell.** `rule-editor/rule-editor.tsx` in a `dialog`: name, "Apply when" checkboxes (new mail, after junk classification, run manually, after sending, when archiving, periodically every N minutes) as in `initializeFilterTypeSelector`; Save disabled while `filters_validate` returns problems, shown inline. **Design refs:** `rule-editor`, `dialog`. **Check:** `rule-editor.test.tsx`.
- [ ] **16.6.3 Condition and action rows.** `rule-editor/conditions/condition-row.tsx`: attribute, operator and value; `operators.logic.ts` lists the operators valid per attribute (the validity tables in `nsMsgImapSearch.cpp`); value widgets for text, date, age, status, tag (`label-pill`), folder, size and custom header name. Match all/any. `rule-editor/actions/action-row.tsx` with a folder picker, tag picker, priority, forward address and template picker; a warning when an action follows Move or Delete. **Design refs:** `rule-editor`, `dropdown-menu`, `label-pill`. **Check:** `condition-row.test.tsx`, `operators.logic.test.ts`.
- [ ] **16.6.4 Query mode and live preview.** A toggle shows the condition as 15.3 query text and back (`search_parse` and `to_query_string`); conditions too deep for rows stay in query mode. `use-filter-preview.ts` shows "Matches N messages in Inbox" (debounced 300 ms, SQL plan count). **Design refs:** `rule-editor`. **Check:** `use-filter-preview.test.ts`.
- [ ] **16.6.5 Add the auto-label form.** `auto-label/auto-label-form.tsx`: "When mail is from / subject contains / sent to … apply label … and skip the Inbox" saves a normal filter with `origin = 'auto_label'` and opens in the full editor on demand. **Design refs:** `auto-label-setup`, `label-pill`. **Check:** `auto-label-form.test.tsx`.
- [ ] **16.6.6 Create filters from elsewhere.** Message context menu **Create filter from message** prefills `from:` with the sender; the Search tab gets **Save as filter**, prefilled with the query. **Design refs:** `context-menu`, `search-results`. **Check:** `apps/desktop/e2e/filters.spec.ts`.
- [ ] **16.6.7 Add the log viewer.** `filter-log/filter-log.tsx`: time, filter, message (click opens it if it still exists), action, outcome; logging switch (`filters.logging`) and Clear log (`viewLog.js`). **Design refs:** `settings-modal`, `empty-state`. **Check:** `filter-log.test.tsx`.
- [ ] **16.6.8 Commit.** `feat(filters): add filter settings, rule editor and log`.

### 16.7 Importing `msgFilterRules.dat`

**Outcome:** Thunderbird filter files import, unusable filters arrive disabled
with a reason, and a writer exists for Phase 29 export.

- [ ] **16.7.1 Read the file format.** `src/import/dat_reader.rs`: `fn read_attribs(text: &str) -> Vec<(FileAttrib, String)>` with `FileAttrib` from `FilterFileAttribTable` (`version`, `logging`, `name`, `enabled`, `description`, `type`, `scriptName`, `action`, `actionValue`, `condition`, `customId`) and `LoadValue` escapes. `fn group_filters(attribs) -> RawFilterList { version, logging, filters: Vec<RawFilter> }`; a filter starts at each `name`. Add `crates/mrv-filters/tests/fixtures/msgFilterRules.dat` covering every action. **Check:** `cargo nextest run -p mrv-filters dat_reader`.
- [ ] **16.7.2 Parse conditions.** `src/import/condition.rs`: `fn parse_condition(s: &str) -> Result<FilterCondition, ConditionError>` ports `ParseCondition` and `DeStreamNew`: `ALL`, `AND`/`OR` before each `(`, quoted values with `\"`, quoted custom headers, attribute strings from `SearchAttribEntryTable`, operator strings from `SearchOperatorEntryTable`. A condition that yields no terms is an error (`test_filterUnusableCondition.js`). Port these files with the MPL-2.0 header (rules §2). **Check:** port `test_filterUnusableCondition.js` to `crates/mrv-filters/tests/test_filter_unusable_condition.rs`.
- [ ] **16.7.3 Map actions and folders.** `src/import/actions.rs`: `ruleActionsTable` strings to `FilterAction`; priorities by name; `JunkScore` as an integer; `AddTag` keys as is. `src/import/folder_uri.rs`: `imap://user@host/INBOX/Sub` and `mailbox://nobody@Local%20Folders/Sub` (percent-decoded) to a folder by account and `remote_path`. Versions: `type |= MANUAL` below version 9; version 6 values are native charset. Unknown actions (Ignore thread, POP3 actions until Phase 20.4.4) become `Unsupported`; such filters and filters with missing folders are saved disabled with `disabled_reason` (`test_filterNoTargetFolder.js`). **Check:** `cargo nextest run -p mrv-filters import_actions` and `crates/mrv-filters/tests/test_filter_no_target_folder.rs`.
- [ ] **16.7.3a Expose one import entry point.** `src/import/mod.rs`: `fn import_filter_file(text: &str, account: AccountId, folders: &dyn FolderUriResolver) -> ImportReport`, with `trait FolderUriResolver { fn resolve(&self, uri: &str) -> Option<FolderId>; }`; `folder_uri.rs` is the default resolver. The UI, the CLI and Phase 29.3.2 all call this. **Check:** `cargo nextest run -p mrv-filters import_filter_file`.
- [ ] **16.7.4 Write the file back.** `src/export/dat_writer.rs`: `fn write_filter_file(filters) -> String` as `SaveTextFilters` (version 9, escaping by `EscapeQuotesInStr`). Property test: `read(write(f)) == f` for supported filters. Import UI: **Import from Thunderbird…** on the Filters page with a report dialog; CLI `mrv filters import <path> --account N`. Phase 29.3 reuses both. **Design refs:** `dialog`, `settings-modal`. **Check:** `crates/mrv-filters/tests/prop_dat_roundtrip.rs` and `cargo run -p mrv-cli -- filters import crates/mrv-filters/tests/fixtures/msgFilterRules.dat --account 1 --data-dir .devdata`.
- [ ] **16.7.5 Commit.** `feat(filters): import and export thunderbird filter files`.

## Learning site pages

Site: `learn/phase-16/`. Walkthrough topics (one page each):

1. `04-walkthrough/01-filter-model.md`: `FilterTypes` bits, `FilterAction` and the JSON storage; anchors `filter_types`, `filter_action`.
2. `04-walkthrough/02-condition-matching.md`: `evaluate` and the three-valued result; anchor `evaluate`.
3. `04-walkthrough/03-thunderbird-term-semantics.md`: diacritics auto mode and the all-addresses rule for negative operators.
4. `04-walkthrough/04-matcher-agrees-with-sql.md`: the property test that keeps filters and search consistent.
5. `04-walkthrough/05-action-order.md`: `sorted_actions` beside `GetSortedActionList`.
6. `04-walkthrough/06-the-post-ingest-stage.md`: `PostIngestHook`, `IncomingFilterRunner` and why notifications come last.
7. `04-walkthrough/07-manual-and-periodic-runs.md`: the two jobs and `PeriodicFilterManager`.
8. `04-walkthrough/08-the-rule-editor.md`: rows, query mode and the live preview.
9. `04-walkthrough/09-reading-msgfilterrules-dat.md`: `read_attribs`, `parse_condition` and folder URI mapping.

## How to test

**Automated**

| Test | Location | Covers |
|---|---|---|
| Model snapshots | `crates/mrv-filters/src/model/` | JSON shape of filters and actions |
| Action order | `crates/mrv-filters/src/model/sorted_actions.rs` | `GetSortedActionList` order |
| Term semantics | `crates/mrv-filters/src/matching/` | Strings, addresses, dates, age, tags, headers |
| Matcher vs SQL | `crates/mrv-filters/tests/prop_matcher_matches_sql.rs` | Same results both ways |
| Custom headers | `crates/mrv-filters/tests/test_filter_custom_headers.rs` | Port of `test_filterCustomHeaders.js` |
| Needs body | `crates/mrv-filters/tests/test_filter_needs_body.rs` | Port of `test_filterNeedsBody.js` |
| IMAP actions | `crates/mrv-filters/tests/test_imap_filter_actions.rs` | Port of `test_imapFilterActions.js` |
| Incoming pipeline | `crates/mrv-filters/tests/incoming.rs` | First sync skipped; IDLE arrival filtered before notify |
| Copy failure log | `crates/mrv-filters/tests/test_filter_copy_failure.rs` | Port of `test_filterCopyFailure.js` |
| Import safety | `crates/mrv-filters/tests/test_filter_unusable_condition.rs`, `test_filter_no_target_folder.rs` | Ports; unusable filters never match all |
| Dat round trip | `crates/mrv-filters/tests/prop_dat_roundtrip.rs` | Reader and writer agree |
| Periodic job | `crates/mrv-filters/src/run/periodic_job.rs` | Rescheduling, minimum period, busy skip |
| UI | `apps/desktop/src/features/filters/**/*.test.tsx`, `apps/desktop/e2e/filters.spec.ts` | List, editor, preview, auto-label, log |

Command: `just test`

**Manual checks**

1. Settings → Filters → New filter "Receipts" (`from:billing@shop.example` → Move to Receipts, Add tag Work) → the preview shows a count; Save.
2. Send a matching mail to the account → no notification; it is in Receipts with the Work pill; the filter log shows two rows.
3. Add a second filter below it that marks mail from the same sender as read → it never runs for those messages (the move ended filtering).
4. Select the Inbox → Run filters → a progress toast, then older matches move.
5. Create a filter with condition `body:"order number"` on an account whose bodies are not prefetched → a new matching mail is still filtered (the body was fetched first).
6. Turn on "Periodically every 1 minute" for a filter that tags unread mail older than a day → within two minutes the tag appears.
7. Import a Thunderbird `msgFilterRules.dat` → the report lists imported and disabled filters with reasons; edit a disabled one, pick a folder, enable it.
8. Right-click a message → Create filter from message → the editor opens with the sender filled in.
9. Toggle query mode in the editor → the rows become `from:… OR subject:…` text and back without change.

## Done criteria

- [ ] The visible result works as described, checked by hand.
- [ ] Every step above is ticked.
- [ ] `just ci` passes (lint, sizes, tests, bindings fresh).
- [ ] Incoming filters on a batch of 1,000 new messages with 20 header-only filters finish in ≤ 1 s on the fake server (`crates/mrv-bench/benches/filters_incoming.rs`), recorded in `bench/baseline.json`.
- [ ] Filtered-away messages never produce a desktop notification (`crates/mrv-filters/tests/incoming.rs`).
- [ ] Every ported Thunderbird test listed above passes.
- [ ] Decision 0045 is recorded.
- [ ] The learning site `learn/phase-16/` builds with `just learn-phase 16`, all 9 walkthrough pages exist, and all includes resolve.
- [ ] The hub lists this phase.

## Post-phase checklist

- [ ] Remove dead code, debug logging and stray `TODO`s (each remaining TODO names a future step, such as `TODO(phase-20.4.4)` for POP3 actions).
- [ ] Record decision 0045 and any plan changes in `plan/PLAN-CHANGES.md`, including the new dependency of `mrv-filters` on `mrv-sync` and the `filters`/`filter_log` DDL for 06-data-model.
- [ ] Update `design/references/catalog.md` (accepted differences for `rule-editor` and `auto-label-setup`).
- [ ] Design provenance audit: every UI `.tsx` added in this phase starts with a `// design-ref:` line naming real surfaces and library entries, `check_work.py` passes, and no screen was invented where the library had a reference.
- [ ] Take demo screenshots into `learn/phase-16/src/images/` and fill `00-overview.md`.
- [ ] Build the learning site (`just learn`), add the phase row to `learn/hub/src/phases.md`, and merge the glossary (filter type, post-ingest hook, PostPlugin, filter log).
- [ ] Mark the phase done in `plan/README.md`.
- [ ] Commit: `docs(plan): complete phase 16`.
- [ ] Demo the visible result to the user. List what was built, anything skipped and why, and any open questions.
