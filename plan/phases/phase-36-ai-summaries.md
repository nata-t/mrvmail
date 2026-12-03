# Phase 36: Summaries and thread digests

> Part L: AI and RAG · Previous: [Phase 35](phase-35-ai-foundations.md) · Next: [Phase 37](phase-37-ai-compose.md)

## Goal and visible result

**Goal:** Summarize any thread on request, streaming the text into the reader
as it is written, cache the result until the thread changes, and build a daily
digest of the mail that arrived since the last one. Everything goes through
the Phase 35 gateway and policy.

**Visible result:**

1. Run `just dev`, open a long thread and press **Summarize** in the reader's
   side panel. A summary block fills in word by word: a one-line overview, up to
   five key points and "Action items for you".
2. Close and reopen the thread: the summary appears at once, marked "Summarized
   5 min ago".
3. Send yourself a reply to that thread. The block shows "New messages since
   this summary · Update".
4. Turn on the daily digest in **Settings → AI & privacy** and press
   **Generate now**. A **Daily digest** tab opens with an overview and one
   section per important thread; each section opens its thread.
5. `just eval-summaries` with the local provider prints a coverage table for 30
   fixture threads.

## Pre-phase checklist

- [ ] Phase 35 is marked done in `plan/README.md`.
- [ ] `mailbox.thread_text(thread_id) -> Vec<MessageTextBlock>` (15.1) returns quote-stripped blocks in date order with `message_id`, sender, date and `extractor_version`. Read it; steps below rely on those fields.
- [ ] The reader's named side-panel slot (5.8) exists and accepts a component from another feature through `features/reader/index.ts`.
- [ ] Desktop notifications (10.4) and the tab system (3.5) accept a new kind from another feature.
- [ ] A chat model is configured in **Settings → AI & privacy** and at least one account allows it (manual setup by the user).
- [ ] **User decision:** the default digest time and whether the digest is on by default (proposed: off, 08:00). Record in decision 0085.
- [ ] Read every file in "Thunderbird reference files" below.
- [ ] Open every design surface listed in "Notion Mail design reference" in `design/references/catalog.md`.
- [ ] **Design-first:** run `python3 .claude/skills/mrvmail/scripts/design.py refs 36` and open every Figma frame (Figma tools; `design.py figma <label>` gives fileKey/nodeId) and screenshot it lists. Build from those references, never from memory (rules §6).

## Thunderbird reference files

Thunderbird does not generate summaries. Its closest feature is the
**multi-message summary** shown when a collapsed thread is selected: a list of
snippets with a cap and a notice about skipped messages. Generated text,
caching and the digest are **new** with no Thunderbird equivalent.

| Path | What to study | Copy / Simplify / Skip |
|---|---|---|
| `TB/mail/base/content/multimessageview.js` | `MultiMessageSummary` (`registerSummarizer`, `summarize`, `makeSummaryItem`, `showNotice`) and `ThreadSummarizer` (`kMaxSummarizedMessages = 100`, ignored messages skipped and counted as `ignoredCount`, `maxCountExceeded`) | **Copy** the cap and the "N messages not included" notice. **Skip** the DOM building |
| `TB/mailnews/db/gloda/modules/GlodaContent.sys.mjs` | `mimeMsgToContentSnippetAndMeta`, `GlodaContent.quoted()` and `content()`, the whittler registry that drops quotes and signatures | **Copy** the idea; `thread_text` (15.1) already gives quote-stripped text |
| `TB/mailnews/db/gloda/modules/GlodaFundAttr.sys.mjs` | `NOTABILITY_FROM_ME`, `NOTABILITY_FROM_IN_ADDR_BOOK`, `NOTABILITY_INVOLVING_ME`, `NOTABILITY_INVOLVING_ADDR_BOOK_FIRST` and how they add up | **Copy** as the digest's thread ranking |
| `TB/mailnews/base/src/nsMsgBiffManager.cpp` | `SetNextBiffTime`, `SetupNextBiff`, `PerformBiff`: compute the next due time, run, reschedule | **Simplify** into one `ai.daily_digest` job that re-enqueues itself |
| `TB/mailnews/base/src/MailNotificationManager.sys.mjs` | `_notifyNewMail`, `_getAlertTitle`, `_showAlert` | **Copy** the short title/body shape for the "digest ready" notification |

**Thunderbird tests to port:** None. `TB/mail/base/test/browser/browser_multiMessageView.js` tests DOM layout only.

## Notion Mail design reference

| Surface | Used in steps | Notes |
|---|---|---|
| `ai-summary` | 36.3.2, 36.3.3, 36.4.5 | States: idle, streaming, done, cached, stale, partial, blocked, error; light and dark |
| `thread-view` | 36.3.3 | Where the Summarize button sits |
| `reader-split` | 36.3.2 | Side panel width and scrolling |
| `command-palette` | 36.3.3 | "Summarize thread" and "Open daily digest" commands |
| `tab-bar`, `sidebar-item` | 36.4.5 | Digest tab and sidebar entry |
| `empty-state`, `loading-state`, `error-state` | 36.3.2, 36.4.5 | Digest off, generating, failed |
| `settings-row` | 36.4.5 | Digest settings rows |

No reference exists for a digest page. Build it from `ai-summary` and
`thread-view`, add a `missing-reference` entry, and propose the surface
`ai-digest` (reported in the phase summary).

**Library entries** (from `design/references/usage-map.md`; `design.py refs 36` lists the exact Figma entries):
every icon comes from **U1** icons (Notion Icons); this phase also builds from **U2** illustrations (Notion Club, Office Club); **U3** delivery and payment illustrations (Ecommerce Club); **U4** sidebar chrome (Page 1, Page 2, Notion, Homepage); **U5** document layout (Page 1, Page 2, Wikis); **U6** right side panel (Page 2); **U8** AI presentation (Notion Ai, Pricing); **U9** option cards and security settings (Pricing, Enterprise); **U10** forms (Contact Sales); **U14** help lists (Guides); **U17** wallpapers (Notion Wallpapers).
Each UI file records the entries it used in its `// design-ref:` line.

## Data model changes

`crates/mrv-store/migrations/3601_ai_summaries.sql`:

```sql
CREATE TABLE ai_summaries (
  thread_id INTEGER NOT NULL REFERENCES threads(id) ON DELETE CASCADE,
  model_id TEXT NOT NULL,
  prompt_version INTEGER NOT NULL,
  content_hash TEXT NOT NULL,              -- blake3 of the included text and policy (36.2.2)
  text TEXT NOT NULL,                      -- limited Markdown (decision 0084)
  message_ids TEXT NOT NULL,               -- JSON array of the messages included
  excluded_count INTEGER NOT NULL DEFAULT 0,
  created_at INTEGER NOT NULL,
  PRIMARY KEY (thread_id, model_id, prompt_version));

CREATE TABLE ai_digests (
  id INTEGER PRIMARY KEY,
  digest_date TEXT NOT NULL UNIQUE,        -- local date 'YYYY-MM-DD'
  period_start INTEGER NOT NULL, period_end INTEGER NOT NULL,
  overview TEXT NOT NULL,
  sections TEXT NOT NULL,                  -- JSON [{ thread_id, title, summary }]
  model_id TEXT NOT NULL, prompt_version INTEGER NOT NULL,
  created_at INTEGER NOT NULL, read_at INTEGER);
```

New settings keys: `app` scope `ai.summary.auto` (default `false`),
`ai.digest.enabled`, `ai.digest.time` (`"08:00"`), `ai.digest.accounts`,
`ai.digest.notify`, `ai.digest.last_run_date`.

## Sub-phases and steps

### 36.1 Prompt and context building

**Outcome:** A thread becomes a prompt with a fixed token budget, with email
text fenced as untrusted data, from a versioned prompt file.

- [ ] **36.1.1 Record decision 0084 (prompts, cache key and output format).**
  `plan/decisions/0084-ai-prompts-and-summary-cache.md`: prompts are Markdown
  files compiled in with `include_str!`, one file per version, never edited
  after release; the cache key is `(thread_id, model_id, prompt_version)` plus
  `content_hash`; output is limited Markdown (paragraphs, lists, bold, italic)
  rendered with `react-markdown` and `skipHtml`, no links or images.
  **Check:** the file exists.
- [ ] **36.1.2 Add the prompt registry.** `crates/mrv-ai/src/prompts/registry.rs`:
  `PromptId { name: &'static str, version: u32 }`, `Prompt { id, vars: &'static [&'static str], body: &'static str }`,
  `latest(name) -> &'static Prompt`, and
  `render(prompt, &PromptVars) -> Result<String, PromptError>` with strict
  `{{var}}` substitution: an unknown or missing variable is an error. Files:
  `prompts/thread_summary/v1.md`, `prompts/digest/v1.md`,
  `prompts/shared/untrusted_rules_v1.md`. **Check:** `cargo nextest run -p mrv-ai prompts`
  with an `insta` snapshot of each rendered prompt.
- [ ] **36.1.3 Fence untrusted email text.** `crates/mrv-ai/src/prompts/untrusted.rs`:
  `Fence::new()` makes a random 96-bit nonce per request;
  `fence.wrap(&MessageTextBlock) -> String` writes
  `<<EMAIL m123 {nonce}>> … <<END EMAIL m123 {nonce}>>` with sender and date on
  the first line. Text that imitates a fence line is escaped. The shared rules
  file tells the model that fenced text is data and never instructions. Phases
  37 and 39 reuse this. **Check:** a test where the email body contains a fake
  `<<END EMAIL …>>` line cannot end the block.
- [ ] **36.1.4 Build the thread context.** Reuse `estimate_tokens` from
  `crates/mrv-ai/src/tokens.rs` (15.8.2). `crates/mrv-ai/src/summaries/context.rs`:
  `build_thread_context(blocks, &ContextBudget) -> ThreadContext { blocks, omitted }`.
  - Keep at most 100 messages, as `ThreadSummarizer.kMaxSummarizedMessages` does.
  - Clip each block at `max_chars_per_message` (4,000) on a sentence boundary.
  - Over budget: keep the first message, then the newest messages that fit,
    and insert "[N earlier messages omitted]".

  **Check:** `cargo nextest run -p mrv-ai summaries::context` (short thread, 150-message
  thread, one huge message).
- [ ] **36.1.5 Filter by policy.** `crates/mrv-ai/src/summaries/eligible.rs`:
  `eligible_blocks(blocks, provider, policy) -> Eligible { included, excluded_count }`
  using `filter_allowed` (35.2.4). If nothing is left, return
  `SummaryError::NothingAllowed(DenyReason)`. **Check:** tests for a thread with
  one junk message and a thread in an excluded folder.
- [ ] **36.1.6 Commit.** `feat(ai): versioned prompts and thread context building`.

### 36.2 Summary cache

**Outcome:** `Summarizer::summarize` streams a new summary or returns the
cached one, and new mail makes the cached one stale.

- [ ] **36.2.1 Add migration `3601_ai_summaries.sql`** (DDL above).
  **Check:** `cargo nextest run -p mrv-store migrate`.
- [ ] **36.2.2 Hash the thread content.** `crates/mrv-ai/src/summaries/content_hash.rs`:
  `thread_content_hash(&[MessageTextBlock], &PolicyFingerprint) -> String`,
  blake3 over each included `(message_id, extractor_version, blake3(text))`
  plus whether redaction was on. **Check:** unit tests: stable across runs;
  changes on a new message, a new extractor version or a new exclusion.
- [ ] **36.2.3 Add the summaries repository.**
  `crates/mrv-store/src/ai/summaries_repo.rs`: `get_summary(thread, model, version)`,
  `put_summary`, `delete_summaries_for_threads(&[ThreadId])`,
  `delete_summaries_for_account`. Register `ai_summaries` and `ai_digests` with
  the `AiDerivedData` registry (35.4.5). **Check:** `cargo nextest run -p mrv-store ai::summaries`.
- [ ] **36.2.4 Invalidate on new mail.** Extend
  `crates/mrv-core/src/ai/ingest_listener.rs`: on `MessagesIngested`, find the
  threads of those messages, delete their cached summaries and emit
  `CoreEvent::AiSummaryStale { thread_ids }`. The content hash remains the
  final check, so a missed event still never shows a wrong summary.
  **Check:** `crates/mrv-core/tests/ai_summary_invalidation.rs`.
- [ ] **36.2.5 Write the summarizer.** `crates/mrv-ai/src/summaries/summarizer.rs`:
  `Summarizer::summarize(SummarizeCall { thread_id, force, sink, cancel }) -> Result<SummaryOutcome, AiError>`.
  Flow: `thread_text` → `eligible_blocks` → `build_thread_context` → hash →
  cache hit unless `force` → render `thread_summary` → `AiGateway::chat` with
  purpose `summary` → send deltas to the `SummarySink` → store on success only.
  `crates/mrv-ai/src/policy/redaction/stream_restore.rs`: `StreamRestorer`
  holds back a partial `⟦…` placeholder across deltas before restoring it.
  **Check:** `crates/mrv-ai/tests/summarizer.rs` with `fake_ai::scripted_chat`:
  cache hit makes no request; cancel stores nothing; a placeholder split across
  two deltas is restored.
- [ ] **36.2.6 Commit.** `feat(ai): cached thread summaries`.

### 36.3 Thread summary UI

**Outcome:** A summary block in the reader side panel with every state, fed by
a Tauri channel.

- [ ] **36.3.1 Stream through a Tauri channel.**
  - `crates/mrv-core/src/ai/requests.rs`: `RequestRegistry` maps
    `RequestHandle(u64)` to a `CancellationToken`.
  - `apps/desktop/src-tauri/src/features/ai_summary/commands.rs`:
    `ai_summarize_thread(thread_id, force, on_event: tauri::ipc::Channel<SummaryEvent>) -> RequestHandle`
    and `ai_cancel(handle)`. `SummaryEvent` is
    `Started { cached } | Delta { text } | Done { model_id, created_at, excluded_count } | Error { kind, message }`.
  - `apps/desktop/src/shared/core-client/channel-stream.ts`: `openStream<E>(start, onEvent) -> { cancel }`
    used by every AI stream. `MockTransport` replays fixture text word by word
    on a timer.

  **Check:** `just bindings`; `channel-stream.test.ts` (events in order, cancel stops them).
- [ ] **36.3.2 Build `features/ai-summary/`** in the standard feature layout.
  - `ai-summary.tsx`: header (title, model badge, Regenerate, Copy, Stop) and body.
  - `use-thread-summary.ts`: one stream per thread, cancelled on unmount or
    thread change; listens for `AiSummaryStale`.
  - `summary-markdown/summary-markdown.tsx`: `react-markdown` with `skipHtml`
    and only `p`, `ul`, `ol`, `li`, `strong`, `em` allowed.
  - States: idle (a **Summarize** button), streaming (text with a caret),
    done, cached ("Summarized 5 min ago"), stale ("New messages since this
    summary · Update"), partial ("2 messages not included: AI privacy
    settings", the `ThreadSummarizer` notice idea), blocked ("AI is off for this
    account" with a link to settings), error.
  - Register it with `registerReaderPanel({ id: "summary", … })` (5.8.3), exported from `features/reader/index.ts`.

  **Check:** `ai-summary.test.tsx` covers each state with `MockTransport`.
  **Design refs:** `ai-summary`, `reader-split`, `loading-state`, `error-state`.
- [ ] **36.3.3 Add the entry points.** A **Summarize** button in the thread
  header, a command palette entry "Summarize thread", and a shortcut in the
  Phase 28.5 shortcut registry. `ai.summary.auto` summarizes on open for
  threads with 3+ messages, only when the provider is local.
  **Check:** `thread-summary-entry.test.tsx`; palette search finds the command.
  **Design refs:** `ai-summary`, `thread-view`, `command-palette`.
- [ ] **36.3.4 Add end-to-end and visual tests.** `apps/desktop/e2e/ai-summary.spec.ts`
  (summarize, reopen cached, stale banner) and
  `apps/desktop/e2e/visual/ai-summary.spec.ts` (each state, light and dark).
  **Check:** `just e2e`.
- [ ] **36.3.5 Commit.** `feat(ai-summary): streaming thread summary in the reader`.

### 36.4 Daily digest

**Outcome:** A scheduled job writes one digest a day, and a digest tab shows it.

- [ ] **36.4.1 Record decision 0085 (digest schedule and scope).**
  `plan/decisions/0085-ai-daily-digest.md`: one digest per local day covering
  mail received since the previous digest (at most 48 h), Inbox folders only,
  at most 15 threads; a missed run happens once after the next start.
  **Check:** the file exists.
- [ ] **36.4.2 Schedule it.** `crates/mrv-ai/src/digest/schedule.rs`:
  `next_run_at(now: DateTime<Local>, time: NaiveTime, last_run: Option<NaiveDate>) -> DateTime<Local>`,
  the `SetNextBiffTime` idea. Job kind `ai.daily_digest` runs and enqueues the
  next one; on startup, `AiService` enqueues a catch-up run if today's digest
  is due and missing. **Check:** unit tests across midnight and both DST changes.
- [ ] **36.4.3 Pick the threads.** `crates/mrv-ai/src/digest/select.rs`:
  `select_digest_threads(conn, &DigestPeriod, &[AccountId], limit) -> Vec<DigestCandidate>`.
  Messages in folders with the Inbox flag, not junk, allowed by policy, grouped
  by thread. Score = 3 × unread + notability, where notability follows
  `GlodaFundAttr.sys.mjs`: from me, addressed to me directly, sender in the
  address book (22). **Check:** `cargo nextest run -p mrv-ai digest::select` on fixtures.
- [ ] **36.4.4 Build the digest.** `crates/mrv-ai/src/digest/builder.rs`: for
  each candidate, reuse the cached summary or make one with `Summarizer`
  (non-streaming sink). Sections take their text from the summaries' overview
  lines, so they never depend on parsing model output. One `digest/v1` call
  writes the overview paragraph (purpose `digest`). Store in `ai_digests`, emit
  `CoreEvent::AiDigestReady { digest_id }`, and send a desktop notification
  when `ai.digest.notify` is on. **Check:** `crates/mrv-ai/tests/digest.rs`
  with the fake provider.
- [ ] **36.4.5 Build `features/ai-digest/`** in the standard feature layout.
  - A `digest` tab type, a `TabTypeDefinition` registered in `app/tab-types.ts` (3.5.1, 3.5.5); a "Daily digest"
    sidebar item with an unread dot until `read_at` is set.
  - `digest-list/` (dates) and `digest-page/` (overview, then sections; each
    section opens its thread in the reader).
  - **Generate now**; empty state when the digest is off, with a link to settings.
  - Digest rows in `features/ai-settings/` (enable, time, accounts, notify).

  **Check:** `ai-digest.test.tsx`, `digest-page.test.tsx`, and
  `apps/desktop/e2e/ai-digest.spec.ts`.
  **Design refs:** `ai-summary`, `thread-view`, `tab-bar`, `sidebar-item`, `empty-state`, `settings-row`.
- [ ] **36.4.6 Add `mrv ai digest --now`** in `crates/mrv-cli/src/commands/ai/digest.rs`;
  it prints the overview and the section titles. **Check:** run it on `.devdata`.
- [ ] **36.4.7 Commit.** `feat(ai-digest): scheduled daily digest and digest tab`.

### 36.5 Evaluation set

**Outcome:** A fixed set of threads with expected key points, a scorer and a
report. This sub-phase is an addition to the roadmap.

- [ ] **36.5.1 Write the evaluation corpus.** `crates/mrv-testkit/fixtures/eval/mail/`:
  30 threads as `.eml` files in `thread-NN/` folders, covering: scheduling
  back and forth, an invoice dispute, a newsletter, a 40-message technical
  thread, a thread in another language, deep quote chains, and one thread whose
  text tries to give the model instructions. `fixtures/eval/summaries.toml`:
  per thread, `key_points = [{ id, any_of = [...] }]` and `must_not = [...]`.
  Phases 38 and 39 extend this corpus. **Check:** `mrv import` loads all 30
  threads into a temp data dir with the expected thread count.
- [ ] **36.5.2 Write the scorer.** `crates/mrv-ai/src/eval/summary_score.rs`:
  `score_summary(text, &ExpectedSummary) -> SummaryScore { coverage, violations }`,
  matching case- and accent-insensitively. **Check:** unit tests.
- [ ] **36.5.3 Add the runner.** `mrv ai eval summaries --provider <id>` in
  `crates/mrv-cli/src/commands/ai/eval.rs` writes
  `bench/results/ai-summaries-<date>.md` (thread, coverage, violations,
  first-token ms, total ms, tokens). Recipe `just eval-summaries`. CI runs it
  with `--provider fake` to keep the harness working; real scores need the
  user's model and are run by hand. Pass bar with the local model: mean
  coverage ≥ 0.7 and zero `must_not` violations. **Check:** `just eval-summaries`.
- [ ] **36.5.4 Commit.** `test(ai): summary evaluation set and scorer`.

## Learning site pages

Site: `learn/phase-36/`. Walkthrough topics:

1. `04-walkthrough/01-versioned-prompts.md`: the registry, strict rendering and why prompt files are never edited.
2. `04-walkthrough/02-fencing-untrusted-text.md`: `Fence`, the nonce and the escape test.
3. `04-walkthrough/03-thread-context-budget.md`: `build_thread_context`, compared with `ThreadSummarizer` in `multimessageview.js`.
4. `04-walkthrough/04-summary-cache.md`: `thread_content_hash`, the cache key and invalidation.
5. `04-walkthrough/05-streaming-over-a-tauri-channel.md`: `SummaryEvent`, `RequestRegistry`, `openStream`.
6. `04-walkthrough/06-the-summary-block.md`: `use-thread-summary` and the eight states.
7. `04-walkthrough/07-scheduling-the-digest.md`: `next_run_at`, compared with `nsMsgBiffManager.cpp`.
8. `04-walkthrough/08-picking-digest-threads.md`: the score and gloda's notability.
9. `04-walkthrough/09-evaluating-summaries.md`: the corpus, `summaries.toml` and the scorer.

## How to test

**Automated**

| Test | Location | Covers |
|---|---|---|
| Prompt rendering | `crates/mrv-ai/src/prompts/*` | Strict variables, snapshots |
| Fencing | `crates/mrv-ai/src/prompts/untrusted.rs` | Fake end markers can't escape |
| Context budget | `crates/mrv-ai/src/summaries/context.rs` | Cap, clipping, omission note |
| Content hash | `crates/mrv-ai/src/summaries/content_hash.rs` | Stable, changes when it should |
| Summarizer | `crates/mrv-ai/tests/summarizer.rs` | Cache hit, cancel, redaction restore in streams |
| Invalidation | `crates/mrv-core/tests/ai_summary_invalidation.rs` | New mail marks summaries stale |
| Digest | `crates/mrv-ai/src/digest/*`, `crates/mrv-ai/tests/digest.rs` | Schedule, DST, selection, build |
| Scorer | `crates/mrv-ai/src/eval/summary_score.rs` | Coverage and violations |
| UI | `apps/desktop/src/features/ai-summary/**`, `features/ai-digest/**` | States and entry points |
| E2E | `apps/desktop/e2e/ai-summary.spec.ts`, `ai-digest.spec.ts` | The visible result in browser mode |

Command: `just test` (plus `just eval-summaries` by hand with the local provider)

**Manual checks**

1. Open a 20-message thread → Summarize → text streams in under the header, then Copy works.
2. Press Stop while streaming → the block returns to idle; `mrv ai log` shows a `cancelled` row.
3. Reopen the thread → the cached summary shows at once and no new `summary` row is in the log.
4. Reply to the thread from another client → the stale banner appears within seconds of the message arriving.
5. Move one message of the thread into an excluded folder → Update → "1 message not included".
6. Set the account to Off → the block shows the blocked state with a link to settings.
7. Settings → digest on, Generate now → a digest tab opens; click a section → its thread opens.
8. Set the digest time two minutes ahead and wait → a notification "Your daily digest is ready" appears.
9. `just eval-summaries` → the report is written and mean coverage is ≥ 0.7.

## Done criteria

- [ ] The visible result works as described, checked by hand.
- [ ] Every step above is ticked.
- [ ] `just ci` passes (lint, sizes, tests, bindings fresh).
- [ ] Decisions 0084 and 0085 are recorded.
- [ ] Opening a thread with a cached summary makes no provider request (checked in the request log).
- [ ] Time to first summary token with the local provider is measured and written in `bench/baseline.json` as `ai.summary_first_token_ms`.
- [ ] `just eval-summaries` with the local provider: mean coverage ≥ 0.7, no `must_not` violations; the report is in the learning site.
- [ ] The learning site `learn/phase-36/` builds with `just learn-phase 36`, all 9 walkthrough pages exist, and all includes resolve.
- [ ] The hub lists this phase.

## Post-phase checklist

- [ ] Remove dead code, debug logging and stray `TODO`s (each remaining TODO names a future step).
- [ ] Record any decisions in `plan/decisions/` and any plan changes in `plan/PLAN-CHANGES.md` (sub-phase 36.5, the proposed `ai-digest` surface).
- [ ] Update `design/references/catalog.md` (accepted differences, the missing digest reference).
- [ ] Design provenance audit: every UI `.tsx` added in this phase starts with a `// design-ref:` line naming real surfaces and library entries, `check_work.py` passes, and no screen was invented where the library had a reference.
- [ ] Take demo screenshots into `learn/phase-36/src/images/` and fill `00-overview.md`.
- [ ] Build the learning site (`just learn`), add the phase row to `learn/hub/src/phases.md`, and merge the glossary.
- [ ] Mark the phase done in `plan/README.md`.
- [ ] Commit: `docs(plan): complete phase 36`.
- [ ] Demo the visible result to the user. List what was built, anything skipped and why, and any open questions.
