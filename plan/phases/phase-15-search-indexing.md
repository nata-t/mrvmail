# Phase 15: Search and the indexing pipeline

> Part E: Find and organize · Previous: [Phase 14](phase-14-reply-drafts-queue.md) · Next: [Phase 16](phase-16-filters.md)

## Goal and visible result

**Goal:** Index every message into a local full-text index (SQLite FTS5) through a
versioned text-extraction stage. Search it with a Gmail-style query language,
narrow any list with a quick filter bar, and fall back to IMAP `SEARCH` for mail
whose bodies are not on disk. Build the AI hooks that Phases 35–39 plug into:
the chunk store, the `mrv-ai` provider traits and the thread text API.

**Visible result:**

1. Run `just dev` on the 500k corpus. A small indicator under the search bar reads
   "Indexing 212,400 / 500,000" and counts up. It disappears when indexing is done.
2. Press `/`, type `from:alice has:attachment invoice -draft`. The query turns into
   chips as you type. Press Enter: a **Search** tab opens with ranked results,
   matched words highlighted in subject and snippet, in under 150 ms.
3. In the Inbox, press `Ctrl+Shift+K`. The quick filter bar appears. Click
   **Unread** and **Attachment**, type `report`: the list narrows at once and shows
   "37 messages".
4. Search for a word that only appears in a message whose body was never
   downloaded. The results footer offers **Search on server**; click it and the
   message appears, marked "from server".
5. `mrv search "subject:budget older_than:1y" --json` prints the same hits from a
   terminal; `mrv ai chunks <message-id>` prints that message's chunks.

## Pre-phase checklist

- [ ] Phase 14 is marked done in `plan/README.md`.
- [ ] The benchmark corpus from Phase 4.9 can be generated (`mrv corpus generate --seed 42`).
- [ ] The APIs this phase builds on exist under these names. If a name differs, fix the steps below first (rules §9): `CoreEvent::MessagesIngested { ids }` (4.4), `JobHandler` and `JobContext::progress` (4.7.2), `ViewSpec` in `crates/mrv-types/src/views/view_spec.rs` (3.1.4) and `ViewFilter::from_spec` (4.6.1), `BlobStore::get` (4.2.3), the `mrv-mime` part tree (5.1), `BodyService::ensure_body` and `CoreEvent::MessageBodyReady { id }` (9.7.3), `registerTabType` (3.5.1), `registerCommand` and the `search.open` command (3.6.2), `ViewQuery` and `SqlFilter` (12.3.2–12.3.3), and the reader side panel (5.8).
- [ ] The fake IMAP server in `mrv-testkit` answers `UID SEARCH` (add it in 15.5.1 if missing).
- [ ] Read [09-ai-readiness.md](../foundations/09-ai-readiness.md) in full; 15.1 and 15.8 build five of its hooks.
- [ ] Read every file in "Thunderbird reference files" below.
- [ ] Open every design surface listed in "Notion Mail design reference" in `design/references/catalog.md`.
- [ ] **Design-first:** run `python3 .claude/skills/mrvmail/scripts/design.py refs 15` and open every Figma frame (Figma tools; `design.py figma <label>` gives fileKey/nodeId) and screenshot it lists. Build from those references, never from memory (rules §6).

## Thunderbird reference files

| Path | What to study | Copy / Simplify / Skip |
|---|---|---|
| `TB/mailnews/db/gloda/modules/GlodaMsgSearcher.sys.mjs` | `RANK_USAGE` = `glodaRank(matchinfo(messagesText), 1.0, 2.0, 2.0, 1.5, 1.5)` for the columns body, subject, attachment names, author, recipients; `DASCORE` adds a recency boost of one week per score point; `scoreOffsets` column bonuses | **Copy** the column weights into `bm25()`; **Simplify** recency into a tie-breaker; **Skip** the second offsets() pass |
| `TB/mailnews/db/gloda/modules/GlodaDatastore.sys.mjs` | `_schema`: the `messagesText` full-text columns (`body, subject, attachmentNames, author, recipients`), insert/update/delete of `messagesText` rows by docid | **Copy** the column set and docid = message id; **Skip** conversations, attributes and the JSON attribute model |
| `TB/mailnews/extensions/fts3/nsGlodaRankerFunction.cpp` | `COLUMN_SATURATION = {10, 1, 1, 1, 1}`: hits beyond the cap stop counting | **Skip**: bm25 already saturates term frequency |
| `TB/mailnews/extensions/fts3/fts3_porter.c` | Bi-gram indexing of CJK runs ("12345" → 12 23 34 45) and phrase queries over them | **Copy** the bigram idea as a pre-segmentation step (decision 0042) |
| `TB/mailnews/db/gloda/modules/IndexMsg.sys.mjs` | `_indexMessage`: body via `coerceBodyToPlaintext`, attachment names, ghost/new handling, `_recover_indexMessage` for bad messages | **Copy** the "mark bad, never retry forever" rule |
| `TB/mailnews/db/gloda/modules/GlodaFundAttr.sys.mjs` | `contentWhittle`: `>` quote depth, the "wrote" lead-in line joins the quote, blank lines trimmed at block edges | **Copy** the quote algorithm into `quotes.rs` |
| `TB/mailnews/db/gloda/modules/GlodaContent.sys.mjs` | `quoted()` / `content()` hunks; `getContentString` indexes only content hunks | **Copy**: FTS indexes new text only; quotes stay in `message_text` |
| `TB/mailnews/search/public/nsMsgSearchCore.idl` | `nsMsgSearchAttrib` (Subject, Sender, Body, Date, MsgStatus, To, CC, ToOrCC, AllAddresses, AgeInDays, Size, AnyText, Keywords, HasAttachmentStatus, JunkStatus, OtherHeader) and `nsMsgSearchOp` | **Copy** as the `SearchAttribute` and `SearchOp` enums |
| `TB/mailnews/search/src/nsMsgSearchTerm.cpp` | `SearchAttribEntryTable`, `SearchOperatorEntryTable`, `MatchString` (case and diacritics "auto" mode), `MatchRfc822String`, `MatchAge`, `GetMatchAllBeforeDeciding` | **Copy** the semantics; Phase 16 reuses them for filters |
| `TB/mailnews/search/src/nsMsgImapSearch.cpp` | `nsMsgSearchOnlineMail::Encode`: `CHARSET` only for non-ASCII and only without `UTF8=ACCEPT` | **Copy** |
| `TB/mailnews/search/src/nsMsgSearchAdapter.cpp` | `EncodeImapTerm` keyword table (`SUBJECT`, `FROM`, `TEXT`, `KEYWORD`, `SENTSINCE`…), the +1 day shift for "after", `EncodeImap` prefixing `UNDELETED` | **Copy** |
| `TB/mail/modules/QuickFilterManager.sys.mjs` | Filters `unread`, `starred`, `addrBook`, `tags` (AND/OR/none modes), `attachment`; `MessageTextFilter` with sender/recipients/subject on and body off; `_parseSearchString` (quotes, `\|` for OR); `sticky` | **Copy** the filter set and defaults |
| `TB/mail/base/content/quickFilterBar.js` | `Ctrl+Shift+K`, Escape clears in steps (`userHitEscape`), sticky across folder changes, result count label | **Copy** the behavior |

**Thunderbird tests to port:** `TB/mailnews/search/test/unit/test_search.js` and `test_searchDiacritics.js` (term semantics, into `mrv-search` unit tests); `TB/mailnews/search/test/unit/test_searchBoolean.js` (AND/OR grouping); `TB/mailnews/search/test/unit/test_searchBodyLimit.js` (body size cap); `TB/mailnews/imap/test/unit/test_imapSearch.js` (server search encoding); `TB/mailnews/db/gloda/test/unit/test_intl.js` (CJK and diacritics); `TB/mail/test/browser/quick-filter-bar/browser_filterLogic.js` and `browser_stickyFilterLogic.js` (as Playwright specs).

## Notion Mail design reference

| Surface | Used in steps | Notes |
|---|---|---|
| `search-bar` | 15.6.2, 15.6.3 | Default, focused, typing with chips, operator suggestions open, indexing note |
| `search-results` | 15.6.4, 15.6.5 | Results list, highlighted terms, empty results, "from server" badge, partial-index notice |
| `quick-filters` | 15.7.3, 15.7.4 | Chips off/on, tag picker open, text field with field toggles, result count |
| `list-header` | 15.7.3 | Where the quick filter bar docks |
| `tab-bar` | 15.6.4 | Search tab icon and title |
| `inbox-row` | 15.6.5 | Reused for results; highlight style on subject and snippet |
| `label-pill` | 15.7.4 | Tag chips in the tag picker |
| `sync-status` | 15.6.6 | Indexing progress shares the sync indicator style |
| `empty-state`, `loading-state` | 15.6.5 | No results; first page loading |
| `dropdown-menu` | 15.6.3 | Operator and recent-search suggestions |
| `reader-split` | 15.8.4 | Dev-only Chunks panel in the reader side panel |

**Library entries** (from `design/references/usage-map.md`; `design.py refs 15` lists the exact Figma entries):
every icon comes from **U1** icons (Notion Icons); this phase also builds from **U2** illustrations (Notion Club, Office Club); **U3** delivery and payment illustrations (Ecommerce Club); **U5** document layout (Page 1, Page 2, Wikis); **U14** help lists (Guides); **U15** grouped lists (Careers); **U17** wallpapers (Notion Wallpapers).
Each UI file records the entries it used in its `// design-ref:` line.

## Data model changes

`crates/mrv-store/migrations/1501_search.sql` (06-data-model, Phase 15, plus the
columns and options marked NEW; report them for 06):

```sql
CREATE TABLE message_text (
  message_id INTEGER PRIMARY KEY REFERENCES messages(id) ON DELETE CASCADE,
  body_text TEXT NOT NULL,                 -- full plain text, quotes and signature included
  segments TEXT NOT NULL,                  -- NEW: JSON [[start,end,kind,depth]], kind body|quote|signature, byte offsets into body_text
  attachment_names TEXT,
  source_body_state INTEGER NOT NULL,      -- NEW: messages.body_state at extraction; lower than now = re-extract
  extractor_version INTEGER NOT NULL,
  extracted_at INTEGER NOT NULL);
CREATE INDEX message_text_version ON message_text(extractor_version);
CREATE VIRTUAL TABLE message_fts USING fts5(
  subject, sender, recipients, body_text, attachment_names,
  content='', contentless_delete=1,        -- NEW option: DELETE by rowid (SQLite >= 3.43)
  tokenize='unicode61 remove_diacritics 2');
INSERT INTO message_fts(message_fts, rank) VALUES('rank', 'bm25(2.0, 1.5, 1.5, 1.0, 2.0)');
CREATE TABLE text_chunks (id INTEGER PRIMARY KEY, source_kind TEXT NOT NULL,  -- 'message'|'attachment'
  source_id INTEGER NOT NULL, chunk_index INTEGER NOT NULL, text TEXT NOT NULL,
  token_count INTEGER NOT NULL, chunker_version INTEGER NOT NULL,
  UNIQUE(source_kind, source_id, chunk_index));
CREATE INDEX text_chunks_version ON text_chunks(chunker_version);
CREATE TRIGGER messages_search_cleanup AFTER DELETE ON messages BEGIN
  DELETE FROM message_fts WHERE rowid = old.id;
  DELETE FROM text_chunks WHERE source_kind = 'message' AND source_id = old.id;
END;
CREATE TRIGGER attachments_chunk_cleanup AFTER DELETE ON attachments BEGIN
  DELETE FROM text_chunks WHERE source_kind = 'attachment' AND source_id = old.id;
END;
```

The `rank` weights follow gloda's column order mapped onto ours: subject 2.0,
sender 1.5, recipients 1.5, body 1.0, attachment names 2.0. FTS rows are never
updated in place: re-indexing deletes the rowid and inserts again.

## Sub-phases and steps

### 15.1 Text extraction stage

**Outcome:** Every message has a `message_text` row with clean plain text,
marked quotes and signature, written by a versioned extractor that runs on ingest
and as a resumable backfill job.

- [ ] **15.1.1 Create `crates/mrv-search` and the migration.** `Cargo.toml` (deps: `mrv-types`, `mrv-store`, `mrv-mime`, `mrv-mailbox`, `mrv-jobs`, `thiserror`, `serde_json`, `html5ever`, `unicode-segmentation`); `src/lib.rs` (re-exports only); `src/error.rs` with `SearchError`. Add `crates/mrv-store/migrations/1501_search.sql` (DDL above) to the migration list. **Check:** `cargo nextest run -p mrv-store migrate` (version bumps, the `rank` config row exists).
- [ ] **15.1.2 Write decision 0040 and the HTML-to-text walker.** `plan/decisions/0040-html-to-text.md`: our own `html5ever` walker versus the `html2text` crate; we need block breaks and `blockquote[type=cite]` spans, which `html2text` hides. Create `src/extract/html_to_text.rs`: `fn html_to_text(html: &str) -> SegmentedText` that skips `head`, `script`, `style`, `template`; emits `\n` at block elements and `<br>`; collapses whitespace; keeps link text, not URLs. **Check:** `cargo nextest run -p mrv-search html_to_text` (snapshot tests with `insta`).
- [ ] **15.1.3 Add the segment types to `mrv-mailbox`.** `crates/mrv-mailbox/src/text/segments.rs`: `enum SegmentKind { Body, Quote { depth: u8 }, Signature }`, `struct TextSegment { start: u32, end: u32, kind: SegmentKind }`, `struct SegmentedText { text: String, segments: Vec<TextSegment> }` with `to_json`/`from_json`. These live in mailbox so 15.1.7 and `mrv-ai` can read them. **Check:** `cargo nextest run -p mrv-mailbox segments` (JSON round trip).
- [ ] **15.1.4 Mark quotes.** `src/extract/quotes.rs`: `fn mark_plain_quotes(lines: &[&str]) -> Vec<TextSegment>`, porting `contentWhittle` from `GlodaFundAttr.sys.mjs`: `>` depth with `> >` normalized, a preceding non-blank line containing "wrote" joins the quote, blank lines at block edges excluded. HTML quotes come from the walker: `blockquote[type=cite]`, `div.moz-cite-prefix`, `div.gmail_quote`. **Check:** `cargo nextest run -p mrv-search quotes` (cases from Gloda's whittle comments, nested depth 3).
- [ ] **15.1.5 Mark signatures.** `src/extract/signature.rs`: `fn mark_signature(text: &SegmentedText) -> SegmentedText`: the last `-- ` line (RFC 3676 §4.3) starts a `Signature` segment; HTML `div.moz-signature`, `pre.moz-signature`, `div.gmail_signature` too. Never mark more than the final 15 lines of plain text. **Check:** `cargo nextest run -p mrv-search signature`.
- [ ] **15.1.6 Add `AttachmentTextExtractor`.** `src/extract/attachments/mod.rs`: `trait AttachmentTextExtractor: Send + Sync { fn supports(&self, mime: &str, filename: Option<&str>) -> bool; fn extract(&self, bytes: &[u8]) -> Result<String, ExtractError>; fn version(&self) -> u32; }`; `plain.rs` (`text/plain`, `text/csv`, `text/markdown`), `html.rs` (uses `html_to_text`), `registry.rs` (`ExtractorRegistry::default()` lists both; PDF and Office come later). **Check:** `cargo nextest run -p mrv-search attachments`.
- [ ] **15.1.7 Build `MessageTextExtractor`.** `src/extract/extractor.rs`: `pub const EXTRACTOR_VERSION: u32 = 1;` and `fn extract(parsed: &ParsedMessage, registry: &ExtractorRegistry) -> ExtractedMessage { text: SegmentedText, attachment_names: String, attachment_text: String }`. Prefer `text/plain` in `multipart/alternative` unless it is empty; cap body text at 1 MiB and attachment text at 100 KiB (the idea of `test_searchBodyLimit.js`). A parse failure yields an empty body plus the bad-message mark in 15.1.9, like `_recover_indexMessage`. **Check:** `cargo nextest run -p mrv-search extractor` over every fixture in `crates/mrv-testkit/fixtures/`.
- [ ] **15.1.8 Add CJK bigrams.** Write `plan/decisions/0042-cjk-and-substring-search.md`: bigram pre-segmentation as in `fts3_porter.c` versus an FTS5 `trigram` table (about 3× the text size) versus nothing. Create `src/extract/cjk.rs`: `fn bigram_cjk(text: &str) -> Cow<str>` rewrites each run of Han, Hiragana, Katakana or Hangul into space-separated overlapping bigrams; a single character stays as is. It is applied to FTS input only, never to `message_text`. **Check:** `cargo nextest run -p mrv-search cjk` (ported cases from `test_intl.js`).
- [ ] **15.1.9 Write the extraction stage.** `src/index/stage.rs`: `fn extract_and_index(tx, message_id) -> Result<StageOutcome>` reads the message row and blob (headers only when `body_state < 3`), runs 15.1.7, upserts `message_text`, then deletes and re-inserts the FTS row (15.2.2) in the same writer transaction. Unreadable messages get `message_properties` row `search.bad = extractor_version` and are skipped until the version changes. **Check:** `cargo nextest run -p mrv-search stage`.
- [ ] **15.1.10 Drive it from events and the job queue.** `src/index/listener.rs`: subscribes to `CoreEvent::MessagesIngested { ids }` and to `CoreEvent::MessageBodyReady { id }` (9.7.3), batching ids into `search.index` jobs of 500. `src/index/backfill.rs`: a `search.backfill` `JobHandler` that walks `messages` by id where `message_text` is missing, has an older `extractor_version`, or `source_body_state < body_state`; it reports `JobContext::progress` and resumes from its last id after a restart. **Check:** `cargo nextest run -p mrv-search backfill` (kill-and-resume test with a fake clock).
- [ ] **15.1.11 Add `mailbox.thread_text()`.** `crates/mrv-mailbox/src/text/thread_text.rs`: `fn thread_text(thread: ThreadId) -> Vec<MessageTextBlock>` with `MessageTextBlock { message_id, sender, date, text, extractor_version }` (Phase 36 reads these fields), ordered by date, using only `Body` segments. Expose it on `MailboxService`. **Check:** `cargo nextest run -p mrv-mailbox thread_text` (a 3-message reply chain returns no quoted lines).
- [ ] **15.1.12 Commit.** `feat(search): add versioned text extraction stage`.

### 15.2 FTS5 index

**Outcome:** `message_fts` holds every message, ranked with gloda's column
weights, and indexing meets B13.

- [ ] **15.2.1 Write decision 0041.** `plan/decisions/0041-fts5-schema.md`: contentless with `contentless_delete=1` (no duplicate text; snippets come from `message_text`), the `bm25` weights from `GlodaMsgSearcher.sys.mjs`, `unicode61 remove_diacritics 2`, and no `prefix=` index unless 15.2.5 shows prefix queries miss B12. **Check:** the file exists and links the TB files.
- [ ] **15.2.2 Write `FtsWriter`.** `src/index/fts_writer.rs`: `fn replace_row(tx, id: MessageId, doc: &FtsDocument)` does `DELETE FROM message_fts WHERE rowid=?` then `INSERT`; `FtsDocument { subject, sender, recipients, body, attachment_names }`. `sender` is "Name address"; `recipients` joins To, Cc and Bcc; `body` is `Body` segments only (gloda indexes content hunks only) plus attachment text, through `bigram_cjk`. **Check:** `cargo nextest run -p mrv-search fts_writer` (delete leaves no match; re-insert ranks the same).
- [ ] **15.2.3 Add `mrv index` CLI.** `crates/mrv-cli/src/commands/index.rs`: `mrv index status` (indexed / total / bad / stale), `mrv index rebuild [--account N]` (queues `search.backfill` with `force`). **Check:** `cargo run -p mrv-cli -- index status --data-dir .devdata`.
- [ ] **15.2.4 Benchmark indexing (B13).** `crates/mrv-bench/benches/index_throughput.rs`: runs the stage over 50k corpus messages with bodies, 500 per transaction. Record messages/s in `bench/baseline.json`. If under 2,000/s, profile and fix (batch prepared statements, parse off the writer thread) before moving on. **Check:** `just bench index_throughput` ≥ 2,000 messages/s.
- [ ] **15.2.5 Benchmark search latency (B12).** `crates/mrv-bench/benches/search_latency.rs`: 20 queries (rare word, common word, phrase, `from:`, prefix `inv*`, CJK, mixed with `is:unread in:inbox`) over the indexed 500k corpus, first 50 results. **Check:** `just bench search_latency` p95 ≤ 150 ms; numbers recorded in `bench/baseline.json`.
- [ ] **15.2.6 Commit.** `feat(search): add fts5 index with gloda weights`.

### 15.3 Query language parser

**Outcome:** A total parser turns any input into an AST built on Thunderbird's
attribute and operator model, with warnings instead of errors.

- [ ] **15.3.1 Write decision 0043 and the AST.** `plan/decisions/0043-search-query-language.md`: Gmail-style syntax, implicit AND, `OR` binds tighter than AND, unknown `foo:bar` is plain text. `src/query/ast.rs`: `enum Expr { And(Vec<Expr>), Or(Vec<Expr>), Not(Box<Expr>), Term(SearchTerm) }`; `SearchTerm { attr: SearchAttribute, op: SearchOp, value: SearchValue }`; `SearchAttribute` mirrors `nsMsgSearchAttrib` (Subject, Sender, Body, Date, Priority, MsgStatus, To, Cc, ToOrCc, AllAddresses, AgeInDays, Size, AnyText, Keywords, HasAttachment, JunkStatus, Folder, OtherHeader(String)); `SearchOp` mirrors `nsMsgSearchOp`; all `serde` + `specta::Type` (Phase 16 stores them). **Check:** `cargo nextest run -p mrv-search ast` (serde round trip).
- [ ] **15.3.2 Write the lexer.** `src/query/lexer.rs`: tokens `Word`, `Quoted`, `Field(name)`, `Minus`, `Or`, `LParen`, `RParen`; handles `field:"quoted value"`, unterminated quotes (closed at end, plus a warning), and `|` inside a word as OR (from `_parseSearchString`). **Check:** `cargo nextest run -p mrv-search lexer`.
- [ ] **15.3.3 Map operators.** `src/query/operators.rs`: `from:`→Sender, `to:`→To, `cc:`→Cc, `subject:`→Subject, `filename:`→attachment names, `has:attachment`→HasAttachment, `is:unread|read|starred|answered|junk`→MsgStatus or JunkStatus, `label:`/`tag:`→Keywords (by tag label or key), `in:inbox|sent|drafts|trash|junk|archive|anywhere|<folder path>`→Folder (without `in:`, Trash and Junk are left out, as in Gmail; `in:anywhere` keeps them), `larger:`/`smaller:` (`10M`, `500k`)→Size. Address values match names or addresses (`MatchRfc822String`). **Check:** `cargo nextest run -p mrv-search operators`.
- [ ] **15.3.4 Parse dates.** `src/query/dates.rs`: `before:`/`after:` accept `YYYY-MM-DD` and `YYYY/MM/DD` in local time; `older_than:`/`newer_than:` accept `Nd`, `Nw`, `Nm`, `Ny` and become `AgeInDays` with `IsGreaterThan`/`IsLessThan` (`MatchAge`). `after:` is exclusive of the day, like `EncodeImapTerm`'s +1 day. **Check:** `cargo nextest run -p mrv-search dates` (with a fixed clock and time zone).
- [ ] **15.3.5 Write the parser and printer.** `src/query/parser.rs`: `fn parse(input: &str) -> ParsedQuery { expr: Expr, warnings: Vec<QueryWarning>, chips: Vec<QueryChip> }` (recursive descent, depth limit 32, never panics); `src/query/printer.rs`: `fn to_query_string(&Expr) -> String`. Seed files for later fuzzing go in `crates/mrv-search/fuzz/corpus/query_parser/` (one query per file, 40 files), ready for the Phase 27.3.4 `query_parser` target. **Check:** `cargo nextest run -p mrv-search parser` and `crates/mrv-search/tests/prop_query_roundtrip.rs` (`parse(print(e)) == e` with `proptest`).
- [ ] **15.3.6 Commit.** `feat(search): add query language parser`.

### 15.4 Search service and ranking

**Outcome:** `core.search()` runs a query through pluggable retrievers and returns
fused, ranked hits with snippets.

- [ ] **15.4.1 Compile to FTS and SQL.** `src/compile/fts.rs`: positive text terms become one MATCH string (`subject:"..."`, `{sender recipients}:"..."`, quotes doubled, CJK bigrammed, the last bare word gets `*` for type-ahead); `src/compile/sql.rs`: flags, tags, folder, dates, size and attachment become SQL on `messages m`; negated or OR-mixed text terms become `m.id [NOT] IN (SELECT rowid FROM message_fts WHERE message_fts MATCH ?)`. The predicate type is Phase 12.3.3's `SqlFilter { clause, params }`, so it ANDs with view filters. `src/compile/plan.rs`: `fn plan(&Expr) -> QueryPlan { fts: Option<String>, filter: SqlFilter }`. String terms use diacritics "auto" mode from `MatchString`. **Check:** `cargo nextest run -p mrv-search compile` (insta snapshots of SQL and MATCH strings).
- [ ] **15.4.2 Define `Retriever`.** `src/service/retriever.rs`: `#[async_trait] trait Retriever: Send + Sync { fn name(&self) -> RetrieverName; async fn retrieve(&self, query: &ParsedQuery, limit: usize) -> Result<Vec<RankedHit>, SearchError>; }` with `RankedHit { message_id, rank: u32, score: f32 }` (the shape Phase 38 expects). The search scope is ANDed into the query as Folder terms before retrievers run. `src/service/fts_retriever.rs`: `FtsRetriever` runs `... WHERE message_fts MATCH ? AND <filter> ORDER BY rank LIMIT ?` on the read pool; filter-only queries order by date. **Check:** `cargo nextest run -p mrv-search fts_retriever`.
- [ ] **15.4.3 Fuse rankings.** `src/fusion/rrf.rs`: `fn fuse_rrf(lists: &[RetrieverHits], weights: &FusionWeights, k: u32) -> Vec<FusedHit>` with `FusedHit { message_id, score, ranks }`, reciprocal rank fusion (k = 60, equal weights for now), ties broken by newer date (a simple form of gloda's `DASCORE` recency). One list passes through unchanged. Phase 38.2 adds weights per mode and the vector retriever. **Check:** `cargo nextest run -p mrv-search fusion`.
- [ ] **15.4.4 Build snippets.** `src/service/snippet.rs`: `fn snippet(body: &SegmentedText, terms: &[String]) -> Snippet { text, highlights: Vec<Range> }`: up to 160 chars around the first hit in a `Body` segment, else the message snippet. Contentless FTS has no `snippet()`, so this reads `message_text`. **Check:** `cargo nextest run -p mrv-search snippet`.
- [ ] **15.4.5 Expose `SearchService`.** `src/service/search_service.rs`: `SearchService::new(retrievers)`, `search(SearchRequest { query, scope: SearchScope, sort: Relevance|Newest, limit }) -> SearchPage { hits, total_estimate, warnings, index_coverage }`. `index_coverage` = indexed / total, so the UI can warn. Wire `Core::search()` in `mrv-core/src/core.rs`; add `mrv search <query> [--json]` in `mrv-cli/src/commands/search.rs`. **Check:** `cargo nextest run -p mrv-core search` and `cargo run -p mrv-cli -- search "from:alice" --data-dir .devdata`.
- [ ] **15.4.6 Results as a view.** Add `ViewSpec::MessageIds { ids, keep_order: true }` in `crates/mrv-types/src/views/view_spec.rs` and its case in `ViewFilter::from_spec` (`crates/mrv-mailbox/src/live_view/filter.rs`), so the result list uses the normal live-view window API; ids live in core memory, never in a table. Add `ViewCondition::Query { text }` to `ViewQuery` (bump its `version` to 2); `compile` in `views/compile_sql.rs` takes a `&dyn QueryConditionCompiler` that `mrv-search` implements and core wires, so a saved View can be a search without `mrv-mailbox` depending on `mrv-search`. **Check:** `cargo nextest run -p mrv-mailbox message_ids_view`.
- [ ] **15.4.7 Tauri commands.** `src-tauri/src/features/search/commands.rs`: `search_parse(input) -> ParsedQuery`, `search_run(request) -> SearchRunResult { view, warnings, coverage }`, `search_index_status() -> IndexStatus`. Add them to `Transport` and `MockTransport` with fixtures. **Check:** `just bindings` then `just test-web`.
- [ ] **15.4.8 Commit.** `feat(search): add search service with pluggable retrievers`.

### 15.5 Server-side IMAP SEARCH fallback

**Outcome:** Queries that need bodies not on disk can run on the server, and
those hits merge into the results.

- [ ] **15.5.1 Fake server SEARCH.** In `crates/mrv-testkit/src/fake_imap/commands/search.rs` support `UID SEARCH` with `UNDELETED`, `SUBJECT`, `FROM`, `TO`, `CC`, `BODY`, `TEXT`, `KEYWORD`, `SEEN`/`UNSEEN`, `FLAGGED`, `SENTSINCE`, `SENTBEFORE`, `LARGER`, `SMALLER`, `HEADER`, `OR`, `NOT`, `CHARSET UTF-8`. **Check:** `cargo nextest run -p mrv-testkit search`.
- [ ] **15.5.2 Encode the AST.** `src/remote/imap_encode.rs`: `fn encode_imap_search(expr: &Expr, utf8_accept: bool) -> Option<String>` following `EncodeImapTerm` and `EncodeImap`: prefix `UNDELETED`, binary `OR`, `NOT`, dates as `dd-Mon-yyyy` with +1 day for "after", `CHARSET UTF-8` only for non-ASCII and only without `UTF8=ACCEPT` (`nsMsgSearchOnlineMail::Encode`). Returns `None` for terms the server cannot do (folder scope is handled by SELECT). **Check:** `cargo nextest run -p mrv-search imap_encode` (cases ported from `test_imapSearch.js`).
- [ ] **15.5.3 Run it.** Define `trait RemoteSearcher` in `src/remote/remote_retriever.rs` (`search_folder(folder, criteria) -> Vec<u32>`) and `RemoteRetriever` (a `Retriever` that maps UIDs through `message_locations`; unknown UIDs are fetched as headers and ingested first). Implement `RemoteSearcher` in `crates/mrv-sync/src/remote_search/imap_remote_search.rs` with `UID SEARCH` on a pooled connection; core wires it. **Check:** `crates/mrv-sync/tests/remote_search.rs` against the fake server.
- [ ] **15.5.4 Decide when it runs.** Setting `search.server_fallback` (`ask` default, `auto`, `never`). With `ask`, `SearchPage` sets `server_search_available` when the query has Body or AnyText terms and the scope has messages with `body_state < 3`; the UI shows the button. Command `search_run_remote(search_id)`. **Check:** `cargo nextest run -p mrv-core search_fallback`.
- [ ] **15.5.5 Commit.** `feat(search): add imap search fallback`.

### 15.6 Search UI and results tab

**Outcome:** A search bar with operator chips, a Search tab type, highlighted
results and visible indexing progress.

- [ ] **15.6.1 Create `features/search/`** in the standard feature layout: `search.queries.ts` (`searchKeys.parse(input)`, `searchKeys.run(request)`, `searchKeys.indexStatus()`), `search.fixtures.ts`, `search.store.ts` (Zustand: draft input, recent searches, synced to `settings` key `search.recent`, max 10). **Check:** `just test-web search`.
- [ ] **15.6.2 Build `search-bar/`.** `search-bar.tsx` with `use-search-input.ts` (debounced `search_parse`, 120 ms). Parsed chips render as removable pills before the free text; Backspace on an empty input removes the last chip. The existing `search.open` command (Ctrl+Shift+F, Phase 3.6.2) and a new `/` binding focus the bar; Escape clears, then blurs. This replaces the Phase 3.5 placeholder in `features/search/`. **Design refs:** `search-bar`. **Check:** `search-bar.test.tsx` (chips appear for `from:a is:unread`).
- [ ] **15.6.3 Add operator suggestions.** `search-bar/suggestions/` with `suggestions.logic.ts`: after `from:`/`to:` suggest recent correspondents (top senders query, `TODO(phase-22.4)` for contact ranking), after `label:` suggest tags, after `in:` suggest folders, on empty focus show recent searches. Arrow keys and Enter pick. **Design refs:** `search-bar`, `dropdown-menu`. **Check:** `suggestions.logic.test.ts`.
- [ ] **15.6.4 Register the Search tab type.** `features/search/results/search-tab.tsx` replaces the 3.5.5 placeholder `search` `TabTypeDefinition` in `app/tab-types.ts`, state `{ query }`, title = the query, restored after restart. Enter in the bar opens or reuses a Search tab. **Design refs:** `tab-bar`, `search-results`. **Check:** `apps/desktop/e2e/search.spec.ts` (Enter opens a tab; restart restores it).
- [ ] **15.6.5 Render results.** `results/search-results.tsx` reuses the message list row from `features/message-list` (through its `index.ts`) with a `highlights` prop; sort menu Relevance/Newest; footer with "Search on server" (15.5.4) and a "from server" badge; empty state with the parsed query shown; notice "Index 64% built, results may be incomplete" when `coverage < 1`. **Design refs:** `search-results`, `inbox-row`, `empty-state`, `loading-state`. **Check:** `search-results.test.tsx`.
- [ ] **15.6.6 Show indexing progress.** `features/search/index-status/index-status.tsx` subscribes to `JobProgress` for `search.backfill` and shows "Indexing N / M" under the bar and in the sidebar status area. **Design refs:** `sync-status`. **Check:** `index-status.test.tsx` with mocked events.
- [ ] **15.6.7 Commit.** `feat(search): add search bar, results tab and index status`.

### 15.7 Quick filter bar

**Outcome:** Thunderbird's quick filter set narrows the current list in place.

- [ ] **15.7.1 Model the state.** `crates/mrv-search/src/quick_filter/state.rs`: `QuickFilterState { unread, starred, contact, attachment, tags: TagFilter { mode: Any|All|None, keys }, text: Option<String>, text_fields: { sender: true, recipients: true, subject: true, body: false } }` and `fn to_expr(&self) -> Option<Expr>` following `QuickFilterManager.sys.mjs` (text split with quotes, `|` = OR, each phrase across the enabled fields). **Check:** `cargo nextest run -p mrv-search quick_filter`.
- [ ] **15.7.2 Contact source.** `src/quick_filter/contacts.rs`: `trait ContactSource { fn is_known(&self, address: &str) -> bool; }`; for now `SentRecipientsContacts` (addresses you sent mail to, built by a small job), replaced by `ContactsService::lookup_email` in `TODO(phase-22.2.2)`. Command `view_set_quick_filter(view, state)` combines the state with the view's spec. **Check:** `cargo nextest run -p mrv-core quick_filter_view` and a B5 check: filtering the 200k Inbox ≤ 300 ms.
- [ ] **15.7.3 Build `features/quick-filters/`** (standard layout): `quick-filters.tsx` docks under the list header; `Ctrl+Shift+K` toggles it; chips Unread, Starred, Contact, Tags, Attachment; result count "N messages"/"No results". Escape clears in steps (text, then chips, then closes), like `userHitEscape`. **Design refs:** `quick-filters`, `list-header`. **Check:** `quick-filters.test.tsx`.
- [ ] **15.7.4 Tags picker and text field.** `tag-picker/tag-picker.tsx` (any/all/none mode, `label-pill` items); `text-filter/text-filter.tsx` with field toggles; a sticky toggle keeps filters across folder changes (setting `quick_filter.sticky`). **Design refs:** `quick-filters`, `label-pill`. **Check:** `apps/desktop/e2e/quick-filters.spec.ts`, ported from `browser_filterLogic.js` and `browser_stickyFilterLogic.js`.
- [ ] **15.7.5 Commit.** `feat(quick-filters): add quick filter bar`.

### 15.8 AI hooks: chunking table and provider trait

**Outcome:** `mrv-ai` exists with provider traits and no implementations, and a
versioned chunker fills `text_chunks` when turned on.

- [ ] **15.8.1 Create `crates/mrv-ai` with the traits.** `src/provider/info.rs`: `enum Locality { Local, Cloud }`, `struct ProviderInfo { id, display_name, locality, model }`; `src/provider/embedding.rs`: `#[async_trait] trait EmbeddingProvider { fn info(&self) -> ProviderInfo; fn dimensions(&self) -> usize; async fn embed(&self, texts: &[String]) -> Result<Vec<Vec<f32>>, AiError>; }`; `src/provider/chat.rs`: `trait ChatProvider { fn info(&self) -> ProviderInfo; async fn complete(&self, req: ChatRequest) -> Result<ChatResponse, AiError>; }`; `src/provider/null.rs`: `NullProvider` (zero vectors of length 8, echo replies) for tests. No network code. **Check:** `cargo nextest run -p mrv-ai provider`.
- [ ] **15.8.2 Write decision 0044 and the chunker.** `plan/decisions/0044-chunking.md`: paragraph-first splitting, target 400 tokens, overlap 50, quotes and signatures excluded, chunk 0 prefixed with `Subject:` and `From:` lines; chunking stays off until Phase 35 turns it on (setting `ai.chunking.enabled`, default false) to protect B15. `src/chunk/chunker.rs`: `pub const CHUNKER_VERSION: u32 = 1;` `fn chunk(input: &ChunkInput, cfg: &ChunkConfig) -> Vec<Chunk { index, text, token_count }>`; `src/tokens.rs`: `fn estimate_tokens(s: &str) -> u32` (chars / 4), the one estimator Phase 36.1.4 reuses. Same input always gives the same chunks. **Check:** `cargo nextest run -p mrv-ai chunker` plus `crates/mrv-ai/tests/prop_chunk_stable.rs`.
- [ ] **15.8.3 Add the chunk job.** `src/chunk/job.rs`: `ai.chunk` `JobHandler` reads `message_text` segments (and attachment text through the 15.1.6 registry), replaces that source's rows in `text_chunks`, and re-chunks only rows with an older `chunker_version`. The extraction stage queues it only when `ai.chunking.enabled`; turning the setting on queues an `ai.chunk_backfill` job that walks every message with `message_text` by id (resumable, with progress), and turning it off deletes all `text_chunks` rows (09-ai-readiness: derived data can be deleted). **Check:** `cargo nextest run -p mrv-ai chunk_job`.
- [ ] **15.8.4 Make it visible.** `mrv ai chunks <message-id>` and `mrv ai chunk --account N` in `crates/mrv-cli/src/commands/ai.rs`; a dev-only "Chunks" panel registered with `registerReaderPanel` (5.8.3) (`features/reader/dev-chunks/`, shown when `import.meta.env.DEV`). **Design refs:** `reader-split`. **Check:** `cargo run -p mrv-cli -- ai chunks 1 --data-dir .devdata`.
- [ ] **15.8.5 Commit.** `feat(ai): add provider traits and versioned chunker`.

## Learning site pages

Site: `learn/phase-15/`. Walkthrough topics (one page each):

1. `04-walkthrough/01-text-extraction.md`: `html_to_text` and `MessageTextExtractor`; anchors `html_to_text`, `extract_message`.
2. `04-walkthrough/02-quotes-and-signatures.md`: `mark_plain_quotes` beside Gloda's `contentWhittle`; anchor `mark_plain_quotes`.
3. `04-walkthrough/03-versioned-pipeline-stages.md`: `EXTRACTOR_VERSION`, the backfill job and resume; anchors `extract_and_index`, `backfill_next_batch`.
4. `04-walkthrough/04-contentless-fts5.md`: the migration, `contentless_delete`, `FtsWriter::replace_row`.
5. `04-walkthrough/05-ranking-like-gloda.md`: the `bm25` weights from `RANK_USAGE` and the recency tie-break; anchor `fuse_rrf`.
6. `04-walkthrough/06-cjk-bigrams.md`: `bigram_cjk` and `fts3_porter.c`'s idea.
7. `04-walkthrough/07-query-language.md`: lexer, parser, operators and the TB attribute model; anchors `parse`, `map_operator`.
8. `04-walkthrough/08-compiling-queries.md`: `plan()`, FTS MATCH strings and SQL predicates.
9. `04-walkthrough/09-retrievers.md`: the `Retriever` trait and why Phase 38 slots in without rewrites.
10. `04-walkthrough/10-imap-search-fallback.md`: `encode_imap_search` and the UID mapping.
11. `04-walkthrough/11-search-ui.md`: `SearchBar`, chips and the Search tab type.
12. `04-walkthrough/12-quick-filter-bar.md`: `QuickFilterState::to_expr` and the Escape steps.
13. `04-walkthrough/13-chunks-and-ai-traits.md`: `chunk()`, `ProviderInfo { locality }` and `thread_text()`.

## How to test

**Automated**

| Test | Location | Covers |
|---|---|---|
| HTML to text | `crates/mrv-search/src/extract/html_to_text.rs` | Blocks, scripts skipped, cite spans |
| Quotes and signatures | `crates/mrv-search/src/extract/quotes.rs`, `signature.rs` | Gloda whittle rules, `-- ` separator |
| Extractor over fixtures | `crates/mrv-search/src/extract/extractor.rs` | Every testkit `.eml`; size caps |
| Backfill resume | `crates/mrv-search/src/index/backfill.rs` | Restart continues; stale versions redone |
| FTS writer | `crates/mrv-search/src/index/fts_writer.rs` | Replace and delete by rowid |
| Query round trip | `crates/mrv-search/tests/prop_query_roundtrip.rs` | Parser and printer agree |
| Term semantics | `crates/mrv-search/tests/search_terms.rs` | Ported `test_search.js`, `test_searchDiacritics.js`, `test_searchBoolean.js` |
| Compile snapshots | `crates/mrv-search/src/compile/` | MATCH and SQL for 30 queries |
| IMAP encoding | `crates/mrv-search/src/remote/imap_encode.rs` | Ported `test_imapSearch.js` |
| Remote search | `crates/mrv-sync/tests/remote_search.rs` | Fake server UID SEARCH, unknown UIDs ingested |
| Chunker stability | `crates/mrv-ai/tests/prop_chunk_stable.rs` | Same input, same chunks and ids |
| Thread text | `crates/mrv-mailbox/src/text/thread_text.rs` | Quote-stripped, ordered |
| Search UI | `apps/desktop/src/features/search/**/*.test.tsx` | Chips, suggestions, results, coverage notice |
| Quick filters E2E | `apps/desktop/e2e/quick-filters.spec.ts` | Ported QFB logic and sticky tests |
| Budgets | `crates/mrv-bench/benches/search_latency.rs`, `index_throughput.rs` | B12, B13 |

Command: `just test` (plus `just bench search_latency index_throughput`)

**Manual checks**

1. Start with a fresh `.devdata` and import the corpus → "Indexing N / M" counts up and disappears at the end.
2. Type `from:alice has:attachment` → two chips appear; Enter → a Search tab with results.
3. Search `"quarterly report"` → only messages with the exact phrase, the phrase highlighted.
4. Search `café` and `cafe` → the same hits.
5. Search a Japanese word from a CJK fixture → the message is found.
6. Search `older_than:1y -is:read` → only unread mail older than a year.
7. Reply to a message with quoting, then search a word that appears only in the quote → the original message ranks first, the reply does not match on the quote.
8. Open the Inbox, `Ctrl+Shift+K`, click Unread and type `budget|invoice` → messages matching either word; Escape three times → text cleared, chips cleared, bar closed.
9. Turn off the network, search a body word of an undownloaded message → "Search on server" is disabled with "Offline"; turn it on, click it → the message appears with "from server".
10. Restart the app → the Search tab comes back with the same query.
11. `mrv ai chunks <id>` on a long message → numbered chunks without quoted text.

## Done criteria

- [ ] The visible result works as described, checked by hand.
- [ ] Every step above is ticked.
- [ ] `just ci` passes (lint, sizes, tests, bindings fresh).
- [ ] B12: full-text search over 500k messages returns the first 50 results in ≤ 150 ms (p95 of the 20-query set).
- [ ] B13: indexing throughput ≥ 2,000 messages/s on the corpus. Both numbers are in `bench/baseline.json`.
- [ ] Every corpus message has a `message_text` row with the current `extractor_version` after backfill.
- [ ] Decisions 0040–0044 are recorded.
- [ ] The learning site `learn/phase-15/` builds with `just learn-phase 15`, all 13 walkthrough pages exist, and all includes resolve.
- [ ] The hub lists this phase.

## Post-phase checklist

- [ ] Remove dead code, debug logging and stray `TODO`s (each remaining TODO names a future step, such as `TODO(phase-22.2.2)`).
- [ ] Record decisions 0040–0044 in `plan/decisions/` and any plan changes in `plan/PLAN-CHANGES.md`, including the new `message_text` columns and the `contentless_delete` option for 06-data-model.
- [ ] Update `design/references/catalog.md` (accepted differences, missing references for `search-bar`, `search-results`, `quick-filters`).
- [ ] Design provenance audit: every UI `.tsx` added in this phase starts with a `// design-ref:` line naming real surfaces and library entries, `check_work.py` passes, and no screen was invented where the library had a reference.
- [ ] Take demo screenshots into `learn/phase-15/src/images/` and fill `00-overview.md`, including the B12/B13 table.
- [ ] Build the learning site (`just learn`), add the phase row to `learn/hub/src/phases.md`, and merge the glossary (FTS5, bm25, contentless table, RRF, chunk).
- [ ] Mark the phase done in `plan/README.md`.
- [ ] Commit: `docs(plan): complete phase 15`.
- [ ] Demo the visible result to the user. List what was built, anything skipped and why, and any open questions.
