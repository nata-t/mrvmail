# Phase 38: Semantic and hybrid search

> Part L: AI and RAG · Previous: [Phase 37](phase-37-ai-compose.md) · Next: [Phase 39](phase-39-mailbox-chat.md)

## Goal and visible result

**Goal:** Search by meaning. Embed the query, add a vector `Retriever` to
`SearchService`, fuse it with the FTS5 retriever by weighted reciprocal rank
fusion, explain why each result matched, and guard quality and speed with an
evaluation set and budget B17.

**Visible result:**

1. Run `just dev` with the embedding index built (Phase 35). Search for
   `the invoice from the plumber last spring`. The plumber's invoice is in the
   top three, although the mail says "Rechnung – Sanitär Müller" and never
   says "plumber".
2. Each result has a "why" line: **Matched words** with the words highlighted,
   **Similar meaning** with the passage that matched, or both.
3. The search bar has a mode menu: **Auto** (default), **Keyword**, **Meaning**.
   `from:anna has:attachment budget` still works in every mode.
4. Stop the local model server and search again: keyword results appear with a
   note "Meaning search unavailable; showing keyword results".
5. `just eval-search` prints recall@10 and MRR for Keyword, Meaning and Hybrid,
   and passes the regression gate.

## Pre-phase checklist

- [ ] Phase 37 is marked done in `plan/README.md`.
- [ ] Read `crates/mrv-search/src/` in full: the `Retriever` trait, `SearchService` (15.4), the query parser (15.3) and the FTS retriever. Steps below assume `Retriever::retrieve(&ParsedQuery, limit) -> Vec<RankedHit>` with `RankedHit { message_id, rank, score }`; use the real names if they differ, and fix this file in the same commit.
- [ ] The vector index from Phase 35 is `ready` for the development data, and decision 0080 names its element type.
- [ ] The benchmark corpus (4.9) and `mrv-bench` exist; B12 has a recorded baseline.
- [ ] **User action:** run `mrv ai eval search --freeze --provider <id>` once in step 38.4.4 with the local embedding model. It downloads nothing; it uses the model the user already installed.
- [ ] Read every file in "Thunderbird reference files" below.
- [ ] Open every design surface listed in "Notion Mail design reference" in `design/references/catalog.md`.
- [ ] **Design-first:** run `python3 .claude/skills/mrvmail/scripts/design.py refs 38` and open every Figma frame (Figma tools; `design.py figma <label>` gives fileKey/nodeId) and screenshot it lists. Build from those references, never from memory (rules §6).

## Thunderbird reference files

Thunderbird searches by keyword only. Gloda's searcher is still the closest
model: it ranks cheaply first and loads full rows only for the top results,
it mixes relevance with recency, and it keeps match offsets to show where a
result matched. Vector retrieval and rank fusion are **new** with no
Thunderbird equivalent.

| Path | What to study | Copy / Simplify / Skip |
|---|---|---|
| `TB/mailnews/db/gloda/modules/GlodaMsgSearcher.sys.mjs` | `GlodaMsgSearcher` (`parseSearchString`, `buildFulltextQuery`, `retrievalLimit`, `sortBy: "-dascore"`, `onItemsAdded` with `scoreOffsets`), the two-phase `NUEVO_FULLTEXT_SQL` (rank under a LIMIT, then fetch offsets only for those), `DASCORE` (rank plus notability, scaled by `FUZZSCORE_TIMESTAMP_FACTOR`, plus date), `COLUMN_ALL_MATCH_SCORES` | **Copy** the two-phase pattern (fuse IDs first, hydrate the window last) and date as tie-breaker. **Simplify** hand-tuned score constants into weighted RRF |
| `TB/mail/base/content/glodaFacetView.js` | The `sortBy` property switching between `-dascore` and `-date`, ties broken by date descending, the `gloda.facetview.sortby` pref | **Copy**: results keep a Relevance / Date sort, and relevance ties fall back to date |
| `TB/mailnews/db/gloda/test/unit/test_msg_search.js` | `test_fulltext_weighting_by_column`, `test_fulltext_weighting_saturation`, `test_static_interestingness_boost_works` | **Copy** as regression tests: hybrid with vector weight 0 must give exactly the keyword order |

**Thunderbird tests to port:** `TB/mailnews/db/gloda/test/unit/test_msg_search.js` → `crates/mrv-search/tests/hybrid_keyword_parity.rs` (the three scenarios above, run through `SearchMode::Hybrid` with `weight_vector = 0`).

## Notion Mail design reference

| Surface | Used in steps | Notes |
|---|---|---|
| `search-bar` | 38.3.2 | Mode menu next to the input; disabled state with tooltip when no index |
| `search-results` | 38.3.3, 38.3.4 | "Why" line, badges, expanded excerpt, coverage and degraded notes |
| `quick-filters` | 38.3.2 | Operators and quick filters keep working in every mode |
| `dropdown-menu`, `tooltip` | 38.3.2 | Mode menu, disabled tooltip |
| `label-pill` | 38.3.3 | "Matched words" and "Similar meaning" badges |
| `error-state` | 38.3.4 | Degraded notice |

Notion Mail's own search is the reference for result density. If no
reference shows a "why" line, follow `search-results` and add a
`missing-reference` entry.

**Library entries** (from `design/references/usage-map.md`; `design.py refs 38` lists the exact Figma entries):
every icon comes from **U1** icons (Notion Icons); this phase also builds from **U2** illustrations (Notion Club, Office Club); **U5** document layout (Page 1, Page 2, Wikis); **U14** help lists (Guides); **U15** grouped lists (Careers).
Each UI file records the entries it used in its `// design-ref:` line.

## Data model changes

None. The vectors live in the Phase 35 tables. New settings keys (`app`
scope): `search.mode` (`"auto" | "keyword" | "semantic"`, default `"auto"`),
`search.hybrid.weight_fts` (1.0), `search.hybrid.weight_vector` (1.0),
`search.hybrid.rrf_k` (60), `search.semantic.min_similarity` (per model, from
the model profile).

## Sub-phases and steps

### 38.1 Query embedding

**Outcome:** A `VectorRetriever` returns ranked messages for the free-text
part of a query, filtered by the query's operators.

- [ ] **38.1.1 Expose the free text of a query.** In `crates/mrv-search/src/query/`,
  add `ParsedQuery::free_text() -> Option<FreeText { text, is_phrase, term_count }>`:
  the words left after operators (`from:`, `has:`, dates, folders) are removed.
  **Check:** `cargo nextest run -p mrv-search free_text` (operators only → `None`;
  a quoted phrase → `is_phrase`).
- [ ] **38.1.2 Make the operator filter reusable.** Expose
  `mrv_search::filters::filter_candidates(conn, &ParsedQuery, &[MessageId]) -> Vec<MessageId>`,
  which applies the query's structured operators to a candidate list with the
  same SQL builder the FTS retriever uses. **Check:** a test that FTS results
  and `filter_candidates` agree on the same operators.
- [ ] **38.1.3 Embed the query.** `crates/mrv-ai/src/retrieval/query_embedder.rs`:
  `QueryEmbedder::embed(text, scope: &[AccountId]) -> Result<QueryVector, AiError>`.
  - Adds the model's query prefix from `model_profiles`.
  - Calls `AiGateway::embed` with purpose `query_embed` and no message IDs.
    Accounts whose policy does not allow the embedding provider are dropped
    from the vector scope.
  - Caches the last 256 `(model_id, text)` vectors in memory.
  - Times out after 2 s; the retriever then reports `Degraded::ProviderUnavailable`.

  **Check:** `crates/mrv-ai/tests/query_embedder.rs` (prefix, cache hit makes no
  request, timeout with the slow fake).
- [ ] **38.1.4 Write the vector retriever.** `crates/mrv-ai/src/retrieval/vector_retriever.rs`:
  `impl mrv_search::Retriever for VectorRetriever`.
  1. KNN on the active `vec_chunks_d<dim>` table, `k = 200`, with the
     `account_id` metadata filter (`retrieval/knn.rs`).
  2. When the element type is `int8` or `bit`, rescore with the float vectors
     from `embeddings` (`retrieval/rescore.rs`).
  3. Group chunks into messages, keeping the best similarity and its chunk ID
     (`retrieval/chunks_to_messages.rs`). Attachment chunks map to their message.
  4. Drop hits below `min_similarity`.
  5. `filter_candidates` with the query's operators; if fewer than 50 are left,
     repeat once with `k = 800`.
  6. Return at most 100 `RankedHit`s, rank 1 first.

  **Check:** `crates/mrv-ai/tests/vector_retriever.rs` with `HashEmbedder`
  vectors: operators filter, attachment chunks map, threshold drops noise.
- [ ] **38.1.5 Register it with `SearchService`.** `crates/mrv-core/src/ai/search_wiring.rs`
  adds the `VectorRetriever` when an index is `ready` and removes it when the
  index is dropped or AI data is deleted. `mrv-search` never depends on
  `mrv-ai`; `mrv-core` does the wiring. **Check:** `crates/mrv-core/tests/ai_search_wiring.rs`.
- [ ] **38.1.6 Commit.** `feat(search): vector retriever over embeddings`.

### 38.2 Hybrid ranking (BM25 + vectors)

**Outcome:** `SearchService` fuses keyword and vector results with weighted
RRF, chooses the mode, and can explain every hit.

- [ ] **38.2.1 Record decision 0087 (hybrid ranking).**
  `plan/decisions/0087-hybrid-ranking.md`: weighted reciprocal rank fusion,
  `score(d) = Σ w_r / (k + rank_r(d))`, `k = 60`, weights from settings, ties
  broken by date descending (`glodaFacetView.js`); why RRF and not score
  normalization (BM25 and cosine scores are on different scales); the Auto mode
  rules from 38.2.3. **Check:** the file exists.
- [ ] **38.2.2 Extend the fusion function.** `fuse_rrf` already exists in
  `crates/mrv-search/src/fusion/rrf.rs` (15.4.3). Add per-mode `FusionWeights`
  and the vector retriever's `RetrieverHits`; change `FusedHit.ranks` to
  `SmallVec<(RetrieverName, u32)>`. It stays pure and knows nothing about AI. **Check:** unit tests (one list keeps
  its order; weight 0 removes a list's influence; date tie-break) and a
  `proptest` that adding a list never removes a message from the union.
- [ ] **38.2.3 Choose the mode.** `crates/mrv-search/src/service/mode.rs`:
  `SearchMode { Keyword, Semantic, Hybrid, Auto }` and
  `resolve_mode(requested, &ParsedQuery, coverage) -> ResolvedMode`. Auto gives
  Keyword when there is no free text, the free text is one word or a quoted
  phrase, or the vector index covers under 80% of chunks in scope; otherwise
  Hybrid. **Check:** `cargo nextest run -p mrv-search mode` (one case per rule).
- [ ] **38.2.4 Run the retrievers and fuse.** In `SearchService::search`:
  run the retrievers concurrently on separate read connections, fuse with
  `fuse_rrf`, then load rows only for the requested window, the gloda
  `NUEVO_FULLTEXT_SQL` idea. The response adds `mode_used` and
  `degraded: Option<Degraded>`. A failing vector retriever never fails the
  search. **Check:** `crates/mrv-search/tests/hybrid_keyword_parity.rs` (the
  three ported gloda scenarios) and `crates/mrv-core/tests/hybrid_search.rs`.
- [ ] **38.2.5 Explain hits.** `crates/mrv-search/src/explain/`:
  `HitExplanation { keyword: Option<KeywordMatch { rank, snippet: Vec<TextSpan> }>, semantic: Option<SemanticMatch { rank, similarity, excerpt }> }`.
  `message_fts` is contentless, so `keyword_snippet.rs`
  (`make_keyword_snippet(body_text, terms, max_chars)`) finds the terms in
  `message_text.body_text` and marks spans, as gloda does with stored offsets.
  The semantic excerpt is the best chunk, cut to about 240 chars around its
  densest sentence. `explain_hits(ids)` runs only for rows on screen.
  **Check:** `cargo nextest run -p mrv-search explain` (diacritics, overlapping terms).
- [ ] **38.2.6 Commit.** `feat(search): hybrid ranking with reciprocal rank fusion`.

### 38.3 Search UI changes

**Outcome:** The search bar has a mode menu, results show why they matched,
and the user can see when meaning search is partial or unavailable.

- [ ] **38.3.1 Extend the commands.** In
  `apps/desktop/src-tauri/src/features/search/commands.rs`, add `mode` to the
  search arguments and `mode_used` and `degraded` to the response; add
  `search_explain(ids) -> Vec<HitExplanation>` and
  `search_index_coverage(scope) -> f32`. Update the transports and
  `search.fixtures.ts`. **Check:** `just bindings`; core-client tests.
- [ ] **38.3.2 Add the mode menu.** `features/search/search-mode/search-mode-menu.tsx`
  and `use-search-mode.ts`: Auto, Keyword, Meaning, saved to `search.mode`. It
  is disabled with the tooltip "Build the semantic index in AI settings" when
  no index is ready. Operators and quick filters are unchanged.
  **Check:** `search-mode-menu.test.tsx`.
  **Design refs:** `search-bar`, `dropdown-menu`, `tooltip`, `quick-filters`.
- [ ] **38.3.3 Add the "why" line.** `features/search/result-why/result-why.tsx`
  and `use-result-explanations.ts` (fetches `search_explain` for visible rows
  only). Badges "Matched words" and "Similar meaning"; the keyword snippet with
  highlighted spans; the semantic excerpt in muted text; click to expand. A
  Relevance / Date sort stays in the results header.
  **Check:** `result-why.test.tsx` (keyword only, semantic only, both).
  **Design refs:** `search-results`, `label-pill`.
- [ ] **38.3.4 Show coverage and degraded notes.** `features/search/search-notices/`:
  "Meaning search covers 78% of your mail" when coverage < 100%, and "Meaning
  search unavailable; showing keyword results" when `degraded` is set, with a
  link to AI settings. **Check:** `search-notices.test.tsx`.
  **Design refs:** `search-results`, `error-state`.
- [ ] **38.3.5 Add end-to-end and visual tests.** `apps/desktop/e2e/semantic-search.spec.ts`
  (mode switch, why line, degraded note) and
  `apps/desktop/e2e/visual/semantic-search.spec.ts`. **Check:** `just e2e`.
- [ ] **38.3.6 Commit.** `feat(search): mode menu and result explanations`.

### 38.4 Evaluation set

**Outcome:** Queries with expected messages, recall@10 and MRR per mode, and a
CI gate that fails on regressions without needing a model.

- [ ] **38.4.1 Record decision 0088 (evaluation harness).**
  `plan/decisions/0088-ai-evaluation-harness.md`: CI runs on **frozen
  vectors** (embeddings of the evaluation corpus and queries made once with the
  reference model and committed), so ranking-code changes are gated without a
  model; model changes are judged by live runs; summary and chat answer quality
  stay manual. **Check:** the file exists.
- [ ] **38.4.2 Extend the evaluation corpus.** Add 150 single messages to
  `crates/mrv-testkit/fixtures/eval/mail/` (invoices from different trades,
  travel, receipts, newsletters, near-duplicates, several languages) and
  `fixtures/eval/search-queries.toml` with 60 queries:
  `{ id, query, kind = "semantic" | "exact" | "mixed", expected = ["<Message-ID>", …] }`.
  Expected messages are named by RFC `Message-ID`, which stays stable across
  imports. Include the plumber-invoice query. **Check:** a loader test that
  every expected Message-ID exists in the corpus.
- [ ] **38.4.3 Write the metrics.** `crates/mrv-ai/src/eval/search_metrics.rs`:
  `recall_at_k(results, expected, k)`, `reciprocal_rank(results, expected)` and
  `summarize_by_kind`. **Check:** unit tests with hand-computed values.
- [ ] **38.4.4 Freeze the vectors.** `mrv ai eval search --freeze --provider <id>`
  embeds every eval chunk and query and writes
  `crates/mrv-testkit/fixtures/eval/vectors/<model-slug>.bin` plus
  `<model-slug>.json` (model, dim, chunker version, corpus hash).
  `crates/mrv-testkit/src/fake_ai/frozen_embedder.rs`: `FrozenEmbedder`
  implements `EmbeddingProvider` from that file and fails with "re-freeze the
  vectors" when the chunker version or corpus hash changed. The user runs the
  freeze. **Check:** the files exist and are under 5 MB.
- [ ] **38.4.5 Add the runner and the gate.** `mrv ai eval search [--frozen | --provider <id>] [--check-baseline <file>]`
  runs Keyword, Semantic and Hybrid and writes
  `bench/results/ai-search-<date>.md`. The gate fails when Hybrid recall@10 or
  MRR is more than 0.02 below `crates/mrv-ai/eval/search-baseline.json`, or when
  Hybrid is more than 0.02 worse than Keyword on `exact` queries. Recipe
  `just eval-search` runs it frozen with the check; add it to `just ci` and to
  the CI `rust-tests` job. **Check:** `just eval-search`; then break the fusion
  weights on purpose and see it fail. Revert.
- [ ] **38.4.6 Tune and set the baseline.** Run a grid over
  `weight_vector ∈ {0.5, 1, 1.5, 2}` and `k ∈ {20, 60}` on frozen vectors.
  Keep the best setting as the default and write it, with the numbers, into
  decision 0087 and the baseline file. Floors: Hybrid recall@10 ≥ 0.85 overall,
  and Hybrid MRR at least 0.10 above Keyword on `semantic` queries.
  **Check:** `just eval-search` passes with the new baseline.
- [ ] **38.4.7 Commit.** `test(search): semantic search evaluation set and ci gate`.

### 38.5 Performance budget B17

**Outcome:** Hybrid search over the 500k corpus meets B17. This sub-phase is
an addition to the roadmap.

- [ ] **38.5.1 Generate corpus embeddings.** `mrv corpus embed --fake --dim <dim>`
  fills `embeddings` and the vector index for the benchmark corpus with
  `HashEmbedder` at the production dimension. Quality doesn't matter here,
  only size and speed. **Check:** `mrv ai status` on the bench data dir shows
  every chunk embedded.
- [ ] **38.5.2 Add the B17 scenario.** `crates/mrv-bench/src/scenarios/semantic_search.rs`:
  50 queries with precomputed query vectors; measure Hybrid end to end (FTS,
  KNN, rescoring, fusion, first 50 rows loaded) at p50 and p95. Budget **B17:
  ≤ 300 ms p95**. Query embedding time is measured separately with the local
  provider and reported, because it depends on the user's hardware.
  **Check:** `just bench` prints B17.
- [ ] **38.5.3 Fix hot spots if needed.** In this order: run FTS and KNN
  concurrently, lower `k`, use the `int8`/`bit` prefilter, cache the account
  filter list. Re-run after each change. Confirm B12 (keyword search) is
  unchanged. **Check:** B17 ≤ 300 ms and B12 ≤ 150 ms in the report.
- [ ] **38.5.4 Record the numbers.** Add B17 and `ai.query_embed_ms` to
  `bench/baseline.json`, and put the report table in the learning site.
  **Check:** the baseline file has both entries.
- [ ] **38.5.5 Commit.** `perf(search): meet the semantic search budget`.

## Learning site pages

Site: `learn/phase-38/`. Walkthrough topics:

1. `04-walkthrough/01-free-text-and-operators.md`: `free_text()` and `filter_candidates`.
2. `04-walkthrough/02-embedding-the-query.md`: `QueryEmbedder`, prefixes, cache and timeout.
3. `04-walkthrough/03-the-vector-retriever.md`: KNN, rescoring, chunks to messages, the threshold.
4. `04-walkthrough/04-reciprocal-rank-fusion.md`: `fuse_rrf`, weights and ties, compared with gloda's `DASCORE`.
5. `04-walkthrough/05-auto-mode.md`: `resolve_mode` and why short queries stay keyword.
6. `04-walkthrough/06-why-this-result.md`: keyword snippets without FTS content and semantic excerpts.
7. `04-walkthrough/07-search-ui-changes.md`: the mode menu, the why line and the notices.
8. `04-walkthrough/08-evaluation-with-frozen-vectors.md`: the queries, the metrics and the CI gate.
9. `04-walkthrough/09-meeting-b17.md`: the bench scenario and the report table.

## How to test

**Automated**

| Test | Location | Covers |
|---|---|---|
| Free text | `crates/mrv-search/src/query/*` | Operators removed, phrases |
| Query embedder | `crates/mrv-ai/tests/query_embedder.rs` | Prefix, cache, timeout |
| Vector retriever | `crates/mrv-ai/tests/vector_retriever.rs` | Filters, attachments, threshold |
| RRF | `crates/mrv-search/src/fusion/rrf.rs` | Order, weights, ties, union property |
| Keyword parity | `crates/mrv-search/tests/hybrid_keyword_parity.rs` | Ported gloda scenarios |
| Hybrid search | `crates/mrv-core/tests/hybrid_search.rs` | Fusion, degraded mode |
| Explanations | `crates/mrv-search/src/explain/*` | Snippets and excerpts |
| Eval metrics and gate | `crates/mrv-ai/src/eval/search_metrics.rs`, `just eval-search` | recall@10, MRR, regressions |
| UI | `features/search/{search-mode,result-why,search-notices}/*.test.tsx` | Menu, why line, notices |
| E2E | `apps/desktop/e2e/semantic-search.spec.ts` | The visible result in browser mode |
| Budget | `crates/mrv-bench/src/scenarios/semantic_search.rs` | B17 |

Command: `just test && just eval-search` (plus `just bench` for B17)

**Manual checks**

1. Search `the invoice from the plumber last spring` in Auto → the plumber's invoice is in the top three with a "Similar meaning" badge.
2. Search `"Rechnung"` (quoted) → Auto uses Keyword; the why line shows highlighted words only.
3. Search `from:anna budget` in Meaning mode → only Anna's messages appear.
4. Delete all AI data → the mode menu is disabled and Auto behaves as Keyword.
5. Stop the local model server → search shows the degraded note and keyword results within the normal time.
6. Rebuild the index halfway → the coverage note shows the current percentage.
7. Open the request log → `query_embed` rows with no message IDs.
8. `just eval-search` → the table shows Hybrid above Keyword on semantic queries and the gate passes.

## Done criteria

- [ ] The visible result works as described, checked by hand.
- [ ] Every step above is ticked.
- [ ] `just ci` passes, including `just eval-search`.
- [ ] Decisions 0087 and 0088 are recorded.
- [ ] B17: Hybrid search over the 500k corpus ≤ 300 ms p95 (query embedding excluded and reported separately); B12 still ≤ 150 ms.
- [ ] Evaluation floors met: Hybrid recall@10 ≥ 0.85; Hybrid MRR ≥ Keyword MRR + 0.10 on semantic queries; no worse than Keyword by more than 0.02 on exact queries.
- [ ] The learning site `learn/phase-38/` builds with `just learn-phase 38`, all 9 walkthrough pages exist, and all includes resolve.
- [ ] The hub lists this phase.

## Post-phase checklist

- [ ] Remove dead code, debug logging and stray `TODO`s (each remaining TODO names a future step).
- [ ] Record any decisions in `plan/decisions/` and any plan changes in `plan/PLAN-CHANGES.md` (B17 in 13-performance-budgets, `just eval-search` in 04-tooling-and-ci, sub-phase 38.5).
- [ ] Update `design/references/catalog.md` (accepted differences, the "why" line reference).
- [ ] Design provenance audit: every UI `.tsx` added in this phase starts with a `// design-ref:` line naming real surfaces and library entries, `check_work.py` passes, and no screen was invented where the library had a reference.
- [ ] Take demo screenshots into `learn/phase-38/src/images/` and fill `00-overview.md`.
- [ ] Build the learning site (`just learn`), add the phase row to `learn/hub/src/phases.md`, and merge the glossary.
- [ ] Mark the phase done in `plan/README.md`.
- [ ] Commit: `docs(plan): complete phase 38`.
- [ ] Demo the visible result to the user. List what was built, anything skipped and why, and any open questions.
